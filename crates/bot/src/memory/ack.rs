//! Generated from `bot/memory/ack.py` by tools/py2rs.py.
//!
//! Say back the thing they just told you, in their own words.
//!
//! A person who says "my sister is called Meg" or "we're flying to Rome on Monday" is handing you
//! something. A friend answers with the thing itself - "Meg, got it" or "Rome on Monday, nice" -
//! not one stock line for every line ("Noted!") and not a question at the end every time either.
//! The store is what makes the echo possible; the person's own words are what make it fit.
//!
//! bot/modules/memory_store.py asks this after its recall answers, and only for a line that is
//! telling the bot something. Every rule here is a guard against taking a turn that is not that:
//!
//! * only a statement - never a question, a request, a greeting, a thanks or a "yes"
//!   (bot/understanding's kind, in memory["understood"]);
//! * only when the line gave the store a fact (bot/memory/facts.extract found one), or when it adds
//!   a detail to the thing we are already on ("i work from home" after a question about naps), so
//!   small talk the bot merely heard is never echoed back;
//! * never a greeting or a self-introduction, because the chat module answers "Nice to meet you,
//!   Tom" better than an echo can;
//! * never a line with a feeling, a loss or good news in it: those belong to the modules that
//!   answer them, and "your dad died in March - noted" would be awful. The caller passes only
//!   lines whose mood is neutral, and bot/compose/loss.py and bot/compose/badnews.py are asked
//!   here as well, so a kind reply always wins over an echo;
//! * never a body that hurts, a fit or a wound ("your dog choked on a bone - noted" says nothing
//!   about the dog), and never a birthday nobody reached ("your mum would have been 70 - noted");
//! * the echo is short: the first clause or two of what they said, cut at a word, so the reply
//!   matches the line instead of repeating it.
//!
//! The frames vary through bot.compose.pick, so the bot does not say "noted" three times running.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 289;
const K: u32 = 54961;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 23403;
    pub const G_loss: u32 = 23404;
    pub const G_negated: u32 = 23405;
    pub const G_pick: u32 = 23406;
    pub const G_trouble: u32 = 23407;
    pub const G_reads_as_bad_news: u32 = 23408;
    pub const G_reads_for_a_pet: u32 = 23409;
    pub const G_reads_like_a_symptom: u32 = 23410;
    pub const G_reads_as_good_news: u32 = 23411;
    pub const G_reads_as_settled: u32 = 23412;
    pub const G_worry_on_the_table: u32 = 23413;
    pub const G_understanding: u32 = 23414;
    pub const G_SHIFT_EARLY: u32 = 23415;
    pub const G_SHIFT_LATE: u32 = 23416;
    pub const G_VERBISH: u32 = 23417;
    pub const G_NUMBER_WORDS: u32 = 23418;
    pub const G_LEFT_OFF_CONTRACTION: u32 = 23419;
    pub const G_LEADERS: u32 = 23420;
    pub const G_opens_without_subject: u32 = 23421;
    pub const G_without_a_leading_exclamation: u32 = 23422;
    pub const G_last_user: u32 = 23423;
    pub const G_there_is_a_chat: u32 = 23424;
    pub const G_opening: u32 = 23425;
    pub const G_say_it_back: u32 = 23426;
    pub const G_facts: u32 = 23427;
    pub const G_hours_after: u32 = 23428;
    pub const G_named: u32 = 23429;
    pub const G_narrow: u32 = 23430;
    pub const G_not_a_trip: u32 = 23431;
    pub const G_taste: u32 = 23432;
    pub const G_topics: u32 = 23433;
    pub const G_stuck_line: u32 = 23434;
    pub const G_DAYS: u32 = 23435;
    pub const G_MONTHS: u32 = 23436;
    pub const G_a_limit_on_the_plan: u32 = 23437;
    pub const G__person_from_pronoun: u32 = 23438;
    pub const G__pronoun_fits: u32 = 23439;
    pub const G_CHILD: u32 = 23440;
    pub const G_PERSON_GROUP: u32 = 23441;
    pub const G_FACTS: u32 = 23442;
    pub const G_EXPLAIN_TAIL: u32 = 23443;
    pub const G_HAVE_THING: u32 = 23444;
    pub const G_NOT_A_THING: u32 = 23445;
    pub const G_AN_AIM: u32 = 23446;
    pub const G_A_FEELING_ABOUT_IT: u32 = 23447;
    pub const G_SOMEONE_GOOD: u32 = 23448;
    pub const G_SOMEONE_TAIL: u32 = 23449;
    pub const G_SOMEONE_COMING: u32 = 23450;
    pub const G_NOT_A_VISIT: u32 = 23451;
    pub const G_VISIT_TAIL: u32 = 23452;
    pub const G_SOMEONE_MILESTONE: u32 = 23453;
    pub const G_SOMEONE_MILESTONE_TAIL: u32 = 23454;
    pub const G_A_SECOND_PERSON: u32 = 23455;
    pub const G_A_BIRTHDAY_TOLD: u32 = 23456;
    pub const G_A_PLAN_VERB: u32 = 23457;
    pub const G_A_DATE_TOLD: u32 = 23458;
    pub const G__a_relation: u32 = 23459;
    pub const G__the_pronoun: u32 = 23460;
    pub const G__the_ages_held: u32 = 23461;
    pub const G__people_in_chat: u32 = 23462;
    pub const G_a_person_named_alone: u32 = 23463;
    pub const G__the_question_about: u32 = 23464;
    pub const G_A_POINTED_AT: u32 = 23465;
    pub const G_a_person_pointed_at: u32 = 23466;
    pub const G__how_many_people: u32 = 23467;
    pub const G__the_people_pointed_at: u32 = 23468;
    pub const G__an_age_held: u32 = 23469;
    pub const G__the_person_pointed_at: u32 = 23470;
    pub const G_a_second_person: u32 = 23471;
    pub const G_A_PERSON_ALONE: u32 = 23472;
    pub const G_WHICH_ONE: u32 = 23473;
    pub const G_A_GROUP_ALONE: u32 = 23474;
    pub const G_A_POSITION: u32 = 23475;
    pub const G_A_POSITION_MAYBE_A_THING: u32 = 23476;
    pub const G_A_POSITION_LINES: u32 = 23477;
    pub const G_A_PERSON_ALONE_LINES: u32 = 23478;
    pub const G_A_KNOWN_AGE_LINES: u32 = 23479;
    pub const G_A_TWO_ALONE_LINES: u32 = 23480;
    pub const G_A_GROUP_ALONE_LINES: u32 = 23481;
    pub const G_FRAMES: u32 = 23482;
    pub const G_STILL_TO_DO: u32 = 23483;
    pub const G_NOT_ONE_THING: u32 = 23484;
    pub const G_THE_LIMIT_GOES_FIRST: u32 = 23485;
    pub const G__A_PLAN_WAS_GIVEN: u32 = 23486;
    pub const G__the_last_reply_gave_a_plan: u32 = 23487;
    pub const G__a_limit_on_the_plan: u32 = 23488;
    pub const G_DAY_SOON: u32 = 23489;
    pub const G_DAY_BEEN_AND_GONE: u32 = 23490;
    pub const G_A_DOING: u32 = 23491;
    pub const G_A_FIGURE: u32 = 23492;
    pub const G_A_DOING_TURNED_DOWN: u32 = 23493;
    pub const G_DAY_JUST_A_STATE: u32 = 23494;
    pub const G_DAY_FAR: u32 = 23495;
    pub const G_A_DAY_ASKED: u32 = 23496;
    pub const G_NOT_A_DAY_TO_LOOK_FORWARD_TO: u32 = 23497;
    pub const G_SOON_TAIL: u32 = 23498;
    pub const G_FAR_TAIL: u32 = 23499;
    pub const G_SORRY_TAIL: u32 = 23500;
    pub const G__a_day_coming: u32 = 23501;
    pub const G__SAID_BACK: u32 = 23502;
    pub const G__SENTENCE: u32 = 23503;
    pub const G__SPACED_DASH: u32 = 23504;
    pub const G_reads_as_a_receipt: u32 = 23505;
    pub const G__one_frame: u32 = 23506;
    pub const G_WORK_FRAMES: u32 = 23507;
    pub const G_WORK_PLACE: u32 = 23508;
    pub const G_HABIT_TAIL: u32 = 23509;
    pub const G_GOING_TAIL: u32 = 23510;
    pub const G_TRIP_TAIL: u32 = 23511;
    pub const G_OCCASION_TAIL: u32 = 23512;
    pub const G_PET_TAIL_ONE: u32 = 23513;
    pub const G_PET_TAIL_MANY: u32 = 23514;
    pub const G_OCCASION_FLAT_TAIL: u32 = 23515;
    pub const G_DIARY_WORDS: u32 = 23516;
    pub const G_DIARY_THING: u32 = 23517;
    pub const G_DIARY_TIME: u32 = 23518;
    pub const G_DIARY_TAIL: u32 = 23519;
    pub const G_DIARY_TIME_TAIL: u32 = 23520;
    pub const G_MEETING_TAIL: u32 = 23521;
    pub const G_MEETING_TIME_TAIL: u32 = 23522;
    pub const G_COMING_TO_STAY: u32 = 23523;
    pub const G_VISIT_TAIL_ONE: u32 = 23524;
    pub const G_VISIT_TAIL_MANY: u32 = 23525;
    pub const G_PLURAL_KIN: u32 = 23526;
    pub const G_A_COMING_WORD: u32 = 23527;
    pub const G__more_than_one_coming: u32 = 23528;
    pub const G_OCCASIONS: u32 = 23529;
    pub const G_SHOWER: u32 = 23530;
    pub const G_PLACES_WITH_THE: u32 = 23531;
    pub const G_THING_BEFORE: u32 = 23532;
    pub const G_PAST_PLAN: u32 = 23533;
    pub const G_TRIP_VERB: u32 = 23534;
    pub const G_DESTINATION: u32 = 23535;
    pub const G_ARRIVE_VERB: u32 = 23536;
    pub const G_DESTINATION_ARRIVAL: u32 = 23537;
    pub const G_NOT_A_TRIP: u32 = 23538;
    pub const G_DATE_AHEAD: u32 = 23539;
    pub const G_DREADED_OCCASION: u32 = 23540;
    pub const G_HOW_LONG_ALREADY: u32 = 23541;
    pub const G_reads_as_a_trip: u32 = 23542;
    pub const G_HABIT: u32 = 23543;
    pub const G_GOING: u32 = 23544;
    pub const G_OBLIGED: u32 = 23545;
    pub const G_FEELING: u32 = 23546;
    pub const G_GOING_BAD: u32 = 23547;
    pub const G_BUDGET_FRAMES: u32 = 23548;
    pub const G_PERIOD: u32 = 23549;
    pub const G_A_SPAN_OF_TIME: u32 = 23550;
    pub const G_FOR_A_THING: u32 = 23551;
    pub const G_BUYING: u32 = 23552;
    pub const G_MONEY: u32 = 23553;
    pub const G_SPENDING_FRAMES: u32 = 23554;
    pub const G_FOOD_FRAMES: u32 = 23555;
    pub const G_DRINK_FRAMES: u32 = 23556;
    pub const G_CONDITION_FOOD: u32 = 23557;
    pub const G_CONDITION_FRAMES: u32 = 23558;
    pub const G_OTHER_LIMIT_FRAMES: u32 = 23559;
    pub const G_LIMIT_FRAMES: u32 = 23560;
    pub const G_A_STAY_PLAN: u32 = 23561;
    pub const G_A_TRIP_PLAN: u32 = 23562;
    pub const G_A_STAY_PERSON: u32 = 23563;
    pub const G__the_plan_in_hand: u32 = 23564;
    pub const G__LIMIT_ONLY: u32 = 23565;
    pub const G__OPENS_WITH_AN_ASK: u32 = 23566;
    pub const G_LIKES_FRAMES: u32 = 23567;
    pub const G_A_LIKE_OF_ONE_THING: u32 = 23568;
    pub const G_A_LIKE_ECHO: u32 = 23569;
    pub const G_A_LIKE_WITH_TWO_HALVES: u32 = 23570;
    pub const G_A_PERSON_LIKED: u32 = 23571;
    pub const G__a_like_of_one_thing: u32 = 23572;
    pub const G__only_a_liking: u32 = 23573;
    pub const G_a_liked_thing: u32 = 23574;
    pub const G__AN_ABILITY: u32 = 23575;
    pub const G_PLAN_TURNS: u32 = 23576;
    pub const G_a_limit_reply: u32 = 23577;
    pub const G_WANTS_IT: u32 = 23578;
    pub const G__a_plan_on_the_table: u32 = 23579;
    pub const G_SAID_BACK_WORDS: u32 = 23580;
    pub const G_LIMIT_AFTER_THE_LINE: u32 = 23581;
    pub const G__a_limit_reply: u32 = 23582;
    pub const G_a_limit_for_the_plan: u32 = 23583;
    pub const G_UP_CLOSED: u32 = 23584;
    pub const G_LEFT_CLOSED: u32 = 23585;
    pub const G_SEPARATION: u32 = 23586;
    pub const G_HEAVY_TURNS: u32 = 23587;
    pub const G__NOT_A_BODY_PART: u32 = 23588;
    pub const G__BULLIED: u32 = 23589;
    pub const G_HURTS_A_PERSON: u32 = 23590;
    pub const G_A_NAME_WAS_VIOLENT: u32 = 23591;
    pub const G_reads_as_cruelty: u32 = 23592;
    pub const G_HEAVY_FRAMES: u32 = 23593;
    pub const G_STILL_FRAMES: u32 = 23594;
    pub const G_LEAD_IN: u32 = 23595;
    pub const G_WANTS_ANSWER: u32 = 23596;
    pub const G_GREETING: u32 = 23597;
    pub const G_DEATH_WORDS: u32 = 23598;
    pub const G_ON_NIGHTS: u32 = 23599;
    pub const G_EARLY_RISE: u32 = 23600;
    pub const G_LATE_FINISH: u32 = 23601;
    pub const G_LONG_SHIFT: u32 = 23602;
    pub const G_SHIFTS_ALL_OVER: u32 = 23603;
    pub const G_WORK_FROM_HOME: u32 = 23604;
    pub const G_NIGHT_TAIL: u32 = 23605;
    pub const G_EARLY_TAIL: u32 = 23606;
    pub const G_LATE_TAIL: u32 = 23607;
    pub const G_LONG_TAIL: u32 = 23608;
    pub const G_SPREAD_TAIL: u32 = 23609;
    pub const G_HOME_TAIL: u32 = 23610;
    pub const G_AN_ASK: u32 = 23611;
    pub const G_reads_as_an_ask: u32 = 23612;
    pub const G_NOT_THE_HOURS: u32 = 23613;
    pub const G_WHEN_DETAIL: u32 = 23614;
    pub const G_WHEN_TODAY: u32 = 23615;
    pub const G_WHEN_TOMORROW: u32 = 23616;
    pub const G_WHEN_DAYS: u32 = 23617;
    pub const G_COUNTED: u32 = 23618;
    pub const G_COUNT: u32 = 23619;
    pub const G__shape_of: u32 = 23620;
    pub const G_WHEN_TODAY_TAIL: u32 = 23621;
    pub const G_WHEN_TOMORROW_TAIL: u32 = 23622;
    pub const G_WHEN_DAYS_TAIL: u32 = 23623;
    pub const G_WHEN_ROOMY_TAIL: u32 = 23624;
    pub const G_TIME_WORD: u32 = 23625;
    pub const G_CLOCK_DETAIL: u32 = 23626;
    pub const G_CLOCK_AT: u32 = 23627;
    pub const G_CLOCK_MORNING_TAIL: u32 = 23628;
    pub const G_CLOCK_AFTER_TAIL: u32 = 23629;
    pub const G_CLOCK_EVENT: u32 = 23630;
    pub const G_CLOCK_FLAT: u32 = 23631;
    pub const G_CLOCK_FLAT_TAIL: u32 = 23632;
    pub const G_CLOCK_WORDS: u32 = 23633;
    pub const G__clock_shape: u32 = 23634;
    pub const G_STEP_OPENS: u32 = 23635;
    pub const G__tells_them_what_to_do: u32 = 23636;
    pub const G_WOULD_HAVE_BEEN: u32 = 23637;
    pub const G_BODY: u32 = 23638;
    pub const G_BODY_STATE_WORDS: u32 = 23639;
    pub const G_BODY_STATE_PHRASES: u32 = 23640;
    pub const G_BODY_STATE_TAIL: u32 = 23641;
    pub const G__a_bare_state: u32 = 23642;
    pub const G_BLEED: u32 = 23643;
    pub const G_SELF_INTRO: u32 = 23644;
    pub const G_MEET_GREET: u32 = 23645;
    pub const G_SUBJECT: u32 = 23646;
    pub const G_STOP: u32 = 23647;
    pub const G_WORD: u32 = 23648;
    pub const G_POLITE: u32 = 23649;
    pub const G_TAIL_OFF: u32 = 23650;
    pub const G_without_filler: u32 = 23651;
    pub const G_STATE: u32 = 23652;
    pub const G_TROUBLE: u32 = 23653;
    pub const G__EMPTY: u32 = 23654;
    pub const G__FEELING_WORDS: u32 = 23655;
    pub const G_A_FEELING: u32 = 23656;
    pub const G_GOOD_MOOD: u32 = 23657;
    pub const G_A_EVENT: u32 = 23658;
    pub const G_A_CLEAR: u32 = 23659;
    pub const G_A_RESULT: u32 = 23660;
    pub const G_A_MOVED: u32 = 23661;
    pub const G_has_news: u32 = 23662;
    pub const G_COMPLAINT: u32 = 23663;
    pub const G__NOT_A_DETAIL: u32 = 23664;
    pub const G__SAID_YES_NO: u32 = 23665;
    pub const G__ANSWER_OPENER: u32 = 23666;
    pub const G__ASKS_MIDWAY: u32 = 23667;
    pub const G__ASKED_FOR: u32 = 23668;
    pub const G_DIGIT: u32 = 23669;
    pub const G__FAULT: u32 = 23670;
    pub const G__NOT_A_DETAIL_SUBJECT: u32 = 23671;
    pub const G_FRAGMENT: u32 = 23672;
    pub const G_WITH_SLASH: u32 = 23673;
    pub const G_DURATION_UNITS: u32 = 23674;
    pub const G_TWO_TO: u32 = 23675;
    pub const G_TWO_PLACE: u32 = 23676;
    pub const G_TWO_VERB: u32 = 23677;
    pub const G_SPEAK: u32 = 23678;
    pub const G_ITS_OWNS_AFTER: u32 = 23679;
    pub const G_SHORT: u32 = 23680;
    pub const G_YES_AFTER: u32 = 23681;
    pub const G_CLAUSES: u32 = 23682;
    pub const G_MOST: u32 = 23683;
    pub const G__repaired: u32 = 23684;
    pub const G_CORRECTED_WITH_UNIT: u32 = 23685;
    pub const G_CORRECTED_ALONE: u32 = 23686;
    pub const G_VALUE_UNIT_WORDS: u32 = 23687;
    pub const G_VALUE_UNIT_GLUED: u32 = 23688;
    pub const G_A_MEASURE: u32 = 23689;
    pub const G_WHOLE_FREQUENCY: u32 = 23690;
    pub const G__the_values_measures: u32 = 23691;
    pub const G__the_units_measure: u32 = 23692;
    pub const G__the_unit_is_said_twice: u32 = 23693;
    pub const G_PUT_RIGHT_LEAD: u32 = 23694;
    pub const G_PUT_RIGHT_TAIL: u32 = 23695;
    pub const G__without_a_frame: u32 = 23696;
    pub const G__without_a_not: u32 = 23697;
    pub const G__the_bare_value: u32 = 23698;
    pub const G_value_put_right: u32 = 23699;
    pub const G__without_a_unit_already_in_the_value: u32 = 23700;
    pub const G__the_line_before: u32 = 23701;
    pub const G__the_unit_before: u32 = 23702;
    pub const G_GIVEN_AWAY: u32 = 23703;
    pub const G_GIVEN_ANIMAL: u32 = 23704;
    pub const G_NOT_THEIRS: u32 = 23705;
    pub const G_GIVEN_AWAY_REPLIES: u32 = 23706;
    pub const G__the_animal_given_away: u32 = 23707;
    pub const G_pet_given_away: u32 = 23708;
    pub const G_OFFERS_A_CHAT: u32 = 23709;
    pub const G_CHAT_OFFER_REPLY: u32 = 23710;
    pub const G__offers_a_chat: u32 = 23711;
    pub const G_A_DATE_ALONE: u32 = 23712;
    pub const G_A_MONTH_ALONE: u32 = 23713;
    pub const G_A_WEEKDAY: u32 = 23714;
    pub const G_A_DATE_ON_A_PLAN: u32 = 23715;
    pub const G_A_DAY_ON_A_PLAN: u32 = 23716;
    pub const G_A_WORRIED_ABOUT_IT: u32 = 23717;
    pub const G_A_DATE_ON_A_HARD_PLAN: u32 = 23718;
    pub const G_A_DAY_ON_A_HARD_PLAN: u32 = 23719;
    pub const G_A_MILESTONE: u32 = 23720;
    pub const G__the_plan_a_date_belongs_to: u32 = 23721;
    pub const G__a_date_on_the_thing_in_hand: u32 = 23722;
    pub const G__after_the_hello: u32 = 23723;
    pub const G_reply: u32 = 23724;
    pub const G_REMARK_BACK: u32 = 23725;
    pub const G_REMARK_EXPENSE: u32 = 23726;
    pub const G_REMARK_STILL_TO_COME: u32 = 23727;
    pub const G_REMARK_ALREADY_PAID: u32 = 23728;
    pub const G_REMARK_LONG: u32 = 23729;
    pub const G_REMARK_BETTER: u32 = 23730;
    pub const G_REMARK_HARD: u32 = 23731;
    pub const G_REMARK_WORK: u32 = 23732;
    pub const G_REMARK_GONE: u32 = 23733;
    pub const G_GROWING: u32 = 23734;
    pub const G_REMARK_REPLIES: u32 = 23735;
    pub const G_REMARK_PRICE_AHEAD: u32 = 23736;
    pub const G_REMARK_TWO_SIDED: u32 = 23737;
    pub const G_REMARK_JUDGES_THE_PRICE: u32 = 23738;
    pub const G_REMARK_FIGURE: u32 = 23739;
    pub const G_REMARK_FIGURE_REPLIES: u32 = 23740;
    pub const G_REMARK_KINDS: u32 = 23741;
    pub const G__the_opening_instead: u32 = 23742;
    pub const G__a_hand_back: u32 = 23743;
    pub const G__a_remark_on_what_was_said: u32 = 23744;
    pub const G__a_price_still_to_come: u32 = 23745;
    pub const G__a_result_is_on_the_table: u32 = 23746;
    pub const G__HOLE: u32 = 23747;
    pub const G__NOT_WORDS: u32 = 23748;
    pub const G__ending_of: u32 = 23749;
    pub const G__pick_ending: u32 = 23750;
    pub const G_PERSON_WORDS: u32 = 23751;
    pub const G_A_REASON_MARKER: u32 = 23752;
    pub const G_NO_REASON: u32 = 23753;
    pub const G_A_CLAUSE_OF_ITS_OWN: u32 = 23754;
    pub const G_AN_AGE_ALONE: u32 = 23755;
    pub const G__after_a_feeling: u32 = 23756;
    pub const G__a_heavy_reply_just_before: u32 = 23757;
    pub const G_THE_STORY_GOES_ON: u32 = 23758;
    pub const G_THIRD_PERSON: u32 = 23759;
    pub const G__bad_news_just_before: u32 = 23760;
    pub const G_carries_the_story_on: u32 = 23761;
    pub const G_LENGTH_TAIL: u32 = 23762;
    pub const G_SINCE_TAIL: u32 = 23763;
    pub const G_LENGTH_KEEPS: u32 = 23764;
    pub const G_THE_OLD_ONE: u32 = 23765;
    pub const G_REPLACING: u32 = 23766;
    pub const G_OLD_ONE_TAIL: u32 = 23767;
    pub const G_the_old_one_aged: u32 = 23768;
    pub const G__the_length: u32 = 23769;
    pub const G__the_hours: u32 = 23770;
    pub const G__a_deadline: u32 = 23771;
    pub const G__an_hour_on_the_day: u32 = 23772;
    pub const G_THE_NOUN_IS_AT: u32 = 23773;
    pub const G_A_MARKED_HOUR: u32 = 23774;
    pub const G__the_figure_is_an_hour: u32 = 23775;
    pub const G__a_clock_time: u32 = 23776;
    pub const G__hours_family: u32 = 23777;
    pub const G_AS_WELL: u32 = 23778;
    pub const G_A_CHILD_IN_THE_LINE: u32 = 23779;
    pub const G_PET_ADDED: u32 = 23780;
    pub const G_PET_ALL_RIGHT: u32 = 23781;
    pub const G__a_pet_that_is_all_right: u32 = 23782;
    pub const G_INTRODUCED_BEFORE: u32 = 23783;
    pub const G_A_NAME_AFTER: u32 = 23784;
    pub const G__nothing_added_but_the_pet: u32 = 23785;
    pub const G_A_VAGUE_MANY: u32 = 23786;
    pub const G_ANIMAL_TAKEN_BACK: u32 = 23787;
    pub const G_A_WANTED_ANIMAL: u32 = 23788;
    pub const G_A_WANT_TURNED_DOWN: u32 = 23789;
    pub const G_A_HAD_AN_ANIMAL: u32 = 23790;
    pub const G_ANIMAL_HAD_ONCE: u32 = 23791;
    pub const G_A_PET_WANTED: u32 = 23792;
    pub const G_A_WANTED_ANIMAL_TAIL: u32 = 23793;
    pub const G__a_wanted_animal: u32 = 23794;
    pub const G__an_animal_wanted: u32 = 23795;
    pub const G__an_animal_they_had_once: u32 = 23796;
    pub const G_PET_WORD: u32 = 23797;
    pub const G__what_a_wanted_animal_needs: u32 = 23798;
    pub const G_ANIMAL_COMING: u32 = 23799;
    pub const G_PET_TAIL_COMING: u32 = 23800;
    pub const G_PET_TAIL_COMING_MANY: u32 = 23801;
    pub const G__the_pets_are_coming: u32 = 23802;
    pub const G__the_animal_coming: u32 = 23803;
    pub const G__the_taken_back_animal: u32 = 23804;
    pub const G__an_animal_turned_down: u32 = 23805;
    pub const G__on_record: u32 = 23806;
    pub const G_WISH_FOR_AN_ANIMAL: u32 = 23807;
    pub const G_A_BREED_BEING_CHOSEN: u32 = 23808;
    pub const G__an_animal_only_planned: u32 = 23809;
    pub const G__the_wished_animal: u32 = 23810;
    pub const G__only_a_wish: u32 = 23811;
    pub const G__an_animal_taken_back: u32 = 23812;
    pub const G__the_pets_said: u32 = 23813;
    pub const G__plain: u32 = 23814;
    pub const G__about_them: u32 = 23815;
    pub const G_NOBODY_AROUND: u32 = 23816;
    pub const G_NOBODY_AROUND_ASK: u32 = 23817;
    pub const G_ANYBODY_AT_ALL: u32 = 23818;
    pub const G_OTHER_PERSON: u32 = 23819;
    pub const G_GOING_HOME: u32 = 23820;
    pub const G_ON_THE_MEND: u32 = 23821;
    pub const G_BACK_AT_IT: u32 = 23822;
    pub const G_GOING_HOME_TAIL: u32 = 23823;
    pub const G_ON_THE_MEND_TAIL: u32 = 23824;
    pub const G_BACK_AT_IT_TAIL: u32 = 23825;
    pub const G_GOING_HOME_MINE: u32 = 23826;
    pub const G_ON_THE_MEND_MINE: u32 = 23827;
    pub const G_BACK_AT_IT_MINE: u32 = 23828;
    pub const G_A_RELATION: u32 = 23829;
    pub const G__who_is_getting_better: u32 = 23830;
    pub const G_a_person_getting_better: u32 = 23831;
    pub const G__the_words_of_the_last_two_turns: u32 = 23832;
    pub const G__with_the_time: u32 = 23833;
    pub const G_A_MOVE: u32 = 23834;
    pub const G_ALONE_AFTER_A_MOVE: u32 = 23835;
    pub const G_ALONE_TAIL: u32 = 23836;
    pub const G_ALONE_AFTER_A_LOSS: u32 = 23837;
    pub const G_nobody_around: u32 = 23838;
    pub const G__WORDS: u32 = 23839;
    pub const G__THE_BOT_AS_SUBJECT: u32 = 23840;
    pub const G__SOMEONE_ELSE_IN_IT: u32 = 23841;
    pub const G__said_to_the_bot: u32 = 23842;
    pub const G__no_subject: u32 = 23843;
    pub const G__asked_last: u32 = 23844;
    pub const G__a_diary_plan: u32 = 23845;
    pub const G__plan_tails: u32 = 23846;
    pub const G_PLACED_IN_THE_PAST: u32 = 23847;
    pub const G__about_a_body: u32 = 23848;
    pub const G_JOB_TO_DO: u32 = 23849;
    pub const G_JOB_HAS_A_DAY: u32 = 23850;
    pub const G_JOB_TAIL: u32 = 23851;
    pub const G_JOB_BEFORE: u32 = 23852;
    pub const G_PAST_JOB: u32 = 23853;
    pub const G_PAST_JOB_PLAIN: u32 = 23854;
    pub const G_the_job_they_had: u32 = 23855;
    pub const G_a_job_to_do: u32 = 23856;
    pub const G__a_job_to_do: u32 = 23857;
    pub const G_WHO_THE_FIGURE_IS: u32 = 23858;
    pub const G_WHO_IS_IT: u32 = 23859;
    pub const G_WHAT_OF_THEM: u32 = 23860;
    pub const G_WHICH_ONES: u32 = 23861;
    pub const G_POINTS_BACK: u32 = 23862;
    pub const G_A_COUNT_OF_THEM: u32 = 23863;
    pub const G_A_DATE_STILL_TO_COME: u32 = 23864;
    pub const G__the_chat_holds_something: u32 = 23865;
    pub const G__the_pronoun_points_at_somebody: u32 = 23866;
    pub const G__somebody_was_being_hurt: u32 = 23867;
    pub const G__who_the_figure_is: u32 = 23868;
    pub const G__what_the_pointer_is: u32 = 23869;
    pub const G_A_WONDERED_CONDITION: u32 = 23870;
    pub const G_A_WONDER_SAID_NO: u32 = 23871;
    pub const G_WITH_AN_ARTICLE: u32 = 23872;
    pub const G_A_CONDITION_KIND: u32 = 23873;
    pub const G_CONDITION_INITIALS: u32 = 23874;
    pub const G_CONDITION_FAMILIES: u32 = 23875;
    pub const G__the_route_for: u32 = 23876;
    pub const G__the_entry_names: u32 = 23877;
    pub const G__a_condition_they_wonder_about: u32 = 23878;
    pub const G__a_thing_they_have: u32 = 23879;
    pub const G_RAISED: u32 = 23880;
    pub const G__a_spending_budget: u32 = 23881;
    pub const G__frames: u32 = 23882;
    pub const G_THEIRS: u32 = 23883;
    pub const G__about_someone_else: u32 = 23884;
    pub const G__a_visit: u32 = 23885;
    pub const G__the_milestone: u32 = 23886;
    pub const G__a_workplace: u32 = 23887;
    pub const G_FAMILY: u32 = 23888;
    pub const G__about_the_family: u32 = 23889;
    pub const G__just_a_liking: u32 = 23890;
    pub const G__heavy: u32 = 23891;
    pub const G__statement: u32 = 23892;
    pub const G__a_loss: u32 = 23893;
    pub const G__learned: u32 = 23894;
    pub const G__children_with_ages: u32 = 23895;
    pub const G__children_said: u32 = 23896;
    pub const G__adds_one_more_allergen: u32 = 23897;
    pub const G__adds_a_detail: u32 = 23898;
    pub const G_REPAIR_FRAME: u32 = 23899;
    pub const G__words: u32 = 23900;
    pub const G_VAGUE: u32 = 23901;
    pub const G__names_nothing: u32 = 23902;
    pub const G__OPENS_WITH_A_LINK: u32 = 23903;
    pub const G_MONEY_ONLY: u32 = 23904;
    pub const G__repairs: u32 = 23905;
    pub const G_KIN_POSSESSIVE: u32 = 23906;
    pub const G_A_COUNT_NOT_A_STATE: u32 = 23907;
    pub const G_UNITS_OF_MEASURE: u32 = 23908;
    pub const G_WHOS: u32 = 23909;
    pub const G__says_something: u32 = 23910;
    pub const G_NO_REFERENT: u32 = 23911;
    pub const G_POINTS_AT_ANOTHER: u32 = 23912;
    pub const G_A_DECISION: u32 = 23913;
    pub const G_REPORTS_AN_ACTION: u32 = 23914;
    pub const G_POINTER_FILLER: u32 = 23915;
    pub const G_NOT_A_THING_TO_HAVE_ANOTHER: u32 = 23916;
    pub const G_ANOTHER_ONE: u32 = 23917;
    pub const G_ANOTHER_ONES: u32 = 23918;
    pub const G_BEFORE_ONE: u32 = 23919;
    pub const G_SOMEONE_ELSE_POINTS_AT_ANOTHER: u32 = 23920;
    pub const G_PRONOUN_POINTS_AT_ANOTHER: u32 = 23921;
    pub const G_ANOTHER_ONE_FOR_SOMEONE: u32 = 23922;
    pub const G_ANOTHER_SOME_FOR_SOMEONE: u32 = 23923;
    pub const G__the_person_the_pointer_is_about: u32 = 23924;
    pub const G__the_thing_the_chat_is_on: u32 = 23925;
    pub const G_A_NAME_GIVEN: u32 = 23926;
    pub const G__a_name_the_store_holds: u32 = 23927;
    pub const G__something_they_avoid: u32 = 23928;
    pub const G__plural: u32 = 23929;
    pub const G_ENDS_THE_THING_VERB: u32 = 23930;
    pub const G__is_a_contraction: u32 = 23931;
    pub const G_A_DETERMINER: u32 = 23932;
    pub const G_ENDS_THE_THING: u32 = 23933;
    pub const G_NOT_A_SECOND_OF: u32 = 23934;
    pub const G__a_thing_the_line_named: u32 = 23935;
    pub const G__a_loss_just_before: u32 = 23936;
    pub const G__another_of_what_we_said: u32 = 23937;
    pub const G__only_the_correction_in_front: u32 = 23938;
    pub const G_HAVE_GOT: u32 = 23939;
    pub const G_HAVE_A: u32 = 23940;
    pub const G__echo: u32 = 23941;
    pub const G_said_back: u32 = 23942;
    pub const G__only_a_dislike: u32 = 23943;
    pub const G_only_a_dislike: u32 = 23944;
    pub const G__tells_it: u32 = 23945;
    pub const G__a_diet: u32 = 23946;
    pub const G_FIGURE_LEAD: u32 = 23947;
    pub const G_FIGURE_FILLER: u32 = 23948;
    pub const G_FIGURE_UNIT: u32 = 23949;
    pub const G_FIGURE_WORD: u32 = 23950;
    pub const G__only_the_figure: u32 = 23951;
    pub const G_A_CONTINUATION: u32 = 23952;
    pub const G_A_CLAUSE: u32 = 23953;
    pub const G_A_SOMEONE: u32 = 23954;
    pub const G__the_rest_of_a_question: u32 = 23955;
    pub const G_the_rest_of_a_question: u32 = 23956;
    pub const G_NO_THEN_A_LINE: u32 = 23957;
    pub const G_NO_THEN_A_LINE_ONLY: u32 = 23958;
    pub const G_NO_LEAD: u32 = 23959;
    pub const G_REACTION_PHRASES: u32 = 23960;
    pub const G_REACTION_WORDS: u32 = 23961;
    pub const G__REACTION_CLAUSE: u32 = 23962;
    pub const G__after_a_reaction: u32 = 23963;
    pub const G__strip_lead_in: u32 = 23964;
    pub const G_without_the_frame: u32 = 23965;
    pub const G_COUNTED_STARS: u32 = 23966;
    pub const G_ONE_STAR: u32 = 23967;
    pub const G_STAR_COUNT: u32 = 23968;
    pub const G_COUNTED_LETTERS: u32 = 23969;
    pub const G_LETTER_COUNT: u32 = 23970;
    pub const G_A_DEGREE: u32 = 23971;
    pub const G_DEGREE_CLASS: u32 = 23972;
    pub const G__spoken: u32 = 23973;
    pub const G_CONTRAST: u32 = 23974;
    pub const G_CONTRAST_SAID_AGAIN: u32 = 23975;
    pub const G_NOT_A_VALUE: u32 = 23976;
    pub const G_PICK_FRAME: u32 = 23977;
    pub const G__pick_off: u32 = 23978;
    pub const G__tail_off: u32 = 23979;
    pub const G__contrast_off: u32 = 23980;
    pub const G_A_REASON_TAIL: u32 = 23981;
    pub const G_A_CORRECTION_IN_FRONT: u32 = 23982;
    pub const G__reason_off: u32 = 23983;
    pub const G_BETWEEN_VALUES: u32 = 23984;
    pub const G__the_value_put_right: u32 = 23985;
    pub const G_VALUE: u32 = 23986;
    pub const G_MAKE_A_VALUE: u32 = 23987;
    pub const G_VALUE_WORDS: u32 = 23988;
    pub const G_UNITS_AFTER: u32 = 23989;
    pub const G__a_value: u32 = 23990;
    pub const G__cut: u32 = 23991;
    pub const G_FIRST_WORD: u32 = 23992;
    pub const G__tidy: u32 = 23993;
}


/// The relation a bare possessive names ("dads" -> "dad"), or "" when it names none.
pub fn _a_relation(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_candidate = V::Undef;
    v_said = rt::method(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1 = v_word.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?, "strip", &[rt::k(K + 2 /*  .,;:!?' */).clone()], &[])?;
    'l3: for x2 in rt::iter(&V::tuple(vec![v_said.clone(), if rt::truthy(&rt::method(&v_said, "endswith", &[rt::k(K + 3 /* s */).clone()], &[])?) { rt::slice(&v_said, &V::None, &V::Int(-1), &V::None)? } else { rt::k(K + 1 /*  */).clone() }, rt::method(&v_said, "replace", &[rt::k(K + 0 /*   */).clone(), rt::k(K + 1 /*  */).clone()], &[])?]))? {
        v_candidate = x2;
        if rt::contains(&rt::g(crate::memory::facts::n::G_RELATIONS), &v_candidate)? {
            return Ok(v_candidate.clone());
        }
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__a_relation: rt::Sig = rt::Sig { name: "_a_relation", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// "he" or "she" for a relation that says it, and "" for one that does not.
pub fn _the_pronoun(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_relation = a[0].clone();
    if rt::contains(&rt::g(crate::memory::facts::n::G_HE), &v_relation)? {
        return Ok(rt::k(K + 4 /* he */).clone());
    }
    if rt::contains(&rt::g(crate::memory::facts::n::G_SHE), &v_relation)? {
        return Ok(rt::k(K + 5 /* she */).clone());
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__the_pronoun: rt::Sig = rt::Sig { name: "_the_pronoun", params: &["relation"], positional: 1, vararg: false, kwarg: false };

/// {relation: age} for the people the chat has already been given an age for.
pub fn _the_ages_held(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_held = V::Undef;
    let mut v_entry = V::Undef;
    let _ = rt::import_from(crate::memory::ID, "others")?;
    v_held = V::dict(rt::Dict::default());
    'l7: for x5 in rt::iter(&{ let o6 = crate::memory::others(&[v_memory.clone()])?; if rt::truthy(&o6) { o6 } else { V::list(vec![]) } })? {
        v_entry = x5;
        if (rt::isa(&v_entry, &[B::dict]) && !rt::is_none(&rt::get(&v_entry, rt::k(K + 6 /* age */))?)) {
            let w8 = rt::get(&v_entry, rt::k(K + 6 /* age */))?;
            rt::set_index(&v_held, &rt::lower(&rt::str(&{ let o9 = rt::get(&v_entry, rt::k(K + 7 /* who */))?; if rt::truthy(&o9) { o9 } else { rt::k(K + 1 /*  */).clone() } }))?, w8)?;
        }
    }
    return Ok(v_held.clone());
}
static SIG__the_ages_held: rt::Sig = rt::Sig { name: "_the_ages_held", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// "the youngest" and "the other one" are people only in a chat that has people in it.
pub fn _people_in_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_user = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_user = { let o11 = rt::get(&v_memory, rt::k(K + 8 /* user */))?; if rt::truthy(&o11) { o11 } else { V::dict(rt::Dict::default()) } };
    if (rt::isa(&v_user, &[B::dict]) && (rt::truthy(&rt::get(&v_user, rt::k(K + 9 /* people */))?) || rt::truthy(&rt::get(&v_user, rt::k(K + 10 /* kids */))?))) {
        return Ok(V::Bool(true));
    }
    let _ = rt::import_from(crate::memory::ID, "others")?;
    if rt::truthy(&crate::memory::others(&[v_memory.clone()])?) {
        return Ok(V::Bool(true));
    }
    'l14: for x12 in rt::iter(&rt::slice(&{ let o13 = rt::get(&v_memory, rt::k(K + 11 /* turns */))?; if rt::truthy(&o13) { o13 } else { V::list(vec![]) } }, &V::Int(-4), &V::None, &V::None)?)? {
        v_turn = x12;
        v_said = if rt::isa(&v_turn, &[B::dict]) { rt::lower(&rt::str(&{ let o15 = rt::get(&{ let o17 = v_turn.clone(); if rt::truthy(&o17) { o17 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* user */))?; if rt::truthy(&o15) { o15 } else { rt::k(K + 1 /*  */).clone() } }))? } else { rt::k(K + 1 /*  */).clone() };
        if { let mut r18 = false;
        'g18: for x19 in rt::iter(&rt::g(crate::memory::facts::n::G_RELATIONS))? {
        let v_one = x19;
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 12 /* \\bmy\\s+ */), &rt::b(B::re_escape, &[v_one.clone()], &[])?)?, rt::k(K + 13 /* \\b */))?, v_said.clone()], &[])?) { r18 = true; break 'g18; }
        }
r18 } {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__people_in_chat: rt::Sig = rt::Sig { name: "_people_in_chat", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The question a person named on its own asks for, or "".
///
/// "and my son", "the twins", "same for my daughter": the line is a person and no fact, so there
/// is nothing to say back and one thing to ask. The store may already hold the age, and then the
/// age is not the question - what they are into is.
pub fn a_person_named_alone(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_only = V::Undef;
    let mut v_match = V::Undef;
    let mut v_said = V::Undef;
    let mut v_ours = V::Undef;
    let mut v_word = V::Undef;
    let mut v_several = V::Undef;
    let mut v_place = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_who = V::Undef;
    let mut v_group = V::Undef;
    let mut v_relation = V::Undef;
    if !rt::isa(&v_text, &[B::str]) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_only = { let o20 = crate::memory::named::the_one_asked_about(&[v_text.clone()])?; if rt::truthy(&o20) { o20 } else { rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&v_text)?], &[])? } };
    v_match = rt::method(&rt::g(n::G_A_PERSON_ALONE), "match", &[rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&v_only)?], &[])?], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_said = rt::method(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 14 /* what */).clone()], &[])?)?)?], &[])?, "strip", &[rt::k(K + 2 /*  .,;:!?' */).clone()], &[])?;
    v_said = rt::method(&rt::g(n::G_WHICH_ONE), "sub", &[rt::k(K + 1 /*  */).clone(), v_said.clone()], &[])?;
    v_ours = V::Bool(rt::contains(rt::k(K + 15), &rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 16 /* det */).clone()], &[])?)?)?);
    v_word = if (rt::truthy(&rt::method(&v_said, "endswith", &[rt::k(K + 3 /* s */).clone()], &[])?) && rt::contains(&rt::g(crate::memory::facts::n::G_RELATIONS), &rt::slice(&v_said, &V::None, &V::Int(-1), &V::None)?)?) { rt::slice(&v_said, &V::None, &V::Int(-1), &V::None)? } else { v_said.clone() };
    v_several = { let o21 = rt::method(&v_said, "endswith", &[rt::k(K + 3 /* s */).clone()], &[])?; if !rt::truthy(&o21) { o21 } else { V::Bool(rt::contains(&rt::g(crate::memory::facts::n::G_RELATIONS), &rt::slice(&v_said, &V::None, &V::Int(-1), &V::None)?)?) } };
    v_place = rt::get(&rt::g(n::G_A_POSITION), &rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 14 /* what */).clone()], &[])?)?)?], &[])?)?;
    if rt::truthy(&v_place) {
        if (rt::contains(&rt::g(n::G_A_POSITION_MAYBE_A_THING), &v_place)? && !rt::truthy(&self::_people_in_chat(&[v_memory.clone()])?)) {
            return Ok(rt::k(K + 1 /*  */).clone());
        }
        v_pool = { let o22 = rt::get(&rt::g(n::G_A_POSITION_LINES), &v_place)?; if rt::truthy(&o22) { o22 } else { rt::g(n::G_A_PERSON_ALONE_LINES) } };
        v_who = rt::add(&if rt::truthy(&v_ours) { rt::k(K + 17 /* Your  */).clone() } else { rt::k(K + 18 /* The  */).clone() }, &v_place)?;
        return Ok(rt::method(&rt::method(&rt::method(&rt::method(&crate::compose::pick(&[v_pool.clone(), v_memory.clone(), v_said.clone()])?, "replace", &[rt::k(K + 19 /* {Who} */).clone(), v_who.clone()], &[])?, "replace", &[rt::k(K + 20 /* {they} */).clone(), rt::k(K + 21 /* they */).clone()], &[])?, "replace", &[rt::k(K + 22 /* {them} */).clone(), rt::k(K + 23 /* them */).clone()], &[])?, "replace", &[rt::k(K + 24 /* {do} */).clone(), rt::k(K + 25 /* do */).clone()], &[])?);
    }
    v_group = { let o23 = rt::get(&rt::g(n::G_A_GROUP_ALONE), &v_said)?; if rt::truthy(&o23) { o23 } else { if rt::truthy(&v_several) { rt::add(&rt::slice(&v_said, &V::None, &V::Int(-1), &V::None)?, rt::k(K + 3 /* s */))? } else { rt::k(K + 1 /*  */).clone() } } };
    if rt::truthy(&v_group) {
        v_who = rt::add(&if rt::truthy(&v_ours) { rt::k(K + 17 /* Your  */).clone() } else { rt::k(K + 18 /* The  */).clone() }, &v_group)?;
        return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_A_GROUP_ALONE_LINES), v_memory.clone(), v_said.clone()])?, "format", &[], &[("Who", v_who.clone())])?);
    }
    v_relation = self::_a_relation(&[v_word.clone()])?;
    if !rt::truthy(&v_relation) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(self::_the_question_about(&[v_relation.clone(), v_said.clone(), v_ours.clone(), v_memory.clone(), rt::default(n::G__the_question_about, 4)])?);
}
static SIG_a_person_named_alone: rt::Sig = rt::Sig { name: "a_person_named_alone", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The question a friend asks about this person, said back their way.
///
/// "your son" for a person who said "my son", and the name when the chat has one: "Jack - what
/// does he get up to?" rather than "your son" for somebody whose name was already given.
pub fn _the_question_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_relation = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_ours = a[2].clone();
    let mut v_memory = a[3].clone();
    let mut v_name = a[4].clone();
    let mut v_pronoun = V::Undef;
    let mut v_they = V::Undef;
    let mut v_them = V::Undef;
    let mut v_who = V::Undef;
    let mut v_known = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_line = V::Undef;
    v_pronoun = self::_the_pronoun(&[v_relation.clone()])?;
    let w24 = if rt::truthy(&v_pronoun) { V::tuple(vec![v_pronoun.clone(), if rt::eq_str(&v_pronoun, "he") { rt::k(K + 26 /* him */).clone() } else { rt::k(K + 27 /* her */).clone() }]) } else { rt::k(K + 28).clone() };
    let u24 = rt::unpack(&w24, 2)?;
    v_they = u24[0].clone();
    v_them = u24[1].clone();
    v_who = { let o25 = v_name.clone(); if rt::truthy(&o25) { o25 } else { rt::add(&if rt::truthy(&v_ours) { rt::k(K + 17 /* Your  */).clone() } else { rt::k(K + 18 /* The  */).clone() }, &v_relation)? } };
    v_known = V::Bool(rt::contains(&self::_the_ages_held(&[v_memory.clone()])?, &v_relation)?);
    v_pool = if rt::truthy(&v_known) { rt::g(n::G_A_KNOWN_AGE_LINES) } else { rt::g(n::G_A_PERSON_ALONE_LINES) };
    v_line = crate::compose::pick(&[v_pool.clone(), v_memory.clone(), v_said.clone()])?;
    return Ok(rt::method(&rt::method(&rt::method(&rt::method(&v_line, "replace", &[rt::k(K + 19 /* {Who} */).clone(), v_who.clone()], &[])?, "replace", &[rt::k(K + 20 /* {they} */).clone(), v_they.clone()], &[])?, "replace", &[rt::k(K + 22 /* {them} */).clone(), v_them.clone()], &[])?, "replace", &[rt::k(K + 24 /* {do} */).clone(), if rt::contains(rt::k(K + 29), &v_they)? { rt::k(K + 30 /* does */).clone() } else { rt::k(K + 25 /* do */).clone() }], &[])?);
}
static SIG__the_question_about: rt::Sig = rt::Sig { name: "_the_question_about", params: &["relation", "said", "ours", "memory", "name"], positional: 5, vararg: false, kwarg: false };

/// The question about the person a "him" or "her" or "them" points at, or "".
pub fn a_person_pointed_at(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_only = V::Undef;
    let mut v_word = V::Undef;
    let mut v_all_named = V::Undef;
    let mut v_who = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_person = V::Undef;
    let mut v_relation = V::Undef;
    let mut v_name = V::Undef;
    if !rt::isa(&v_text, &[B::str]) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_only = crate::memory::named::the_one_asked_about(&[v_text.clone()])?;
    if (!rt::truthy(&v_only) || !rt::truthy(&rt::method(&rt::g(n::G_A_POINTED_AT), "match", &[rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&v_only)?)?], &[])?], &[])?)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_word = rt::strip(&rt::lower(&v_only)?)?;
    if (!rt::contains(rt::k(K + 31), &v_word)? && rt::lt(&self::_how_many_people(&[v_memory.clone()])?, &V::Int(2))?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if !rt::contains(rt::k(K + 31), &v_word)? {
        v_all_named = self::_the_people_pointed_at(&[v_memory.clone()])?;
        if rt::ge(&V::int(rt::len(&v_all_named)?), &V::Int(2))? {
            v_who = rt::method(rt::k(K + 32 /*  and  */), "join", &[rt::slice(&v_all_named, &V::None, &V::Int(2), &V::None)?], &[])?;
            v_pool = if { let mut r26 = true;
            'g26: for x27 in rt::iter(&rt::slice(&v_all_named, &V::None, &V::Int(2), &V::None)?)? {
            let v_one = x27;
            if !rt::truthy(&self::_an_age_held(&[v_memory.clone(), v_one.clone()])?) { r26 = false; break 'g26; }
            }
r26 } { rt::g(n::G_A_TWO_ALONE_LINES) } else { rt::g(n::G_A_GROUP_ALONE_LINES) };
            return Ok(rt::method(&crate::compose::pick(&[v_pool.clone(), v_memory.clone(), v_who.clone()])?, "format", &[], &[("Who", v_who.clone())])?);
        }
    }
    v_person = self::_the_person_pointed_at(&[v_word.clone(), v_memory.clone()])?;
    if !rt::truthy(&v_person) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    let w28 = v_person.clone();
    let u28 = rt::unpack(&w28, 2)?;
    v_relation = u28[0].clone();
    v_name = u28[1].clone();
    return Ok(self::_the_question_about(&[v_relation.clone(), v_relation.clone(), V::Bool(true), v_memory.clone(), v_name.clone()])?);
}
static SIG_a_person_pointed_at: rt::Sig = rt::Sig { name: "a_person_pointed_at", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// How many people of theirs the chat holds.
pub fn _how_many_people(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let _ = rt::import_from(crate::memory::ID, "others")?;
    return Ok(rt::b(B::sum, &[rt::generator({ let mut l29: Vec<V> = Vec::new();
    for x30 in rt::iter(&{ let o31 = crate::memory::others(&[v_memory.clone()])?; if rt::truthy(&o31) { o31 } else { V::list(vec![]) } })? {
    let v_entry = x30;
    if !(rt::isa(&v_entry, &[B::dict]) && rt::contains(&rt::g(crate::memory::facts::n::G_RELATIONS), &rt::lower(&rt::str(&{ let o32 = rt::get(&v_entry, rt::k(K + 7 /* who */))?; if rt::truthy(&o32) { o32 } else { rt::k(K + 1 /*  */).clone() } }))?)?) { continue; }
    l29.push(V::Int(1));
    }
l29 })], &[])?);
}
static SIG__how_many_people: rt::Sig = rt::Sig { name: "_how_many_people", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The names of the people the chat holds, in the order they were given, named only.
pub fn _the_people_pointed_at(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_names = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_name = V::Undef;
    let _ = rt::import_from(crate::memory::ID, "others")?;
    v_names = V::list(vec![]);
    'l35: for x33 in rt::iter(&{ let o34 = crate::memory::others(&[v_memory.clone()])?; if rt::truthy(&o34) { o34 } else { V::list(vec![]) } })? {
        v_entry = x33;
        if !rt::isa(&v_entry, &[B::dict]) {
            continue 'l35;
        }
        if !rt::contains(&rt::g(crate::memory::facts::n::G_RELATIONS), &rt::lower(&rt::str(&{ let o36 = rt::get(&v_entry, rt::k(K + 7 /* who */))?; if rt::truthy(&o36) { o36 } else { rt::k(K + 1 /*  */).clone() } }))?)? {
            continue 'l35;
        }
        v_name = rt::strip(&rt::str(&{ let o37 = rt::get(&v_entry, rt::k(K + 33 /* name */))?; if rt::truthy(&o37) { o37 } else { rt::k(K + 1 /*  */).clone() } }))?;
        if (!rt::truthy(&v_name) || !rt::truthy(&rt::method(&rt::slice(&v_name, &V::None, &V::Int(1), &V::None)?, "isalpha", &[], &[])?)) {
            continue 'l35;
        }
        v_name = rt::add(&rt::method(&rt::index(&v_name, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_name, &V::Int(1), &V::None, &V::None)?)?;
        if !rt::contains(&v_names, &v_name)? {
            let _ = rt::method(&v_names, "append", &[v_name.clone()], &[])?;
        }
    }
    return Ok(v_names.clone());
}
static SIG__the_people_pointed_at: rt::Sig = rt::Sig { name: "_the_people_pointed_at", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Whether the chat already has an age for the person of this name.
pub fn _an_age_held(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_name = a[1].clone();
    let mut v_entry = V::Undef;
    let mut v_held = V::Undef;
    let _ = rt::import_from(crate::memory::ID, "others")?;
    'l40: for x38 in rt::iter(&{ let o39 = crate::memory::others(&[v_memory.clone()])?; if rt::truthy(&o39) { o39 } else { V::list(vec![]) } })? {
        v_entry = x38;
        if !rt::isa(&v_entry, &[B::dict]) {
            continue 'l40;
        }
        v_held = rt::lower(&rt::strip(&rt::str(&{ let o41 = rt::get(&v_entry, rt::k(K + 33 /* name */))?; if rt::truthy(&o41) { o41 } else { rt::k(K + 1 /*  */).clone() } }))?)?;
        if (rt::eq(&v_held, &rt::lower(&rt::strip(&v_name)?)?) && rt::truthy(&rt::get(&v_entry, rt::k(K + 6 /* age */))?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__an_age_held: rt::Sig = rt::Sig { name: "_an_age_held", params: &["memory", "name"], positional: 2, vararg: false, kwarg: false };

/// (relation, name) for the person the word points at, or None when the chat has nobody.
pub fn _the_person_pointed_at(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_wanted = V::Undef;
    let mut v_people = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_relation = V::Undef;
    let mut v_name = V::Undef;
    let _ = rt::import_from(crate::memory::ID, "others")?;
    v_wanted = rt::get(&{ let mut d42 = rt::Dict::default();
rt::dict_put(&mut d42, rt::k(K + 26 /* him */).clone(), rt::g(crate::memory::facts::n::G_HE))?;
rt::dict_put(&mut d42, rt::k(K + 27 /* her */).clone(), rt::g(crate::memory::facts::n::G_SHE))?;
V::dict(d42) }, &v_word)?;
    v_people = V::list({ let mut l43: Vec<V> = Vec::new();
    for x44 in rt::iter(&{ let o45 = crate::memory::others(&[v_memory.clone()])?; if rt::truthy(&o45) { o45 } else { V::list(vec![]) } })? {
    let v_entry = x44;
    if !rt::isa(&v_entry, &[B::dict]) { continue; }
    l43.push(v_entry.clone());
    }
l43 });
    'l47: for x46 in rt::iter(&rt::b(B::reversed, &[v_people.clone()], &[])?)? {
        v_entry = x46;
        v_relation = rt::lower(&rt::strip(&rt::str(&{ let o48 = rt::get(&v_entry, rt::k(K + 7 /* who */))?; if rt::truthy(&o48) { o48 } else { rt::k(K + 1 /*  */).clone() } }))?)?;
        if !rt::contains(&rt::g(crate::memory::facts::n::G_RELATIONS), &v_relation)? {
            continue 'l47;
        }
        if (!rt::is_none(&v_wanted) && !rt::contains(&v_wanted, &v_relation)?) {
            continue 'l47;
        }
        v_name = rt::strip(&rt::str(&{ let o49 = rt::get(&v_entry, rt::k(K + 33 /* name */))?; if rt::truthy(&o49) { o49 } else { rt::k(K + 1 /*  */).clone() } }))?;
        if (rt::truthy(&v_name) && rt::truthy(&rt::method(&rt::slice(&v_name, &V::None, &V::Int(1), &V::None)?, "isalpha", &[], &[])?)) {
            v_name = rt::add(&rt::method(&rt::index(&v_name, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_name, &V::Int(1), &V::None, &V::None)?)?;
        }
        return Ok(V::tuple(vec![v_relation.clone(), v_name.clone()]));
    }
    return Ok(V::None);
}
static SIG__the_person_pointed_at: rt::Sig = rt::Sig { name: "_the_person_pointed_at", params: &["word", "memory"], positional: 2, vararg: false, kwarg: false };

/// The ask for the date of the fact this line leaves out, or "".
///
/// "my mums birthday is in may" / "and my dads" is one fact about two people, and the second
/// half says only who. The fact before it is the one being carried over, so the reply keeps it
/// and asks for the part the line did not give - the date - instead of saying the noun back.
/// Only a line that names a person and nothing else comes here, and only when the turn before it
/// was a dated fact about a different person, so a line that changes the subject is left alone.
pub fn a_second_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_match = V::Undef;
    let mut v_who = V::Undef;
    let mut v_before = V::Undef;
    let mut v_first = V::Undef;
    let mut v_said = V::Undef;
    let mut v_verb = V::Undef;
    let mut v_pronoun = V::Undef;
    if !rt::isa(&v_text, &[B::str]) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_match = rt::method(&rt::g(n::G_A_SECOND_PERSON), "match", &[rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&v_text)?], &[])?], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_who = self::_a_relation(&[rt::method(&v_match, "group", &[rt::k(K + 7 /* who */).clone()], &[])?])?;
    if !rt::truthy(&v_who) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_before = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o50 = crate::memory::last_user(&[v_memory.clone(), V::Int(1)])?; if rt::truthy(&o50) { o50 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_before) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_first = 'n51: {     for x52 in rt::iter(&rt::g(crate::memory::facts::n::G_RELATIONS))? {
    let v_one = x52;
    if !rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 12 /* \\bmy\\s+ */), &rt::b(B::re_escape, &[v_one.clone()], &[])?)?, rt::k(K + 1 /*  */))?, v_before.clone()], &[])?) { continue; }
    break 'n51 v_one.clone();
    }
rt::k(K + 1 /*  */).clone() };
    if (!rt::truthy(&v_first) || rt::eq(&v_first, &v_who)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G_A_BIRTHDAY_TOLD), "search", &[v_before.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_DATE_TOLD), "search", &[v_before.clone()], &[])?)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_said = rt::add(rt::k(K + 34 /* your  */), &v_who)?;
    if rt::truthy(&rt::method(&rt::g(n::G_A_BIRTHDAY_TOLD), "search", &[v_before.clone()], &[])?) {
        return Ok(rt::add(&rt::add(rt::k(K + 35 /* And  */), &v_said)?, rt::k(K + 36 /* 's birthday — when is that? */))?);
    }
    v_verb = rt::method(&rt::g(n::G_A_PLAN_VERB), "search", &[v_before.clone()], &[])?;
    v_pronoun = self::_the_pronoun(&[v_who.clone()])?;
    if (rt::truthy(&v_verb) && rt::truthy(&v_pronoun)) {
        return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 35 /* And  */), &v_said)?, rt::k(K + 37 /*  — when's  */))?, &v_pronoun)?, rt::k(K + 0 /*   */))?, &rt::lower(&rt::method(&v_verb, "group", &[rt::k(K + 38 /* verb */).clone()], &[])?)?)?, rt::k(K + 39 /* ? */))?);
    }
    return Ok(rt::add(&rt::add(rt::k(K + 35 /* And  */), &v_said)?, rt::k(K + 40 /*  — when is that? */))?);
}
static SIG_a_second_person: rt::Sig = rt::Sig { name: "a_second_person", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the bot's last reply told the person something to do, or how to choose it.
pub fn _the_last_reply_gave_a_plan(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    let mut v_turn = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 11 /* turns */))? } else { V::None };
    v_said = rt::k(K + 1 /*  */).clone();
    'l55: for x53 in rt::iter(&rt::b(B::reversed, &[{ let o54 = v_turns.clone(); if rt::truthy(&o54) { o54 } else { V::list(vec![]) } }], &[])?)? {
        v_turn = x53;
        if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::strip(&rt::str(&{ let o56 = rt::get(&v_turn, rt::k(K + 41 /* bot */))?; if rt::truthy(&o56) { o56 } else { rt::k(K + 1 /*  */).clone() } }))?)) {
            v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&rt::index(&v_turn, rt::k(K + 41 /* bot */))?))?)?], &[])?;
            break 'l55;
        }
    }
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::b(B::re_search, &[rt::k(K + 42 /* \\d */).clone(), v_said.clone()], &[])?) || rt::contains(&v_said, rt::k(K + 43 /* : */))?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_PLAN_WAS_GIVEN), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(crate::memory::stuck::_the_answer_gave_a_step(&[v_memory.clone()])?);
}
static SIG__the_last_reply_gave_a_plan: rt::Sig = rt::Sig { name: "_the_last_reply_gave_a_plan", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The line's own limit put in front of the plan the last reply gave, or None.
///
/// Only after a step: "i still have the school run to sort" before the bot has said anything is a
/// fact to take in, and the store files it. After a step it is the person narrowing the plan, and
/// what a friend says is that the named thing goes first.
pub fn _a_limit_on_the_plan(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_read = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_found = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_words = V::Undef;
    let mut v_pool = V::Undef;
    if !rt::truthy(&self::_the_last_reply_gave_a_plan(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    v_found = rt::method(&rt::g(n::G_STILL_TO_DO), "search", &[v_read.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    v_thing = rt::method(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::method(&v_found, "group", &[V::Int(1)], &[])?)?], &[])?, "strip", &[rt::k(K + 44 /*  .,!?:; */).clone()], &[])?;
    v_words = rt::split(&v_thing)?;
    if (!{ let c57_0 = V::Int(1); let c57_1 = V::int(rt::len(&v_words)?); rt::le(&c57_0, &c57_1)? && { let c57_2 = V::Int(4); rt::le(&c57_1, &c57_2)? } } || rt::truthy(&rt::method(&rt::g(n::G_NOT_ONE_THING), "search", &[v_thing.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_pool = V::tuple({ let mut l58: Vec<V> = Vec::new();
    for x59 in rt::iter(&rt::g(n::G_THE_LIMIT_GOES_FIRST))? {
    let v_line = x59;
    l58.push(rt::method(&v_line, "format", &[], &[("thing", v_thing.clone())])?);
    }
l58 });
    return Ok(crate::compose::pick(&[v_pool.clone(), v_memory.clone(), v_read.clone()])?);
}
static SIG__a_limit_on_the_plan: rt::Sig = rt::Sig { name: "_a_limit_on_the_plan", params: &["read", "memory"], positional: 2, vararg: false, kwarg: false };

/// Which pool a line about a day ahead wants, or None when it is not one.
///
/// Only the day words matter here: the thing itself is the line, said back by the caller, so a
/// pool that says one true thing about a date ahead fits any line with a date on it.
pub fn _a_day_coming(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_coming = V::Undef;
    v_said = { let o60 = v_clean.clone(); if rt::truthy(&o60) { o60 } else { rt::k(K + 1 /*  */).clone() } };
    if (rt::truthy(&rt::method(&rt::g(n::G_A_DAY_ASKED), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_DAY_BEEN_AND_GONE), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_DAY_JUST_A_STATE), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_FIGURE), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_DOING_TURNED_DOWN), "search", &[v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_A_DOING), "search", &[v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_NOT_A_DAY_TO_LOOK_FORWARD_TO), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G_SORRY_TAIL));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_DAY_FAR), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G_FAR_TAIL));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_DAY_SOON), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G_SOON_TAIL));
    }
    return Ok(V::None);
}
static SIG__a_day_coming: rt::Sig = rt::Sig { name: "_a_day_coming", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when a reply is one of the frames above with the person's words in it.
///
/// A receipt with the composer's own question after it counts too: "Two kids - good to know.
/// How old are they?" is the same nod with a follow-up stuck on the back of it, and every
/// caller here asks this question exactly to know whether there is anything to stand behind.
/// Read whole, the question after the frame stopped the match, and "what would you do" after
/// that turn was answered "Same as I said: two kids - good to know." - the bot repeating a nod
/// as though it were a view.
pub fn reads_as_a_receipt(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_readings = V::Undef;
    let mut v_reading = V::Undef;
    let mut v_first = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o61 = v_text.clone(); if rt::truthy(&o61) { o61 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    v_readings = V::tuple(vec![v_said.clone(), rt::method(&rt::g(n::G__SPACED_DASH), "sub", &[rt::k(K + 45 /* ,  */).clone(), v_said.clone()], &[])?]);
    'l63: for x62 in rt::iter(&v_readings)? {
        v_reading = x62;
        if rt::truthy(&self::_one_frame(&[v_reading.clone()])?) {
            return Ok(V::Bool(true));
        }
    }
    'l65: for x64 in rt::iter(&v_readings)? {
        v_reading = x64;
        v_first = rt::index(&rt::method(&rt::g(n::G__SENTENCE), "split", &[v_reading.clone()], &[])?, &V::Int(0))?;
        if (!rt::eq(&v_first, &v_reading) && rt::truthy(&self::_one_frame(&[v_first.clone()])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG_reads_as_a_receipt: rt::Sig = rt::Sig { name: "reads_as_a_receipt", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the whole line is one frame with the person's words inside it.
pub fn _one_frame(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_front = V::Undef;
    let mut v_back = V::Undef;
    let mut v_middle = V::Undef;
    'l67: for x66 in rt::iter(&rt::g(n::G__SAID_BACK))? {
        let w68 = x66;
        let u68 = rt::unpack(&w68, 2)?;
        v_front = u68[0].clone();
        v_back = u68[1].clone();
        if (rt::truthy(&v_front) && !rt::truthy(&rt::method(&v_said, "startswith", &[v_front.clone()], &[])?)) {
            continue 'l67;
        }
        if (rt::truthy(&v_back) && !rt::truthy(&rt::method(&v_said, "endswith", &[v_back.clone()], &[])?)) {
            continue 'l67;
        }
        v_middle = rt::method(&rt::slice(&v_said, &V::int(rt::len(&v_front)?), &rt::sub(&V::int(rt::len(&v_said)?), &V::int(rt::len(&v_back)?))?, &V::None)?, "strip", &[rt::k(K + 46 /*  —-.:,; */).clone()], &[])?;
        if rt::truthy(&v_middle) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__one_frame: rt::Sig = rt::Sig { name: "_one_frame", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// True when the line names more than one person coming, from where "my"/"our" starts.
///
/// `word` is the first word after "my"/"our", which is the one the pronoun used to be read from.
/// A plural there is enough on its own, and so is an "and" before the coming word: "my mum and
/// dad are coming" and "my aunt and uncle are visiting" are two visitors, and the question after
/// the receipt has to be the one for a pair.
pub fn _more_than_one_coming(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_start = a[1].clone();
    let mut v_word = a[2].clone();
    let mut v_rest = V::Undef;
    let mut v_cut = V::Undef;
    if rt::contains(&rt::g(n::G_PLURAL_KIN), &v_word)? {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 3 /* s */).clone()], &[])?) && rt::contains(&rt::g(crate::memory::facts::n::G_RELATIONS), &rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?)? && !rt::contains(&rt::g(crate::memory::facts::n::G_RELATIONS), &v_word)?) {
        return Ok(V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 47 /* \\b(?:are|were|were both|are both)\\b */).clone(), v_said.clone()], &[])?)));
    }
    v_rest = rt::slice(&v_said, &v_start, &V::None, &V::None)?;
    v_cut = rt::method(&rt::g(n::G_A_COMING_WORD), "search", &[v_rest.clone()], &[])?;
    if rt::truthy(&v_cut) {
        v_rest = rt::slice(&v_rest, &V::None, &rt::method(&v_cut, "start", &[], &[])?, &V::None)?;
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 48 /* \\band (?:i|me|we|us)\\b */).clone(), v_rest.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 49 /* \\band\\b|& */).clone(), v_rest.clone()], &[])?)));
}
static SIG__more_than_one_coming: rt::Sig = rt::Sig { name: "_more_than_one_coming", params: &["said", "start", "word"], positional: 3, vararg: false, kwarg: false };

/// "trip", "occasion" or None: a plan that is coming, told to a friend.
///
/// A friend answers "we're going to spain in july" with something about Spain, and an occasion
/// with something about the day, not with a coach's "what's the first step you're unsure
/// about?". The composer asks this so a trip is not read as a project with a first step, and
/// the echo asks it so it can answer the trip rather than file it. Only another person's trip
/// is left alone: "my sister is going to spain in july" is not the speaker's to be asked
/// about.
pub fn reads_as_a_trip(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_flat = V::Undef;
    let mut v_destination = V::Undef;
    let mut v_after_to = V::Undef;
    let mut v_head = V::Undef;
    let mut v_named = V::Undef;
    let mut v_two_word = V::Undef;
    if (!rt::isa(&v_clean, &[B::str]) || !rt::truthy(&rt::strip(&v_clean)?)) {
        return Ok(V::None);
    }
    v_flat = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&v_clean)?)?], &[])?;
    if (!rt::truthy(&rt::method(&rt::g(n::G_DATE_AHEAD), "search", &[v_flat.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_OBLIGED), "search", &[v_flat.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::meets(&rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 50 /* [a-z']+ */).clone(), v_flat.clone()], &[])?], &[])?, &rt::g(n::G_PAST_PLAN))? {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&v_flat, "startswith", &[rt::k(K + 51).clone()], &[])?) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_TRIP_VERB), "search", &[v_flat.clone()], &[])?) {
        return Ok(V::None);
    }
    v_destination = rt::method(&rt::g(n::G_DESTINATION), "search", &[v_flat.clone()], &[])?;
    if (!rt::truthy(&v_destination) && rt::truthy(&rt::method(&rt::g(n::G_ARRIVE_VERB), "search", &[v_flat.clone()], &[])?)) {
        v_destination = rt::method(&rt::g(n::G_DESTINATION_ARRIVAL), "search", &[v_flat.clone()], &[])?;
    }
    if (!rt::truthy(&v_destination) || rt::contains(&rt::g(n::G_NOT_A_TRIP), &rt::method(&v_destination, "group", &[V::Int(1)], &[])?)?) {
        return Ok(V::None);
    }
    v_after_to = rt::slice(&rt::b(B::re_findall, &[rt::k(K + 52 /* [a-z'’]+ */).clone(), rt::slice(&v_flat, &rt::method(&v_destination, "start", &[], &[])?, &V::None, &V::None)?], &[])?, &V::Int(1), &V::Int(5), &V::None)?;
    if rt::truthy(&crate::memory::not_a_trip::not_a_destination(&[v_after_to.clone(), if rt::truthy(&v_after_to) { rt::index(&v_after_to, &V::Int(0))? } else { rt::k(K + 1 /*  */).clone() }])?) {
        return Ok(V::None);
    }
    if rt::meets(&rt::b(B::set, &[v_after_to.clone()], &[])?, &rt::g(n::G_NOT_A_TRIP))? {
        return Ok(V::None);
    }
    if rt::meets(&rt::b(B::set, &[v_after_to.clone()], &[])?, &rt::g(n::G_OCCASIONS))? {
        if (rt::contains(&v_after_to, rt::k(K + 53 /* shower */))? && !rt::meets(&rt::b(B::set, &[v_after_to.clone()], &[])?, &rt::g(n::G_SHOWER))?) {
            return Ok(V::None);
        }
        return Ok(if rt::truthy(&rt::method(&rt::g(n::G_DREADED_OCCASION), "search", &[v_flat.clone()], &[])?) { rt::k(K + 54 /* occasion_flat */).clone() } else { rt::k(K + 55 /* occasion */).clone() });
    }
    v_head = if rt::truthy(&v_after_to) { rt::index(&v_after_to, &V::Int(0))? } else { rt::k(K + 1 /*  */).clone() };
    if (rt::contains(&rt::g(n::G_THING_BEFORE), &v_head)? || rt::truthy(&rt::method(&v_head, "endswith", &[rt::k(K + 56).clone()], &[])?)) {
        v_named = if rt::gt(&V::int(rt::len(&v_after_to)?), &V::Int(1))? { rt::index(&v_after_to, &V::Int(1))? } else { rt::k(K + 1 /*  */).clone() };
        v_two_word = rt::method(rt::k(K + 0 /*   */), "join", &[rt::slice(&v_after_to, &V::Int(1), &V::Int(3), &V::None)?], &[])?;
        if !(rt::eq_str(&v_head, "the") && (rt::contains(&rt::g(n::G_PLACES_WITH_THE), &v_named)? || rt::contains(&rt::g(n::G_PLACES_WITH_THE), &v_two_word)?)) {
            return Ok(V::None);
        }
    }
    if !rt::truthy(&v_head) {
        return Ok(V::None);
    }
    return Ok(rt::k(K + 58 /* trip */).clone());
}
static SIG_reads_as_a_trip: rt::Sig = rt::Sig { name: "reads_as_a_trip", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// Which plan the last few turns are on: "stay", "trip", or None.
///
/// A limit only means something against the plan it is a limit on, and the two plans want
/// different frames: a guest who cannot manage the stairs is a bed and a bathroom, while a person
/// who cannot walk far on a day out is a short, flat route. Read from the line itself and the
/// last few turns, so a limit said with nobody planning anything is still the pools' business.
pub fn _the_plan_in_hand(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_clean = a[1].clone();
    let mut v_lines = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    v_lines = V::list(vec![]);
    if (rt::isa(&v_clean, &[B::str]) && rt::truthy(&rt::strip(&v_clean)?)) {
        let _ = rt::method(&v_lines, "append", &[v_clean.clone()], &[])?;
    }
    if rt::isa(&v_memory, &[B::dict]) {
        'l71: for x69 in rt::iter(&rt::b(B::reversed, &[rt::slice(&{ let o70 = rt::get(&v_memory, rt::k(K + 11 /* turns */))?; if rt::truthy(&o70) { o70 } else { V::list(vec![]) } }, &rt::neg(&rt::g(n::G_PLAN_TURNS))?, &V::None, &V::None)?], &[])?)? {
            v_turn = x69;
            v_said = if rt::isa(&v_turn, &[B::dict]) { rt::get(&v_turn, rt::k(K + 8 /* user */))? } else { V::None };
            if (rt::isa(&v_said, &[B::str]) && rt::truthy(&rt::strip(&v_said)?)) {
                let _ = rt::method(&v_lines, "append", &[rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&v_said)?], &[])?], &[])?;
            }
        }
    }
    'l73: for x72 in rt::iter(&v_lines)? {
        v_said = x72;
        if (rt::truthy(&rt::method(&rt::g(n::G_A_STAY_PLAN), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_A_STAY_PERSON), "search", &[v_said.clone()], &[])?)) {
            return Ok(rt::k(K + 59 /* stay */).clone());
        }
    }
    'l75: for x74 in rt::iter(&v_lines)? {
        v_said = x74;
        if (rt::truthy(&rt::method(&rt::g(n::G_A_TRIP_PLAN), "search", &[v_said.clone()], &[])?) && !rt::truthy(&crate::memory::facts::a_limit_on_the_plan(&[v_said.clone()])?)) {
            return Ok(rt::k(K + 58 /* trip */).clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_plan_in_hand: rt::Sig = rt::Sig { name: "_the_plan_in_hand", params: &["memory", "clean"], positional: 2, vararg: false, kwarg: false };

/// Whether the line's whole echo is one thing the person likes.
pub fn _a_like_of_one_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_echo = V::Undef;
    let mut v_match = V::Undef;
    let mut v_thing = V::Undef;
    v_echo = self::_echo(&[v_clean.clone(), v_memory.clone()])?;
    v_match = rt::method(&rt::g(n::G_A_LIKE_ECHO), "match", &[{ let o76 = v_echo.clone(); if rt::truthy(&o76) { o76 } else { rt::k(K + 1 /*  */).clone() } }], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::Bool(false));
    }
    v_thing = rt::method(&v_match, "group", &[rt::k(K + 60 /* thing */).clone()], &[])?;
    if (rt::truthy(&rt::method(&rt::g(n::G_A_LIKE_WITH_TWO_HALVES), "search", &[v_thing.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_PERSON_LIKED), "search", &[v_thing.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!{ let mut r77 = false;
    'g77: for x78 in rt::iter(&{ let o79 = rt::g(crate::memory::facts::n::G_RELATIONS); if rt::truthy(&o79) { o79 } else { rt::k(K + 61).clone() } })? {
    let v_word = x78;
    if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 13 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 13 /* \\b */))?, v_thing.clone(), V::Int(2)], &[])?) { r77 = true; break 'g77; }
    }
r77 }));
}
static SIG__a_like_of_one_thing: rt::Sig = rt::Sig { name: "_a_like_of_one_thing", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the line filed a like and nothing else worth an answer of its own.
///
/// The same guard as `_just_a_liking`, but a pet said in the like ("i love my dog") is not a
/// second thing to answer: the store files the animal and then answers "Noted: you love your
/// dog." A name, a job or a limit in the same line is a fact of its own and keeps its own ending.
pub fn _only_a_liking(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_found = a[0].clone();
    let mut v_rest = V::Undef;
    v_rest = V::set({ let mut t80 = rt::Set::default();
    for x81 in rt::iter(&rt::method(&{ let o83 = v_found.clone(); if rt::truthy(&o83) { o83 } else { V::dict(rt::Dict::default()) } }, "items", &[], &[])?)? {
    let u84 = rt::unpack(&x81, 2)?;
    let v_key = u84[0].clone();
    let v_value = u84[1].clone();
    if !(rt::truthy(&v_value) && !rt::contains(rt::k(K + 62), &v_key)? && !rt::truthy(&rt::method(&v_key, "endswith", &[rt::k(K + 63 /* _frame */).clone()], &[])?)) { continue; }
    let y80 = v_key.clone();
    rt::set_put(&mut t80, y80)?;
    }
t80 });
    return Ok(V::Bool((rt::truthy(&rt::get(&{ let o86 = v_found.clone(); if rt::truthy(&o86) { o86 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 64 /* tastes */))?) && !rt::truthy(&v_rest))));
}
static SIG__only_a_liking: rt::Sig = rt::Sig { name: "_only_a_liking", params: &["found"], positional: 1, vararg: false, kwarg: false };

/// The thing a stated like is about, or "" when the line filed no like.
///
/// Only "how" of "yes" is a like: "i hate mushrooms" files the same shape with "no", and the
/// dislike is answered by the composer's own question about the thing.
pub fn a_liked_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_found = a[0].clone();
    let mut v_entry = V::Undef;
    let mut v_thing = V::Undef;
    'l91: for x87 in rt::iter(&{ let o88 = rt::get(&{ let o90 = v_found.clone(); if rt::truthy(&o90) { o90 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 64 /* tastes */))?; if rt::truthy(&o88) { o88 } else { V::list(vec![]) } })? {
        v_entry = x87;
        if (!rt::isa(&v_entry, &[B::dict]) || !rt::eq_str(&rt::str(&{ let o92 = rt::get(&v_entry, rt::k(K + 66 /* how */))?; if rt::truthy(&o92) { o92 } else { rt::k(K + 1 /*  */).clone() } }), "yes")) {
            continue 'l91;
        }
        v_thing = rt::method(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o93 = rt::get(&v_entry, rt::k(K + 60 /* thing */))?; if rt::truthy(&o93) { o93 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?, "strip", &[rt::k(K + 67 /*  ,.:;!? */).clone()], &[])?;
        if (rt::truthy(&v_thing) && !rt::contains(&v_thing, rt::k(K + 68 /* { */))? && !rt::contains(&v_thing, rt::k(K + 69 /* } */))? && rt::le(&V::int(rt::len(&rt::split(&v_thing)?)?), &V::Int(4))? && rt::truthy(&rt::method(&rt::g(n::G_A_LIKE_OF_ONE_THING), "match", &[v_thing.clone()], &[])?)) {
            return Ok(v_thing.clone());
        }
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG_a_liked_thing: rt::Sig = rt::Sig { name: "a_liked_thing", params: &["found"], positional: 1, vararg: false, kwarg: false };

/// The limit said back with what the bot will do with it, or None when the line is more.
///
/// Read before the pools a limit has already been misread by, so it has to say nothing at all
/// unless the line really is only a limit: "im going to keep it cheap this month" is a month
/// they have planned, not a limit to promise anything about.
pub fn a_limit_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_family = V::Undef;
    let mut v_found = V::Undef;
    if !rt::isa(&v_text, &[B::str]) {
        return Ok(V::None);
    }
    v_clean = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&v_text)?], &[])?;
    if (!rt::truthy(&v_clean) || rt::contains(&v_clean, rt::k(K + 39 /* ? */))?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__OPENS_WITH_AN_ASK), "match", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    v_family = crate::memory::facts::a_limit_on_the_plan(&[v_clean.clone()])?;
    if rt::is_none(&v_family) {
        return Ok(V::None);
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G__AN_ABILITY), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&self::_a_plan_on_the_table(&[v_memory.clone(), v_clean.clone()])?)) {
        return Ok(V::None);
    }
    v_found = self::_learned(&[v_text.clone(), v_memory.clone()])?;
    if (rt::truthy(&v_found) && !rt::le(&rt::b(B::set, &[v_found.clone()], &[])?, &rt::g(n::G__LIMIT_ONLY))?) {
        return Ok(V::None);
    }
    return Ok(self::_a_limit_reply(&[v_clean.clone(), v_family.clone(), v_memory.clone()])?);
}
static SIG_a_limit_reply: rt::Sig = rt::Sig { name: "a_limit_reply", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether there is a plan for the limit to be about.
///
/// A limit is a narrowing of something. Said on its own it is a remark about their life ("im on a
/// budget", "im not very energetic"), and those are answered better by the pools that read a
/// budget as the cheap-meals question and a mood as a mood. It is a limit on a plan when the plan
/// was said in the last few turns, was filed by the store, or is being said here in the same
/// breath ("i want to keep it cheap").
pub fn _a_plan_on_the_table(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_clean = a[1].clone();
    let mut v_seen = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    if (rt::isa(&v_clean, &[B::str]) && rt::truthy(&rt::method(&rt::g(n::G_WANTS_IT), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_seen = V::Int(0);
    'l96: for x94 in rt::iter(&rt::b(B::reversed, &[{ let o95 = rt::get(&v_memory, rt::k(K + 11 /* turns */))?; if rt::truthy(&o95) { o95 } else { V::list(vec![]) } }], &[])?)? {
        v_turn = x94;
        v_said = if rt::isa(&v_turn, &[B::dict]) { rt::get(&v_turn, rt::k(K + 8 /* user */))? } else { V::None };
        if (!rt::isa(&v_said, &[B::str]) || !rt::truthy(&rt::strip(&v_said)?)) {
            continue 'l96;
        }
        let z97 = V::Int(1);
        rt::iadd(&mut v_seen, &z97)?;
        if rt::gt(&v_seen, &rt::g(n::G_PLAN_TURNS))? {
            return Ok(V::Bool(false));
        }
        if (rt::truthy(&rt::method(&rt::g(crate::memory::facts::n::G_PLAN), "search", &[v_said.clone()], &[])?) && !rt::truthy(&crate::memory::facts::a_limit_on_the_plan(&[v_said.clone()])?)) {
            return Ok(V::Bool(true));
        }
        if rt::truthy(&rt::get(&{ let o99 = crate::memory::facts::extract(&[v_said.clone(), V::Bool(false)])?; if rt::truthy(&o99) { o99 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 70 /* plan */))?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_plan_on_the_table: rt::Sig = rt::Sig { name: "_a_plan_on_the_table", params: &["memory", "clean"], positional: 2, vararg: false, kwarg: false };

/// The limit said back, with what the bot will do with it.
pub fn _a_limit_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_family = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_body = V::Undef;
    let mut v_after = V::Undef;
    let mut v_frames = V::Undef;
    v_body = { let o100 = self::_echo(&[v_clean.clone(), V::None])?; if rt::truthy(&o100) { o100 } else { v_clean.clone() } };
    if (rt::eq_str(&v_family, "move") && rt::eq_str(&self::_the_plan_in_hand(&[v_memory.clone(), v_clean.clone()])?, "stay")) {
        v_family = rt::k(K + 72 /* move_stay */).clone();
    }
    if rt::gt(&V::int(rt::len(&rt::split(&v_body)?)?), &rt::g(n::G_SAID_BACK_WORDS))? {
        v_after = rt::get(&rt::g(n::G_LIMIT_AFTER_THE_LINE), &v_family)?;
        if rt::truthy(&v_after) {
            return Ok(rt::call(&rt::g(n::G__pick_ending), &[v_after.clone(), v_memory.clone()], &[])?);
        }
    }
    v_frames = { let o101 = rt::get(&rt::g(n::G_LIMIT_FRAMES), &v_family)?; if rt::truthy(&o101) { o101 } else { rt::index(&rt::g(n::G_LIMIT_FRAMES), rt::k(K + 73 /* other */))? } };
    return Ok(rt::call(&rt::g(n::G__pick_ending), &[v_frames.clone(), v_memory.clone()], &[("thing", v_body.clone()), ("Thing", rt::add(&rt::method(&rt::slice(&v_body, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_body, &V::Int(1), &V::None, &V::None)?)?)])?);
}
static SIG__a_limit_reply: rt::Sig = rt::Sig { name: "_a_limit_reply", params: &["clean", "family", "memory"], positional: 3, vararg: false, kwarg: false };

/// A limit on the plan in hand, or None when no plan is in hand or no frame fits it.
///
/// Read by the chat module before it hands back the answer it already gave: a limit said about
/// the plan ("shes 78 and cant do stairs" after "my mum is coming to stay") is the one thing that
/// should change the answer, and the card went round three times instead. It only speaks when a
/// plan of a kind the frames are written for is on the table, so a limit in a chat about a diet
/// or a dripping tap keeps the reply it has.
pub fn a_limit_for_the_plan(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_family = V::Undef;
    if !rt::isa(&v_text, &[B::str]) {
        return Ok(V::None);
    }
    v_clean = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&v_text)?], &[])?;
    if (!rt::truthy(&v_clean) || rt::contains(&v_clean, rt::k(K + 39 /* ? */))? || rt::truthy(&rt::method(&rt::g(n::G__OPENS_WITH_AN_ASK), "match", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_family = crate::memory::facts::a_limit_on_the_plan(&[v_clean.clone()])?;
    if rt::is_none(&v_family) {
        return Ok(V::None);
    }
    if !rt::truthy(&crate::memory::there_is_a_chat(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    if !rt::eq_str(&self::_the_plan_in_hand(&[v_memory.clone(), rt::default(n::G__the_plan_in_hand, 1)])?, "stay") {
        return Ok(V::None);
    }
    return Ok(self::_a_limit_reply(&[v_clean.clone(), v_family.clone(), v_memory.clone()])?);
}
static SIG_a_limit_for_the_plan: rt::Sig = rt::Sig { name: "a_limit_for_the_plan", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether this line says somebody is doing the person harm.
pub fn reads_as_cruelty(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o102 = v_said.clone(); if rt::truthy(&o102) { o102 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_text) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__BULLIED), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_NAME_WAS_VIOLENT), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_HURTS_A_PERSON), "search", &[v_text.clone()], &[])?)));
}
static SIG_reads_as_cruelty: rt::Sig = rt::Sig { name: "reads_as_cruelty", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// Whether this line asks something, in a shape a person types.
pub fn reads_as_an_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    return Ok(V::Bool((rt::contains(&v_line, rt::k(K + 39 /* ? */))? || rt::truthy(&rt::method(&rt::g(n::G_AN_ASK), "match", &[rt::strip(&rt::str(&{ let o104 = v_line.clone(); if rt::truthy(&o104) { o104 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?))));
}
static SIG_reads_as_an_ask: rt::Sig = rt::Sig { name: "reads_as_an_ask", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// Which kind of clock this deadline is: today, tomorrow, days, or room.
///
/// "Two days" is not "three weeks": a figure counted in days leaves a step a day, and a figure
/// counted in weeks or months is room to spread the whole thing out. The pools are one per shape
/// so a deadline tonight never gets a sentence written for one three weeks off.
pub fn _shape_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_when = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_number = V::Undef;
    let mut v_unit = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G_WHEN_TODAY), "search", &[v_when.clone()], &[])?) {
        return Ok(rt::k(K + 74 /* today */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_WHEN_TOMORROW), "search", &[v_when.clone()], &[])?) {
        return Ok(rt::k(K + 75 /* tomorrow */).clone());
    }
    v_found = rt::method(&rt::g(n::G_COUNTED), "search", &[v_when.clone()], &[])?;
    if rt::truthy(&v_found) {
        v_number = rt::method(&rt::g(n::G_COUNT), "get", &[rt::lower(&rt::method(&v_found, "group", &[V::Int(1)], &[])?)?, rt::method(&v_found, "group", &[V::Int(1)], &[])?], &[])?;
        v_unit = rt::lower(&rt::method(&v_found, "group", &[V::Int(2)], &[])?)?;
        if rt::truthy(&rt::method(&v_unit, "startswith", &[rt::k(K + 76 /* month */).clone()], &[])?) {
            return Ok(rt::k(K + 77 /* room */).clone());
        }
        if rt::le(&rt::b(B::int, &[v_number.clone()], &[])?, &if rt::truthy(&rt::method(&v_unit, "startswith", &[rt::k(K + 78 /* day */).clone()], &[])?) { V::Int(5) } else { V::Int(1) })? {
            return Ok(rt::k(K + 79 /* days */).clone());
        }
        return Ok(rt::k(K + 77 /* room */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_WHEN_DAYS), "search", &[v_when.clone()], &[])?) {
        return Ok(rt::k(K + 79 /* days */).clone());
    }
    return Ok(rt::k(K + 77 /* room */).clone());
}
static SIG__shape_of: rt::Sig = rt::Sig { name: "_shape_of", params: &["when"], positional: 1, vararg: false, kwarg: false };

/// Which half of the day the hour is in: "morning" or "after".
///
/// "At ten" is the morning, "at 2:30" is the afternoon, and "half nine" is half past nine in the
/// morning - so a bare figure in the early hours is read as the afternoon, which is what a
/// person means when they say an appointment is at two.
pub fn _clock_shape(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_when = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_token = V::Undef;
    let mut v_hour = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o105 = v_when.clone(); if rt::truthy(&o105) { o105 } else { rt::k(K + 1 /*  */).clone() } }))?;
    v_found = rt::b(B::re_search, &[rt::k(K + 80 /* \\d{1,2}|[a-z]+ */).clone(), v_said.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(rt::k(K + 81 /* morning */).clone());
    }
    v_token = rt::method(&v_found, "group", &[V::Int(0)], &[])?;
    v_hour = if !rt::truthy(&rt::method(&v_token, "isdigit", &[], &[])?) { rt::get(&rt::g(n::G_CLOCK_WORDS), &v_token)? } else { rt::b(B::int, &[v_token.clone()], &[])? };
    if rt::is_none(&v_hour) {
        return Ok(rt::k(K + 81 /* morning */).clone());
    }
    if (rt::contains(&v_said, rt::k(K + 82 /* pm */))? || rt::contains(&v_said, rt::k(K + 83 /* p.m */))?) {
        return Ok(rt::k(K + 84 /* after */).clone());
    }
    if (rt::contains(&v_said, rt::k(K + 85 /* am */))? || rt::contains(&v_said, rt::k(K + 86 /* a.m */))?) {
        return Ok(rt::k(K + 81 /* morning */).clone());
    }
    if rt::le(&v_hour, &V::Int(3))? {
        return Ok(rt::k(K + 84 /* after */).clone());
    }
    return Ok(if rt::lt(&v_hour, &V::Int(12))? { rt::k(K + 81 /* morning */).clone() } else { rt::k(K + 84 /* after */).clone() });
}
static SIG__clock_shape: rt::Sig = rt::Sig { name: "_clock_shape", params: &["when"], positional: 1, vararg: false, kwarg: false };

/// Whether the answer just given was advice they can act on, rather than a list of facts.
pub fn _tells_them_what_to_do(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_opening = V::Undef;
    v_opening = rt::index(&rt::b(B::re_split, &[rt::k(K + 87 /* (?<=[.!?])\\s+ */).clone(), rt::strip(&rt::str(&{ let o106 = v_said.clone(); if rt::truthy(&o106) { o106 } else { rt::k(K + 1 /*  */).clone() } }))?], &[("maxsplit", V::Int(1))])?, &V::Int(0))?;
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_STEP_OPENS), "match", &[rt::strip(&v_opening)?], &[])?)));
}
static SIG__tells_them_what_to_do: rt::Sig = rt::Sig { name: "_tells_them_what_to_do", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// Whether the line is nothing but a state of the body ("im bunged up", "im shaky").
pub fn _a_bare_state(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l107: Vec<V> = Vec::new();
    for x108 in rt::iter(&rt::split(&rt::method(&v_clean, "replace", &[rt::k(K + 88 /* - */).clone(), rt::k(K + 0 /*   */).clone()], &[])?)?)? {
    let v_w = x108;
    l107.push(rt::method(&v_w, "strip", &[rt::k(K + 89 /* .,!?;: */).clone()], &[])?);
    }
l107 });
    v_words = V::list({ let mut l109: Vec<V> = Vec::new();
    for x110 in rt::iter(&v_words)? {
    let v_w = x110;
    if !rt::truthy(&v_w) { continue; }
    l109.push(v_w.clone());
    }
l109 });
    if rt::contains(&V::tuple(vec![V::list(vec![rt::k(K + 90 /* im */).clone()]), V::list(vec![rt::k(K + 91 /* i'm */).clone()]), V::list(vec![rt::k(K + 92 /* iam */).clone()])]), &rt::slice(&v_words, &V::None, &V::Int(1), &V::None)?)? {
        v_words = rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?;
    } else {
        if rt::eq(&rt::slice(&v_words, &V::None, &V::Int(2), &V::None)?, &V::list(vec![rt::k(K + 93 /* i */).clone(), rt::k(K + 85 /* am */).clone()])) {
            v_words = rt::slice(&v_words, &V::Int(2), &V::None, &V::None)?;
        } else {
            return Ok(V::Bool(false));
        }
    }
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(false));
    }
    if rt::contains(&rt::g(n::G_BODY_STATE_PHRASES), &rt::method(rt::k(K + 0 /*   */), "join", &[v_words.clone()], &[])?)? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(({ let mut r113 = false;
    'g113: for x114 in rt::iter(&v_words)? {
    let v_w = x114;
    if rt::contains(&rt::g(n::G_BODY_STATE_WORDS), &v_w)? { r113 = true; break 'g113; }
    }
r113 } && { let mut r115 = true;
    'g115: for x116 in rt::iter(&v_words)? {
    let v_w = x116;
    if !(rt::contains(&rt::g(n::G_BODY_STATE_WORDS), &v_w)? || rt::contains(&rt::g(n::G_BODY_STATE_TAIL), &v_w)?) { r115 = false; break 'g115; }
    }
r115 })));
}
static SIG__a_bare_state: rt::Sig = rt::Sig { name: "_a_bare_state", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// Whether the line carries something that happened, as opposed to how they feel.
pub fn has_news(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    v_text = { let o117 = v_text.clone(); if rt::truthy(&o117) { o117 } else { rt::k(K + 1 /*  */).clone() } };
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_A_EVENT), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_CLEAR), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_RESULT), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_MOVED), "search", &[v_text.clone()], &[])?))));
}
static SIG_has_news: rt::Sig = rt::Sig { name: "has_news", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The line with the words that were wrong repaired, for the guards that match English.
///
/// `clean` stays exactly as typed, because that is what the echo says back to the person -
/// repeating "kiling" at somebody who can spell it is the cold part of "Got it". But a symptom,
/// a fault and bad news are matched on the words of English, so a slip hides them: "my back is
/// kiling me" is a body that hurts, not a fact to file away. The repaired line is the engine's
/// own reading (`understood["plain"]`), and only when that reading is of this line.
pub fn _repaired(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_understood = V::Undef;
    v_understood = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 94 /* understood */))? } else { V::None };
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(v_clean.clone());
    }
    if !rt::eq(&rt::get(&v_understood, rt::k(K + 95 /* clean */))?, &rt::lower(&v_clean)?) {
        return Ok(v_clean.clone());
    }
    return Ok({ let o118 = rt::get(&v_understood, rt::k(K + 96 /* plain */))?; if rt::truthy(&o118) { o118 } else { v_clean.clone() } });
}
static SIG__repaired: rt::Sig = rt::Sig { name: "_repaired", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// The kinds of measure the value is already said in: "10 km" -> {"distance"}.
///
/// A unit word anywhere in the value counts, not only the last one, because "4 miles each way"
/// carries its miles in the middle and appending "miles" to it said the unit twice. "three times"
/// names none: "times" starts a measure rather than being one (see VALUE_UNIT_WORDS), so the
/// "a week" of the line before is still needed to finish it. "twice" does name one, and so does
/// "daily": a frequency said in one word needs nothing put after it.
pub fn _the_values_measures(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_word = V::Undef;
    let mut v_glued = V::Undef;
    v_found = rt::b(B::set, &[], &[])?;
    'l121: for x119 in rt::iter(&rt::split(&rt::str(&{ let o120 = v_value.clone(); if rt::truthy(&o120) { o120 } else { rt::k(K + 1 /*  */).clone() } }))?)? {
        v_word = x119;
        if rt::contains(&rt::g(n::G_WHOLE_FREQUENCY), &rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 97 /* .,!?;:'’ */).clone()], &[])?)?)? {
            let _ = rt::method(&v_found, "add", &[rt::k(K + 98 /* time */).clone()], &[])?;
        }
        v_word = rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 97 /* .,!?;:'’ */).clone()], &[])?)?;
        v_glued = rt::method(&rt::g(n::G_VALUE_UNIT_GLUED), "match", &[v_word.clone()], &[])?;
        if rt::truthy(&v_glued) {
            v_word = rt::lower(&rt::method(&v_glued, "group", &[V::Int(1)], &[])?)?;
        }
        if rt::contains(&rt::g(n::G_VALUE_UNIT_WORDS), &v_word)? {
            let _ = rt::method(&v_found, "add", &[rt::method(&rt::g(n::G_A_MEASURE), "get", &[v_word.clone(), v_word.clone()], &[])?], &[])?;
        }
    }
    return Ok(v_found.clone());
}
static SIG__the_values_measures: rt::Sig = rt::Sig { name: "_the_values_measures", params: &["value"], positional: 1, vararg: false, kwarg: false };

/// The kinds of measure the unit of the line before names: "every morning" -> {"time"}.
pub fn _the_units_measure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_unit = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_word = V::Undef;
    let mut v_measure = V::Undef;
    v_found = rt::b(B::set, &[], &[])?;
    'l124: for x122 in rt::iter(&rt::split(&rt::str(&{ let o123 = v_unit.clone(); if rt::truthy(&o123) { o123 } else { rt::k(K + 1 /*  */).clone() } }))?)? {
        v_word = x122;
        v_measure = rt::get(&rt::g(n::G_A_MEASURE), &rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 97 /* .,!?;:'’ */).clone()], &[])?)?)?;
        if rt::truthy(&v_measure) {
            let _ = rt::method(&v_found, "add", &[v_measure.clone()], &[])?;
        }
    }
    return Ok(v_found.clone());
}
static SIG__the_units_measure: rt::Sig = rt::Sig { name: "_the_units_measure", params: &["unit"], positional: 1, vararg: false, kwarg: false };

/// Whether saying the line's unit after this value would measure the same thing twice.
///
/// "5 km" then "10 km" (or "10km", or "10 miles", or "4 miles each way"): the line before
/// measures a distance and so does the new figure, so its unit on the end is a second measure of
/// the same thing ("10 km km, then."). "5k every morning" then "10k" is different - a distance
/// and a routine - and the routine still belongs to the line, which is why "Got it - 10k every
/// morning." stays right there.
pub fn _the_unit_is_said_twice(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_unit = a[1].clone();
    let mut v_here = V::Undef;
    let mut v_there = V::Undef;
    v_here = self::_the_values_measures(&[v_value.clone()])?;
    v_there = self::_the_units_measure(&[v_unit.clone()])?;
    if (rt::truthy(&v_here) && rt::truthy(&v_there)) {
        return Ok(V::Bool(rt::meets(&v_here, &v_there)?));
    }
    return Ok(V::Bool(false));
}
static SIG__the_unit_is_said_twice: rt::Sig = rt::Sig { name: "_the_unit_is_said_twice", params: &["value", "unit"], positional: 2, vararg: false, kwarg: false };

/// The words left when a frame phrase is taken off one end, and whether one was taken.
pub fn _without_a_frame(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_phrases = a[1].clone();
    let mut v_back = a[2].clone();
    let mut v_took = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_end = V::Undef;
    let mut v_said = V::Undef;
    v_words = rt::b(B::list, &[v_words.clone()], &[])?;
    v_took = V::Bool(false);
    'l125: loop {
        if !rt::truthy(&v_words) { break 'l125; }
        let mut else127 = true;
        'l127: for x126 in rt::iter(&v_phrases)? {
            v_phrase = x126;
            v_end = if rt::truthy(&v_back) { rt::slice(&v_words, &rt::neg(&V::int(rt::len(&v_phrase)?))?, &V::None, &V::None)? } else { rt::slice(&v_words, &V::None, &V::int(rt::len(&v_phrase)?), &V::None)? };
            v_said = V::tuple({ let mut l128: Vec<V> = Vec::new();
            for x129 in rt::iter(&v_end)? {
            let v_word = x129;
            l128.push(rt::method(&rt::lower(&v_word)?, "strip", &[rt::k(K + 97 /* .,!?;:'’ */).clone()], &[])?);
            }
l128 });
            if rt::eq(&v_said, &v_phrase) {
                v_words = if rt::truthy(&v_back) { rt::slice(&v_words, &V::None, &rt::neg(&V::int(rt::len(&v_phrase)?))?, &V::None)? } else { rt::slice(&v_words, &V::int(rt::len(&v_phrase)?), &V::None, &V::None)? };
                v_took = V::Bool(true);
                else127 = false;
                break 'l127;
            }
        }
        if else127 {
            break 'l125;
        }
    }
    return Ok(V::tuple(vec![v_words.clone(), v_took.clone()]));
}
static SIG__without_a_frame: rt::Sig = rt::Sig { name: "_without_a_frame", params: &["words", "phrases", "back"], positional: 3, vararg: false, kwarg: false };

/// The words with a trailing "not <figure>" taken off, which is the figure being taken back.
pub fn _without_a_not(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    if (rt::ge(&V::int(rt::len(&v_words)?), &V::Int(3))? && rt::eq_str(&rt::method(&rt::lower(&rt::index(&v_words, &V::Int(-2))?)?, "strip", &[rt::k(K + 100 /* .,!? */).clone()], &[])?, "not") && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 42 /* \\d */).clone(), rt::index(&v_words, &V::Int(-1))?], &[])?)) {
        return Ok(V::tuple(vec![rt::slice(&v_words, &V::None, &V::Int(-2), &V::None)?, V::Bool(true)]));
    }
    return Ok(V::tuple(vec![rt::b(B::list, &[v_words.clone()], &[])?, V::Bool(false)]));
}
static SIG__without_a_not: rt::Sig = rt::Sig { name: "_without_a_not", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// The figure a correction names when it has no verb in it, or "" when it is not one.
///
/// The frame has to be there - a figure on its own ("1150") answers a question as often as it
/// corrects a line - and the figure is what is left between the frame in front and the one
/// behind. "1150, not 1200" keeps 1150: the figure after "not" is the one being taken back.
pub fn _the_bare_value(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_led = V::Undef;
    let mut v__ = V::Undef;
    let mut v_tailed = V::Undef;
    v_words = V::list({ let mut l130: Vec<V> = Vec::new();
    for x131 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 101 /* [\\s,]+ */).clone(), rt::method(&{ let o132 = v_clean.clone(); if rt::truthy(&o132) { o132 } else { rt::k(K + 1 /*  */).clone() } }, "strip", &[rt::k(K + 102 /*  .!? */).clone()], &[])?], &[])?)? {
    let v_word = x131;
    if !rt::truthy(&v_word) { continue; }
    l130.push(v_word.clone());
    }
l130 });
    if !rt::truthy(&v_words) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    let w133 = self::_without_a_frame(&[v_words.clone(), rt::g(n::G_PUT_RIGHT_LEAD), V::Bool(false)])?;
    let u133 = rt::unpack(&w133, 2)?;
    v_words = u133[0].clone();
    v_led = u133[1].clone();
    let w134 = self::_without_a_not(&[v_words.clone()])?;
    let u134 = rt::unpack(&w134, 2)?;
    v_words = u134[0].clone();
    v__ = u134[1].clone();
    let w135 = self::_without_a_frame(&[v_words.clone(), rt::g(n::G_PUT_RIGHT_TAIL), V::Bool(true)])?;
    let u135 = rt::unpack(&w135, 2)?;
    v_words = u135[0].clone();
    v_tailed = u135[1].clone();
    if !(rt::truthy(&v_led) || rt::truthy(&v_tailed)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if (!rt::truthy(&v_words) || rt::gt(&V::int(rt::len(&v_words)?), &V::Int(4))?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(rt::method(&rt::method(rt::k(K + 0 /*   */), "join", &[v_words.clone()], &[])?, "strip", &[rt::k(K + 103 /*  .,!? */).clone()], &[])?);
}
static SIG__the_bare_value: rt::Sig = rt::Sig { name: "_the_bare_value", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The correction said back, or "" when the line is not one that only puts a value right.
///
/// Two things have to hold. The line has to be the frame and a value and nothing else ("make it
/// four", "change that to 10k"): "my boiler is broken" then "make it stop", and "a new sofa"
/// then "make it bigger", are the rest of a sentence and stay with the modules that read it.
/// And the line before has to measure something ("three *times a week*", "5k *every morning*"),
/// because a figure said back with no unit is the bot claiming a value it does not hold — which
/// is the one thing the store's correction refuses (see FalseFactTest in tests/test_memory.py).
pub fn value_put_right(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_match = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_value = V::Undef;
    let mut v_words = V::Undef;
    let mut v_unit = V::Undef;
    v_match = rt::method(&rt::g(n::G_MAKE_A_VALUE), "match", &[{ let o136 = v_clean.clone(); if rt::truthy(&o136) { o136 } else { rt::k(K + 1 /*  */).clone() } }], &[])?;
    v_bare = rt::k(K + 1 /*  */).clone();
    if !rt::truthy(&v_match) {
        v_bare = self::_the_bare_value(&[{ let o137 = v_clean.clone(); if rt::truthy(&o137) { o137 } else { rt::k(K + 1 /*  */).clone() } }])?;
        if !rt::truthy(&v_bare) {
            return Ok(rt::k(K + 1 /*  */).clone());
        }
    }
    if !rt::truthy(&self::_the_line_before(&[v_memory.clone()])?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_value = rt::method(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&if rt::truthy(&v_match) { rt::method(&v_match, "group", &[rt::k(K + 104 /* value */).clone()], &[])? } else { v_bare.clone() })?], &[])?, "strip", &[rt::k(K + 105 /*  . */).clone()], &[])?;
    if (!rt::truthy(&v_value) || rt::gt(&V::int(rt::len(&rt::split(&v_value)?)?), &V::Int(4))?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_words = V::list({ let mut l138: Vec<V> = Vec::new();
    for x139 in rt::iter(&rt::split(&v_value)?)? {
    let v_word = x139;
    l138.push(rt::method(&rt::lower(&v_word)?, "strip", &[rt::k(K + 106 /* .,!?'’ */).clone()], &[])?);
    }
l138 });
    if rt::truthy(&v_bare) {
        if !(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 42 /* \\d */).clone(), v_value.clone()], &[])?) || { let mut r140 = true;
        'g140: for x141 in rt::iter(&v_words)? {
        let v_word = x141;
        if !(rt::contains(&rt::g(n::G_VALUE_WORDS), &v_word)? || rt::contains(&rt::g(n::G_WHOLE_FREQUENCY), &v_word)?) { r140 = false; break 'g140; }
        }
r140 }) {
            return Ok(rt::k(K + 1 /*  */).clone());
        }
    } else {
        if !(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 42 /* \\d */).clone(), v_value.clone()], &[])?) || { let mut r142 = true;
        'g142: for x143 in rt::iter(&v_words)? {
        let v_word = x143;
        if !(rt::contains(&rt::g(n::G_VALUE_WORDS), &v_word)? || rt::contains(&rt::g(n::G_DAYS), &v_word)? || rt::contains(&rt::g(n::G_MONTHS), &v_word)? || rt::contains(&rt::g(n::G_WHOLE_FREQUENCY), &v_word)?) { r142 = false; break 'g142; }
        }
r142 }) {
            return Ok(rt::k(K + 1 /*  */).clone());
        }
    }
    v_unit = self::_the_unit_before(&[v_memory.clone()])?;
    if !rt::truthy(&v_unit) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_unit = self::_without_a_unit_already_in_the_value(&[v_value.clone(), v_unit.clone()])?;
    if rt::truthy(&self::_the_unit_is_said_twice(&[v_value.clone(), v_unit.clone()])?) {
        return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_CORRECTED_ALONE), v_memory.clone(), v_clean.clone()])?, "format", &[], &[("value", v_value.clone()), ("Value", rt::add(&rt::method(&rt::slice(&v_value, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_value, &V::Int(1), &V::None, &V::None)?)?)])?);
    }
    return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_CORRECTED_WITH_UNIT), v_memory.clone(), v_clean.clone()])?, "format", &[], &[("value", v_value.clone()), ("Value", rt::add(&rt::method(&rt::slice(&v_value, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_value, &V::Int(1), &V::None, &V::None)?)?), ("unit", v_unit.clone())])?);
}
static SIG_value_put_right: rt::Sig = rt::Sig { name: "value_put_right", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// The unit of the line before with the word the value already ends in taken off.
///
/// "i swim 3 times a week" then "sorry 5 times" is "5 times a week" - the value carries the
/// "times" and the line carries the "a week" - and it was "5 times times a week, then." because
/// the unit of the line before is read from after its figure, "times a week", and put on a value
/// that had just said "times" itself.
pub fn _without_a_unit_already_in_the_value(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_unit = a[1].clone();
    let mut v_unit_words = V::Undef;
    let mut v_value_words = V::Undef;
    let mut v_last = V::Undef;
    v_unit_words = rt::split(&rt::str(&{ let o144 = v_unit.clone(); if rt::truthy(&o144) { o144 } else { rt::k(K + 1 /*  */).clone() } }))?;
    v_value_words = rt::split(&rt::str(&{ let o145 = v_value.clone(); if rt::truthy(&o145) { o145 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if (rt::lt(&V::int(rt::len(&v_unit_words)?), &V::Int(2))? || !rt::truthy(&v_value_words)) {
        return Ok(v_unit.clone());
    }
    v_last = rt::lower(&rt::method(&rt::index(&v_value_words, &V::Int(-1))?, "strip", &[rt::k(K + 97 /* .,!?;:'’ */).clone()], &[])?)?;
    if rt::eq(&v_last, &rt::lower(&rt::method(&rt::index(&v_unit_words, &V::Int(0))?, "strip", &[rt::k(K + 97 /* .,!?;:'’ */).clone()], &[])?)?) {
        return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[rt::slice(&v_unit_words, &V::Int(1), &V::None, &V::None)?], &[])?);
    }
    return Ok(v_unit.clone());
}
static SIG__without_a_unit_already_in_the_value: rt::Sig = rt::Sig { name: "_without_a_unit_already_in_the_value", params: &["value", "unit"], positional: 2, vararg: false, kwarg: false };

/// The line the person said just before, or "" when there is none.
pub fn _the_line_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_said = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_turns = rt::get(&v_memory, rt::k(K + 11 /* turns */))?;
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_last = rt::index(&v_turns, &V::Int(-1))?;
    v_said = if rt::isa(&v_last, &[B::dict]) { rt::get(&v_last, rt::k(K + 8 /* user */))? } else { V::None };
    return Ok(if rt::isa(&v_said, &[B::str]) { v_said.clone() } else { rt::k(K + 1 /*  */).clone() });
}
static SIG__the_line_before: rt::Sig = rt::Sig { name: "_the_line_before", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The words the line before measures its figure in: "three times a week" -> "times a week".
///
/// "i run 5k every morning" -> "every morning". Nothing when that line has no figure at all
/// ("im tired") or when its figure is followed by nothing that measures it ("i finish at 5",
/// "my appointment is on the 3rd"): a new figure with no unit of the old one is a number the
/// bot would be making up a home for.
pub fn _the_unit_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_figure = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_following = V::Undef;
    v_said = self::_the_line_before(&[v_memory.clone()])?;
    if !rt::truthy(&rt::strip(&v_said)?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_words = V::list({ let mut l146: Vec<V> = Vec::new();
    for x147 in rt::iter(&rt::split(&v_said)?)? {
    let v_word = x147;
    if !rt::truthy(&rt::method(&v_word, "strip", &[rt::k(K + 89 /* .,!?;: */).clone()], &[])?) { continue; }
    l146.push(rt::method(&v_word, "strip", &[rt::k(K + 89 /* .,!?;: */).clone()], &[])?);
    }
l146 });
    'l149: for x148 in rt::iter(&rt::b(B::enumerate, &[rt::slice(&v_words, &V::None, &V::Int(-1), &V::None)?], &[])?)? {
        let w150 = x148;
        let u150 = rt::unpack(&w150, 2)?;
        v_index = u150[0].clone();
        v_word = u150[1].clone();
        v_figure = rt::lower(&v_word)?;
        if rt::contains(rt::k(K + 107), &v_figure)? {
            continue 'l149;
        }
        if !(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 42 /* \\d */).clone(), v_figure.clone()], &[])?) || rt::contains(&rt::g(n::G_VALUE_WORDS), &v_figure)? || rt::contains(&rt::g(n::G_DAYS), &v_figure)? || rt::contains(&rt::g(n::G_MONTHS), &v_figure)?) {
            continue 'l149;
        }
        v_tail = V::list(vec![]);
        'l152: for x151 in rt::iter(&rt::slice(&v_words, &rt::add(&v_index, &V::Int(1))?, &rt::add(&v_index, &V::Int(4))?, &V::None)?)? {
            v_following = x151;
            if (rt::contains(&rt::g(n::G_UNITS_AFTER), &rt::lower(&v_following)?)? && rt::lt(&V::int(rt::len(&v_tail)?), &V::Int(3))?) {
                let _ = rt::method(&v_tail, "append", &[rt::lower(&v_following)?], &[])?;
                continue 'l152;
            }
            break 'l152;
        }
        if rt::truthy(&v_tail) {
            return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[v_tail.clone()], &[])?);
        }
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__the_unit_before: rt::Sig = rt::Sig { name: "_the_unit_before", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The animal the line hands over, as a word to put in a sentence ("dog"), or "".
///
/// The line usually names the kind ("our dog", "the cats"), and when it names only the
/// animal - "we gave max away last week" - the record the store has just taken off the list is
/// where the kind is. Without either there is nothing to say the warm line about.
pub fn _the_animal_given_away(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_found = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_gone = V::Undef;
    let mut v_records = V::Undef;
    let mut v_said = V::Undef;
    let mut v_record = V::Undef;
    let mut v_name = V::Undef;
    v_found = rt::method(&rt::g(n::G_GIVEN_ANIMAL), "search", &[v_text.clone()], &[])?;
    if rt::truthy(&v_found) {
        v_kind = rt::lower(&rt::method(&v_found, "group", &[V::Int(1)], &[])?)?;
        return Ok(if (rt::truthy(&rt::method(&v_kind, "endswith", &[rt::k(K + 3 /* s */).clone()], &[])?) && !rt::truthy(&rt::method(&v_kind, "endswith", &[rt::k(K + 108 /* ss */).clone()], &[])?)) { rt::slice(&v_kind, &V::None, &V::Int(-1), &V::None)? } else { v_kind.clone() });
    }
    v_gone = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 109 /* denial */))? } else { V::None };
    v_records = if rt::isa(&v_gone, &[B::dict]) { rt::get(&v_gone, rt::k(K + 110 /* pets */))? } else { V::None };
    v_said = rt::lower(&v_text)?;
    'l155: for x153 in rt::iter(&{ let o154 = v_records.clone(); if rt::truthy(&o154) { o154 } else { V::list(vec![]) } })? {
        v_record = x153;
        if !rt::isa(&v_record, &[B::dict]) {
            continue 'l155;
        }
        v_name = rt::lower(&rt::strip(&rt::str(&{ let o156 = rt::get(&v_record, rt::k(K + 33 /* name */))?; if rt::truthy(&o156) { o156 } else { rt::k(K + 1 /*  */).clone() } }))?)?;
        if (rt::truthy(&v_name) && rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 13 /* \\b */), &rt::b(B::re_escape, &[v_name.clone()], &[])?)?, rt::k(K + 13 /* \\b */))?, v_said.clone()], &[])?)) {
            v_kind = rt::lower(&rt::str(&{ let o157 = rt::get(&v_record, rt::k(K + 112 /* animal */))?; if rt::truthy(&o157) { o157 } else { rt::k(K + 111 /* pet */).clone() } }))?;
            return Ok(if (rt::truthy(&rt::method(&v_kind, "endswith", &[rt::k(K + 3 /* s */).clone()], &[])?) && !rt::truthy(&rt::method(&v_kind, "endswith", &[rt::k(K + 108 /* ss */).clone()], &[])?)) { rt::slice(&v_kind, &V::None, &V::Int(-1), &V::None)? } else { v_kind.clone() });
        }
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__the_animal_given_away: rt::Sig = rt::Sig { name: "_the_animal_given_away", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The warm line for an animal given to a new home, or None when this is another line.
///
/// bot/modules/memory_store.py asks this on the turn it takes the animal off the list, and
/// `reply` asks it for a line the store had no record of: either way the person gets the same
/// kind of answer, and never "Right — no dog, then." for a dog they loved.
pub fn pet_given_away(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_kind = V::Undef;
    if !rt::isa(&v_text, &[B::str]) {
        return Ok(V::None);
    }
    v_clean = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&v_text)?], &[])?;
    if (!rt::truthy(&v_clean) || !rt::truthy(&rt::method(&rt::g(n::G_GIVEN_AWAY), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_NOT_THEIRS), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::b(B::re_match, &[rt::k(K + 113 /* \\s*(?:i|we)\\b */).clone(), v_clean.clone(), V::Int(2)], &[])?)) {
        return Ok(V::None);
    }
    v_kind = self::_the_animal_given_away(&[v_clean.clone(), v_memory.clone()])?;
    if !rt::truthy(&v_kind) {
        return Ok(V::None);
    }
    return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_GIVEN_AWAY_REPLIES), if rt::isa(&v_memory, &[B::dict]) { v_memory.clone() } else { V::dict(rt::Dict::default()) }, v_clean.clone()])?, "format", &[], &[("animal", v_kind.clone())])?);
}
static SIG_pet_given_away: rt::Sig = rt::Sig { name: "pet_given_away", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// A short warm yes to a line that came to talk, never the line said back.
///
/// A chat offered in the days after bad news is not a fresh start: "my dad died last month" then
/// "just wanted to chat really" is the same grief going on, and the line that said it is still on
/// the screen, so that turn keeps the reply it had.
pub fn _offers_a_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G_OFFERS_A_CHAT), "match", &[{ let o159 = v_clean.clone(); if rt::truthy(&o159) { o159 } else { rt::k(K + 1 /*  */).clone() } }], &[])?) {
        return Ok(V::None);
    }
    'l162: for x160 in rt::iter(&if rt::isa(&v_memory, &[B::dict]) { rt::slice(&{ let o161 = rt::get(&v_memory, rt::k(K + 11 /* turns */))?; if rt::truthy(&o161) { o161 } else { V::list(vec![]) } }, &V::Int(-3), &V::None, &V::None)? } else { V::list(vec![]) })? {
        v_turn = x160;
        v_said = if rt::isa(&v_turn, &[B::dict]) { rt::lower(&rt::str(&{ let o163 = rt::get(&{ let o165 = v_turn.clone(); if rt::truthy(&o165) { o165 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* user */))?; if rt::truthy(&o163) { o163 } else { rt::k(K + 1 /*  */).clone() } }))? } else { rt::k(K + 1 /*  */).clone() };
        if (rt::truthy(&v_said) && (rt::truthy(&crate::compose::badnews::reads_as_bad_news(&[v_said.clone()])?) || rt::truthy(&crate::compose::loss::reads_as_loss(&[v_said.clone(), V::None, V::Bool(false)])?))) {
            return Ok(V::None);
        }
    }
    return Ok(crate::compose::pick(&[rt::g(n::G_CHAT_OFFER_REPLY), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
}
static SIG__offers_a_chat: rt::Sig = rt::Sig { name: "_offers_a_chat", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// The word for the plan a bare date is the date of, and its kind, or ("", "") for none.
///
/// Only the kinds of plan a date belongs to: an occasion, a birthday said as its number, an
/// appointment in the diary, or a trip somewhere. The kind is what the phrase is built with - "a
/// july wedding" is an occasion, "the dentist on tuesday" is an appointment.
pub fn _the_plan_a_date_belongs_to(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    let mut v_occasion = V::Undef;
    let mut v_diary = V::Undef;
    let mut v_head = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o166 = v_text.clone(); if rt::truthy(&o166) { o166 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(rt::k(K + 114).clone());
    }
    v_words = rt::b(B::re_findall, &[rt::k(K + 50 /* [a-z']+ */).clone(), v_said.clone()], &[])?;
    v_occasion = 'n167: {     for x168 in rt::iter(&v_words)? {
    let v_word = x168;
    if !rt::contains(&rt::g(n::G_OCCASIONS), &v_word)? { continue; }
    break 'n167 v_word.clone();
    }
rt::k(K + 1 /*  */).clone() };
    if rt::truthy(&v_occasion) {
        return Ok(V::tuple(vec![v_occasion.clone(), rt::k(K + 55 /* occasion */).clone()]));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_MILESTONE), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 115 /* \\b(?:my|our)\\b */).clone(), v_said.clone()], &[])?)) {
        return Ok(rt::k(K + 116).clone());
    }
    v_diary = rt::method(&rt::g(n::G_DIARY_THING), "search", &[v_said.clone()], &[])?;
    if rt::truthy(&v_diary) {
        return Ok(V::tuple(vec![rt::lower(&rt::method(&v_diary, "group", &[V::Int(0)], &[])?)?, rt::k(K + 117 /* diary */).clone()]));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_TRIP_VERB), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_DESTINATION), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_OBLIGED), "search", &[v_said.clone()], &[])?) && !rt::meets(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::g(n::G_PAST_PLAN))?) {
        v_head = rt::lower(&rt::method(&rt::method(&rt::g(n::G_DESTINATION), "search", &[v_said.clone()], &[])?, "group", &[V::Int(1)], &[])?)?;
        if (!rt::contains(&rt::g(n::G_NOT_A_TRIP), &v_head)? && !rt::contains(&rt::g(n::G_THING_BEFORE), &v_head)?) {
            return Ok(rt::k(K + 118).clone());
        }
    }
    return Ok(rt::k(K + 114).clone());
}
static SIG__the_plan_a_date_belongs_to: rt::Sig = rt::Sig { name: "_the_plan_a_date_belongs_to", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The plan's own date, said back as what the time means for it, or None.
///
/// Only when the chat is already on a thing a date can belong to - an occasion or something in
/// the diary - and the line is that date and nothing else. Anything else keeps its own reply.
pub fn _a_date_on_the_thing_in_hand(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_record = V::Undef;
    let mut v_text = V::Undef;
    let mut v_when = V::Undef;
    let mut v_plan = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_said_so_far = V::Undef;
    let mut v_worried = V::Undef;
    let mut v_a_day = V::Undef;
    let mut v_made = V::Undef;
    let mut v_article = V::Undef;
    let mut v_pool = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o169 = v_clean.clone(); if rt::truthy(&o169) { o169 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    v_found = rt::method(&rt::g(n::G_A_DATE_ALONE), "match", &[v_said.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    v_record = crate::memory::topics::current(&[v_memory.clone()])?;
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o170 = rt::get(&{ let o172 = v_record.clone(); if rt::truthy(&o172) { o172 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 119 /* text */))?; if rt::truthy(&o170) { o170 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_text) {
        return Ok(V::None);
    }
    v_when = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::method(&v_found, "group", &[rt::k(K + 120 /* when */).clone()], &[])?)?)?], &[])?;
    if (!rt::truthy(&v_when) || rt::contains(&rt::b(B::re_findall, &[rt::k(K + 50 /* [a-z']+ */).clone(), v_text.clone()], &[])?, &v_when)?) {
        return Ok(V::None);
    }
    let w173 = self::_the_plan_a_date_belongs_to(&[v_text.clone()])?;
    let u173 = rt::unpack(&w173, 2)?;
    v_plan = u173[0].clone();
    v_kind = u173[1].clone();
    if !rt::truthy(&v_plan) {
        return Ok(V::None);
    }
    v_thing = rt::add(&rt::method(&rt::slice(&v_when, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_when, &V::Int(1), &V::None, &V::None)?)?;
    v_said_so_far = rt::method(rt::k(K + 0 /*   */), "join", &[rt::add(&V::list(vec![v_text.clone()]), &V::list({ let mut l174: Vec<V> = Vec::new();
    for x175 in rt::iter(&rt::slice(&{ let o176 = rt::get(&v_memory, rt::k(K + 11 /* turns */))?; if rt::truthy(&o176) { o176 } else { V::list(vec![]) } }, &V::Int(-4), &V::None, &V::None)?)? {
    let v_turn = x175;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l174.push(rt::lower(&rt::str(&{ let o177 = rt::get(&v_turn, rt::k(K + 8 /* user */))?; if rt::truthy(&o177) { o177 } else { rt::k(K + 1 /*  */).clone() } }))?);
    }
l174 }))?], &[])?;
    v_worried = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_WORRIED_ABOUT_IT), "search", &[v_said_so_far.clone()], &[])?));
    v_a_day = rt::method(&rt::g(n::G_A_MONTH_ALONE), "match", &[v_when.clone()], &[])?;
    if rt::eq_str(&v_kind, "diary") {
        if rt::truthy(&rt::method(&rt::g(n::G_A_WEEKDAY), "match", &[v_when.clone()], &[])?) {
            v_made = rt::add(&rt::add(&rt::add(rt::k(K + 121 /* the  */), &v_plan)?, rt::k(K + 122 /*  on  */))?, &v_thing)?;
        } else {
            if rt::truthy(&v_a_day) {
                v_made = rt::add(&rt::add(&rt::add(rt::k(K + 121 /* the  */), &v_plan)?, rt::k(K + 123 /*  in  */))?, &v_thing)?;
            } else {
                v_made = rt::add(&rt::add(&rt::add(rt::k(K + 121 /* the  */), &v_plan)?, rt::k(K + 0 /*   */))?, &v_thing)?;
            }
        }
    } else {
        if rt::truthy(&v_a_day) {
            v_article = if rt::contains(rt::k(K + 124 /* aeiou */), &rt::lower(&rt::index(&v_thing, &V::Int(0))?)?)? { rt::k(K + 125 /* an  */).clone() } else { rt::k(K + 126 /* a  */).clone() };
            v_made = rt::add(&rt::add(&rt::add(&v_article, &v_thing)?, rt::k(K + 0 /*   */))?, &v_plan)?;
        } else {
            if (rt::truthy(&rt::method(&rt::g(n::G_A_WEEKDAY), "match", &[v_when.clone()], &[])?) || rt::contains(rt::k(K + 127), &v_when)?) {
                v_made = rt::add(&rt::add(&rt::add(rt::k(K + 121 /* the  */), &v_plan)?, rt::k(K + 0 /*   */))?, &rt::lower(&v_thing)?)?;
            } else {
                v_made = rt::add(&rt::add(&rt::add(rt::k(K + 121 /* the  */), &v_plan)?, rt::k(K + 0 /*   */))?, &rt::lower(&v_thing)?)?;
            }
        }
    }
    v_made = rt::add(&rt::method(&rt::slice(&v_made, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_made, &V::Int(1), &V::None, &V::None)?)?;
    if rt::truthy(&v_a_day) {
        v_pool = if rt::truthy(&v_worried) { rt::g(n::G_A_DATE_ON_A_HARD_PLAN) } else { rt::g(n::G_A_DATE_ON_A_PLAN) };
        return Ok(rt::method(&crate::compose::pick(&[v_pool.clone(), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, "format", &[], &[("Thing", v_made.clone())])?);
    }
    v_pool = if rt::truthy(&v_worried) { rt::g(n::G_A_DAY_ON_A_HARD_PLAN) } else { rt::g(n::G_A_DAY_ON_A_PLAN) };
    return Ok(rt::method(&crate::compose::pick(&[v_pool.clone(), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, "format", &[], &[("Thing", v_made.clone())])?);
}
static SIG__a_date_on_the_thing_in_hand: rt::Sig = rt::Sig { name: "_a_date_on_the_thing_in_hand", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// What the line says after the hello, or "" when the hello is all of it.
pub fn _after_the_hello(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_match = V::Undef;
    v_match = rt::method(&rt::g(n::G_GREETING), "match", &[v_clean.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(rt::method(&rt::slice(&v_clean, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?, "lstrip", &[rt::k(K + 128 /*  ,.!-:; */).clone()], &[])?);
}
static SIG__after_the_hello: rt::Sig = rt::Sig { name: "_after_the_hello", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// A short echo of the fact they just gave, or None when this is not that kind of line.
pub fn reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_dated = V::Undef;
    let mut v_reported = V::Undef;
    let mut v_understood = V::Undef;
    let mut v_read = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_had = V::Undef;
    let mut v_alone = V::Undef;
    let mut v_limit = V::Undef;
    let mut v_second = V::Undef;
    let mut v_corrected = V::Undef;
    let mut v_aged = V::Undef;
    let mut v_given = V::Undef;
    let mut v_deadline = V::Undef;
    let mut v_clock = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_lasting = V::Undef;
    let mut v_hours = V::Undef;
    let mut v_chat = V::Undef;
    let mut v_job = V::Undef;
    let mut v_found = V::Undef;
    let mut v_wanted = V::Undef;
    let mut v_nobody = V::Undef;
    let mut v_animal_wanted = V::Undef;
    let mut v_coming = V::Undef;
    let mut v_planned = V::Undef;
    let mut v_said = V::Undef;
    let mut v_animal = V::Undef;
    let mut v_remark = V::Undef;
    let mut v_another = V::Undef;
    let mut v_more = V::Undef;
    let mut v_habit = V::Undef;
    let mut v_plain = V::Undef;
    let mut v_pets = V::Undef;
    let mut v_ill = V::Undef;
    let mut v_many = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_kids = V::Undef;
    let mut v_plan = V::Undef;
    let mut v_frames = V::Undef;
    let mut v_opened = V::Undef;
    if !rt::isa(&v_text, &[B::str]) {
        return Ok(V::None);
    }
    v_clean = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&v_text)?], &[])?;
    if (!rt::truthy(&v_clean) || rt::contains(&v_clean, rt::k(K + 39 /* ? */))?) {
        return Ok(V::None);
    }
    v_dated = self::_a_date_on_the_thing_in_hand(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_dated) {
        return Ok(v_dated.clone());
    }
    let _ = rt::import_from(crate::compose::ID, "fallback")?;
    if rt::truthy(&crate::compose::fallback_chain::_the_morning_has_a_clock(&[rt::lower(&v_clean)?])?) {
        return Ok(V::None);
    }
    let _ = rt::import_from(crate::compose::fallback_data::ID, "A_DISMISSAL")?;
    if rt::truthy(&rt::method(&rt::g(crate::compose::fallback_data::n::G_A_DISMISSAL), "match", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    v_reported = crate::memory::facts::_reported_clause(&[v_clean.clone()])?;
    if (rt::truthy(&v_reported) && rt::truthy(&crate::memory::facts::extract(&[v_reported.clone(), V::Bool(false)])?)) {
        v_clean = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&v_reported)?], &[])?;
        v_text = v_clean.clone();
    }
    v_understood = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 94 /* understood */))? } else { V::None };
    if (rt::isa(&v_understood, &[B::dict]) && rt::truthy(&rt::get(&v_understood, rt::k(K + 129 /* suggestion */))?)) {
        return Ok(V::None);
    }
    if (rt::isa(&v_understood, &[B::dict]) && rt::truthy(&rt::get(&v_understood, rt::k(K + 130 /* errand */))?)) {
        return Ok(V::None);
    }
    v_read = self::_repaired(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&rt::method(&rt::g(n::G_GREETING), "search", &[v_clean.clone()], &[])?) {
        v_rest = self::_after_the_hello(&[v_clean.clone()])?;
        if (!rt::truthy(&v_rest) || !rt::truthy(&crate::memory::facts::about_themselves(&[v_rest.clone()])?)) {
            return Ok(V::None);
        }
        let q178 = v_rest.clone();
        v_clean = q178.clone();
        v_text = q178.clone();
        v_read = self::_repaired(&[v_clean.clone(), v_memory.clone()])?;
    } else {
        if (rt::truthy(&rt::method(&rt::g(n::G_MEET_GREET), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_SELF_INTRO), "search", &[v_clean.clone()], &[])?)) {
            return Ok(V::None);
        }
    }
    v_had = self::the_job_they_had(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_had) {
        return Ok(v_had.clone());
    }
    v_alone = self::a_person_named_alone(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_alone) {
        return Ok(v_alone.clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_WANTS_ANSWER), "search", &[v_read.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(crate::memory::facts::n::G_RELATION_WHOS_AGE), "search", &[v_read.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_a_result_is_on_the_table(&[v_clean.clone()])?) {
        return Ok(V::None);
    }
    v_limit = self::_a_limit_on_the_plan(&[v_read.clone(), v_memory.clone()])?;
    if rt::truthy(&v_limit) {
        return Ok(v_limit.clone());
    }
    v_second = self::a_second_person(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_second) {
        return Ok(v_second.clone());
    }
    v_corrected = self::value_put_right(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_corrected) {
        return Ok(v_corrected.clone());
    }
    v_aged = self::the_old_one_aged(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_aged) {
        return Ok(v_aged.clone());
    }
    if !rt::truthy(&self::_statement(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    v_given = self::pet_given_away(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_given) {
        return Ok(v_given.clone());
    }
    if !rt::is_none(&crate::compose::trouble::reads_as_trouble(&[v_read.clone(), V::None, rt::default(crate::compose::trouble::n::G_reads_as_trouble, 2)])?) {
        return Ok(V::None);
    }
    v_limit = self::a_limit_reply(&[v_text.clone(), v_memory.clone()])?;
    if !rt::is_none(&v_limit) {
        return Ok(v_limit.clone());
    }
    if rt::truthy(&self::_no_subject(&[v_clean.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&crate::compose::badnews::reads_as_bad_news(&[rt::lower(&v_read)?])?) || rt::truthy(&self::_a_loss(&[v_text.clone(), v_memory.clone(), v_read.clone()])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_bad_news_just_before(&[v_read.clone(), v_memory.clone()])?) {
        return Ok(crate::compose::pick(&[rt::g(n::G_THE_STORY_GOES_ON), v_memory.clone(), v_read.clone()])?);
    }
    if rt::truthy(&crate::compose::badnews::reads_like_a_symptom(&[rt::lower(&v_read)?])?) {
        return Ok(V::None);
    }
    if rt::truthy(&crate::compose::goodnews::reads_as_good_news(&[rt::lower(&v_read)?])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&crate::compose::goodnews::reads_as_settled(&[rt::lower(&v_clean)?])?) && rt::truthy(&crate::compose::goodnews::worry_on_the_table(&[v_memory.clone(), V::Int(4)])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_DEATH_WORDS), "search", &[v_read.clone()], &[])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_WOULD_HAVE_BEEN), "search", &[v_read.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_BODY), "search", &[v_read.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_BLEED), "search", &[v_read.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_FEELING), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_said_to_the_bot(&[v_clean.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_a_bare_state(&[rt::lower(&v_clean)?])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_GOOD_MOOD), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&self::has_news(&[v_clean.clone()])?)) {
        return Ok(V::None);
    }
    v_alone = self::nobody_around(&[rt::lower(&v_clean)?, v_memory.clone()])?;
    if rt::truthy(&v_alone) {
        return Ok(crate::compose::pick(&[v_alone.clone(), v_memory.clone(), v_clean.clone()])?);
    }
    v_deadline = self::_a_deadline(&[v_clean.clone(), v_read.clone(), v_memory.clone()])?;
    if rt::truthy(&v_deadline) {
        return Ok(v_deadline.clone());
    }
    v_clock = self::_a_clock_time(&[v_clean.clone(), v_read.clone(), v_memory.clone()])?;
    if rt::truthy(&v_clock) {
        return Ok(v_clock.clone());
    }
    if rt::truthy(&self::_after_a_feeling(&[v_clean.clone(), v_memory.clone()])?) {
        v_thing = self::_echo(&[v_clean.clone(), V::None])?;
        if rt::truthy(&v_thing) {
            return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_EXPLAIN_TAIL), v_memory.clone(), v_clean.clone()])?, "format", &[], &[("thing", v_thing.clone()), ("Thing", rt::add(&rt::method(&rt::slice(&v_thing, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_thing, &V::Int(1), &V::None, &V::None)?)?)])?);
        }
    }
    v_lasting = self::_the_length(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_lasting) {
        return Ok(v_lasting.clone());
    }
    v_hours = self::_the_hours(&[v_clean.clone(), v_read.clone(), v_memory.clone()])?;
    if rt::truthy(&v_hours) {
        return Ok(v_hours.clone());
    }
    v_chat = self::_offers_a_chat(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_chat) {
        return Ok(v_chat.clone());
    }
    v_job = self::_a_job_to_do(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_job) {
        return Ok(v_job.clone());
    }
    v_found = self::_learned(&[v_text.clone(), v_memory.clone()])?;
    if (rt::truthy(&v_found) && rt::truthy(&self::_only_a_wish(&[v_found.clone()])?)) {
        v_wanted = rt::add(rt::k(K + 126 /* a  */), &self::_the_wished_animal(&[v_found.clone(), v_clean.clone()])?)?;
        return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_WISH_FOR_AN_ANIMAL), v_memory.clone(), v_clean.clone()])?, "format", &[], &[("Thing", rt::add(&rt::method(&rt::slice(&v_wanted, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_wanted, &V::Int(1), &V::None, &V::None)?)?), ("thing", v_wanted.clone())])?);
    }
    if rt::truthy(&v_found) {
        v_nobody = self::_who_the_figure_is(&[v_found.clone(), v_memory.clone(), rt::lower(&v_clean)?])?;
        if rt::truthy(&v_nobody) {
            return Ok(v_nobody.clone());
        }
    }
    if (rt::truthy(&v_found) && rt::le(&rt::b(B::set, &[v_found.clone()], &[])?, &rt::const_set(rt::k(K + 131), false))? && !rt::truthy(&self::_only_the_figure(&[v_clean.clone()])?)) {
        return Ok(V::None);
    }
    v_animal_wanted = self::_an_animal_wanted(&[v_clean.clone()])?;
    if (rt::truthy(&v_animal_wanted) && !rt::truthy(&self::_on_record(&[v_animal_wanted.clone(), v_memory.clone()])?)) {
        return Ok(self::_what_a_wanted_animal_needs(&[v_animal_wanted.clone(), v_clean.clone(), v_memory.clone()])?);
    }
    v_coming = if rt::truthy(&v_found) { self::_the_animal_coming(&[v_found.clone()])? } else { rt::k(K + 1 /*  */).clone() };
    if rt::truthy(&v_coming) {
        return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_ANIMAL_COMING), v_memory.clone(), v_coming.clone()])?, "format", &[], &[("animal", v_coming.clone())])?);
    }
    v_planned = self::_an_animal_only_planned(&[v_found.clone(), v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_planned) {
        v_said = if rt::contains(rt::k(K + 132), &rt::index(&rt::split(&v_planned)?, &V::Int(0))?)? { v_planned.clone() } else { if rt::contains(rt::k(K + 124 /* aeiou */), &rt::slice(&v_planned, &V::None, &V::Int(1), &V::None)?)? { rt::add(rt::k(K + 125 /* an  */), &v_planned)? } else { rt::add(rt::k(K + 126 /* a  */), &v_planned)? } };
        return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_A_BREED_BEING_CHOSEN), v_memory.clone(), v_clean.clone()])?, "format", &[], &[("animal", v_said.clone()), ("Animal", rt::add(&rt::method(&rt::slice(&v_said, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?)])?);
    }
    if (rt::truthy(&v_found) && (rt::truthy(&self::_an_animal_taken_back(&[v_found.clone()])?) || rt::truthy(&self::_an_animal_turned_down(&[v_found.clone(), v_memory.clone()])?))) {
        v_animal = self::_the_taken_back_animal(&[v_found.clone()])?;
        if (rt::truthy(&v_animal) && !rt::truthy(&self::_on_record(&[v_animal.clone(), v_memory.clone()])?)) {
            if rt::truthy(&self::_an_animal_they_had_once(&[v_clean.clone()])?) {
                return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_ANIMAL_HAD_ONCE), v_memory.clone(), v_animal.clone()])?, "format", &[], &[("animal", v_animal.clone()), ("Animal", rt::add(&rt::method(&rt::slice(&v_animal, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_animal, &V::Int(1), &V::None, &V::None)?)?)])?);
            }
            return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_ANIMAL_TAKEN_BACK), v_memory.clone(), v_animal.clone()])?, "format", &[], &[("animal", v_animal.clone()), ("Animal", rt::add(&rt::method(&rt::slice(&v_animal, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_animal, &V::Int(1), &V::None, &V::None)?)?)])?);
        }
        return Ok(V::None);
    }
    v_remark = self::_a_remark_on_what_was_said(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_remark) {
        let _ = self::_a_hand_back(&[v_remark.clone(), v_memory.clone()])?;
        return Ok(v_remark.clone());
    }
    v_another = self::_another_of_what_we_said(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_another) {
        return Ok(v_another.clone());
    }
    v_more = self::_adds_one_more_allergen(&[v_text.clone(), v_memory.clone()])?;
    if (!rt::truthy(&v_more) && rt::truthy(&rt::get(&rt::method(&{ let o180 = v_memory.clone(); if rt::truthy(&o180) { o180 } else { V::dict(rt::Dict::default()) } }, "get", &[rt::k(K + 94 /* understood */).clone(), V::dict(rt::Dict::default())], &[])?, rt::k(K + 133 /* routine */))?)) {
        v_habit = self::_plain(&[v_clean.clone(), v_memory.clone()])?;
        if rt::truthy(&v_habit) {
            return Ok(v_habit.clone());
        }
    }
    v_said = V::None;
    if (!rt::truthy(&v_found) || (!rt::truthy(&v_more) && !rt::truthy(&self::_tells_it(&[v_clean.clone(), v_found.clone()])?))) {
        v_said = self::_a_thing_they_have(&[v_clean.clone(), v_memory.clone()])?;
    }
    if rt::truthy(&v_said) {
        return Ok({ let o182 = self::_the_opening_instead(&[v_said.clone(), v_clean.clone(), v_memory.clone()])?; if rt::truthy(&o182) { o182 } else { v_said.clone() } });
    }
    if (!rt::truthy(&v_found) || (!rt::truthy(&v_more) && !rt::truthy(&self::_tells_it(&[v_clean.clone(), v_found.clone()])?))) {
        v_plain = self::_plain(&[v_clean.clone(), v_memory.clone()])?;
        return Ok({ let o183 = self::_the_opening_instead(&[v_plain.clone(), v_clean.clone(), v_memory.clone()])?; if rt::truthy(&o183) { o183 } else { v_plain.clone() } });
    }
    v_pets = if rt::isa(&v_found, &[B::dict]) { rt::get(&v_found, rt::k(K + 110 /* pets */))? } else { V::None };
    v_ill = { let o184 = V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_A_CHILD_IN_THE_LINE), "search", &[v_clean.clone()], &[])?)); if !rt::truthy(&o184) { o184 } else { crate::compose::badnews::reads_for_a_pet(&[rt::lower(&v_clean)?])? } };
    if (rt::truthy(&v_pets) && !rt::truthy(&v_more) && rt::eq(&rt::b(B::set, &[v_found.clone()], &[])?, &rt::const_set(rt::k(K + 134), false)) && !rt::truthy(&rt::method(&rt::g(n::G_AS_WELL), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_CHILD_IN_THE_LINE), "search", &[v_clean.clone()], &[])?) && rt::truthy(&v_ill)) {
        return Ok(V::None);
    }
    if (rt::truthy(&v_pets) && !rt::truthy(&v_more) && rt::eq(&rt::b(B::set, &[v_found.clone()], &[])?, &rt::const_set(rt::k(K + 134), false)) && !rt::truthy(&rt::method(&rt::g(n::G_AS_WELL), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_CHILD_IN_THE_LINE), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&self::_nothing_added_but_the_pet(&[v_clean.clone(), v_pets.clone()])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&v_pets) && !rt::truthy(&v_more) && rt::eq(&rt::b(B::set, &[v_found.clone()], &[])?, &rt::const_set(rt::k(K + 134), false)) && !rt::truthy(&rt::method(&rt::g(n::G_AS_WELL), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_CHILD_IN_THE_LINE), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&self::_a_pet_that_is_all_right(&[v_clean.clone(), v_pets.clone()])?)) {
        let w185 = self::_the_pets_said(&[v_pets.clone(), v_clean.clone()])?;
        let u185 = rt::unpack(&w185, 2)?;
        v_said = u185[0].clone();
        v_many = u185[1].clone();
        if rt::truthy(&v_said) {
            if rt::truthy(&self::_the_pets_are_coming(&[v_pets.clone(), v_memory.clone()])?) {
                v_pool = if rt::truthy(&v_many) { rt::g(n::G_PET_TAIL_COMING_MANY) } else { rt::g(n::G_PET_TAIL_COMING) };
            } else {
                v_pool = if rt::truthy(&v_many) { rt::g(n::G_PET_TAIL_MANY) } else { rt::g(n::G_PET_TAIL_ONE) };
            }
            return Ok(rt::method(&crate::compose::pick(&[v_pool.clone(), v_memory.clone(), v_clean.clone()])?, "format", &[], &[("thing", v_said.clone()), ("Thing", rt::add(&rt::method(&rt::slice(&v_said, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?)])?);
        }
    }
    v_kids = self::_children_with_ages(&[v_text.clone()])?;
    if rt::truthy(&v_kids) {
        v_thing = self::_children_said(&[v_kids.clone()])?;
    } else {
        if (rt::truthy(&v_more) && rt::eq(&rt::b(B::list, &[{ let o186 = rt::get(&v_found, rt::k(K + 135 /* allergies */))?; if rt::truthy(&o186) { o186 } else { V::list(vec![]) } }], &[])?, &v_more)) {
            v_thing = rt::add(&rt::add(rt::k(K + 136 /* you're allergic to  */), &rt::method(rt::k(K + 32 /*  and  */), "join", &[v_more.clone()], &[])?)?, rt::k(K + 137 /*  too */))?;
        } else {
            v_thing = self::_echo(&[v_clean.clone(), v_memory.clone()])?;
        }
    }
    if !rt::truthy(&v_thing) {
        return Ok(V::None);
    }
    v_plan = self::_plan_tails(&[v_found.clone(), v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_plan) {
        return Ok(rt::call(&rt::g(n::G__pick_ending), &[v_plan.clone(), v_memory.clone()], &[("thing", v_thing.clone()), ("Thing", rt::add(&rt::method(&rt::slice(&v_thing, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_thing, &V::Int(1), &V::None, &V::None)?)?), ("food", rt::method(&rt::g(n::G_CONDITION_FOOD), "get", &[rt::lower(&rt::str(&{ let o187 = rt::get(&v_found, rt::k(K + 138 /* condition */))?; if rt::truthy(&o187) { o187 } else { rt::k(K + 1 /*  */).clone() } }))?, rt::k(K + 139 /* that */).clone()], &[])?)])?);
    }
    v_frames = self::_frames(&[v_found.clone(), self::_heavy(&[v_memory.clone()])?, v_clean.clone(), v_memory.clone()])?;
    if rt::is(&v_frames, &rt::g(n::G_FRAMES)) {
        v_opened = crate::memory::opening::the_opening(&[v_thing.clone(), v_clean.clone(), v_memory.clone()])?;
        if rt::truthy(&v_opened) {
            return Ok(v_opened.clone());
        }
    }
    return Ok(rt::call(&rt::g(n::G__pick_ending), &[v_frames.clone(), v_memory.clone()], &[("thing", v_thing.clone()), ("Thing", rt::add(&rt::method(&rt::slice(&v_thing, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_thing, &V::Int(1), &V::None, &V::None)?)?), ("food", rt::method(&rt::g(n::G_CONDITION_FOOD), "get", &[rt::lower(&rt::str(&{ let o188 = rt::get(&v_found, rt::k(K + 138 /* condition */))?; if rt::truthy(&o188) { o188 } else { rt::k(K + 1 /*  */).clone() } }))?, rt::k(K + 139 /* that */).clone()], &[])?)])?);
}
static SIG_reply: rt::Sig = rt::Sig { name: "reply", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The question about the fact, where a receipt of the line is all the reply would be.
///
/// On the first line of a chat a receipt is the filing cabinet: nothing comes back about the
/// two jobs or the six-year-old. bot/memory/opening.py asks the question a friend asks about
/// the fact instead, and stands aside for every line that is not that shape.
pub fn _the_opening_instead(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_clean = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_thing = V::Undef;
    if (!rt::truthy(&v_said) || !rt::truthy(&self::reads_as_a_receipt(&[v_said.clone()])?)) {
        return Ok(V::None);
    }
    v_thing = self::_echo(&[v_clean.clone(), v_memory.clone()])?;
    if !rt::truthy(&v_thing) {
        return Ok(V::None);
    }
    return Ok(crate::memory::opening::the_opening(&[v_thing.clone(), v_clean.clone(), v_memory.clone()])?);
}
static SIG__the_opening_instead: rt::Sig = rt::Sig { name: "_the_opening_instead", params: &["said", "clean", "memory"], positional: 3, vararg: false, kwarg: false };

/// Note a reply that answered a remark, so the turn after it can tell it from a new subject.
///
/// The echo it replaces ("Got it - it takes forever.") was skipped by
/// `bot/memory/topics.py::said_again` as an acknowledgement that says nothing of its own, which
/// is how a follow-up two turns later still reached the answer above it. A remark is the same
/// thing said properly - the subject stays where it was - so it keeps that behaviour without
/// having to look like an acknowledgement. Only the reply's own words are kept, so a turn that
/// gave something else is never mistaken for one.
pub fn _a_hand_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_kept = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::b(B::re_findall, &[rt::k(K + 140 /* [a-z0-9']+ */).clone(), rt::method(&rt::lower(&rt::str(&{ let o189 = v_reply.clone(); if rt::truthy(&o189) { o189 } else { rt::k(K + 1 /*  */).clone() } }))?, "replace", &[rt::k(K + 141 /* ’ */).clone(), rt::k(K + 142 /* ' */).clone()], &[])?], &[])?], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    v_kept = rt::get(&v_memory, rt::k(K + 143 /* hand_backs */))?;
    if !rt::isa(&v_kept, &[B::list]) {
        v_kept = V::list(vec![]);
        let w190 = v_kept.clone();
        rt::set_index(&v_memory, rt::k(K + 143 /* hand_backs */), w190)?;
    }
    let _ = rt::method(&v_kept, "append", &[v_said.clone()], &[])?;
    rt::set_slice(&v_kept, &V::None, &V::Int(-4), &V::tuple(vec![]))?;
    Ok(V::None)
}
static SIG__a_hand_back: rt::Sig = rt::Sig { name: "_a_hand_back", params: &["reply", "memory"], positional: 2, vararg: false, kwarg: false };

/// The reply to a one-line remark about the turn before, or None when the line is not one.
///
/// Only a short line that points back with a pronoun or a "the" and states one of the kinds
/// above, and only after someone has said something for it to be about.
pub fn _a_remark_on_what_was_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_body = V::Undef;
    let mut v_topic_text = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_options = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_turns = rt::get(&v_memory, rt::k(K + 11 /* turns */))?;
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(V::None);
    }
    v_body = rt::strip(&v_clean)?;
    if rt::gt(&V::int(rt::len(&rt::split(&v_body)?)?), &V::Int(9))? {
        return Ok(V::None);
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G_REMARK_BACK), "match", &[v_body.clone()], &[])?) || rt::contains(&v_body, rt::k(K + 39 /* ? */))?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_REMARK_TWO_SIDED), "search", &[v_body.clone()], &[])?) {
        return Ok(V::None);
    }
    v_topic_text = if rt::isa(&rt::get(&v_memory, rt::k(K + 144 /* topic */))?, &[B::dict]) { rt::str(&{ let o191 = rt::get(&{ let o193 = rt::get(&v_memory, rt::k(K + 144 /* topic */))?; if rt::truthy(&o193) { o193 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 119 /* text */))?; if rt::truthy(&o191) { o191 } else { rt::k(K + 1 /*  */).clone() } }) } else { rt::k(K + 1 /*  */).clone() };
    'l195: for x194 in rt::iter(&rt::g(n::G_REMARK_KINDS))? {
        let w196 = x194;
        let u196 = rt::unpack(&w196, 2)?;
        v_pattern = u196[0].clone();
        v_kind = u196[1].clone();
        if !rt::truthy(&rt::method(&v_pattern, "search", &[v_body.clone()], &[])?) {
            continue 'l195;
        }
        if (rt::eq_str(&v_kind, "gone") && !rt::truthy(&rt::method(&rt::g(n::G_GROWING), "search", &[rt::add(&rt::add(&v_body, rt::k(K + 0 /*   */))?, &v_topic_text)?], &[])?)) {
            continue 'l195;
        }
        if (rt::eq_str(&v_kind, "expense") && !rt::truthy(&rt::method(&rt::g(n::G_REMARK_JUDGES_THE_PRICE), "search", &[v_body.clone()], &[])?)) {
            if !rt::truthy(&rt::method(&rt::g(n::G_REMARK_FIGURE), "search", &[v_body.clone()], &[])?) {
                continue 'l195;
            }
            return Ok(crate::compose::pick(&[rt::g(n::G_REMARK_FIGURE_REPLIES), v_memory.clone(), v_body.clone()])?);
        }
        v_options = rt::index(&rt::g(n::G_REMARK_REPLIES), &v_kind)?;
        if (rt::eq_str(&v_kind, "expense") && rt::truthy(&self::_a_price_still_to_come(&[v_body.clone(), v_topic_text.clone()])?)) {
            v_options = rt::g(n::G_REMARK_PRICE_AHEAD);
        }
        if rt::truthy(&self::_asked_last(&[v_memory.clone()])?) {
            v_options = { let o197 = V::tuple({ let mut l198: Vec<V> = Vec::new();
            for x199 in rt::iter(&v_options)? {
            let v_one = x199;
            if !!rt::truthy(&rt::method(&v_one, "endswith", &[rt::k(K + 39 /* ? */).clone()], &[])?) { continue; }
            l198.push(v_one.clone());
            }
l198 }); if rt::truthy(&o197) { o197 } else { v_options.clone() } };
        }
        return Ok(crate::compose::pick(&[v_options.clone(), v_memory.clone(), v_body.clone()])?);
    }
    return Ok(V::None);
}
static SIG__a_remark_on_what_was_said: rt::Sig = rt::Sig { name: "_a_remark_on_what_was_said", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether an expense remark is about a price nobody has paid yet.
///
/// "it cost a fortune" and "the flights are expensive" are the same kind of remark and want
/// different endings: the first is money already spent, which is why the question that follows
/// is whether it was worth it, and the second is a bill still to come, where that question asks
/// about a thing that has not happened. The plan on the table decides it - a line in the past
/// ("redid", "cost me", "last year") is behind them, and a plan still to happen ("going to",
/// "in august", "next month") is not - and with nothing to say either way it counts as still to
/// come, because asking someone whether an unbooked trip was worth it reads as the bot not
/// having listened.
pub fn _a_price_still_to_come(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_body = a[0].clone();
    let mut v_topic_text = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::join(rt::k(K + 0 /*   */), { let mut l200: Vec<V> = Vec::new();
    for x201 in rt::iter(&V::tuple(vec![{ let o202 = v_body.clone(); if rt::truthy(&o202) { o202 } else { rt::k(K + 1 /*  */).clone() } }, { let o203 = v_topic_text.clone(); if rt::truthy(&o203) { o203 } else { rt::k(K + 1 /*  */).clone() } }]))? {
    let v_part = x201;
    if !rt::truthy(&v_part) { continue; }
    l200.push(v_part.clone());
    }
l200 })?;
    if rt::truthy(&rt::method(&rt::g(n::G_REMARK_STILL_TO_COME), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_REMARK_ALREADY_PAID), "search", &[v_said.clone()], &[])?)));
}
static SIG__a_price_still_to_come: rt::Sig = rt::Sig { name: "_a_price_still_to_come", params: &["body", "topic_text"], positional: 2, vararg: false, kwarg: false };

/// Whether this line is a result the person is waiting on or has just heard.
///
/// Asked of bot/compose/fallback.py, which owns the two readings and the two replies, and
/// imported here rather than at the top of the file because that file imports this one.
pub fn _a_result_is_on_the_table(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let _ = rt::import_from(crate::compose::ID, "fallback")?;
    return Ok(crate::compose::fallback::reads_as_a_result_line(&[v_clean.clone()])?);
}
static SIG__a_result_is_on_the_table: rt::Sig = rt::Sig { name: "_a_result_is_on_the_table", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The words a frame adds after the thing said back: the part that repeats between turns.
pub fn _ending_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_frame = a[0].clone();
    let mut v_parts = V::Undef;
    v_parts = rt::method(&rt::g(n::G__HOLE), "split", &[v_frame.clone()], &[])?;
    return Ok(if rt::gt(&V::int(rt::len(&v_parts)?), &V::Int(1))? { rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::method(&rt::g(n::G__NOT_WORDS), "sub", &[rt::k(K + 0 /*   */).clone(), rt::lower(&rt::index(&v_parts, &V::Int(1))?)?], &[])?)?], &[])? } else { rt::k(K + 1 /*  */).clone() });
}
static SIG__ending_of: rt::Sig = rt::Sig { name: "_ending_of", params: &["frame"], positional: 1, vararg: false, kwarg: false };

/// One of the endings, never the one the reply before it ended with.
///
/// The store says a different thing back each turn - "Your son is 9", then "Your daughter is
/// 4" - so bot.compose.pick cannot see the repeat: the whole line differs and the ending is the
/// same twice running, which reads as a script even though the sentence does not. Facts follow
/// facts, so this is where it happens most: "my son is 9 / my daughter is 4" came back as two
/// "I'm sorry it's all coming at once" in a row.
pub fn _pick_ending(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_frames = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_fields = a[2].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_fresh = V::Undef;
    v_turns = { let o204 = rt::get(&v_memory, rt::k(K + 11 /* turns */))?; if rt::truthy(&o204) { o204 } else { V::list(vec![]) } };
    v_last = rt::k(K + 1 /*  */).clone();
    if (rt::truthy(&v_turns) && rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict])) {
        v_last = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::method(&rt::g(n::G__NOT_WORDS), "sub", &[rt::k(K + 0 /*   */).clone(), rt::lower(&rt::str(&{ let o205 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 41 /* bot */))?; if rt::truthy(&o205) { o205 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)?], &[])?;
    }
    v_fresh = V::list({ let mut l206: Vec<V> = Vec::new();
    for x207 in rt::iter(&v_frames)? {
    let v_frame = x207;
    if !!(rt::truthy(&self::_ending_of(&[v_frame.clone()])?) && rt::contains(&v_last, &self::_ending_of(&[v_frame.clone()])?)?) { continue; }
    l206.push(v_frame.clone());
    }
l206 });
    return Ok(rt::method(&crate::compose::pick(&[{ let o208 = v_fresh.clone(); if rt::truthy(&o208) { o208 } else { rt::b(B::list, &[v_frames.clone()], &[])? } }, v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, "format", &[], &{ let mut w209: Vec<(&'static str, V)> = Vec::new(); w209.extend(rt::keywords(&v_fields)?); w209 })?);
}
static SIG__pick_ending: rt::Sig = rt::Sig { name: "_pick_ending", params: &["frames", "memory"], positional: 2, vararg: false, kwarg: true };

/// Whether this line is the reason for a feeling they said on the turn before.
///
/// The reading of the line before is asked for again here rather than kept: memory["understood"]
/// is this turn's reading, the modules answer in any order, and a marker written by one module
/// would be lost with its copy when another one's reply is the one the user got. A feeling is
/// the engine's own reading (intent "feeling", negative), so "my boss said my reports are late"
/// is news and not one.
///
/// The line has to be a short statement about the person or the people in it: a fact about the
/// world ("my car is broken") keeps its ordinary echo, and a question has its own answer.
pub fn _after_a_feeling(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_index = V::Undef;
    let mut v_last = V::Undef;
    let mut v_said = V::Undef;
    let mut v_back = V::Undef;
    let mut v_read = V::Undef;
    let mut v_now = V::Undef;
    let mut v_words = V::Undef;
    let mut v_first = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G_AN_AGE_ALONE), "match", &[rt::strip(&rt::str(&{ let o210 = v_clean.clone(); if rt::truthy(&o210) { o210 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?) {
        return Ok(V::Bool(false));
    }
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_turns = rt::get(&v_memory, rt::k(K + 11 /* turns */))?;
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(V::Bool(false));
    }
    v_index = rt::sub(&V::int(rt::len(&v_turns)?), &V::Int(1))?;
    v_last = rt::index(&v_turns, &v_index)?;
    v_said = if rt::isa(&v_last, &[B::dict]) { rt::get(&v_last, rt::k(K + 8 /* user */))? } else { V::None };
    if (!rt::isa(&v_said, &[B::str]) || !rt::truthy(&rt::strip(&v_said)?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_NO_REASON), "match", &[rt::strip(&v_said)?], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_A_CLAUSE_OF_ITS_OWN), "search", &[rt::str(&{ let o211 = v_clean.clone(); if rt::truthy(&o211) { o211 } else { rt::k(K + 1 /*  */).clone() } })], &[])?)) {
        let z212 = V::Int(1);
        rt::isub(&mut v_index, &z212)?;
        if rt::lt(&v_index, &V::Int(0))? {
            return Ok(V::Bool(false));
        }
        v_back = rt::index(&v_turns, &v_index)?;
        v_said = if rt::isa(&v_back, &[B::dict]) { rt::get(&v_back, rt::k(K + 8 /* user */))? } else { V::None };
        if (!rt::isa(&v_said, &[B::str]) || !rt::truthy(&rt::strip(&v_said)?)) {
            return Ok(V::Bool(false));
        }
    }
    v_read = crate::understanding::understand(&[v_said.clone(), V::None])?;
    if rt::eq_str(&rt::get(&v_read, rt::k(K + 148 /* emotion */))?, "confused") {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_AN_AIM), "search", &[v_said.clone()], &[])?) {
        v_now = crate::understanding::understand(&[v_clean.clone(), V::None])?;
        if (!(rt::eq_str(&rt::get(&v_now, rt::k(K + 150 /* intent */))?, "feeling") && rt::lt(&{ let o213 = rt::get(&v_now, rt::k(K + 151 /* polarity */))?; if rt::truthy(&o213) { o213 } else { V::Int(0) } }, &V::Int(0))?) && !rt::truthy(&rt::method(&rt::g(n::G_A_FEELING_ABOUT_IT), "search", &[v_clean.clone()], &[])?)) {
            return Ok(V::Bool(false));
        }
    }
    if (!rt::eq_str(&rt::get(&v_read, rt::k(K + 150 /* intent */))?, "feeling") || rt::gt(&{ let o214 = rt::get(&v_read, rt::k(K + 151 /* polarity */))?; if rt::truthy(&o214) { o214 } else { V::Int(0) } }, &V::Int(0))?) {
        if !rt::truthy(&self::_a_heavy_reply_just_before(&[v_memory.clone(), v_index.clone()])?) {
            return Ok(V::Bool(false));
        }
    }
    v_words = rt::split(&v_clean)?;
    if (!rt::truthy(&v_words) || rt::gt(&V::int(rt::len(&v_words)?), &V::Int(12))?) {
        return Ok(V::Bool(false));
    }
    v_first = rt::method(&rt::lower(&rt::index(&v_words, &V::Int(0))?)?, "strip", &[rt::k(K + 152 /* ,;:! */).clone()], &[])?;
    if rt::contains(rt::k(K + 153), &v_first)? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::meets(&rt::g(n::G_PERSON_WORDS), &V::set({ let mut t215 = rt::Set::default();
    for x216 in rt::iter(&v_words)? {
    let v_word = x216;
    let y215 = rt::method(&rt::lower(&v_word)?, "strip", &[rt::k(K + 152 /* ,;:! */).clone()], &[])?;
    rt::set_put(&mut t215, y215)?;
    }
t215 }))?));
}
static SIG__after_a_feeling: rt::Sig = rt::Sig { name: "_after_a_feeling", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the reply they got on turn `index` was about something heavy they are carrying.
///
/// bot/modules/chat.py notes the pool it answered from when that pool is one of the heavy ones
/// (its HEAVY_FEELINGS), and the note survives only if that module's reply is the one the person
/// got. The engine's own reading is asked first and this is the second reading, because the
/// engine files some heavy lines as news: "i miss my mum" is read as news, and the line after it
/// ("she lives in spain") was answered "Got it - she lives in spain", which drops the missing.
pub fn _a_heavy_reply_just_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_index = a[1].clone();
    let mut v_note = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_note = rt::get(&v_memory, rt::k(K + 154 /* heavy_reply */))?;
    if !rt::isa(&v_note, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::eq(&rt::get(&v_note, rt::k(K + 155 /* turn */))?, &v_index)));
}
static SIG__a_heavy_reply_just_before: rt::Sig = rt::Sig { name: "_a_heavy_reply_just_before", params: &["memory", "index"], positional: 2, vararg: false, kwarg: false };

/// Whether the line carries on a hard story the last turn or two began.
///
/// The store files a fact and the echo hands it straight back, which is right for "my sister is
/// called Meg". It is wrong in the middle of a story: after "im thinking of leaving my husband",
/// "she took the kids to her mums" is the next line of it, not a detail to file, and "Noted:
/// she took the kids to her mums" answers a marriage breaking up with a receipt.
///
/// Both halves have to be true - bad news just before, and this line about someone else doing
/// something - because a neutral fact told in a hard week is still a fact: "my sister is called
/// Meg" after "my wife left me" is the one warm thing in the chat, and it must keep its echo.
/// "Bad news" is read two ways because a person says it two ways: a break-up or a diagnosis
/// (bot/compose/badnews.py) and a death (bot/compose/loss.py). "my nan died last week" then
/// "he took the car" is the same story going on, and the car line was answering it with
/// motorway advice.
/// The other half of this rule is already in _learned, for a detail rather than a fact; asking
/// it here covers the facts as well.
pub fn _bad_news_just_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G_THIRD_PERSON), "match", &[self::_strip_lead_in(&[v_clean.clone(), V::Bool(false)])?], &[])?) {
        return Ok(V::Bool(false));
    }
    'l219: for x217 in rt::iter(&rt::slice(&{ let o218 = rt::get(&v_memory, rt::k(K + 11 /* turns */))?; if rt::truthy(&o218) { o218 } else { V::list(vec![]) } }, &V::Int(-2), &V::None, &V::None)?)? {
        v_turn = x217;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l219;
        }
        v_said = rt::lower(&rt::str(&{ let o220 = rt::get(&v_turn, rt::k(K + 8 /* user */))?; if rt::truthy(&o220) { o220 } else { rt::k(K + 1 /*  */).clone() } }))?;
        if (rt::truthy(&crate::compose::badnews::reads_as_bad_news(&[v_said.clone()])?) || rt::truthy(&crate::compose::loss::reads_as_loss(&[v_said.clone(), V::None, V::Bool(false)])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__bad_news_just_before: rt::Sig = rt::Sig { name: "_bad_news_just_before", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether this line is the next line of a hard story the last turn or two began.
///
/// The public reading of `_bad_news_just_before`, for the arbiter: a line that opens on someone
/// else ("she took the kids to her mums", "she packed her things last night") is the story going
/// on, not a request and not a fact to file. A question is never that - "what do i do about the
/// kids" inside the same story is a real ask, and the modules that answer asks should have it.
pub fn carries_the_story_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    if (!rt::isa(&v_text, &[B::str]) || rt::contains(&v_text, rt::k(K + 39 /* ? */))?) {
        return Ok(V::Bool(false));
    }
    v_clean = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&v_text)?], &[])?;
    if !rt::truthy(&v_clean) {
        return Ok(V::Bool(false));
    }
    return Ok(self::_bad_news_just_before(&[v_clean.clone(), v_memory.clone()])?);
}
static SIG_carries_the_story_on: rt::Sig = rt::Sig { name: "carries_the_story_on", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The reply to a line giving the age of the thing they are replacing, or None.
///
/// "i need a new washing machine" then "the old one is 12 years old" was read as a child of
/// twelve and answered "One kid, twelve - noted.", and once that was put right the line fell
/// through to the composer's echo - "Got it - the old one is 12 years old." The age is what the
/// purchase is measured against, so the reply says what the number means for it.
///
/// Two things have to hold. The line has to be the thing in hand and its age, and nothing else:
/// a thing named for itself ("my boiler is 8 years old") is a question about that thing and has
/// an entry of its own. And the turn before has to be about getting or replacing one, because
/// an age on its own is not a purchase: "my car is 12 years old" after a line about the children
/// stays with whatever reads the car.
pub fn the_old_one_aged(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_found = V::Undef;
    let mut v_said_age = V::Undef;
    let mut v_age = V::Undef;
    let mut v_spoken = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    if !rt::isa(&v_clean, &[B::str]) {
        return Ok(V::None);
    }
    v_found = rt::method(&rt::g(n::G_THE_OLD_ONE), "match", &[v_clean.clone()], &[])?;
    if (!rt::truthy(&v_found) || rt::gt(&V::int(rt::len(&rt::split(&v_clean)?)?), &V::Int(9))?) {
        return Ok(V::None);
    }
    v_said_age = rt::lower(&rt::method(&v_found, "group", &[rt::k(K + 156 /* n */).clone()], &[])?)?;
    if rt::truthy(&rt::method(&v_said_age, "isdigit", &[], &[])?) {
        v_age = rt::b(B::int, &[v_said_age.clone()], &[])?;
    } else {
        v_spoken = rt::get(&rt::g(crate::memory::facts::n::G_WORD_NUMBERS), &v_said_age)?;
        if !rt::isa(&v_spoken, &[B::int]) {
            return Ok(V::None);
        }
        v_age = v_spoken.clone();
    }
    if !{ let c221_0 = V::Int(5); let c221_1 = v_age.clone(); rt::le(&c221_0, &c221_1)? && { let c221_2 = V::Int(40); rt::le(&c221_1, &c221_2)? } } {
        return Ok(V::None);
    }
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 11 /* turns */))? } else { V::None };
    v_said = V::list({ let mut l222: Vec<V> = Vec::new();
    for x223 in rt::iter(&{ let o224 = v_turns.clone(); if rt::truthy(&o224) { o224 } else { V::list(vec![]) } })? {
    let v_turn = x223;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l222.push(rt::str(&{ let o225 = rt::get(&v_turn, rt::k(K + 8 /* user */))?; if rt::truthy(&o225) { o225 } else { rt::k(K + 1 /*  */).clone() } }));
    }
l222 });
    if (!rt::truthy(&v_said) || !rt::truthy(&rt::method(&rt::g(n::G_REPLACING), "search", &[rt::index(&v_said, &V::Int(-1))?], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_FEELING), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_DEATH_WORDS), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_BLEED), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_OLD_ONE_TAIL), v_memory.clone(), v_clean.clone()])?, "format", &[], &[("n", v_age.clone())])?);
}
static SIG_the_old_one_aged: rt::Sig = rt::Sig { name: "the_old_one_aged", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// The reply to a line that says only how long the thing has been going, or None.
///
/// Said a turn after the bot answered that thing, this is the person telling the answer how
/// long it has had: "its been like that for a week" is not a detail to file and hand back, and
/// handing it back is what the fridge conversation came out as. The length belongs with the
/// answer, so this only reads the line when the last turn was an answer - a length said cold is
/// its own subject and keeps its own reply. A body that hurts, a loss and a feeling are somebody
/// else's turn even said this short.
pub fn _the_length(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_found = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_amount = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_when = V::Undef;
    let mut v_length = V::Undef;
    if !rt::truthy(&crate::memory::narrow::only_a_length(&[v_clean.clone()])?) {
        return Ok(V::None);
    }
    let _ = rt::import_from(crate::memory::ID, "tried")?;
    if !rt::truthy(&crate::memory::tried::after_an_answer(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&crate::compose::badnews::reads_like_a_symptom(&[rt::lower(&v_clean)?])?) || rt::truthy(&crate::compose::badnews::reads_as_bad_news(&[rt::lower(&v_clean)?])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_FEELING), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_DEATH_WORDS), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_found = rt::method(&rt::g(crate::memory::narrow::n::G_A_LENGTH), "search", &[v_clean.clone()], &[])?;
    v_lead = rt::lower(&rt::method(&v_found, "group", &[rt::k(K + 157 /* lead */).clone()], &[])?)?;
    v_amount = rt::method(&v_found, "group", &[rt::k(K + 158 /* amount */).clone()], &[])?;
    v_unit = rt::lower(&rt::method(&v_found, "group", &[rt::k(K + 159 /* unit */).clone()], &[])?)?;
    if rt::eq_str(&v_lead, "since") {
        v_when = if rt::contains(&rt::g(crate::memory::narrow::n::G_LENGTH_NAMED_DAYS), &v_unit)? { rt::add(&rt::method(&rt::index(&v_unit, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_unit, &V::Int(1), &V::None, &V::None)?)? } else { v_unit.clone() };
        return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_SINCE_TAIL), v_memory.clone(), v_clean.clone()])?, "format", &[], &[("when", v_when.clone())])?);
    }
    v_length = if rt::truthy(&v_amount) { rt::rem(rt::k(K + 161 /* %s %s */), &V::tuple(vec![v_amount.clone(), v_unit.clone()]))? } else { v_unit.clone() };
    if rt::contains(&rt::g(n::G_LENGTH_KEEPS), &v_lead)? {
        v_length = rt::rem(rt::k(K + 161 /* %s %s */), &V::tuple(vec![v_lead.clone(), v_length.clone()]))?;
    }
    return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_LENGTH_TAIL), v_memory.clone(), v_clean.clone()])?, "format", &[], &[("length", rt::add(&rt::method(&rt::index(&v_length, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_length, &V::Int(1), &V::None, &V::None)?)?)])?);
}
static SIG__the_length: rt::Sig = rt::Sig { name: "_the_length", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// The reply to a line about the hours they work, or None.
///
/// "i work nights" is a fact about their week, and the store filed it: "Noted: you work
/// nights." is a clerk with a form, not a friend. The reply is about the life those hours make
/// - the body clock, the week that moves, the day with no edges - and it is chosen by which of
/// those the line says, never by the words of a topic, so it cannot be pasted onto another
/// line. Only a line that is only that: a body that will not sleep, a job they are sick of, a
/// wage, a rota they want out of and any ask are all somebody else's turn, and a loss thread
/// keeps its own quiet.
pub fn _the_hours(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_read = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_turns = V::Undef;
    let mut v_recent = V::Undef;
    let mut v_last_ask = V::Undef;
    let mut v_family = V::Undef;
    let mut v_pool = V::Undef;
    if (rt::contains(&v_clean, rt::k(K + 39 /* ? */))? || rt::truthy(&rt::method(&rt::g(n::G_WANTS_ANSWER), "search", &[v_read.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_NOT_THE_HOURS), "search", &[v_read.clone()], &[])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_DEATH_WORDS), "search", &[v_read.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_FEELING), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_BLEED), "search", &[v_read.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&crate::compose::badnews::reads_like_a_symptom(&[rt::lower(&v_read)?])?) || rt::truthy(&crate::compose::badnews::reads_as_bad_news(&[rt::lower(&v_read)?])?)) {
        return Ok(V::None);
    }
    v_turns = V::list({ let mut l226: Vec<V> = Vec::new();
    for x227 in rt::iter(&{ let o228 = rt::get(&v_memory, rt::k(K + 11 /* turns */))?; if rt::truthy(&o228) { o228 } else { V::list(vec![]) } })? {
    let v_one = x227;
    if !rt::isa(&v_one, &[B::dict]) { continue; }
    l226.push(v_one.clone());
    }
l226 });
    v_recent = rt::join(rt::k(K + 0 /*   */), { let mut l229: Vec<V> = Vec::new();
    for x230 in rt::iter(&rt::slice(&v_turns, &V::Int(-3), &V::None, &V::None)?)? {
    let v_one = x230;
    l229.push(rt::str(&{ let o231 = rt::get(&v_one, rt::k(K + 8 /* user */))?; if rt::truthy(&o231) { o231 } else { rt::k(K + 1 /*  */).clone() } }));
    }
l229 })?;
    if (rt::truthy(&v_recent) && rt::truthy(&rt::method(&rt::g(n::G_DEATH_WORDS), "search", &[v_recent.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_last_ask = if rt::truthy(&v_turns) { rt::str(&{ let o232 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 8 /* user */))?; if rt::truthy(&o232) { o232 } else { rt::k(K + 1 /*  */).clone() } }) } else { rt::k(K + 1 /*  */).clone() };
    if (rt::truthy(&v_turns) && rt::eq_str(&rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 163 /* module */))?, "answers") && rt::truthy(&self::reads_as_an_ask(&[v_last_ask.clone()])?)) {
        return Ok(V::None);
    }
    let w233 = self::_hours_family(&[v_read.clone()])?;
    let u233 = rt::unpack(&w233, 2)?;
    v_family = u233[0].clone();
    v_pool = u233[1].clone();
    if rt::is_none(&v_pool) {
        return Ok(V::None);
    }
    let _ = crate::memory::hours::note(&[v_memory.clone(), v_family.clone()])?;
    return Ok(crate::compose::pick(&[v_pool.clone(), v_memory.clone(), v_clean.clone()])?);
}
static SIG__the_hours: rt::Sig = rt::Sig { name: "_the_hours", params: &["clean", "read", "memory"], positional: 3, vararg: false, kwarg: false };

/// The reply to a line that only says when the thing we just answered has to happen.
///
/// "its tomorrow" and "its in three weeks" are the person telling us the answer we just gave has
/// a clock on it. The answer is aimed at the clock rather than said again: a deadline a day off
/// is cut down to its first step, and one weeks off is spread out. Only after a real answer - a
/// line from the answers module long enough to be advice - because a deadline has nothing to
/// change when the turn before it was a hello or a hedge, and never in a loss thread, where the
/// clock is not the thing that matters.
pub fn _a_deadline(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_read = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_found = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_said = V::Undef;
    let mut v_recent = V::Undef;
    let mut v_when = V::Undef;
    let mut v_pools = V::Undef;
    let mut v_pool = V::Undef;
    v_found = rt::method(&rt::g(n::G_WHEN_DETAIL), "search", &[v_clean.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    if rt::gt(&V::int(rt::len(&rt::split(&v_clean)?)?), &V::Int(7))? {
        return Ok(V::None);
    }
    v_turns = V::list({ let mut l234: Vec<V> = Vec::new();
    for x235 in rt::iter(&{ let o236 = rt::get(&v_memory, rt::k(K + 11 /* turns */))?; if rt::truthy(&o236) { o236 } else { V::list(vec![]) } })? {
    let v_one = x235;
    if !rt::isa(&v_one, &[B::dict]) { continue; }
    l234.push(v_one.clone());
    }
l234 });
    if !rt::truthy(&v_turns) {
        return Ok(V::None);
    }
    v_last = rt::index(&v_turns, &V::Int(-1))?;
    v_said = rt::str(&{ let o237 = rt::get(&v_last, rt::k(K + 41 /* bot */))?; if rt::truthy(&o237) { o237 } else { rt::k(K + 1 /*  */).clone() } });
    if (!rt::eq_str(&rt::get(&v_last, rt::k(K + 163 /* module */))?, "answers") || rt::lt(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(18))?) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_tells_them_what_to_do(&[v_said.clone()])?) {
        return Ok(V::None);
    }
    v_recent = rt::add(&rt::add(&v_said, rt::k(K + 0 /*   */))?, &rt::join(rt::k(K + 0 /*   */), { let mut l238: Vec<V> = Vec::new();
    for x239 in rt::iter(&rt::slice(&v_turns, &V::Int(-3), &V::None, &V::None)?)? {
    let v_one = x239;
    l238.push(rt::str(&{ let o240 = rt::get(&v_one, rt::k(K + 8 /* user */))?; if rt::truthy(&o240) { o240 } else { rt::k(K + 1 /*  */).clone() } }));
    }
l238 })?)?;
    if (rt::truthy(&rt::method(&rt::g(n::G_DEATH_WORDS), "search", &[v_recent.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_BLEED), "search", &[v_recent.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_FEELING), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_when = rt::strip(&rt::method(&v_found, "group", &[rt::k(K + 120 /* when */).clone()], &[])?)?;
    v_pools = { let mut d241 = rt::Dict::default();
rt::dict_put(&mut d241, rt::k(K + 74 /* today */).clone(), rt::g(n::G_WHEN_TODAY_TAIL))?;
rt::dict_put(&mut d241, rt::k(K + 75 /* tomorrow */).clone(), rt::g(n::G_WHEN_TOMORROW_TAIL))?;
rt::dict_put(&mut d241, rt::k(K + 79 /* days */).clone(), rt::g(n::G_WHEN_DAYS_TAIL))?;
V::dict(d241) };
    v_pool = rt::method(&v_pools, "get", &[self::_shape_of(&[v_when.clone()])?, rt::g(n::G_WHEN_ROOMY_TAIL)], &[])?;
    return Ok(rt::method(&crate::compose::pick(&[v_pool.clone(), v_memory.clone(), v_clean.clone()])?, "format", &[], &[("when", v_when.clone()), ("When", rt::add(&rt::method(&rt::slice(&v_when, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_when, &V::Int(1), &V::None, &V::None)?)?)])?);
}
static SIG__a_deadline: rt::Sig = rt::Sig { name: "_a_deadline", params: &["clean", "read", "memory"], positional: 3, vararg: false, kwarg: false };

/// Which pool an hour on the day belongs to: "nerves" for an appointment, "flat" for a shift.
///
/// "i have a night shift tomorrow" / "its at 10pm" is an hour on the day too, and a night shift at
/// ten is spent asleep in the morning: the appointment pools, which all say what the morning is
/// for, say the opposite of that person's day. The flat pool says only that the day fits round
/// the hour, which is true of a shift, a class, a viewing and lunch with a sister.
pub fn _an_hour_on_the_day(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    if (!rt::isa(&v_text, &[B::str]) || !rt::truthy(&v_text)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_CLOCK_EVENT), "search", &[v_text.clone()], &[])?) {
        return Ok(rt::k(K + 164 /* nerves */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_CLOCK_FLAT), "search", &[v_text.clone()], &[])?) {
        return Ok(rt::k(K + 165 /* flat */).clone());
    }
    let _ = rt::import_from(crate::memory::ID, "when")?;
    return Ok(if rt::truthy(&rt::method(&rt::g(crate::memory::when::n::G_EVENT_WORD), "search", &[v_text.clone()], &[])?) { rt::k(K + 164 /* nerves */).clone() } else { V::None });
}
static SIG__an_hour_on_the_day: rt::Sig = rt::Sig { name: "_an_hour_on_the_day", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the figure is an hour at all: "40" is a quantity, and a clock stops at 24.
pub fn _the_figure_is_an_hour(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_when = a[0].clone();
    let mut v_head = V::Undef;
    v_head = rt::b(B::re_match, &[rt::k(K + 166 /* \\s*(\\d{1,2})(?!\\d) */).clone(), v_when.clone()], &[])?;
    if !rt::truthy(&v_head) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let c242_0 = V::Int(1); let c242_1 = rt::b(B::int, &[rt::method(&v_head, "group", &[V::Int(1)], &[])?], &[])?; rt::le(&c242_0, &c242_1)? && { let c242_2 = V::Int(24); rt::le(&c242_1, &c242_2)? } }));
}
static SIG__the_figure_is_an_hour: rt::Sig = rt::Sig { name: "_the_figure_is_an_hour", params: &["when"], positional: 1, vararg: false, kwarg: false };

/// The reply to a line that only gives the hour the thing we just answered is at, or None.
///
/// "its at 10" and "the interview is at 10" say when the answer above has to happen, and the
/// answer is aimed at the hour instead of being said back. Only after a real answer that tells
/// them what to do, and only when the conversation already names something that goes in a diary
/// (an interview, an appointment, a scan, a flight): the same words after advice about the roses
/// ("its at 10") are not an appointment, and the store has nothing to build a morning around.
pub fn _a_clock_time(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_read = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_found = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_said = V::Undef;
    let mut v_module = V::Undef;
    let mut v_theirs = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_recent = V::Undef;
    let mut v_when = V::Undef;
    let mut v_named = V::Undef;
    let mut v_at = V::Undef;
    let mut v_pool = V::Undef;
    if rt::gt(&V::int(rt::len(&rt::split(&v_clean)?)?), &V::Int(8))? {
        return Ok(V::None);
    }
    v_found = { let o243 = rt::method(&rt::g(n::G_CLOCK_DETAIL), "search", &[v_clean.clone()], &[])?; if rt::truthy(&o243) { o243 } else { rt::method(&rt::g(n::G_CLOCK_AT), "search", &[v_clean.clone()], &[])? } };
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    let _ = rt::import_from(crate::memory::ID, "when")?;
    v_turns = V::list({ let mut l244: Vec<V> = Vec::new();
    for x245 in rt::iter(&{ let o246 = rt::get(&v_memory, rt::k(K + 11 /* turns */))?; if rt::truthy(&o246) { o246 } else { V::list(vec![]) } })? {
    let v_one = x245;
    if !rt::isa(&v_one, &[B::dict]) { continue; }
    l244.push(v_one.clone());
    }
l244 });
    if !rt::truthy(&v_turns) {
        return Ok(V::None);
    }
    v_last = rt::index(&v_turns, &V::Int(-1))?;
    v_said = rt::str(&{ let o247 = rt::get(&v_last, rt::k(K + 41 /* bot */))?; if rt::truthy(&o247) { o247 } else { rt::k(K + 1 /*  */).clone() } });
    v_module = rt::get(&v_last, rt::k(K + 163 /* module */))?;
    v_theirs = rt::join(rt::k(K + 0 /*   */), { let mut l248: Vec<V> = Vec::new();
    for x249 in rt::iter(&rt::slice(&v_turns, &V::Int(-3), &V::None, &V::None)?)? {
    let v_one = x249;
    l248.push(rt::str(&{ let o250 = rt::get(&v_one, rt::k(K + 8 /* user */))?; if rt::truthy(&o250) { o250 } else { rt::k(K + 1 /*  */).clone() } }));
    }
l248 })?;
    if (rt::eq_str(&v_module, "greeting") && !rt::lt(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(5))?) {
        if !(rt::truthy(&self::_an_hour_on_the_day(&[v_said.clone()])?) || rt::truthy(&self::_an_hour_on_the_day(&[v_theirs.clone()])?)) {
            return Ok(V::None);
        }
    } else {
        if (!rt::contains(rt::k(K + 168), &v_module)? || rt::lt(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(5))?) {
            return Ok(V::None);
        }
    }
    v_kind = self::_an_hour_on_the_day(&[v_theirs.clone()])?;
    if !rt::truthy(&v_kind) {
        return Ok(V::None);
    }
    v_recent = rt::add(&rt::add(&v_said, rt::k(K + 0 /*   */))?, &v_theirs)?;
    if (rt::truthy(&rt::method(&rt::g(n::G_DEATH_WORDS), "search", &[v_theirs.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_BLEED), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_FEELING), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_when = rt::strip(&rt::method(&v_found, "group", &[rt::k(K + 120 /* when */).clone()], &[])?)?;
    if !rt::truthy(&self::_the_figure_is_an_hour(&[v_when.clone()])?) {
        return Ok(V::None);
    }
    v_named = rt::method(&rt::g(n::G_THE_NOUN_IS_AT), "search", &[v_clean.clone()], &[])?;
    if (rt::truthy(&v_named) && !rt::truthy(&rt::method(&rt::g(n::G_A_MARKED_HOUR), "search", &[v_when.clone()], &[])?) && !rt::truthy(&self::_an_hour_on_the_day(&[rt::method(&v_named, "group", &[rt::k(K + 169 /* noun */).clone()], &[])?])?)) {
        return Ok(V::None);
    }
    v_at = rt::add(rt::k(K + 170 /* At  */), &v_when)?;
    if rt::eq_str(&v_kind, "flat") {
        v_pool = rt::g(n::G_CLOCK_FLAT_TAIL);
    } else {
        v_pool = if rt::eq_str(&self::_clock_shape(&[v_when.clone()])?, "after") { rt::g(n::G_CLOCK_AFTER_TAIL) } else { rt::g(n::G_CLOCK_MORNING_TAIL) };
    }
    return Ok(rt::method(&crate::compose::pick(&[v_pool.clone(), v_memory.clone(), v_clean.clone()])?, "format", &[], &[("At", rt::add(&rt::method(&rt::slice(&v_at, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_at, &V::Int(1), &V::None, &V::None)?)?), ("When", rt::add(&rt::method(&rt::slice(&v_when, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_when, &V::Int(1), &V::None, &V::None)?)?), ("when", v_when.clone())])?);
}
static SIG__a_clock_time: rt::Sig = rt::Sig { name: "_a_clock_time", params: &["clean", "read", "memory"], positional: 3, vararg: false, kwarg: false };

/// Which kind of week the line names, and the pool that answers it.
///
/// Six shapes people put their hours in, and the reply has to be about the one they said: a
/// night shift has a body clock to it, an early start has a night before, working from home has
/// no edges at all.
pub fn _hours_family(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_read = a[0].clone();
    if rt::truthy(&rt::method(&rt::g(n::G_ON_NIGHTS), "search", &[v_read.clone()], &[])?) {
        return Ok(V::tuple(vec![rt::k(K + 171 /* nights */).clone(), rt::g(n::G_NIGHT_TAIL)]));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_SHIFT_LATE), "search", &[v_read.clone()], &[])?) {
        return Ok(V::tuple(vec![rt::k(K + 172 /* late */).clone(), rt::g(n::G_LATE_TAIL)]));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_SHIFT_EARLY), "search", &[v_read.clone()], &[])?) {
        return Ok(V::tuple(vec![rt::k(K + 173 /* early */).clone(), rt::g(n::G_EARLY_TAIL)]));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_EARLY_RISE), "search", &[v_read.clone()], &[])?) {
        return Ok(V::tuple(vec![rt::k(K + 173 /* early */).clone(), rt::g(n::G_EARLY_TAIL)]));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_LATE_FINISH), "search", &[v_read.clone()], &[])?) {
        return Ok(V::tuple(vec![rt::k(K + 172 /* late */).clone(), rt::g(n::G_LATE_TAIL)]));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_LONG_SHIFT), "search", &[v_read.clone()], &[])?) {
        return Ok(V::tuple(vec![rt::k(K + 174 /* long */).clone(), rt::g(n::G_LONG_TAIL)]));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_SHIFTS_ALL_OVER), "search", &[v_read.clone()], &[])?) {
        return Ok(V::tuple(vec![rt::k(K + 175 /* spread */).clone(), rt::g(n::G_SPREAD_TAIL)]));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_WORK_FROM_HOME), "search", &[v_read.clone()], &[])?) {
        return Ok(V::tuple(vec![rt::k(K + 176 /* home */).clone(), rt::g(n::G_HOME_TAIL)]));
    }
    return Ok(rt::k(K + 177).clone());
}
static SIG__hours_family: rt::Sig = rt::Sig { name: "_hours_family", params: &["read"], positional: 1, vararg: false, kwarg: false };

/// Whether the line says the animal is fine, rather than how it is ill.
///
/// Read after the animal word, so "my dog is fine" counts and "my dog is being sick" does not.
pub fn _a_pet_that_is_all_right(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_kept = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_pet = V::Undef;
    let mut v_word = V::Undef;
    let mut v_found = V::Undef;
    v_text = rt::str(&{ let o251 = v_clean.clone(); if rt::truthy(&o251) { o251 } else { rt::k(K + 1 /*  */).clone() } });
    'l254: for x252 in rt::iter(&{ let o253 = v_kept.clone(); if rt::truthy(&o253) { o253 } else { V::list(vec![]) } })? {
        v_pet = x252;
        if !rt::isa(&v_pet, &[B::dict]) {
            continue 'l254;
        }
        v_word = rt::lower(&rt::strip(&rt::str(&{ let o256 = rt::get(&v_pet, rt::k(K + 178 /* breed */))?; if rt::truthy(&o256) { o256 } else { { let o255 = rt::get(&v_pet, rt::k(K + 112 /* animal */))?; if rt::truthy(&o255) { o255 } else { rt::k(K + 1 /*  */).clone() } } } }))?)?;
        if !rt::truthy(&v_word) {
            continue 'l254;
        }
        v_found = rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 13 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 179 /* s?\\b */))?, v_text.clone(), V::Int(2)], &[])?;
        if (rt::truthy(&v_found) && rt::truthy(&rt::method(&rt::g(n::G_PET_ALL_RIGHT), "search", &[rt::slice(&v_text, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?], &[])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_pet_that_is_all_right: rt::Sig = rt::Sig { name: "_a_pet_that_is_all_right", params: &["clean", "kept"], positional: 2, vararg: false, kwarg: false };

/// Whether the words after the animal add nothing but its name, count, age or breed.
///
/// The animal word is the one the person used ("pug", not the store's "dog"), so a breed is
/// found in the line as they said it. A line that never repeats the animal ("we got one") keeps
/// the tail: the store reached an animal, and only the words beside it could say otherwise.
pub fn _nothing_added_but_the_pet(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_kept = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_pet = V::Undef;
    let mut v_word = V::Undef;
    let mut v_found = V::Undef;
    v_text = rt::str(&{ let o257 = v_clean.clone(); if rt::truthy(&o257) { o257 } else { rt::k(K + 1 /*  */).clone() } });
    'l260: for x258 in rt::iter(&{ let o259 = v_kept.clone(); if rt::truthy(&o259) { o259 } else { V::list(vec![]) } })? {
        v_pet = x258;
        if !rt::isa(&v_pet, &[B::dict]) {
            continue 'l260;
        }
        v_word = rt::lower(&rt::strip(&rt::str(&{ let o262 = rt::get(&v_pet, rt::k(K + 178 /* breed */))?; if rt::truthy(&o262) { o262 } else { { let o261 = rt::get(&v_pet, rt::k(K + 112 /* animal */))?; if rt::truthy(&o261) { o261 } else { rt::k(K + 1 /*  */).clone() } } } }))?)?;
        if !rt::truthy(&v_word) {
            continue 'l260;
        }
        v_found = rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 13 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 179 /* s?\\b */))?, v_text.clone(), V::Int(2)], &[])?;
        if !rt::truthy(&v_found) {
            continue 'l260;
        }
        if rt::truthy(&rt::method(&rt::g(n::G_PET_ALL_RIGHT), "search", &[rt::slice(&v_text, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?], &[])?) {
            continue 'l260;
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_INTRODUCED_BEFORE), "search", &[rt::slice(&v_text, &V::None, &rt::method(&v_found, "start", &[], &[])?, &V::None)?], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_A_NAME_AFTER), "match", &[rt::slice(&v_text, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?], &[])?)) {
            continue 'l260;
        }
        if !rt::truthy(&rt::method(&rt::g(n::G_PET_ADDED), "match", &[rt::slice(&v_text, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?], &[])?) {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(true));
}
static SIG__nothing_added_but_the_pet: rt::Sig = rt::Sig { name: "_nothing_added_but_the_pet", params: &["clean", "kept"], positional: 2, vararg: false, kwarg: false };

/// True when the line asks for an animal rather than turning one down or remembering one.
pub fn _a_wanted_animal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_low = V::Undef;
    v_low = rt::str(&{ let o263 = v_clean.clone(); if rt::truthy(&o263) { o263 } else { rt::k(K + 1 /*  */).clone() } });
    if rt::truthy(&rt::method(&rt::g(n::G_A_WANT_TURNED_DOWN), "search", &[v_low.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_WANTED_ANIMAL), "search", &[v_low.clone()], &[])?)));
}
static SIG__a_wanted_animal: rt::Sig = rt::Sig { name: "_a_wanted_animal", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The animal a line wants, or "".
///
/// Read from the line and not from the store, because the want is often the only thing the store
/// does not keep: "my son would like a rabbit" filed the son and dropped the rabbit.
pub fn _an_animal_wanted(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_match = V::Undef;
    v_low = rt::str(&{ let o264 = v_clean.clone(); if rt::truthy(&o264) { o264 } else { rt::k(K + 1 /*  */).clone() } });
    if !rt::truthy(&self::_a_wanted_animal(&[v_low.clone()])?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    'l266: for x265 in rt::iter(&rt::method(&rt::g(crate::memory::facts::n::G_PETS), "finditer", &[v_low.clone()], &[])?)? {
        v_match = x265;
        return Ok(rt::lower(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_PET_WORD), "search", &[v_low.clone()], &[])?) {
        return Ok(rt::k(K + 111 /* pet */).clone());
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__an_animal_wanted: rt::Sig = rt::Sig { name: "_an_animal_wanted", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the line is an animal the person used to have, not one they are asking for.
pub fn _an_animal_they_had_once(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_low = V::Undef;
    v_low = rt::str(&{ let o267 = v_clean.clone(); if rt::truthy(&o267) { o267 } else { rt::k(K + 1 /*  */).clone() } });
    if rt::truthy(&self::_a_wanted_animal(&[v_low.clone()])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_HAD_AN_ANIMAL), "search", &[v_low.clone()], &[])?)));
}
static SIG__an_animal_they_had_once: rt::Sig = rt::Sig { name: "_an_animal_they_had_once", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// What having one of these takes, from the knowledge base, or the want's next question.
///
/// The line already names the animal, so the entry it reaches is that animal's own. A want that
/// no entry answers - "the kids want a pet", a fish nobody has named - gets the shortest honest
/// thing a friend says, which is the next question, never the animal handed back.
pub fn _what_a_wanted_animal_needs(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_animal = a[0].clone();
    let mut v_clean = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_reading = V::Undef;
    let mut v_found = V::Undef;
    let mut v_reply = V::Undef;
    v_reading = V::dict(rt::Dict::default());
    let r269: Result<(), rt::Exc> = 't269: {
        let _ = rt::tr!('t269, rt::import_from(crate::knowledge::ID, "lookup"));
        v_reading = rt::tr!('t269, crate::understanding::understand(&[rt::tr!('t269, rt::add(rt::k(K + 180 /* what do i need for a  */), &v_animal)), V::None]));
        v_found = rt::tr!('t269, crate::knowledge::lookup::find(&[v_reading.clone(), V::None, V::None, V::Bool(false)]));
        Ok(())
    };
    if let Err(e269) = r269 {
        {
            v_found = V::None;
        }
    }
    if !rt::is_none(&v_found) {
        v_reply = rt::b(B::getattr_, &[v_found.clone(), rt::k(K + 181 /* reply */).clone(), V::None], &[])?;
        let r270: Result<(), rt::Exc> = 't270: {
            v_reply = if rt::truthy(&rt::tr!('t270, rt::b(B::callable, &[v_reply.clone()], &[]))) { rt::tr!('t270, rt::call(&v_reply.clone(), &[v_memory.clone(), v_reading.clone()], &[])) } else { v_reply.clone() };
            Ok(())
        };
        if let Err(e270) = r270 {
            {
                v_reply = rt::k(K + 1 /*  */).clone();
            }
        }
        if (rt::isa(&v_reply, &[B::str]) && rt::truthy(&rt::strip(&v_reply)?)) {
            return Ok(rt::strip(&v_reply)?);
        }
    }
    if rt::eq_str(&v_animal, "pet") {
        return Ok(crate::compose::pick(&[rt::g(n::G_A_PET_WANTED), v_memory.clone(), v_clean.clone()])?);
    }
    return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_A_WANTED_ANIMAL_TAIL), v_memory.clone(), v_clean.clone()])?, "format", &[], &[("animal", v_animal.clone()), ("Animal", rt::add(&rt::method(&rt::slice(&v_animal, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_animal, &V::Int(1), &V::None, &V::None)?)?)])?);
}
static SIG__what_a_wanted_animal_needs: rt::Sig = rt::Sig { name: "_what_a_wanted_animal_needs", params: &["animal", "clean", "memory"], positional: 3, vararg: false, kwarg: false };

/// Whether the animals this line names are ones the store already has on their way.
///
/// Read from the store and not the line: the line that says the animal is coming has its own
/// reply (`ANIMAL_COMING`), and this is for the lines after it, which name the animal again
/// without saying it is on its way. A puppy is a dog, so the kinds are compared rather than the
/// words.
pub fn _the_pets_are_coming(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_pets = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_coming = V::Undef;
    let mut v_pet = V::Undef;
    let mut v_kind = V::Undef;
    v_coming = rt::b(B::set, &[], &[])?;
    'l277: for x271 in rt::iter(&{ let o272 = rt::get(&{ let o274 = rt::get(&{ let o276 = v_memory.clone(); if rt::truthy(&o276) { o276 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* user */))?; if rt::truthy(&o274) { o274 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 110 /* pets */))?; if rt::truthy(&o272) { o272 } else { V::list(vec![]) } })? {
        v_pet = x271;
        if (rt::isa(&v_pet, &[B::dict]) && rt::truthy(&rt::get(&v_pet, rt::k(K + 182 /* coming */))?)) {
            v_kind = rt::method(&rt::g(crate::memory::facts::n::G_ANIMAL_KINDS), "get", &[rt::lower(&rt::strip(&rt::str(&{ let o278 = rt::get(&v_pet, rt::k(K + 112 /* animal */))?; if rt::truthy(&o278) { o278 } else { rt::k(K + 1 /*  */).clone() } }))?)?, rt::k(K + 1 /*  */).clone()], &[])?;
            if rt::truthy(&v_kind) {
                let _ = rt::method(&v_coming, "add", &[v_kind.clone()], &[])?;
            }
        }
    }
    if !rt::truthy(&v_coming) {
        return Ok(V::Bool(false));
    }
    'l281: for x279 in rt::iter(&{ let o280 = v_pets.clone(); if rt::truthy(&o280) { o280 } else { V::list(vec![]) } })? {
        v_pet = x279;
        if !rt::isa(&v_pet, &[B::dict]) {
            continue 'l281;
        }
        if (rt::truthy(&rt::get(&v_pet, rt::k(K + 33 /* name */))?) || rt::gt(&{ let o282 = rt::get(&v_pet, rt::k(K + 183 /* count */))?; if rt::truthy(&o282) { o282 } else { V::Int(0) } }, &V::Int(1))? || !rt::truthy(&rt::get(&v_pet, rt::k(K + 178 /* breed */))?)) {
            continue 'l281;
        }
        v_kind = rt::method(&rt::g(crate::memory::facts::n::G_ANIMAL_KINDS), "get", &[rt::lower(&rt::strip(&rt::str(&{ let o283 = rt::get(&v_pet, rt::k(K + 112 /* animal */))?; if rt::truthy(&o283) { o283 } else { rt::k(K + 1 /*  */).clone() } }))?)?, rt::k(K + 1 /*  */).clone()], &[])?;
        if rt::contains(&v_coming, &v_kind)? {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_pets_are_coming: rt::Sig = rt::Sig { name: "_the_pets_are_coming", params: &["pets", "memory"], positional: 2, vararg: false, kwarg: false };

/// The animal word of an animal the line says is on its way, or "".
pub fn _the_animal_coming(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_found = a[0].clone();
    let mut v_pet = V::Undef;
    let mut v_animal = V::Undef;
    'l288: for x284 in rt::iter(&{ let o285 = rt::get(&{ let o287 = v_found.clone(); if rt::truthy(&o287) { o287 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 110 /* pets */))?; if rt::truthy(&o285) { o285 } else { V::list(vec![]) } })? {
        v_pet = x284;
        if (rt::isa(&v_pet, &[B::dict]) && rt::truthy(&rt::get(&v_pet, rt::k(K + 182 /* coming */))?)) {
            v_animal = rt::lower(&rt::strip(&rt::str(&{ let o289 = rt::get(&v_pet, rt::k(K + 112 /* animal */))?; if rt::truthy(&o289) { o289 } else { rt::k(K + 1 /*  */).clone() } }))?)?;
            if rt::truthy(&v_animal) {
                return Ok(v_animal.clone());
            }
        }
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__the_animal_coming: rt::Sig = rt::Sig { name: "_the_animal_coming", params: &["found"], positional: 1, vararg: false, kwarg: false };

/// The animal word the take-back names, or "".
pub fn _the_taken_back_animal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_found = a[0].clone();
    let mut v_pet = V::Undef;
    let mut v_animal = V::Undef;
    'l294: for x290 in rt::iter(&{ let o291 = rt::get(&{ let o293 = v_found.clone(); if rt::truthy(&o293) { o293 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 110 /* pets */))?; if rt::truthy(&o291) { o291 } else { V::list(vec![]) } })? {
        v_pet = x290;
        if (rt::isa(&v_pet, &[B::dict]) && rt::truthy(&rt::get(&v_pet, rt::k(K + 184 /* not_theirs */))?)) {
            v_animal = rt::lower(&rt::strip(&rt::str(&{ let o295 = rt::get(&v_pet, rt::k(K + 112 /* animal */))?; if rt::truthy(&o295) { o295 } else { rt::k(K + 1 /*  */).clone() } }))?)?;
            if rt::truthy(&v_animal) {
                return Ok(v_animal.clone());
            }
        }
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__the_taken_back_animal: rt::Sig = rt::Sig { name: "_the_taken_back_animal", params: &["found"], positional: 1, vararg: false, kwarg: false };

/// True when the line is a "no" on an animal they do not have.
///
/// "i dont want a dog" files a dog that is not theirs and, beside it, a taste of "no" on the
/// dog, so the take-back reading saw a second fact in the line and declined. What answered the
/// refusal was the composer, holding the answer above: "Nothing there was a dog, so the answer
/// holds. A bed, two bowls, a crate or pen, a collar and lead..." - the whole dog kit handed
/// back to a person who has just said no to it. A taste of "no" on the same animal is the
/// refusal said in the store's own words, not another thing in the line, and an animal they do
/// have keeps the store's own line.
pub fn _an_animal_turned_down(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_found = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_pets = V::Undef;
    let mut v_animal = V::Undef;
    let mut v_named = V::Undef;
    let mut v_tastes = V::Undef;
    if !rt::isa(&v_found, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_pets = V::list({ let mut l296: Vec<V> = Vec::new();
    for x297 in rt::iter(&{ let o298 = rt::get(&v_found, rt::k(K + 110 /* pets */))?; if rt::truthy(&o298) { o298 } else { V::list(vec![]) } })? {
    let v_pet = x297;
    if !rt::isa(&v_pet, &[B::dict]) { continue; }
    l296.push(v_pet.clone());
    }
l296 });
    if (!rt::truthy(&v_pets) || !{ let mut r299 = true;
    'g299: for x300 in rt::iter(&v_pets)? {
    let v_pet = x300;
    if !rt::truthy(&rt::get(&v_pet, rt::k(K + 184 /* not_theirs */))?) { r299 = false; break 'g299; }
    }
r299 }) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::sub(&rt::b(B::set, &[v_found.clone()], &[])?, &rt::const_set(rt::k(K + 185), false))?) {
        return Ok(V::Bool(false));
    }
    v_animal = self::_the_taken_back_animal(&[v_found.clone()])?;
    if (!rt::truthy(&v_animal) || rt::truthy(&self::_on_record(&[v_animal.clone(), v_memory.clone()])?)) {
        return Ok(V::Bool(false));
    }
    v_named = V::set({ let mut t301 = rt::Set::default();
    for x302 in rt::iter(&v_pets)? {
    let v_pet = x302;
    for x303 in rt::iter(rt::k(K + 186))? {
    let v_field = x303;
    let y301 = rt::lower(&rt::strip(&rt::str(&{ let o304 = rt::get(&v_pet, &v_field)?; if rt::truthy(&o304) { o304 } else { rt::k(K + 1 /*  */).clone() } }))?)?;
    rt::set_put(&mut t301, y301)?;
    }
    }
t301 });
    let _ = rt::method(&v_named, "discard", &[rt::k(K + 1 /*  */).clone()], &[])?;
    v_tastes = V::list({ let mut l305: Vec<V> = Vec::new();
    for x306 in rt::iter(&{ let o307 = rt::get(&v_found, rt::k(K + 64 /* tastes */))?; if rt::truthy(&o307) { o307 } else { V::list(vec![]) } })? {
    let v_taste = x306;
    if !rt::isa(&v_taste, &[B::dict]) { continue; }
    l305.push(v_taste.clone());
    }
l305 });
    return Ok(V::Bool((rt::truthy(&v_tastes) && { let mut r311 = true;
    'g311: for x312 in rt::iter(&v_tastes)? {
    let v_taste = x312;
    if !rt::contains(&v_named, &rt::lower(&rt::strip(&rt::str(&{ let o313 = rt::get(&v_taste, rt::k(K + 60 /* thing */))?; if rt::truthy(&o313) { o313 } else { rt::k(K + 1 /*  */).clone() } }))?)?)? { r311 = false; break 'g311; }
    }
r311 })));
}
static SIG__an_animal_turned_down: rt::Sig = rt::Sig { name: "_an_animal_turned_down", params: &["found", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the store holds an animal of that kind as one of theirs.
pub fn _on_record(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_animal = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_user = V::Undef;
    let mut v_pets = V::Undef;
    let mut v_pet = V::Undef;
    v_user = if rt::isa(&v_memory, &[B::dict]) { rt::get(&{ let o315 = v_memory.clone(); if rt::truthy(&o315) { o315 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* user */))? } else { V::None };
    v_pets = if rt::isa(&v_user, &[B::dict]) { rt::get(&{ let o317 = v_user.clone(); if rt::truthy(&o317) { o317 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 110 /* pets */))? } else { V::None };
    'l320: for x318 in rt::iter(&{ let o319 = v_pets.clone(); if rt::truthy(&o319) { o319 } else { V::list(vec![]) } })? {
        v_pet = x318;
        if (rt::isa(&v_pet, &[B::dict]) && rt::eq(&rt::lower(&rt::strip(&rt::str(&{ let o321 = rt::get(&v_pet, rt::k(K + 112 /* animal */))?; if rt::truthy(&o321) { o321 } else { rt::k(K + 1 /*  */).clone() } }))?)?, &v_animal)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__on_record: rt::Sig = rt::Sig { name: "_on_record", params: &["animal", "memory"], positional: 2, vararg: false, kwarg: false };

/// The animal word a line renames inside a plan to get one, or "".
///
/// Both halves are asked of the store and the subject rather than of the wording: the line gives
/// one animal and no flag on it, the correction is a bare naming, and the chat is on a plan to
/// get something. A line that is not a correction, or a chat that is on anything else, is left
/// to the pet tail and to every other rule.
pub fn _an_animal_only_planned(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_found = a[0].clone();
    let mut v_clean = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_pets = V::Undef;
    let mut v_pet = V::Undef;
    let mut v_record = V::Undef;
    let mut v_plan = V::Undef;
    v_pets = V::list({ let mut l322: Vec<V> = Vec::new();
    for x323 in rt::iter(&{ let o324 = rt::get(&{ let o326 = v_found.clone(); if rt::truthy(&o326) { o326 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 110 /* pets */))?; if rt::truthy(&o324) { o324 } else { V::list(vec![]) } })? {
    let v_pet = x323;
    if !rt::isa(&v_pet, &[B::dict]) { continue; }
    l322.push(v_pet.clone());
    }
l322 });
    if !rt::eq(&V::int(rt::len(&v_pets)?), &V::Int(1)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_pet = rt::index(&v_pets, &V::Int(0))?;
    if (rt::truthy(&rt::get(&v_pet, rt::k(K + 187 /* wanted */))?) || rt::truthy(&rt::get(&v_pet, rt::k(K + 182 /* coming */))?) || rt::truthy(&rt::get(&v_pet, rt::k(K + 184 /* not_theirs */))?)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if !rt::truthy(&rt::method(&rt::g(crate::memory::topics::n::G_NAMES_THE_THING), "match", &[rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o327 = v_clean.clone(); if rt::truthy(&o327) { o327 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?], &[])?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_record = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 144 /* topic */))? } else { V::None };
    v_plan = if rt::isa(&v_record, &[B::dict]) { rt::str(&{ let o328 = rt::get(&v_record, rt::k(K + 119 /* text */))?; if rt::truthy(&o328) { o328 } else { rt::k(K + 1 /*  */).clone() } }) } else { rt::k(K + 1 /*  */).clone() };
    if (!rt::truthy(&v_plan) || rt::eq(&rt::lower(&rt::strip(&v_plan)?)?, &rt::lower(&rt::strip(&rt::str(&{ let o329 = v_clean.clone(); if rt::truthy(&o329) { o329 } else { rt::k(K + 1 /*  */).clone() } }))?)?)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if !rt::truthy(&rt::method(&rt::g(crate::memory::topics::n::G_A_THING_ON_ITS_WAY), "search", &[v_plan.clone()], &[])?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(rt::lower(&rt::strip(&rt::str(&{ let o331 = rt::get(&v_pet, rt::k(K + 178 /* breed */))?; if rt::truthy(&o331) { o331 } else { { let o330 = rt::get(&v_pet, rt::k(K + 112 /* animal */))?; if rt::truthy(&o330) { o330 } else { rt::k(K + 1 /*  */).clone() } } } }))?)?);
}
static SIG__an_animal_only_planned: rt::Sig = rt::Sig { name: "_an_animal_only_planned", params: &["found", "clean", "memory"], positional: 3, vararg: false, kwarg: false };

/// The animal the line wishes for, as they named it - the breed if they gave one.
pub fn _the_wished_animal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_found = a[0].clone();
    let mut v_clean = a[1].clone();
    let mut v_pet = V::Undef;
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    'l336: for x332 in rt::iter(&{ let o333 = rt::get(&{ let o335 = v_found.clone(); if rt::truthy(&o335) { o335 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 110 /* pets */))?; if rt::truthy(&o333) { o333 } else { V::list(vec![]) } })? {
        v_pet = x332;
        if (rt::isa(&v_pet, &[B::dict]) && rt::truthy(&rt::get(&v_pet, rt::k(K + 187 /* wanted */))?)) {
            v_said = rt::lower(&rt::strip(&rt::str(&{ let o338 = rt::get(&v_pet, rt::k(K + 178 /* breed */))?; if rt::truthy(&o338) { o338 } else { { let o337 = rt::get(&v_pet, rt::k(K + 112 /* animal */))?; if rt::truthy(&o337) { o337 } else { rt::k(K + 1 /*  */).clone() } } } }))?)?;
            if rt::truthy(&v_said) {
                return Ok(v_said.clone());
            }
        }
    }
    v_words = V::list({ let mut l339: Vec<V> = Vec::new();
    for x340 in rt::iter(&rt::split(&rt::str(&{ let o341 = v_clean.clone(); if rt::truthy(&o341) { o341 } else { rt::k(K + 1 /*  */).clone() } }))?)? {
    let v_word = x340;
    if !rt::truthy(&rt::method(&v_word, "isalpha", &[], &[])?) { continue; }
    l339.push(v_word.clone());
    }
l339 });
    return Ok(if rt::truthy(&v_words) { rt::index(&v_words, &V::Int(-1))? } else { rt::k(K + 188 /* one */).clone() });
}
static SIG__the_wished_animal: rt::Sig = rt::Sig { name: "_the_wished_animal", params: &["found", "clean"], positional: 2, vararg: false, kwarg: false };

/// True when everything the line gave the store is an animal the person would like.
pub fn _only_a_wish(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_found = a[0].clone();
    let mut v_pets = V::Undef;
    if (!rt::isa(&v_found, &[B::dict]) || rt::truthy(&rt::sub(&rt::b(B::set, &[v_found.clone()], &[])?, &rt::const_set(rt::k(K + 134), false))?)) {
        return Ok(V::Bool(false));
    }
    v_pets = V::list({ let mut l342: Vec<V> = Vec::new();
    for x343 in rt::iter(&{ let o344 = rt::get(&v_found, rt::k(K + 110 /* pets */))?; if rt::truthy(&o344) { o344 } else { V::list(vec![]) } })? {
    let v_pet = x343;
    if !rt::isa(&v_pet, &[B::dict]) { continue; }
    l342.push(v_pet.clone());
    }
l342 });
    return Ok(V::Bool((rt::truthy(&v_pets) && { let mut r347 = true;
    'g347: for x348 in rt::iter(&v_pets)? {
    let v_pet = x348;
    if !rt::truthy(&rt::get(&v_pet, rt::k(K + 187 /* wanted */))?) { r347 = false; break 'g347; }
    }
r347 })));
}
static SIG__only_a_wish: rt::Sig = rt::Sig { name: "_only_a_wish", params: &["found"], positional: 1, vararg: false, kwarg: false };

/// True when the only thing the line gave the store is an animal being taken back.
///
/// A wish is not a take-back. "i want a labrador" and "i might get a dog" name an animal the
/// person would like, and answering "No dog, then." agreed to take away a dog nobody had, and
/// said no to a line that was asking about one. The store marks the two apart (`wanted`), so a
/// wished-for animal declines here and the composer answers what they would do with one.
pub fn _an_animal_taken_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_found = a[0].clone();
    let mut v_pets = V::Undef;
    if (!rt::isa(&v_found, &[B::dict]) || rt::truthy(&rt::sub(&rt::b(B::set, &[v_found.clone()], &[])?, &rt::const_set(rt::k(K + 134), false))?)) {
        return Ok(V::Bool(false));
    }
    v_pets = V::list({ let mut l349: Vec<V> = Vec::new();
    for x350 in rt::iter(&{ let o351 = rt::get(&v_found, rt::k(K + 110 /* pets */))?; if rt::truthy(&o351) { o351 } else { V::list(vec![]) } })? {
    let v_pet = x350;
    if !rt::isa(&v_pet, &[B::dict]) { continue; }
    l349.push(v_pet.clone());
    }
l349 });
    if { let mut r352 = false;
    'g352: for x353 in rt::iter(&v_pets)? {
    let v_pet = x353;
    if rt::truthy(&rt::get(&v_pet, rt::k(K + 187 /* wanted */))?) { r352 = true; break 'g352; }
    }
r352 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&v_pets) && { let mut r356 = true;
    'g356: for x357 in rt::iter(&v_pets)? {
    let v_pet = x357;
    if !rt::truthy(&rt::get(&v_pet, rt::k(K + 184 /* not_theirs */))?) { r356 = false; break 'g356; }
    }
r356 })));
}
static SIG__an_animal_taken_back: rt::Sig = rt::Sig { name: "_an_animal_taken_back", params: &["found"], positional: 1, vararg: false, kwarg: false };

/// The pets the store kept, as a person would say them: "two cats and a dog, Milly and Tom".
///
/// The store has one entry per animal, with the count and the name beside it, so the numbers and
/// the names are both there; what was missing is the sentence a friend would make of them. Two
/// cats and a dog is not "two dogs", which is what counting the entries says.
pub fn _the_pets_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_kept = a[0].clone();
    let mut v_clean = a[1].clone();
    let mut v_number = V::Undef;
    let mut v_groups = V::Undef;
    let mut v_pet = V::Undef;
    let mut v_count = V::Undef;
    let mut v_breed_word = V::Undef;
    let mut v_animal = V::Undef;
    let mut v_group = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_word = V::Undef;
    let mut v_said = V::Undef;
    let mut v_names = V::Undef;
    let mut v_many = V::Undef;
    v_number = { let mut d358 = rt::Dict::default();
rt::dict_put(&mut d358, V::Int(1), rt::k(K + 188 /* one */).clone())?;
rt::dict_put(&mut d358, V::Int(2), rt::k(K + 189 /* two */).clone())?;
rt::dict_put(&mut d358, V::Int(3), rt::k(K + 190 /* three */).clone())?;
rt::dict_put(&mut d358, V::Int(4), rt::k(K + 191 /* four */).clone())?;
rt::dict_put(&mut d358, V::Int(5), rt::k(K + 192 /* five */).clone())?;
rt::dict_put(&mut d358, V::Int(6), rt::k(K + 193 /* six */).clone())?;
rt::dict_put(&mut d358, V::Int(7), rt::k(K + 194 /* seven */).clone())?;
rt::dict_put(&mut d358, V::Int(8), rt::k(K + 195 /* eight */).clone())?;
rt::dict_put(&mut d358, V::Int(9), rt::k(K + 196 /* nine */).clone())?;
rt::dict_put(&mut d358, V::Int(10), rt::k(K + 197 /* ten */).clone())?;
V::dict(d358) };
    v_groups = V::list(vec![]);
    'l361: for x359 in rt::iter(&{ let o360 = v_kept.clone(); if rt::truthy(&o360) { o360 } else { V::list(vec![]) } })? {
        v_pet = x359;
        if !rt::isa(&v_pet, &[B::dict]) {
            continue 'l361;
        }
        let r362: Result<(), rt::Exc> = 't362: {
            v_count = rt::tr!('t362, rt::b(B::int, &[{ let o363 = rt::tr!('t362, rt::get(&v_pet, rt::k(K + 183 /* count */))); if rt::truthy(&o363) { o363 } else { V::Int(1) } }], &[]));
            Ok(())
        };
        if let Err(e362) = r362 {
            if e362.is(&[rt::Kind::TypeError, rt::Kind::ValueError]) {
                v_count = V::Int(1);
            } else
            {
            return Err(e362);
            }
        }
        v_breed_word = if rt::truthy(&rt::get(&v_pet, rt::k(K + 198 /* breed_of_one */))?) { rt::k(K + 1 /*  */).clone() } else { rt::str(&{ let o364 = rt::get(&v_pet, rt::k(K + 178 /* breed */))?; if rt::truthy(&o364) { o364 } else { rt::k(K + 1 /*  */).clone() } }) };
        v_animal = rt::lower(&rt::strip(&rt::str(&{ let o366 = v_breed_word.clone(); if rt::truthy(&o366) { o366 } else { { let o365 = rt::get(&v_pet, rt::k(K + 112 /* animal */))?; if rt::truthy(&o365) { o365 } else { rt::k(K + 1 /*  */).clone() } } } }))?)?;
        if !rt::truthy(&v_animal) {
            continue 'l361;
        }
        let mut else368 = true;
        'l368: for x367 in rt::iter(&v_groups)? {
            v_group = x367;
            if rt::eq(&rt::index(&v_group, &V::Int(0))?, &v_animal) {
                let mut y369 = rt::index(&v_group, &V::Int(1))?;
                let z369 = v_count.clone();
                rt::iadd(&mut y369, &z369)?;
                let w370 = y369;
                rt::set_index(&v_group, &V::Int(1), w370)?;
                else368 = false;
                break 'l368;
            }
        }
        if else368 {
            let _ = rt::method(&v_groups, "append", &[V::list(vec![v_animal.clone(), v_count.clone()])], &[])?;
        }
    }
    if !rt::truthy(&v_groups) {
        return Ok(rt::k(K + 199).clone());
    }
    if (rt::eq(&V::int(rt::len(&v_groups)?), &V::Int(1)) && rt::eq(&rt::index(&rt::index(&v_groups, &V::Int(0))?, &V::Int(1))?, &V::Int(1)) && rt::truthy(&rt::method(&rt::g(n::G_A_VAGUE_MANY), "search", &[rt::str(&{ let o371 = v_clean.clone(); if rt::truthy(&o371) { o371 } else { rt::k(K + 1 /*  */).clone() } })], &[])?)) {
        return Ok(rt::k(K + 199).clone());
    }
    v_parts = V::list(vec![]);
    'l373: for x372 in rt::iter(&v_groups)? {
        let w374 = x372;
        let u374 = rt::unpack(&w374, 2)?;
        v_animal = u374[0].clone();
        v_count = u374[1].clone();
        if rt::eq(&v_count, &V::Int(1)) {
            let _ = rt::method(&v_parts, "append", &[rt::add(&if rt::contains(rt::k(K + 124 /* aeiou */), &rt::slice(&v_animal, &V::None, &V::Int(1), &V::None)?)? { rt::k(K + 125 /* an  */).clone() } else { rt::k(K + 126 /* a  */).clone() }, &v_animal)?], &[])?;
        } else {
            v_word = if rt::truthy(&rt::method(&v_animal, "endswith", &[rt::k(K + 3 /* s */).clone()], &[])?) { v_animal.clone() } else { rt::add(&v_animal, rt::k(K + 3 /* s */))? };
            let _ = rt::method(&v_parts, "append", &[{ let mut s375 = String::new(); rt::push_str(&mut s375, &rt::method(&v_number, "get", &[v_count.clone(), rt::str(&v_count)], &[])?); s375.push_str(" "); rt::push_str(&mut s375, &v_word); V::from(s375) }], &[])?;
        }
    }
    v_said = if rt::gt(&V::int(rt::len(&v_parts)?), &V::Int(1))? { rt::add(&rt::add(&rt::method(rt::k(K + 45 /* ,  */), "join", &[rt::slice(&v_parts, &V::None, &V::Int(-1), &V::None)?], &[])?, rt::k(K + 32 /*  and  */))?, &rt::index(&v_parts, &V::Int(-1))?)? } else { rt::index(&v_parts, &V::Int(0))? };
    v_names = V::list({ let mut l376: Vec<V> = Vec::new();
    for x377 in { let mut l378: Vec<V> = Vec::new();
    for x379 in rt::iter(&v_kept)? {
    let v_pet = x379;
    if !rt::isa(&v_pet, &[B::dict]) { continue; }
    l378.push(rt::strip(&rt::str(&{ let o380 = rt::get(&v_pet, rt::k(K + 33 /* name */))?; if rt::truthy(&o380) { o380 } else { rt::k(K + 1 /*  */).clone() } }))?);
    }
l378 }.into_iter() {
    let v_n = x377;
    if !rt::truthy(&v_n) { continue; }
    l376.push(rt::add(&rt::method(&rt::slice(&v_n, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_n, &V::Int(1), &V::None, &V::None)?)?);
    }
l376 });
    if rt::eq(&V::int(rt::len(&v_names)?), &V::Int(1)) {
        let z381 = { let mut s382 = String::new(); s382.push_str(" called "); rt::push_str(&mut s382, &rt::index(&v_names, &V::Int(0))?); V::from(s382) };
        rt::iadd(&mut v_said, &z381)?;
    } else {
        if rt::truthy(&v_names) {
            let z383 = rt::add(&rt::add(rt::k(K + 45 /* ,  */), &rt::method(rt::k(K + 45 /* ,  */), "join", &[rt::slice(&v_names, &V::None, &V::Int(-1), &V::None)?], &[])?)?, &{ let mut s384 = String::new(); s384.push_str(" and "); rt::push_str(&mut s384, &rt::index(&v_names, &V::Int(-1))?); V::from(s384) })?;
            rt::iadd(&mut v_said, &z383)?;
        }
    }
    v_many = V::Bool(rt::gt(&rt::b(B::sum, &[rt::generator({ let mut l385: Vec<V> = Vec::new();
    for x386 in rt::iter(&v_groups)? {
    let u387 = rt::unpack(&x386, 2)?;
    let v__ = u387[0].clone();
    let v_count = u387[1].clone();
    l385.push(v_count.clone());
    }
l385 })], &[])?, &V::Int(1))?);
    return Ok(V::tuple(vec![v_said.clone(), v_many.clone()]));
}
static SIG__the_pets_said: rt::Sig = rt::Sig { name: "_the_pets_said", params: &["kept", "clean"], positional: 2, vararg: false, kwarg: false };

/// An echo of a line with no fact in it, with a tail that fits what kind of line it is.
///
/// Only a plain statement about their own life gets here: fallback asks this after the symptom,
/// good-news, plan and trouble questions, for a line whose mood is neutral. A line that is a
/// fault to troubleshoot is left to bot/compose/trouble.py, which asks the better question.
pub fn _plain(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_body = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_options = V::Undef;
    v_body = self::_strip_lead_in(&[v_clean.clone(), V::Bool(false)])?;
    if (!rt::truthy(&v_body) || !rt::is_none(&crate::compose::trouble::reads_as_trouble(&[v_clean.clone(), V::None, rt::default(crate::compose::trouble::n::G_reads_as_trouble, 2)])?)) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_about_them(&[v_body.clone()])?) {
        return Ok(V::None);
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G_HABIT), "search", &[v_body.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_GOING), "search", &[v_body.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_OBLIGED), "search", &[v_body.clone()], &[])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_TROUBLE), "search", &[v_body.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_FEELING), "search", &[v_body.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_thing = self::_echo(&[v_clean.clone(), v_memory.clone()])?;
    if !rt::truthy(&v_thing) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_HABIT), "search", &[v_body.clone()], &[])?) {
        v_options = rt::g(n::G_HABIT_TAIL);
    } else {
        if (rt::truthy(&rt::method(&rt::g(n::G_GOING), "search", &[v_body.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_GOING_BAD), "search", &[v_body.clone()], &[])?)) {
            v_options = rt::g(n::G_GOING_TAIL);
        } else {
            return Ok(V::None);
        }
    }
    return Ok(rt::method(&crate::compose::pick(&[v_options.clone(), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, "format", &[], &[("thing", v_thing.clone()), ("Thing", rt::add(&rt::method(&rt::slice(&v_thing, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_thing, &V::Int(1), &V::None, &V::None)?)?)])?);
}
static SIG__plain: rt::Sig = rt::Sig { name: "_plain", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the line is about their own life rather than the world or someone else's.
///
/// The shape it matched is what makes it specific (HABIT or GOING), so the subject is enough
/// here: "i do legs on a tuesday" and "i'm trying to save money" have no state word in them.
pub fn _about_them(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_body = a[0].clone();
    let mut v_first = V::Undef;
    v_first = if rt::truthy(&rt::split(&v_body)?) { rt::method(&rt::lower(&rt::index(&rt::split(&v_body)?, &V::Int(0))?)?, "strip", &[rt::k(K + 200 /* ,;: */).clone()], &[])? } else { rt::k(K + 1 /*  */).clone() };
    return Ok(V::Bool(rt::contains(rt::k(K + 201), &v_first)?));
}
static SIG__about_them: rt::Sig = rt::Sig { name: "_about_them", params: &["body"], positional: 1, vararg: false, kwarg: false };

/// "them" for somebody else in the line, "me" for the speaker, "" for nobody.
pub fn _who_is_getting_better(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_low = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 50 /* [a-z']+ */).clone(), v_low.clone()], &[])?], &[])?;
    if rt::meets(&v_words, &rt::bit_or(&rt::g(n::G_OTHER_PERSON), &rt::g(n::G_A_RELATION))?)? {
        return Ok(rt::k(K + 23 /* them */).clone());
    }
    if rt::meets(&v_words, &rt::b(B::frozenset, &[rt::k(K + 202).clone()], &[])?)? {
        return Ok(rt::k(K + 203 /* me */).clone());
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__who_is_getting_better: rt::Sig = rt::Sig { name: "_who_is_getting_better", params: &["low"], positional: 1, vararg: false, kwarg: false };

/// The pool for news that somebody is getting well, or None.
pub fn a_person_getting_better(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_plain = V::Undef;
    let mut v_low = V::Undef;
    let mut v_said = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_theirs = V::Undef;
    let mut v_ours = V::Undef;
    let mut v_match = V::Undef;
    v_plain = rt::method(&rt::method(&rt::str(&{ let o388 = v_clean.clone(); if rt::truthy(&o388) { o388 } else { rt::k(K + 1 /*  */).clone() } }), "replace", &[rt::k(K + 141 /* ’ */).clone(), rt::k(K + 142 /* ' */).clone()], &[])?, "replace", &[rt::k(K + 204 /* ‘ */).clone(), rt::k(K + 142 /* ' */).clone()], &[])?;
    v_low = rt::lower(&v_plain)?;
    if (!rt::truthy(&rt::strip(&v_low)?) || rt::truthy(&rt::method(&rt::g(n::G_DEATH_WORDS), "search", &[v_low.clone()], &[])?)) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_who_is_getting_better(&[v_low.clone()])?) {
        return Ok(V::None);
    }
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::add(&V::list(vec![v_low.clone()]), &self::_the_words_of_the_last_two_turns(&[v_memory.clone()])?)?], &[])?;
    if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 205).clone(), v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    v_mine = V::Bool(rt::eq_str(&self::_who_is_getting_better(&[v_low.clone()])?, "me"));
    'l390: for x389 in rt::iter(&V::tuple(vec![V::tuple(vec![rt::g(n::G_GOING_HOME), rt::g(n::G_GOING_HOME_TAIL), rt::g(n::G_GOING_HOME_MINE)]), V::tuple(vec![rt::g(n::G_ON_THE_MEND), rt::g(n::G_ON_THE_MEND_TAIL), rt::g(n::G_ON_THE_MEND_MINE)]), V::tuple(vec![rt::g(n::G_BACK_AT_IT), rt::g(n::G_BACK_AT_IT_TAIL), rt::g(n::G_BACK_AT_IT_MINE)])]))? {
        let w391 = x389;
        let u391 = rt::unpack(&w391, 3)?;
        v_pattern = u391[0].clone();
        v_theirs = u391[1].clone();
        v_ours = u391[2].clone();
        v_match = rt::method(&v_pattern, "search", &[v_low.clone()], &[])?;
        if (rt::truthy(&v_match) && !rt::truthy(&crate::compose::negated(&[v_low.clone(), rt::method(&v_match, "group", &[V::Int(0)], &[])?, V::Int(3)])?)) {
            return Ok(self::_with_the_time(&[if rt::truthy(&v_mine) { v_ours.clone() } else { v_theirs.clone() }, v_low.clone()])?);
        }
    }
    return Ok(V::None);
}
static SIG_a_person_getting_better: rt::Sig = rt::Sig { name: "a_person_getting_better", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// The person's own lines from the last two turns, lowercased, oldest first.
pub fn _the_words_of_the_last_two_turns(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_turn = V::Undef;
    v_words = V::list(vec![]);
    'l396: for x392 in rt::iter(&{ let o393 = rt::get(&{ let o395 = v_memory.clone(); if rt::truthy(&o395) { o395 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 11 /* turns */))?; if rt::truthy(&o393) { o393 } else { V::list(vec![]) } })? {
        v_turn = x392;
        if rt::isa(&v_turn, &[B::dict]) {
            let _ = rt::method(&v_words, "append", &[rt::lower(&rt::str(&{ let o397 = rt::get(&v_turn, rt::k(K + 8 /* user */))?; if rt::truthy(&o397) { o397 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
        } else {
            if rt::isa(&v_turn, &[B::str]) {
                let _ = rt::method(&v_words, "append", &[rt::lower(&v_turn)?], &[])?;
            }
        }
    }
    return Ok(rt::slice(&v_words, &V::Int(-2), &V::None, &V::None)?);
}
static SIG__the_words_of_the_last_two_turns: rt::Sig = rt::Sig { name: "_the_words_of_the_last_two_turns", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The pool with the time the line gave in it ("out next week" -> "out next week").
pub fn _with_the_time(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_pool = a[0].clone();
    let mut v_low = a[1].clone();
    let mut v_match = V::Undef;
    let mut v_when = V::Undef;
    v_match = rt::b(B::re_search, &[rt::k(K + 206).clone(), v_low.clone()], &[])?;
    v_when = if rt::truthy(&v_match) { rt::method(&v_match, "group", &[V::Int(1)], &[])? } else { rt::k(K + 207 /* soon */).clone() };
    return Ok(V::tuple({ let mut l398: Vec<V> = Vec::new();
    for x399 in rt::iter(&v_pool)? {
    let v_line = x399;
    l398.push(rt::method(&v_line, "replace", &[rt::k(K + 208 /* {soon} */).clone(), v_when.clone()], &[])?);
    }
l398 }));
}
static SIG__with_the_time: rt::Sig = rt::Sig { name: "_with_the_time", params: &["pool", "low"], positional: 2, vararg: false, kwarg: false };

/// The pool for a line that says, as a fact, that they have nobody, or None.
pub fn nobody_around(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_plain = V::Undef;
    let mut v_hit = V::Undef;
    let mut v_said = V::Undef;
    v_plain = rt::method(&rt::method(&rt::str(&{ let o400 = v_clean.clone(); if rt::truthy(&o400) { o400 } else { rt::k(K + 1 /*  */).clone() } }), "replace", &[rt::k(K + 141 /* ’ */).clone(), rt::k(K + 142 /* ' */).clone()], &[])?, "replace", &[rt::k(K + 204 /* ‘ */).clone(), rt::k(K + 142 /* ' */).clone()], &[])?;
    v_hit = rt::method(&rt::g(n::G_NOBODY_AROUND), "search", &[v_plain.clone()], &[])?;
    if (!rt::truthy(&v_hit) || rt::truthy(&rt::method(&rt::g(n::G_NOBODY_AROUND_ASK), "search", &[v_plain.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ANYBODY_AT_ALL), "search", &[v_plain.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::meets(&rt::b(B::set, &[rt::split(&rt::slice(&v_plain, &V::None, &rt::method(&v_hit, "start", &[], &[])?, &V::None)?)?], &[])?, &rt::g(n::G_OTHER_PERSON))? {
        return Ok(V::None);
    }
    if rt::truthy(&crate::compose::negated(&[v_plain.clone(), rt::slice(&rt::method(&v_hit, "group", &[V::Int(0)], &[])?, &V::None, &V::Int(12), &V::None)?, V::Int(3)])?) {
        return Ok(V::None);
    }
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::add(&V::list(vec![v_plain.clone()]), &V::list({ let mut l401: Vec<V> = Vec::new();
    for x402 in rt::iter(&rt::slice(&{ let o403 = rt::get(&v_memory, rt::k(K + 11 /* turns */))?; if rt::truthy(&o403) { o403 } else { V::list(vec![]) } }, &V::Int(-2), &V::None, &V::None)?)? {
    let v_one = x402;
    l401.push(rt::str(&{ let o404 = v_one.clone(); if rt::truthy(&o404) { o404 } else { rt::k(K + 1 /*  */).clone() } }));
    }
l401 }))?], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G_DEATH_WORDS), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G_ALONE_AFTER_A_LOSS));
    }
    return Ok(if rt::truthy(&rt::method(&rt::g(n::G_A_MOVE), "search", &[v_said.clone()], &[])?) { rt::g(n::G_ALONE_AFTER_A_MOVE) } else { rt::g(n::G_ALONE_TAIL) });
}
static SIG_nobody_around: rt::Sig = rt::Sig { name: "nobody_around", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the line opens on the bot and has nothing of the person's life in it.
pub fn _said_to_the_bot(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    if !rt::truthy(&rt::method(&rt::g(n::G__THE_BOT_AS_SUBJECT), "match", &[{ let o405 = v_clean.clone(); if rt::truthy(&o405) { o405 } else { rt::k(K + 1 /*  */).clone() } }], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__SOMEONE_ELSE_IN_IT), "search", &[{ let o406 = v_clean.clone(); if rt::truthy(&o406) { o406 } else { rt::k(K + 1 /*  */).clone() } }], &[])?)));
}
static SIG__said_to_the_bot: rt::Sig = rt::Sig { name: "_said_to_the_bot", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// Whether the line opens with a helper and nothing that can be a subject: "was out all day".
///
/// Saying the thing back needs somebody in it. People leave the subject off a short line
/// ("am shattered", "was out all day", "have no idea"), and handing it back as it stands - "Got
/// it - were shattered after the move" - reads worse than the stock line it replaced. The
/// understanding engine already knows the shape (it puts the "i" back for its own reading),
/// so this asks it instead of listing the helpers a second time.
pub fn _no_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_understood = V::Undef;
    let mut v_words = V::Undef;
    v_understood = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 94 /* understood */))? } else { V::None };
    if (rt::isa(&v_understood, &[B::dict]) && rt::truthy(&rt::get(&v_understood, rt::k(K + 209 /* dropped_subject */))?)) {
        return Ok(V::Bool(true));
    }
    v_words = V::list({ let mut l407: Vec<V> = Vec::new();
    for x408 in rt::iter(&rt::method(&rt::g(n::G__WORDS), "findall", &[rt::lower(&self::_repaired(&[v_clean.clone(), v_memory.clone()])?)?], &[])?)? {
    let v_word = x408;
    if !rt::truthy(&v_word) { continue; }
    l407.push(v_word.clone());
    }
l407 });
    'l409: loop {
        if !(rt::truthy(&v_words) && rt::contains(&rt::g(n::G_LEADERS), &rt::index(&v_words, &V::Int(0))?)?) { break 'l409; }
        v_words = rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?;
    }
    return Ok({ let o410 = V::Bool(rt::truthy(&v_words)); if !rt::truthy(&o410) { o410 } else { crate::understanding::normalize::opens_without_subject(&[v_words.clone(), V::Int(0)])? } });
}
static SIG__no_subject: rt::Sig = rt::Sig { name: "_no_subject", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the bot's last reply ended on a question, so this one must not ask another.
pub fn _asked_last(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 11 /* turns */))? } else { V::None };
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(V::Bool(false));
    }
    v_last = if rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict]) { rt::index(&v_turns, &V::Int(-1))? } else { V::dict(rt::Dict::default()) };
    return Ok(rt::method(&rt::strip(&rt::str(&{ let o412 = rt::get(&v_last, rt::k(K + 41 /* bot */))?; if rt::truthy(&o412) { o412 } else { rt::k(K + 1 /*  */).clone() } }))?, "endswith", &[rt::k(K + 39 /* ? */).clone()], &[])?);
}
static SIG__asked_last: rt::Sig = rt::Sig { name: "_asked_last", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The endings an appointment or a visit wants, or None when the plan is something else.
///
/// A plan that names a day and nothing else is either a thing in the diary - the dentist, a scan,
/// an interview, a haircut - or one of their people coming to stay. Both were filed and handed
/// back ("Noted: the dentist is on tuesday.", "Noted: your mum's coming on friday."), which tells
/// the person nothing about the thing they have just put in their week. What is still open is the
/// time, or how long the visit lasts, so that is what the ending asks. A plan with no day in the
/// line ("i want to save for a house") is a project and keeps the reply it has.
pub fn _a_diary_plan(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_found = a[0].clone();
    let mut v_clean = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_who = V::Undef;
    let mut v_named = V::Undef;
    let mut v_word = V::Undef;
    let mut v_person = V::Undef;
    let mut v_at_home = V::Undef;
    if (!rt::isa(&v_found, &[B::dict]) || !rt::truthy(&rt::get(&v_found, rt::k(K + 70 /* plan */))?)) {
        return Ok(V::None);
    }
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o413 = v_clean.clone(); if rt::truthy(&o413) { o413 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_said) || !rt::truthy(&rt::method(&rt::g(n::G_DATE_AHEAD), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::meets(&rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 50 /* [a-z']+ */).clone(), v_said.clone()], &[])?], &[])?, &rt::g(n::G_PAST_PLAN))? {
        return Ok(V::None);
    }
    v_who = V::None;
    v_named = rt::b(B::re_search, &[rt::k(K + 210 /* \\b(?:my|our)\\s+([a-z]+) */).clone(), v_said.clone()], &[])?;
    if rt::truthy(&v_named) {
        v_word = rt::method(&v_named, "group", &[V::Int(1)], &[])?;
        v_person = 'n414: {         for x415 in rt::iter(&V::tuple(vec![v_word.clone(), rt::b(B::re_sub, &[rt::k(K + 211 /* 's$ */).clone(), rt::k(K + 1 /*  */).clone(), v_word.clone()], &[])?, rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?]))? {
        let v_one = x415;
        if !rt::contains(&rt::g(crate::memory::facts::n::G_RELATIONS), &v_one)? { continue; }
        break 'n414 v_one.clone();
        }
rt::k(K + 1 /*  */).clone() };
        v_at_home = rt::b(B::re_search, &[rt::k(K + 212 /* \\b(?:coming|heading|getting|moving|flying) (?:back )?home\\b */).clone(), v_said.clone()], &[])?;
        if (rt::contains(&rt::g(crate::memory::facts::n::G_RELATIONS), &v_person)? && rt::truthy(&rt::method(&rt::g(n::G_COMING_TO_STAY), "search", &[v_said.clone()], &[])?) && !rt::truthy(&v_at_home)) {
            v_who = if rt::truthy(&self::_more_than_one_coming(&[v_said.clone(), rt::method(&v_named, "end", &[], &[])?, v_word.clone()])?) { rt::k(K + 21 /* they */).clone() } else { if (rt::contains(&rt::g(crate::memory::facts::n::G_SHE), &v_person)? && !rt::contains(&rt::g(crate::memory::facts::n::G_HE), &v_person)?) { rt::k(K + 5 /* she */).clone() } else { if (rt::contains(&rt::g(crate::memory::facts::n::G_HE), &v_person)? && !rt::contains(&rt::g(crate::memory::facts::n::G_SHE), &v_person)?) { rt::k(K + 4 /* he */).clone() } else { rt::k(K + 21 /* they */).clone() } } };
        }
    }
    if rt::eq_str(&v_who, "they") {
        return Ok(rt::g(n::G_VISIT_TAIL_MANY));
    }
    if rt::truthy(&v_who) {
        return Ok(V::tuple({ let mut l416: Vec<V> = Vec::new();
        for x417 in rt::iter(&rt::g(n::G_VISIT_TAIL_ONE))? {
        let v_one = x417;
        l416.push(rt::method(&v_one, "replace", &[rt::k(K + 213 /* {who} */).clone(), v_who.clone()], &[])?);
        }
l416 }));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_DIARY_THING), "search", &[v_said.clone()], &[])?) {
        return Ok(if rt::truthy(&rt::method(&rt::g(n::G_DIARY_TIME), "search", &[v_said.clone()], &[])?) { rt::g(n::G_DIARY_TIME_TAIL) } else { rt::g(n::G_DIARY_TAIL) });
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 214 /* \\b(?:meet|meeting|seeing)\\b */).clone(), v_said.clone()], &[])?) {
        return Ok(if rt::truthy(&rt::method(&rt::g(n::G_DIARY_TIME), "search", &[v_said.clone()], &[])?) { rt::g(n::G_MEETING_TAIL) } else { rt::g(n::G_MEETING_TIME_TAIL) });
    }
    if rt::meets(&rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 50 /* [a-z']+ */).clone(), v_said.clone()], &[])?], &[])?, &rt::g(n::G_OCCASIONS))? {
        return Ok(rt::g(n::G_OCCASION_TAIL));
    }
    return Ok(V::None);
}
static SIG__a_diary_plan: rt::Sig = rt::Sig { name: "_a_diary_plan", params: &["found", "clean"], positional: 2, vararg: false, kwarg: false };

/// The endings a trip or an occasion wants, or None when the line is another kind of plan.
///
/// Everything else the store filed as a plan - "i want to save for a house", "im going to
/// start running" - is a project with a first step and keeps its own reply, which the composer
/// gives it.
pub fn _plan_tails(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_found = a[0].clone();
    let mut v_clean = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_kind = V::Undef;
    let mut v_options = V::Undef;
    v_kind = self::reads_as_a_trip(&[v_clean.clone()])?;
    if rt::eq_str(&v_kind, "trip") {
        v_options = rt::g(n::G_TRIP_TAIL);
    } else {
        if rt::eq_str(&v_kind, "occasion") {
            v_options = rt::g(n::G_OCCASION_TAIL);
        } else {
            if rt::eq_str(&v_kind, "occasion_flat") {
                v_options = rt::g(n::G_OCCASION_FLAT_TAIL);
            } else {
                v_options = self::_a_diary_plan(&[v_found.clone(), v_clean.clone()])?;
                if !rt::truthy(&v_options) {
                    return Ok(V::None);
                }
            }
        }
    }
    if rt::truthy(&rt::method(&rt::g(n::G_HOW_LONG_ALREADY), "search", &[v_clean.clone()], &[])?) {
        v_options = { let o418 = V::tuple({ let mut l419: Vec<V> = Vec::new();
        for x420 in rt::iter(&v_options)? {
        let v_one = x420;
        if !!rt::contains(&rt::lower(&v_one)?, rt::k(K + 215 /* how long */))? { continue; }
        l419.push(v_one.clone());
        }
l419 }); if rt::truthy(&o418) { o418 } else { v_options.clone() } };
    }
    if rt::truthy(&self::_asked_last(&[v_memory.clone()])?) {
        v_options = { let o421 = V::tuple({ let mut l422: Vec<V> = Vec::new();
        for x423 in rt::iter(&v_options)? {
        let v_one = x423;
        if !!rt::truthy(&rt::method(&v_one, "endswith", &[rt::k(K + 39 /* ? */).clone()], &[])?) { continue; }
        l422.push(v_one.clone());
        }
l422 }); if rt::truthy(&o421) { o421 } else { v_options.clone() } };
    }
    return Ok(v_options.clone());
}
static SIG__plan_tails: rt::Sig = rt::Sig { name: "_plan_tails", params: &["found", "clean", "memory"], positional: 3, vararg: false, kwarg: false };

/// Whether the line is the person's own body or health, however it words it.
pub fn _about_a_body(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_read = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_read_it = V::Undef;
    let r424: Result<(), rt::Exc> = 't424: {
        v_read_it = rt::tr!('t424, crate::understanding::understand(&[v_read.clone(), if rt::isa(&v_memory, &[B::dict]) { v_memory.clone() } else { V::dict(rt::Dict::default()) }]));
        Ok(())
    };
    if let Err(e424) = r424 {
        {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool((rt::isa(&v_read_it, &[B::dict]) && rt::eq_str(&rt::get(&v_read_it, rt::k(K + 144 /* topic */))?, "health"))));
}
static SIG__about_a_body: rt::Sig = rt::Sig { name: "_about_a_body", params: &["read", "memory"], positional: 2, vararg: false, kwarg: false };

/// A job the person said they used to do, answered as that, or None.
///
/// The reading is the store's own (`facts.JOB_WAS` and the job `facts.extract` keeps), so a line
/// this answers is a line the store filed: a job word, said in the past, about the person and
/// not about somebody else, and not a question.
pub fn the_job_they_had(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_job = V::Undef;
    let mut v_pool = V::Undef;
    if (!rt::isa(&v_clean, &[B::str]) || rt::contains(&v_clean, rt::k(K + 39 /* ? */))?) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::method(&rt::g(crate::memory::facts::n::G_JOB_WAS), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    v_job = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o426 = rt::get(&crate::memory::facts::extract(&[v_clean.clone(), V::Bool(false)])?, rt::k(K + 217 /* job */))?; if rt::truthy(&o426) { o426 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_job) {
        return Ok(V::None);
    }
    if rt::contains(&rt::g(crate::memory::facts::n::G_WAS_NOT_A_JOB), &rt::lower(&rt::index(&rt::split(&v_job)?, &V::Int(0))?)?)? {
        return Ok(V::None);
    }
    v_pool = if rt::truthy(&rt::method(&rt::g(n::G_JOB_BEFORE), "search", &[v_clean.clone()], &[])?) { rt::g(n::G_PAST_JOB) } else { rt::g(n::G_PAST_JOB_PLAIN) };
    return Ok(rt::method(&crate::compose::pick(&[v_pool.clone(), v_memory.clone(), v_clean.clone()])?, "format", &[], &[("x", v_job.clone()), ("X", rt::add(&rt::method(&rt::slice(&v_job, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_job, &V::Int(1), &V::None, &V::None)?)?)])?);
}
static SIG_the_job_they_had: rt::Sig = rt::Sig { name: "the_job_they_had", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// A thing with something still to be done to it, as the job it is, or None.
///
/// Every lane that has to know whether a line is a job on the person's list rather than an
/// appointment to get ready for reads it here, so one gate decides it for all of them.
pub fn a_job_to_do(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let r427: Result<(), rt::Exc> = 't427: {
        return Ok(rt::tr!('t427, self::_a_job_to_do(&[v_text.clone(), v_memory.clone()])));
        Ok(())
    };
    if let Err(e427) = r427 {
        {
            return Ok(V::None);
        }
    }
    unreachable!();
}
static SIG_a_job_to_do: rt::Sig = rt::Sig { name: "a_job_to_do", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// A thing with something still to be done to it, answered as the job it is.
///
/// "i have got a loft to clear out" is not a possession - it is a job on their list - and the
/// receipt it used to get ("Noted: you've got a loft to clear out") is the filing cabinet
/// STYLE.md rules out. The same gate as `_a_thing_they_have` decides it is a thing at all; then a
/// verb of doing after "to" makes it a job, and the reply is the question a friend asks about a
/// job. It is asked here, before the fact paths, so a line about the person's evening in front of
/// it cannot change the reading.
pub fn _a_job_to_do(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_read = V::Undef;
    let mut v_match = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_what = V::Undef;
    let mut v_tails = V::Undef;
    v_read = { let o428 = self::_spoken(&[self::_repairs(&[v_clean.clone(), v_memory.clone()])?])?; if rt::truthy(&o428) { o428 } else { v_clean.clone() } };
    if !rt::truthy(&rt::method(&rt::g(n::G_JOB_TO_DO), "search", &[v_read.clone()], &[])?) {
        return Ok(V::None);
    }
    v_match = rt::method(&rt::g(n::G_HAVE_THING), "search", &[v_read.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_thing = rt::method(&rt::lower(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?, "strip", &[rt::k(K + 218 /* -' */).clone()], &[])?;
    if (!rt::truthy(&v_thing) || rt::contains(&rt::g(n::G_NOT_A_THING), &v_thing)? || rt::truthy(&rt::method(&v_thing, "isdigit", &[], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&self::_about_a_body(&[v_read.clone(), v_memory.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_PLACED_IN_THE_PAST), "search", &[v_read.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_HABIT), "search", &[v_read.clone()], &[])?) {
        return Ok(V::None);
    }
    v_what = self::_echo(&[v_clean.clone(), v_memory.clone()])?;
    if !rt::truthy(&v_what) {
        return Ok(V::None);
    }
    v_what = rt::method(&rt::g(n::G_HAVE_A), "sub", &[rt::k(K + 219 /* \\1've got a */).clone(), v_what.clone()], &[])?;
    v_tails = if rt::truthy(&rt::method(&rt::g(n::G_JOB_HAS_A_DAY), "search", &[v_read.clone()], &[])?) { rt::slice(&rt::g(n::G_JOB_TAIL), &V::Int(1), &V::None, &V::None)? } else { rt::g(n::G_JOB_TAIL) };
    return Ok(rt::method(&crate::compose::pick(&[v_tails.clone(), v_memory.clone(), v_read.clone()])?, "format", &[], &[("thing", v_what.clone()), ("Thing", rt::add(&rt::method(&rt::slice(&v_what, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_what, &V::Int(1), &V::None, &V::None)?)?)])?);
}
static SIG__a_job_to_do: rt::Sig = rt::Sig { name: "_a_job_to_do", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether a line was said before this one, so a pointer in this line can point at it.
///
/// The rule this serves is the operator's: a reply that leans on what was said earlier needs
/// something said earlier, and on a first message there is nothing, so the line itself has to be
/// answered. `memory` on a first turn is not empty - the understanding, the facts read from the
/// line and the topic are all in it before anybody composes a reply - so the turns said before
/// this one are the thing to ask about.
pub fn _the_chat_holds_something(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    return Ok(crate::memory::there_is_a_chat(&[v_memory.clone()])?);
}
static SIG__the_chat_holds_something: rt::Sig = rt::Sig { name: "_the_chat_holds_something", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Whether a pronoun in this line can point at a person or an animal the chat has named.
///
/// The store reads "she"/"he" against the people in the chat, and this asks the same reader, plus
/// the two things it does not cover: an animal, which is a "he", a "she" or an "it" as far as the
/// words go ("my cat has stopped eating" then "she's 12" is about the cat), and a "they", which
/// is the group the chat has been naming ("something with the kids" then "theyre 6 and 9").
pub fn _the_pronoun_points_at_somebody(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_low = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_held = V::Undef;
    let mut v_theirs = V::Undef;
    let mut v_fits = V::Undef;
    let mut v_said = V::Undef;
    let mut v_word = V::Undef;
    let mut v_words = V::Undef;
    let mut v_turn = V::Undef;
    if rt::truthy(&crate::memory::relations::_person_from_pronoun(&[v_low.clone(), v_memory.clone(), rt::default(crate::memory::relations::n::G__person_from_pronoun, 2)])?) {
        return Ok(V::Bool(true));
    }
    v_held = { let o430 = v_memory.clone(); if rt::truthy(&o430) { o430 } else { V::dict(rt::Dict::default()) } };
    v_theirs = if rt::isa(&rt::get(&v_held, rt::k(K + 8 /* user */))?, &[B::dict]) { rt::get(&v_held, rt::k(K + 8 /* user */))? } else { V::dict(rt::Dict::default()) };
    if { let mut r432 = false;
    'g432: for x433 in rt::iter(&{ let o434 = rt::get(&v_theirs, rt::k(K + 110 /* pets */))?; if rt::truthy(&o434) { o434 } else { V::list(vec![]) } })? {
    let v_pet = x433;
    if rt::isa(&v_pet, &[B::dict]) { r432 = true; break 'g432; }
    }
r432 } {
        return Ok(V::Bool(true));
    }
    v_fits = V::None;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 220 /* \\b(?:she|shes|she's|her)\\b */).clone(), { let o435 = v_low.clone(); if rt::truthy(&o435) { o435 } else { rt::k(K + 1 /*  */).clone() } }, V::Int(2)], &[])?) {
        v_fits = rt::g(crate::memory::facts::n::G_SHE);
    } else {
        if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 221 /* \\b(?:he|hes|he's|his)\\b */).clone(), { let o436 = v_low.clone(); if rt::truthy(&o436) { o436 } else { rt::k(K + 1 /*  */).clone() } }, V::Int(2)], &[])?) {
            v_fits = rt::g(crate::memory::facts::n::G_HE);
        }
    }
    if rt::truthy(&v_fits) {
        v_said = rt::join(rt::k(K + 0 /*   */), { let mut l437: Vec<V> = Vec::new();
        for x438 in rt::iter(&rt::slice(&{ let o439 = rt::get(&v_held, rt::k(K + 11 /* turns */))?; if rt::truthy(&o439) { o439 } else { V::list(vec![]) } }, &V::Int(-4), &V::None, &V::None)?)? {
        let v_turn = x438;
        l437.push(rt::lower(&rt::str(&{ let o440 = rt::get(&{ let o442 = v_turn.clone(); if rt::truthy(&o442) { o442 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* user */))?; if rt::truthy(&o440) { o440 } else { rt::k(K + 1 /*  */).clone() } }))?);
        }
l437 })?;
        'l444: for x443 in rt::iter(&rt::b(B::sorted, &[rt::method(&rt::g(n::G_PERSON_WORDS), "union", &[rt::g(n::G_CHILD)], &[])?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
            v_word = x443;
            if !rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 13 /* \\b */), &v_word)?, rt::k(K + 13 /* \\b */))?, v_said.clone()], &[])?) {
                continue 'l444;
            }
            if rt::truthy(&crate::memory::relations::_pronoun_fits(&[v_word.clone(), v_fits.clone()])?) {
                return Ok(V::Bool(true));
            }
        }
    }
    if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 222 /* \\b(?:they|theyre|they're|them|their|theirs|those|these)\\b */).clone(), { let o445 = v_low.clone(); if rt::truthy(&o445) { o445 } else { rt::k(K + 1 /*  */).clone() } }, V::Int(2)], &[])?) {
        return Ok(V::Bool(false));
    }
    v_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 50 /* [a-z']+ */).clone(), { let o446 = v_low.clone(); if rt::truthy(&o446) { o446 } else { rt::k(K + 1 /*  */).clone() } }], &[])?], &[])?;
    'l449: for x447 in rt::iter(&rt::slice(&{ let o448 = rt::get(&v_held, rt::k(K + 11 /* turns */))?; if rt::truthy(&o448) { o448 } else { V::list(vec![]) } }, &V::Int(-4), &V::None, &V::None)?)? {
        v_turn = x447;
        let z450 = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 50 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o451 = rt::get(&{ let o453 = v_turn.clone(); if rt::truthy(&o453) { o453 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* user */))?; if rt::truthy(&o451) { o451 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?], &[])?;
        rt::ior(&mut v_words, &z450)?;
    }
    'l455: for x454 in rt::iter(&v_words)? {
        v_word = x454;
        if (rt::contains(&rt::g(n::G_PERSON_GROUP), &v_word)? || rt::contains(&rt::g(n::G_CHILD), &v_word)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool({ let mut r456 = false;
    'g456: for x457 in rt::iter(&{ let o458 = rt::get(&v_held, rt::k(K + 223 /* others */))?; if rt::truthy(&o458) { o458 } else { V::list(vec![]) } })? {
    let v_entry = x457;
    if !rt::isa(&v_entry, &[B::dict]) { continue; }
    if (rt::truthy(&rt::strip(&rt::str(&{ let o459 = rt::get(&v_entry, rt::k(K + 7 /* who */))?; if rt::truthy(&o459) { o459 } else { rt::k(K + 1 /*  */).clone() } }))?) && !rt::truthy(&rt::method(&rt::str(&rt::get(&v_entry, rt::k(K + 7 /* who */))?), "endswith", &[rt::k(K + 3 /* s */).clone()], &[])?)) { r456 = true; break 'g456; }
    }
r456 }));
}
static SIG__the_pronoun_points_at_somebody: rt::Sig = rt::Sig { name: "_the_pronoun_points_at_somebody", params: &["low", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the line before this one said somebody is doing the person harm.
///
/// "the kids at school pick on her" is a line about one person, and the store keeps nobody from
/// it because she is only "her" - so the next line's "she" points at that person and at nobody
/// else. This is the same room `_heavy` reads, for a line that names a figure instead of a fact.
pub fn _somebody_was_being_hurt(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { V::list({ let mut l460: Vec<V> = Vec::new();
    for x461 in rt::iter(&{ let o462 = rt::get(&v_memory, rt::k(K + 11 /* turns */))?; if rt::truthy(&o462) { o462 } else { V::list(vec![]) } })? {
    let v_turn = x461;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l460.push(v_turn.clone());
    }
l460 }) } else { V::list(vec![]) };
    if !rt::truthy(&v_turns) {
        return Ok(V::Bool(false));
    }
    return Ok(self::reads_as_cruelty(&[rt::str(&{ let o463 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 8 /* user */))?; if rt::truthy(&o463) { o463 } else { rt::k(K + 1 /*  */).clone() } })])?);
}
static SIG__somebody_was_being_hurt: rt::Sig = rt::Sig { name: "_somebody_was_being_hurt", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The question that asks who an age or a height belongs to, or None.
///
/// Only for a reading that names nobody: "an age, of a person" with no person in it. The store
/// keeps "my son is 9" against the son and drops "hes 9" when the chat holds no "he", so the
/// note for the second one is about a fact nobody kept. `_person_from_pronoun` is the reader the
/// store itself uses, so a chat that has the person - "my son is called tom" then "hes 9" - is
/// left to the receipt it deserves.
pub fn _who_the_figure_is(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_found = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_low = a[2].clone();
    let mut v_entries = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_figure = V::Undef;
    let mut v_pron = V::Undef;
    let mut v_said = V::Undef;
    v_entries = if rt::isa(&v_found, &[B::dict]) { rt::get(&v_found, rt::k(K + 223 /* others */))? } else { V::None };
    if !rt::truthy(&v_entries) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_SOMEONE_MILESTONE), "search", &[{ let o464 = v_low.clone(); if rt::truthy(&o464) { o464 } else { rt::k(K + 1 /*  */).clone() } }], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_DATE_STILL_TO_COME), "search", &[{ let o465 = v_low.clone(); if rt::truthy(&o465) { o465 } else { rt::k(K + 1 /*  */).clone() } }], &[])?)) {
        return Ok(V::None);
    }
    'l467: for x466 in rt::iter(&v_entries)? {
        v_entry = x466;
        if (!rt::isa(&v_entry, &[B::dict]) || rt::truthy(&rt::get(&v_entry, rt::k(K + 7 /* who */))?)) {
            continue 'l467;
        }
        v_figure = { let o468 = rt::get(&v_entry, rt::k(K + 6 /* age */))?; if rt::truthy(&o468) { o468 } else { rt::get(&v_entry, rt::k(K + 224 /* height */))? } };
        if !rt::truthy(&v_figure) {
            continue 'l467;
        }
        if (rt::truthy(&rt::get(&v_entry, rt::k(K + 225 /* pronoun */))?) && rt::truthy(&self::_the_pronoun_points_at_somebody(&[v_low.clone(), v_memory.clone()])?)) {
            return Ok(V::None);
        }
        if (rt::truthy(&rt::get(&v_entry, rt::k(K + 225 /* pronoun */))?) && rt::truthy(&self::_somebody_was_being_hurt(&[v_memory.clone()])?)) {
            v_pron = rt::lower(&rt::strip(&rt::str(&{ let o469 = rt::get(&v_entry, rt::k(K + 225 /* pronoun */))?; if rt::truthy(&o469) { o469 } else { rt::k(K + 1 /*  */).clone() } }))?)?;
            v_said = if rt::isa(&v_figure, &[B::int]) { rt::rem(rt::k(K + 226 /* %s's %s */), &V::tuple(vec![v_pron.clone(), v_figure.clone()]))? } else { rt::k(K + 1 /*  */).clone() };
            if rt::truthy(&v_said) {
                return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_HEAVY_FRAMES), v_memory.clone(), v_low.clone()])?, "format", &[], &[("thing", v_said.clone()), ("Thing", rt::add(&rt::method(&rt::slice(&v_said, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?)])?);
            }
            return Ok(V::None);
        }
        if (rt::isa(&v_figure, &[B::int]) && rt::truthy(&v_figure)) {
            return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_WHO_THE_FIGURE_IS), v_memory.clone(), v_low.clone()])?, "format", &[], &[("figure", rt::str(&v_figure)), ("Figure", rt::str(&v_figure))])?);
        }
        return Ok(crate::compose::pick(&[rt::g(n::G_WHO_IS_IT), v_memory.clone(), v_low.clone()])?);
    }
    return Ok(V::None);
}
static SIG__who_the_figure_is: rt::Sig = rt::Sig { name: "_who_the_figure_is", params: &["found", "memory", "low"], positional: 3, vararg: false, kwarg: false };

/// The question that asks what a bare "them" names, or None.
///
/// Only while the chat holds nothing: once there are turns, "them" points at something the
/// person said, and a chat that has a thing in it is not this reader's business.
pub fn _what_the_pointer_is(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_read = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_count = V::Undef;
    let mut v_counted = V::Undef;
    if rt::truthy(&self::_the_chat_holds_something(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_POINTS_BACK), "search", &[{ let o470 = v_read.clone(); if rt::truthy(&o470) { o470 } else { rt::k(K + 1 /*  */).clone() } }], &[])?) {
        return Ok(V::None);
    }
    v_count = rt::method(&rt::g(n::G_A_COUNT_OF_THEM), "search", &[{ let o471 = v_read.clone(); if rt::truthy(&o471) { o471 } else { rt::k(K + 1 /*  */).clone() } }], &[])?;
    if rt::truthy(&v_count) {
        v_counted = rt::method(&v_count, "group", &[V::Int(1)], &[])?;
        return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_WHAT_OF_THEM), v_memory.clone(), v_read.clone()])?, "format", &[], &[("Count", rt::add(&rt::method(&rt::slice(&v_counted, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_counted, &V::Int(1), &V::None, &V::None)?)?)])?);
    }
    return Ok(crate::compose::pick(&[rt::g(n::G_WHICH_ONES), v_memory.clone(), v_read.clone()])?);
}
static SIG__what_the_pointer_is: rt::Sig = rt::Sig { name: "_what_the_pointer_is", params: &["read", "memory"], positional: 2, vararg: false, kwarg: false };

/// The frames that suit the kind of condition being wondered about.
pub fn _the_route_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_family = V::Undef;
    let mut v_frames = V::Undef;
    v_low = rt::lower(&v_thing)?;
    'l473: for x472 in rt::iter(&rt::g(n::G_CONDITION_FAMILIES))? {
        let w474 = x472;
        let u474 = rt::unpack(&w474, 2)?;
        v_family = u474[0].clone();
        v_frames = u474[1].clone();
        if (!rt::is_none(&v_family) && rt::truthy(&rt::method(&v_family, "search", &[v_low.clone()], &[])?)) {
            return Ok(v_frames.clone());
        }
    }
    return Ok(rt::index(&rt::index(&rt::g(n::G_CONDITION_FAMILIES), &V::Int(-1))?, &V::Int(1))?);
}
static SIG__the_route_for: rt::Sig = rt::Sig { name: "_the_route_for", params: &["thing"], positional: 1, vararg: false, kwarg: false };

/// Whether the entry that answered the line is about this thing at all.
///
/// "i think i have an eating disorder" reached an entry about cities, so a card being in reach
/// is not the same as the card being about the worry. An entry that will not say is taken at its
/// word.
pub fn _the_entry_names(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_entry = a[0].clone();
    let mut v_head = a[1].clone();
    let mut v_keys = V::Undef;
    let mut v_word = V::Undef;
    v_keys = rt::b(B::getattr_, &[v_entry.clone(), rt::k(K + 227 /* key */).clone(), rt::k(K + 61).clone()], &[])?;
    if !rt::truthy(&v_keys) {
        return Ok(V::Bool(true));
    }
    if rt::contains(&v_keys, &v_head)? {
        return Ok(V::Bool(true));
    }
    'l476: for x475 in rt::iter(&v_keys)? {
        v_word = x475;
        if (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))? && (rt::eq(&rt::slice(&v_word, &V::None, &V::Int(4), &V::None)?, &rt::slice(&v_head, &V::None, &V::Int(4), &V::None)?) || rt::eq(&rt::slice(&v_word, &V::None, &V::Int(5), &V::None)?, &rt::slice(&v_head, &V::None, &V::Int(5), &V::None)?))) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_entry_names: rt::Sig = rt::Sig { name: "_the_entry_names", params: &["entry", "head"], positional: 2, vararg: false, kwarg: false };

/// The answer to "i think i have <condition>", or "" when this is not that line.
///
/// Only the lines nothing else can answer come here: a line the knowledge base has an entry
/// for is answered from it ("i think i have gout" is answered about gout), and a symptom word
/// is the bad-news or chat pool's turn ("a chest infection" keeps its own answer).
pub fn _a_condition_they_wonder_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_match = V::Undef;
    let mut v_words = V::Undef;
    let mut v_article = V::Undef;
    let mut v_head = V::Undef;
    let mut v_initials = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_phrase = V::Undef;
    if (!rt::truthy(&v_clean) || rt::truthy(&rt::method(&rt::g(n::G_A_WONDER_SAID_NO), "search", &[v_clean.clone()], &[])?)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_match = rt::method(&rt::g(n::G_A_WONDERED_CONDITION), "search", &[v_clean.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_words = rt::split(&rt::method(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 60 /* thing */).clone()], &[])?)?)?], &[])?, "strip", &[rt::k(K + 228 /* -'  */).clone()], &[])?)?;
    if !rt::truthy(&v_words) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_article = if rt::contains(&rt::g(n::G_WITH_AN_ARTICLE), &rt::index(&v_words, &V::Int(0))?)? { rt::index(&v_words, &V::Int(0))? } else { rt::k(K + 1 /*  */).clone() };
    if rt::truthy(&v_article) {
        v_words = rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?;
    }
    if !rt::truthy(&v_words) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_head = rt::index(&v_words, &V::Int(-1))?;
    if (rt::contains(&rt::g(n::G_NOT_A_THING), &v_head)? || rt::truthy(&rt::method(&v_head, "isdigit", &[], &[])?)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if ({ let mut r477 = false;
    'g477: for x478 in rt::iter(&v_words)? {
    let v_word = x478;
    if rt::contains(&rt::g(n::G_NUMBER_WORDS), &v_word)? { r477 = true; break 'g477; }
    }
r477 } || { let mut r479 = false;
    'g479: for x480 in rt::iter(&v_head)? {
    let v_ch = x480;
    if rt::truthy(&rt::method(&v_ch, "isdigit", &[], &[])?) { r479 = true; break 'g479; }
    }
r479 }) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if ({ let mut r481 = false;
    'g481: for x482 in rt::iter(&v_words)? {
    let v_word = x482;
    if rt::contains(&rt::g(n::G_VERBISH), &v_word)? { r481 = true; break 'g481; }
    }
r481 } && !rt::truthy(&rt::method(&rt::g(n::G_A_CONDITION_KIND), "search", &[v_head.clone()], &[])?)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_initials = V::Bool(rt::contains(&rt::g(n::G_CONDITION_INITIALS), &v_head)?);
    if (rt::truthy(&v_article) && !(rt::truthy(&rt::method(&rt::g(n::G_A_CONDITION_KIND), "search", &[v_head.clone()], &[])?) || rt::truthy(&v_initials))) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if rt::truthy(&crate::compose::badnews::reads_like_a_symptom(&[rt::lower(&v_clean)?])?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_entry = crate::memory::topics::an_entry_for(&[v_clean.clone()])?;
    if (!rt::is_none(&v_entry) && rt::truthy(&self::_the_entry_names(&[v_entry.clone(), v_head.clone()])?)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_phrase = rt::method(rt::k(K + 0 /*   */), "join", &[V::list({ let mut l483: Vec<V> = Vec::new();
    for x484 in rt::iter(&v_words)? {
    let v_word = x484;
    l483.push(if rt::truthy(&v_initials) { rt::method(&v_head, "upper", &[], &[])? } else { v_word.clone() });
    }
l483 })], &[])?;
    if rt::truthy(&v_article) {
        v_phrase = rt::add(&rt::add(&v_article, rt::k(K + 0 /*   */))?, &v_phrase)?;
    }
    return Ok(rt::method(&crate::compose::pick(&[self::_the_route_for(&[v_phrase.clone()])?, v_memory.clone(), v_phrase.clone()])?, "format", &[], &[("thing", v_phrase.clone())])?);
}
static SIG__a_condition_they_wonder_about: rt::Sig = rt::Sig { name: "_a_condition_they_wonder_about", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// A thing they have, said back: "i have a bike" -> "Noted: you have a bike".
///
/// Only when the line is the thing and nothing else: the thing word has to be a thing (not a
/// feeling, an idea, a question or a body that hurts), and what is behind it is the rest of the
/// line or nothing.
pub fn _a_thing_they_have(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_read = V::Undef;
    let mut v_match = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_what = V::Undef;
    let mut v_pointer = V::Undef;
    v_read = { let o485 = self::_spoken(&[self::_repairs(&[v_clean.clone(), v_memory.clone()])?])?; if rt::truthy(&o485) { o485 } else { v_clean.clone() } };
    v_match = rt::method(&rt::g(n::G_HAVE_THING), "search", &[v_read.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_thing = rt::method(&rt::lower(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?, "strip", &[rt::k(K + 218 /* -' */).clone()], &[])?;
    if (!rt::truthy(&v_thing) || rt::contains(&rt::g(n::G_NOT_A_THING), &v_thing)? || rt::truthy(&rt::method(&v_thing, "isdigit", &[], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&self::_about_a_body(&[v_read.clone(), v_memory.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_PLACED_IN_THE_PAST), "search", &[v_read.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_HABIT), "search", &[v_read.clone()], &[])?) {
        return Ok(V::None);
    }
    v_what = self::_echo(&[v_clean.clone(), v_memory.clone()])?;
    if !rt::truthy(&v_what) {
        return Ok(V::None);
    }
    v_pointer = self::_what_the_pointer_is(&[v_read.clone(), v_memory.clone()])?;
    if rt::truthy(&v_pointer) {
        return Ok(v_pointer.clone());
    }
    return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_FRAMES), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?, "format", &[], &[("thing", v_what.clone()), ("Thing", rt::add(&rt::method(&rt::slice(&v_what, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_what, &V::Int(1), &V::None, &V::None)?)?)])?);
}
static SIG__a_thing_they_have: rt::Sig = rt::Sig { name: "_a_thing_they_have", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether a stated budget is money to spend on a thing rather than a month to live inside.
///
/// Asked once, where the budget frame is chosen, so every way of stating a budget gets the same
/// reading: the period decides it when the line names one, and otherwise the conversation does.
pub fn _a_spending_budget(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_recent = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_topic = V::Undef;
    let mut v_said = V::Undef;
    let mut v_others = V::Undef;
    let mut v_line = V::Undef;
    if (rt::truthy(&rt::method(&rt::g(n::G_PERIOD), "search", &[{ let o486 = v_clean.clone(); if rt::truthy(&o486) { o486 } else { rt::k(K + 1 /*  */).clone() } }], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_SPAN_OF_TIME), "search", &[{ let o487 = v_clean.clone(); if rt::truthy(&o487) { o487 } else { rt::k(K + 1 /*  */).clone() } }], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(crate::memory::facts::n::G_INTENDED_SPEND), "search", &[{ let o488 = v_clean.clone(); if rt::truthy(&o488) { o488 } else { rt::k(K + 1 /*  */).clone() } }], &[])?) || rt::truthy(&rt::method(&rt::g(crate::memory::facts::n::G_THE_THING_MAY_COST), "search", &[{ let o489 = v_clean.clone(); if rt::truthy(&o489) { o489 } else { rt::k(K + 1 /*  */).clone() } }], &[])?) || rt::truthy(&rt::method(&rt::g(crate::memory::facts::n::G_ALL_I_CAN_DO), "search", &[{ let o490 = v_clean.clone(); if rt::truthy(&o490) { o490 } else { rt::k(K + 1 /*  */).clone() } }], &[])?)) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_FOR_A_THING), "search", &[{ let o491 = v_clean.clone(); if rt::truthy(&o491) { o491 } else { rt::k(K + 1 /*  */).clone() } }], &[])?) {
        return Ok(V::Bool(true));
    }
    v_recent = V::list(vec![{ let o492 = v_clean.clone(); if rt::truthy(&o492) { o492 } else { rt::k(K + 1 /*  */).clone() } }]);
    'l495: for x493 in rt::iter(&if rt::isa(&v_memory, &[B::dict]) { rt::slice(&{ let o494 = rt::get(&v_memory, rt::k(K + 11 /* turns */))?; if rt::truthy(&o494) { o494 } else { V::list(vec![]) } }, &V::Int(-3), &V::None, &V::None)? } else { V::list(vec![]) })? {
        v_turn = x493;
        if rt::isa(&v_turn, &[B::dict]) {
            let _ = rt::method(&v_recent, "append", &[rt::str(&{ let o496 = rt::get(&v_turn, rt::k(K + 8 /* user */))?; if rt::truthy(&o496) { o496 } else { rt::k(K + 1 /*  */).clone() } })], &[])?;
        }
    }
    'l499: for x497 in rt::iter(&if rt::isa(&v_memory, &[B::dict]) { rt::slice(&{ let o498 = rt::get(&v_memory, rt::k(K + 229 /* topics */))?; if rt::truthy(&o498) { o498 } else { V::list(vec![]) } }, &V::Int(-2), &V::None, &V::None)? } else { V::list(vec![]) })? {
        v_topic = x497;
        if rt::isa(&v_topic, &[B::dict]) {
            let _ = rt::method(&v_recent, "append", &[rt::str(&{ let o500 = rt::get(&v_topic, rt::k(K + 119 /* text */))?; if rt::truthy(&o500) { o500 } else { rt::k(K + 1 /*  */).clone() } })], &[])?;
        }
    }
    v_said = rt::lower(&rt::strip(&{ let o501 = v_clean.clone(); if rt::truthy(&o501) { o501 } else { rt::k(K + 1 /*  */).clone() } })?)?;
    v_others = V::list({ let mut l502: Vec<V> = Vec::new();
    for x503 in rt::iter(&v_recent)? {
    let v_line = x503;
    if !!rt::eq(&rt::lower(&rt::strip(&v_line)?)?, &v_said) { continue; }
    l502.push(v_line.clone());
    }
l502 });
    if rt::truthy(&rt::method(&rt::g(n::G_RAISED), "search", &[{ let o504 = v_clean.clone(); if rt::truthy(&o504) { o504 } else { rt::k(K + 1 /*  */).clone() } }], &[])?) {
        'l506: for x505 in rt::iter(&v_others)? {
            v_line = x505;
            if (rt::truthy(&rt::method(&rt::g(n::G_FOR_A_THING), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_BUYING), "search", &[v_line.clone()], &[])?)) {
                return Ok(V::Bool(true));
            }
            if (rt::truthy(&rt::method(&rt::g(n::G_PERIOD), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_SPAN_OF_TIME), "search", &[v_line.clone()], &[])?)) {
                return Ok(V::Bool(false));
            }
        }
    }
    if rt::truthy(&rt::method(&rt::g(n::G_MONEY), "search", &[rt::lower(&rt::method(rt::k(K + 0 /*   */), "join", &[v_others.clone()], &[])?)?], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_BUYING), "search", &[rt::lower(&rt::method(rt::k(K + 0 /*   */), "join", &[v_recent.clone()], &[])?)?], &[])?)));
}
static SIG__a_spending_budget: rt::Sig = rt::Sig { name: "_a_spending_budget", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// Which set of endings this fact wants: a limit is answered with what the bot does with it.
pub fn _frames(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_found = a[0].clone();
    let mut v_heavy = a[1].clone();
    let mut v_clean = a[2].clone();
    let mut v_memory = a[3].clone();
    let mut v_condition = V::Undef;
    let mut v_step = V::Undef;
    let mut v_coming = V::Undef;
    if rt::truthy(&rt::get(&v_found, rt::k(K + 230 /* budget */))?) {
        return Ok(if rt::truthy(&self::_a_spending_budget(&[v_clean.clone(), v_memory.clone()])?) { rt::g(n::G_SPENDING_FRAMES) } else { rt::g(n::G_BUDGET_FRAMES) });
    }
    v_condition = rt::lower(&rt::str(&{ let o507 = rt::get(&v_found, rt::k(K + 138 /* condition */))?; if rt::truthy(&o507) { o507 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if rt::contains(&rt::g(n::G_CONDITION_FOOD), &v_condition)? {
        return Ok(rt::g(n::G_CONDITION_FRAMES));
    }
    if (rt::truthy(&rt::get(&v_found, rt::k(K + 231 /* diet */))?) || rt::truthy(&rt::get(&v_found, rt::k(K + 135 /* allergies */))?)) {
        if rt::contains(&rt::lower(&rt::str(&{ let o508 = rt::get(&v_found, rt::k(K + 231 /* diet */))?; if rt::truthy(&o508) { o508 } else { rt::k(K + 1 /*  */).clone() } }))?, rt::k(K + 232 /* alcohol */))? {
            return Ok(rt::g(n::G_DRINK_FRAMES));
        }
        return Ok(rt::g(n::G_FOOD_FRAMES));
    }
    if (rt::truthy(&v_heavy) && !rt::truthy(&self::_just_a_liking(&[v_found.clone()])?)) {
        return Ok(if rt::truthy(&self::_about_the_family(&[v_found.clone()])?) { rt::g(n::G_HEAVY_FRAMES) } else { rt::g(n::G_STILL_FRAMES) });
    }
    if { let mut r509 = false;
    'g509: for x510 in rt::iter(&{ let o511 = rt::get(&v_found, rt::k(K + 223 /* others */))?; if rt::truthy(&o511) { o511 } else { V::list(vec![]) } })? {
    let v_entry = x510;
    if (rt::isa(&v_entry, &[B::dict]) && rt::truthy(&rt::get(&v_entry, rt::k(K + 135 /* allergies */))?)) { r509 = true; break 'g509; }
    }
r509 } {
        return Ok(rt::g(n::G_OTHER_LIMIT_FRAMES));
    }
    if rt::truthy(&self::_about_someone_else(&[v_found.clone(), v_clean.clone()])?) {
        if rt::truthy(&rt::method(&rt::g(n::G_SOMEONE_GOOD), "search", &[rt::str(&{ let o512 = v_clean.clone(); if rt::truthy(&o512) { o512 } else { rt::k(K + 1 /*  */).clone() } })], &[])?) {
            return Ok(rt::g(n::G_SOMEONE_TAIL));
        }
        if rt::truthy(&self::_the_milestone(&[v_clean.clone()])?) {
            return Ok(rt::g(n::G_SOMEONE_MILESTONE_TAIL));
        }
        if rt::truthy(&self::_a_visit(&[v_clean.clone()])?) {
            return Ok(rt::g(n::G_VISIT_TAIL));
        }
    }
    if rt::truthy(&self::_a_workplace(&[v_found.clone(), v_heavy.clone(), v_memory.clone()])?) {
        v_step = rt::rem(&V::int(rt::len(&{ let o513 = v_clean.clone(); if rt::truthy(&o513) { o513 } else { rt::k(K + 1 /*  */).clone() } })?), &V::int(rt::len(&rt::g(n::G_WORK_FRAMES))?))?;
        return Ok(rt::add(&rt::slice(&rt::g(n::G_WORK_FRAMES), &v_step, &V::None, &V::None)?, &rt::slice(&rt::g(n::G_WORK_FRAMES), &V::None, &v_step, &V::None)?)?);
    }
    v_coming = self::_a_day_coming(&[v_clean.clone()])?;
    if rt::truthy(&v_coming) {
        return Ok(v_coming.clone());
    }
    if (rt::truthy(&self::_only_a_liking(&[v_found.clone()])?) && rt::truthy(&self::a_liked_thing(&[v_found.clone()])?) && rt::truthy(&self::_a_like_of_one_thing(&[v_clean.clone(), v_memory.clone()])?)) {
        v_step = rt::rem(&V::int(rt::len(&{ let o514 = v_clean.clone(); if rt::truthy(&o514) { o514 } else { rt::k(K + 1 /*  */).clone() } })?), &V::int(rt::len(&rt::g(n::G_LIKES_FRAMES))?))?;
        return Ok(rt::add(&rt::slice(&rt::g(n::G_LIKES_FRAMES), &v_step, &V::None, &V::None)?, &rt::slice(&rt::g(n::G_LIKES_FRAMES), &V::None, &v_step, &V::None)?)?);
    }
    return Ok(rt::g(n::G_FRAMES));
}
static SIG__frames: rt::Sig = rt::Sig { name: "_frames", params: &["found", "heavy", "clean", "memory"], positional: 4, vararg: false, kwarg: false };

/// Whether the line's fact is about a person of theirs rather than about the person typing.
///
/// A win of their own is answered by the composer's own good-news pools (`reads_as_good_news`
/// declines it here), so only somebody else's is read: their son, their mum, their neighbour.
pub fn _about_someone_else(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_found = a[0].clone();
    let mut v_clean = a[1].clone();
    let mut v_key = V::Undef;
    'l516: for x515 in rt::iter(rt::k(K + 233))? {
        v_key = x515;
        if rt::truthy(&rt::get(&{ let o518 = v_found.clone(); if rt::truthy(&o518) { o518 } else { V::dict(rt::Dict::default()) } }, &v_key)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_THEIRS), "search", &[rt::str(&{ let o519 = v_clean.clone(); if rt::truthy(&o519) { o519 } else { rt::k(K + 1 /*  */).clone() } })], &[])?)));
}
static SIG__about_someone_else: rt::Sig = rt::Sig { name: "_about_someone_else", params: &["found", "clean"], positional: 2, vararg: false, kwarg: false };

/// Whether the line is a visit announced, rather than a lift or a question.
///
/// A question is not news ("when is my sister coming" asks the bot what it cannot know), and the
/// errand on the way past is not a visit ("my mum is coming to pick me up").
pub fn _a_visit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::str(&{ let o520 = v_clean.clone(); if rt::truthy(&o520) { o520 } else { rt::k(K + 1 /*  */).clone() } });
    if (!rt::truthy(&rt::strip(&v_said)?) || rt::truthy(&rt::method(&rt::method(&v_said, "rstrip", &[], &[])?, "endswith", &[rt::k(K + 39 /* ? */).clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NOT_A_VISIT), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::b(B::re_match, &[rt::k(K + 234 /* \\s*(?:when|what|how|why|where|who|is|are|does|do|will|did)\\b */).clone(), v_said.clone(), V::Int(2)], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_SOMEONE_COMING), "search", &[v_said.clone()], &[])?)));
}
static SIG__a_visit: rt::Sig = rt::Sig { name: "_a_visit", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// A round birthday or an anniversary of somebody else's, which is not the same as an age.
///
/// "my son is 9" is a fact to keep; "my mum is 70 next week" is a thing people make something
/// of, and "my son got a prize at school" is news rather than a milestone.
pub fn _the_milestone(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_SOMEONE_MILESTONE), "search", &[rt::str(&{ let o521 = v_clean.clone(); if rt::truthy(&o521) { o521 } else { rt::k(K + 1 /*  */).clone() } })], &[])?)));
}
static SIG__the_milestone: rt::Sig = rt::Sig { name: "_the_milestone", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// Whether the line told the bot where the person works, and nothing else.
///
/// Only the place the work is in: the store keeps it beside the job ("in a warehouse", "at
/// tesco"), so those words are the tell. A line that files something else as well - an age, a
/// pet, a place they live - keeps the plain frames, because the thing said back is then two
/// facts and a workplace ending answers only one of them. A hard week two turns back keeps its
/// own endings as well: there the apology is the reply, whatever was filed.
pub fn _a_workplace(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_found = a[0].clone();
    let mut v_heavy = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_rest = V::Undef;
    let mut v_frame = V::Undef;
    let mut v_known = V::Undef;
    if (rt::truthy(&v_heavy) || !rt::isa(&v_found, &[B::dict]) || !rt::truthy(&rt::get(&v_found, rt::k(K + 217 /* job */))?)) {
        return Ok(V::Bool(false));
    }
    v_rest = V::list({ let mut l522: Vec<V> = Vec::new();
    for x523 in rt::iter(&rt::method(&v_found, "items", &[], &[])?)? {
    let u524 = rt::unpack(&x523, 2)?;
    let v_key = u524[0].clone();
    let v_value = u524[1].clone();
    if !(rt::truthy(&v_value) && !rt::eq_str(&v_key, "job") && !rt::truthy(&rt::method(&v_key, "endswith", &[rt::k(K + 63 /* _frame */).clone()], &[])?)) { continue; }
    l522.push(v_key.clone());
    }
l522 });
    if rt::truthy(&v_rest) {
        return Ok(V::Bool(false));
    }
    v_frame = rt::k(K + 1 /*  */).clone();
    if rt::isa(&v_memory, &[B::dict]) {
        v_known = if rt::isa(&rt::get(&v_memory, rt::k(K + 8 /* user */))?, &[B::dict]) { rt::get(&v_memory, rt::k(K + 8 /* user */))? } else { V::dict(rt::Dict::default()) };
        v_frame = rt::lower(&rt::strip(&rt::str(&{ let o526 = rt::get(&v_known, rt::k(K + 235 /* job_frame */))?; if rt::truthy(&o526) { o526 } else { rt::k(K + 1 /*  */).clone() } }))?)?;
    }
    return Ok(V::Bool((rt::truthy(&v_frame) && rt::contains(&rt::g(n::G_WORK_PLACE), &rt::index(&rt::split(&v_frame)?, &V::Int(0))?)?)));
}
static SIG__a_workplace: rt::Sig = rt::Sig { name: "_a_workplace", params: &["found", "heavy", "memory"], positional: 3, vararg: false, kwarg: false };

/// Whether the fact filed is about a person of theirs rather than a pet, a job or a taste.
///
/// "my son is 9" after a death is the family the death named, and the apology belongs on it.
/// "i have two cats" and "i work in a shop" are the person telling you about their life, and the
/// apology there says the cats are part of the pile.
pub fn _about_the_family(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_found = a[0].clone();
    return Ok(V::Bool({ let mut r527 = false;
    'g527: for x528 in rt::iter(&rt::g(n::G_FAMILY))? {
    let v_key = x528;
    if rt::truthy(&rt::get(&{ let o530 = v_found.clone(); if rt::truthy(&o530) { o530 } else { V::dict(rt::Dict::default()) } }, &v_key)?) { r527 = true; break 'g527; }
    }
r527 }));
}
static SIG__about_the_family: rt::Sig = rt::Sig { name: "_about_the_family", params: &["found"], positional: 1, vararg: false, kwarg: false };

/// Whether the only thing this line filed is a taste, which is not something that lands.
///
/// "i love pasta" two turns after a death was answered "You love pasta — I'm sorry it's all coming
/// at once", which reads as a mistake: a liking is not one more thing on a person's plate, and it
/// is not what the room of a hard week changes. Anything else in the line (an age, a pet, a job)
/// can be that, and keeps the heavy ending.
pub fn _just_a_liking(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_found = a[0].clone();
    let mut v_rest = V::Undef;
    v_rest = V::set({ let mut t531 = rt::Set::default();
    for x532 in rt::iter(&rt::method(&{ let o534 = v_found.clone(); if rt::truthy(&o534) { o534 } else { V::dict(rt::Dict::default()) } }, "items", &[], &[])?)? {
    let u535 = rt::unpack(&x532, 2)?;
    let v_key = u535[0].clone();
    let v_value = u535[1].clone();
    if !(rt::truthy(&v_value) && !rt::eq_str(&v_key, "tastes") && !rt::truthy(&rt::method(&v_key, "endswith", &[rt::k(K + 63 /* _frame */).clone()], &[])?)) { continue; }
    let y531 = v_key.clone();
    rt::set_put(&mut t531, y531)?;
    }
t531 });
    return Ok(V::Bool((rt::truthy(&rt::get(&{ let o537 = v_found.clone(); if rt::truthy(&o537) { o537 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 64 /* tastes */))?) && !rt::truthy(&v_rest))));
}
static SIG__just_a_liking: rt::Sig = rt::Sig { name: "_just_a_liking", params: &["found"], positional: 1, vararg: false, kwarg: false };

/// Whether the last few turns hold a death, a separation or harm somebody is doing.
///
/// Only the recent turns: a funeral six turns ago has been answered, and a fact told now is
/// not still being said through it. A line that is itself a loss or bad news is guarded where
/// it arrives, so this is only about the room the next fact is said in.
pub fn _heavy(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    'l540: for x538 in rt::iter(&rt::slice(&{ let o539 = rt::get(&v_memory, rt::k(K + 11 /* turns */))?; if rt::truthy(&o539) { o539 } else { V::list(vec![]) } }, &rt::neg(&rt::g(n::G_HEAVY_TURNS))?, &V::None, &V::None)?)? {
        v_turn = x538;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l540;
        }
        v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o541 = rt::get(&v_turn, rt::k(K + 8 /* user */))?; if rt::truthy(&o541) { o541 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
        if !rt::truthy(&v_said) {
            continue 'l540;
        }
        if (rt::truthy(&crate::compose::loss::reads_as_loss(&[v_said.clone(), V::None, V::Bool(false)])?) || rt::truthy(&rt::method(&rt::g(n::G_SEPARATION), "search", &[rt::lower(&v_said)?], &[])?) || rt::truthy(&self::reads_as_cruelty(&[v_said.clone()])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__heavy: rt::Sig = rt::Sig { name: "_heavy", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Whether the understanding engine read the line as telling the bot something.
pub fn _statement(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = V::Undef;
    let mut v_kind = V::Undef;
    v_understood = rt::get(&v_memory, rt::k(K + 94 /* understood */))?;
    v_kind = if rt::isa(&v_understood, &[B::dict]) { rt::get(&v_understood, rt::k(K + 236 /* kind */))? } else { V::None };
    if (rt::isa(&v_kind, &[B::str]) && rt::truthy(&v_kind)) {
        return Ok(V::Bool(rt::contains(rt::k(K + 237), &v_kind)?));
    }
    return Ok(V::Bool(true));
}
static SIG__statement: rt::Sig = rt::Sig { name: "_statement", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Whether bot/compose/loss.py reads a death or a grief in the line: that is its turn.
pub fn _a_loss(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = a[2].clone();
    let mut v_understood = V::Undef;
    let mut v_topics = V::Undef;
    v_understood = rt::get(&v_memory, rt::k(K + 94 /* understood */))?;
    v_topics = if rt::isa(&v_understood, &[B::dict]) { rt::get(&v_understood, rt::k(K + 229 /* topics */))? } else { V::None };
    return Ok(V::Bool(!rt::is_none(&crate::compose::loss::reply_for(&[v_text.clone(), v_memory.clone(), v_clean.clone(), v_topics.clone(), V::None])?)));
}
static SIG__a_loss: rt::Sig = rt::Sig { name: "_a_loss", params: &["text", "memory", "clean"], positional: 3, vararg: false, kwarg: false };

/// The facts in the line for the store to keep, or an empty dict when there are none.
///
/// The chat-speak is folded first: the store's patterns want "i am", and people type "im", so
/// "thanks, also im vegetarian" is a diet like any other. A detail added to what we are already
/// on counts too: "i work from home" and "i can put away about 200 a month" store no fact of
/// their own, but they are theirs and worth answering with the thing itself rather than a stock
/// line. Those come back as {"detail": True}, so the caller has something to say back while the
/// store keeps its usual keys.
pub fn _learned(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_found = V::Undef;
    let mut v_kept = V::Undef;
    v_found = { let o542 = crate::memory::facts::extract(&[self::_spoken(&[v_text.clone()])?, V::Bool(false)])?; if rt::truthy(&o542) { o542 } else { crate::memory::facts::extract(&[v_text.clone(), V::Bool(false)])? } };
    v_kept = { let mut d543 = rt::Dict::default();
    for x544 in rt::iter(&rt::method(&v_found, "items", &[], &[])?)? {
    let u545 = rt::unpack(&x544, 2)?;
    let v_key = u545[0].clone();
    let v_value = u545[1].clone();
    if !(rt::contains(&rt::g(n::G_FACTS), &v_key)? && rt::truthy(&v_value)) { continue; }
    let (a543, b543) = (v_key.clone(), v_value.clone());
    rt::dict_put(&mut d543, a543, b543)?;
    }
V::dict(d543) };
    if rt::truthy(&v_kept) {
        return Ok(v_kept.clone());
    }
    if rt::truthy(&self::_adds_one_more_allergen(&[v_text.clone(), v_memory.clone()])?) {
        return Ok({ let mut d546 = rt::Dict::default();
rt::dict_put(&mut d546, rt::k(K + 135 /* allergies */).clone(), self::_adds_one_more_allergen(&[v_text.clone(), v_memory.clone()])?)?;
V::dict(d546) });
    }
    if rt::truthy(&self::_adds_a_detail(&[v_text.clone(), v_memory.clone()])?) {
        return Ok({ let mut d547 = rt::Dict::default();
rt::dict_put(&mut d547, rt::k(K + 238 /* detail */).clone(), V::Bool(true))?;
V::dict(d547) });
    }
    return Ok(V::dict(rt::Dict::default()));
}
static SIG__learned: rt::Sig = rt::Sig { name: "_learned", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The children a line names with an age: "my kids are ada 7 and sam 4".
pub fn _children_with_ages(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_reader = V::Undef;
    v_reader = rt::b(B::getattr_, &[V::Module(crate::memory::facts::ID), rt::k(K + 239 /* _kids_named_with_ages */).clone(), V::None], &[])?;
    let r549: Result<(), rt::Exc> = 't549: {
        return Ok(if rt::truthy(&v_reader) { rt::tr!('t549, rt::call(&v_reader.clone(), &[v_text.clone()], &[])) } else { V::list(vec![]) });
        Ok(())
    };
    if let Err(e549) = r549 {
        {
            return Ok(V::list(vec![]));
        }
    }
    unreachable!();
}
static SIG__children_with_ages: rt::Sig = rt::Sig { name: "_children_with_ages", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The children said back by name and age: "Ada is 7 and Sam is 4".
pub fn _children_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_kids = a[0].clone();
    let mut v_parts = V::Undef;
    let mut v_kid = V::Undef;
    let mut v_name = V::Undef;
    v_parts = V::list(vec![]);
    'l551: for x550 in rt::iter(&rt::slice(&v_kids, &V::None, &V::Int(4), &V::None)?)? {
        v_kid = x550;
        v_name = rt::str(&{ let o552 = rt::get(&v_kid, rt::k(K + 33 /* name */))?; if rt::truthy(&o552) { o552 } else { rt::k(K + 1 /*  */).clone() } });
        if !rt::truthy(&v_name) {
            continue 'l551;
        }
        let _ = rt::method(&v_parts, "append", &[rt::add(&rt::add(&rt::add(&rt::method(&rt::slice(&v_name, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_name, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 240 /*  is  */))?, &rt::str(&rt::get(&v_kid, rt::k(K + 6 /* age */))?))?], &[])?;
    }
    return Ok(rt::method(rt::k(K + 32 /*  and  */), "join", &[v_parts.clone()], &[])?);
}
static SIG__children_said: rt::Sig = rt::Sig { name: "_children_said", params: &["kids"], positional: 1, vararg: false, kwarg: false };

/// The allergy a line adds to the ones on record, or []: "and milk too" after peanuts.
///
/// Only an allergy the person already gave is added to: a food word on its own says nothing
/// about what it is being added to, and guessing "milk" into an allergy for someone who has
/// not said they are allergic to anything is the one mistake worth never making.
pub fn _adds_one_more_allergen(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_known = V::Undef;
    let mut v_held = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::list(vec![]));
    }
    v_known = if rt::isa(&rt::get(&v_memory, rt::k(K + 8 /* user */))?, &[B::dict]) { rt::get(&v_memory, rt::k(K + 8 /* user */))? } else { V::dict(rt::Dict::default()) };
    v_held = { let o554 = rt::get(&v_known, rt::k(K + 135 /* allergies */))?; if rt::truthy(&o554) { o554 } else { V::list(vec![]) } };
    if (!rt::isa(&v_held, &[B::list]) || !rt::truthy(&v_held)) {
        return Ok(V::list(vec![]));
    }
    return Ok(crate::memory::facts::one_more(&[v_text.clone()])?);
}
static SIG__adds_one_more_allergen: rt::Sig = rt::Sig { name: "_adds_one_more_allergen", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the line says something new about the thing we are on, with nothing to store.
///
/// A person who adds a detail ("we live in a flat on the third floor", "i can put away about 200
/// a month", "something without meat") is handing over the thing that makes the next answer
/// theirs. Saying it back is what a friend does; the stock line ("got it, is there anything you
/// would like a hand with?") could have come before any message at all.
///
/// The guards matter more than the rule: there has to be a topic for the detail to belong to, the
/// line has to say something the topic did not, and it must not be a question, a fault to
/// troubleshoot or a misbehaviour to answer kindly.
pub fn _adds_a_detail(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_record = V::Undef;
    let mut v_clean = V::Undef;
    let mut v_read = V::Undef;
    let mut v_said_words = V::Undef;
    let mut v_carried = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_known = V::Undef;
    let mut v_earlier = V::Undef;
    if rt::is_none(&v_memory) {
        return Ok(V::Bool(false));
    }
    v_record = { let o555 = crate::memory::topics::carried_topic(&[v_memory.clone(), v_text.clone()])?; if rt::truthy(&o555) { o555 } else { crate::memory::topics::current(&[v_memory.clone()])? } };
    if !rt::truthy(&v_record) {
        return Ok(V::Bool(false));
    }
    v_clean = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o556 = v_text.clone(); if rt::truthy(&o556) { o556 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    v_read = self::_repaired(&[v_clean.clone(), v_memory.clone()])?;
    if (rt::contains(&v_clean, rt::k(K + 39 /* ? */))? || rt::truthy(&rt::method(&rt::g(n::G_WANTS_ANSWER), "search", &[v_read.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_TROUBLE), "search", &[v_read.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&crate::compose::trouble::reads_as_trouble(&[v_read.clone(), rt::split(&v_read)?, rt::default(crate::compose::trouble::n::G_reads_as_trouble, 2)])?) {
        return Ok(V::Bool(false));
    }
    v_said_words = self::_words(&[v_clean.clone()])?;
    if rt::lt(&V::int(rt::len(&v_said_words)?), &V::Int(2))? {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 241 /* [A-Za-z\\u00c0-\\u024f] */).clone(), self::_strip_lead_in(&[v_clean.clone(), V::Bool(false)])?], &[])?) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 241 /* [A-Za-z\\u00c0-\\u024f] */).clone(), rt::method(&rt::g(n::G_REPAIR_FRAME), "sub", &[rt::k(K + 1 /*  */).clone(), v_clean.clone()], &[])?], &[])?) {
        return Ok(V::Bool(false));
    }
    if (rt::le(&V::int(rt::len(&rt::split(&v_clean)?)?), &V::Int(2))? && !rt::truthy(&rt::method(&rt::g(n::G_DIGIT), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    v_carried = rt::add(&rt::add(&{ let o557 = rt::get(&v_record, rt::k(K + 119 /* text */))?; if rt::truthy(&o557) { o557 } else { rt::k(K + 1 /*  */).clone() } }, rt::k(K + 0 /*   */))?, &rt::join(rt::k(K + 0 /*   */), { let mut l558: Vec<V> = Vec::new();
    for x559 in rt::iter(&rt::slice(&{ let o560 = rt::get(&v_memory, rt::k(K + 11 /* turns */))?; if rt::truthy(&o560) { o560 } else { V::list(vec![]) } }, &V::Int(-3), &V::None, &V::None)?)? {
    let v_turn = x559;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l558.push(rt::str(&{ let o561 = rt::get(&v_turn, rt::k(K + 8 /* user */))?; if rt::truthy(&o561) { o561 } else { rt::k(K + 1 /*  */).clone() } }));
    }
l558 })?)?;
    if (rt::truthy(&rt::method(&rt::g(n::G_DEATH_WORDS), "search", &[v_carried.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__NOT_A_DETAIL_SUBJECT), "search", &[v_carried.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    'l564: for x562 in rt::iter(&rt::slice(&{ let o563 = rt::get(&v_memory, rt::k(K + 11 /* turns */))?; if rt::truthy(&o563) { o563 } else { V::list(vec![]) } }, &V::Int(-2), &V::None, &V::None)?)? {
        v_turn = x562;
        if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&crate::compose::badnews::reads_as_bad_news(&[rt::str(&{ let o565 = rt::get(&v_turn, rt::k(K + 8 /* user */))?; if rt::truthy(&o565) { o565 } else { rt::k(K + 1 /*  */).clone() } })])?)) {
            return Ok(V::Bool(false));
        }
    }
    v_known = rt::b(B::set, &[self::_words(&[{ let o566 = rt::get(&v_record, rt::k(K + 119 /* text */))?; if rt::truthy(&o566) { o566 } else { rt::k(K + 1 /*  */).clone() } }])?], &[])?;
    'l569: for x567 in rt::iter(&{ let o568 = rt::get(&v_record, rt::k(K + 242 /* details */))?; if rt::truthy(&o568) { o568 } else { V::list(vec![]) } })? {
        v_earlier = x567;
        let z570 = rt::b(B::set, &[self::_words(&[rt::str(&v_earlier)])?], &[])?;
        rt::ior(&mut v_known, &z570)?;
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__NOT_A_DETAIL), "search", &[v_read.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__ANSWER_OPENER), "match", &[v_read.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__ASKED_FOR), "match", &[v_read.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__SAID_YES_NO), "match", &[v_read.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__ASKS_MIDWAY), "search", &[v_read.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__FAULT), "search", &[v_read.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r571 = false;
    'g571: for x572 in rt::iter(&v_said_words)? {
    let v_word = x572;
    if !rt::contains(&v_known, &v_word)? { r571 = true; break 'g571; }
    }
r571 }));
}
static SIG__adds_a_detail: rt::Sig = rt::Sig { name: "_adds_a_detail", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The words of `text` that carry meaning: no articles, no auxiliaries, lower case.
pub fn _words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_word = V::Undef;
    v_out = V::list(vec![]);
    'l575: for x573 in rt::iter(&rt::method(&rt::g(n::G_WORD), "findall", &[rt::lower(&rt::str(&{ let o574 = v_text.clone(); if rt::truthy(&o574) { o574 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)? {
        v_word = x573;
        if rt::contains(&rt::g(n::G__EMPTY), &v_word)? {
            continue 'l575;
        }
        let _ = rt::method(&v_out, "append", &[v_word.clone()], &[])?;
    }
    return Ok(v_out.clone());
}
static SIG__words: rt::Sig = rt::Sig { name: "_words", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the words left are only filler and vague ones, so there is nothing to say back.
pub fn _names_nothing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_body = a[0].clone();
    let mut v_named = V::Undef;
    v_named = V::list({ let mut l576: Vec<V> = Vec::new();
    for x577 in rt::iter(&self::_words(&[v_body.clone()])?)? {
    let v_word = x577;
    if !!rt::contains(&rt::g(n::G_VAGUE), &v_word)? { continue; }
    l576.push(v_word.clone());
    }
l576 });
    return Ok(V::Bool(!rt::truthy(&v_named)));
}
static SIG__names_nothing: rt::Sig = rt::Sig { name: "_names_nothing", params: &["body"], positional: 1, vararg: false, kwarg: false };

/// The line with the understanding engine's own corrections in it.
///
/// A friend does not say your typo back. "my dog is geting old" was answered "your dog is geting
/// old", and "im alergic" came back spelled the same way; the engine had already repaired both
/// words for its own reading, and the echo only used its chat-speak table (SHORT), which is a
/// different list. So the echo takes every word the engine repaired, in place, and keeps the
/// words it left alone - a hyphen, a digit or a name is what they typed.
///
/// A contraction typed without its apostrophe is one word where the reading has two: "were going
/// to spain in may" reads as "we are going to spain in may", and the echo knows neither line, so
/// it never got said back at all. The engine keeps that table (`LEFT_OFF_CONTRACTION`), so the
/// count of words comes from it rather than from a second list here, and only the words it adds
/// are allowed to appear where the person typed one.
pub fn _repairs(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_understood = V::Undef;
    let mut v_plain = V::Undef;
    let mut v_typed = V::Undef;
    let mut v_fixed = V::Undef;
    let mut v_pairs = V::Undef;
    let mut v_was_at = V::Undef;
    let mut v_now_at = V::Undef;
    let mut v_words = V::Undef;
    let mut v_was = V::Undef;
    let mut v_now = V::Undef;
    v_understood = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 94 /* understood */))? } else { V::None };
    v_plain = if rt::isa(&v_understood, &[B::dict]) { rt::get(&v_understood, rt::k(K + 96 /* plain */))? } else { V::None };
    if (!rt::isa(&v_plain, &[B::str]) || !rt::truthy(&rt::strip(&v_plain)?)) {
        return Ok(v_clean.clone());
    }
    let p578_0 = rt::split(&v_clean)?;
    let p578_1 = rt::split(&v_plain)?;
    v_typed = p578_0;
    v_fixed = p578_1;
    if !rt::truthy(&v_typed) {
        return Ok(v_clean.clone());
    }
    let p579_0 = V::list(vec![]);
    let p579_1 = V::Int(0);
    let p579_2 = V::Int(0);
    v_pairs = p579_0;
    v_was_at = p579_1;
    v_now_at = p579_2;
    'l580: loop {
        if !(rt::lt(&v_was_at, &V::int(rt::len(&v_typed)?))? && rt::lt(&v_now_at, &V::int(rt::len(&v_fixed)?))?) { break 'l580; }
        v_words = rt::get(&rt::g(n::G_LEFT_OFF_CONTRACTION), &rt::lower(&rt::index(&v_typed, &v_was_at)?)?)?;
        if (rt::truthy(&v_words) && rt::eq(&rt::slice(&v_fixed, &v_now_at, &rt::add(&v_now_at, &V::int(rt::len(&v_words)?))?, &V::None)?, &rt::b(B::list, &[v_words.clone()], &[])?)) {
            let _ = rt::method(&v_pairs, "append", &[V::tuple(vec![rt::index(&v_typed, &v_was_at)?, rt::method(rt::k(K + 0 /*   */), "join", &[v_words.clone()], &[])?])], &[])?;
            let z581 = V::int(rt::len(&v_words)?);
            rt::iadd(&mut v_now_at, &z581)?;
        } else {
            if (rt::eq(&rt::lower(&rt::index(&v_typed, &v_was_at)?)?, &rt::lower(&rt::index(&v_fixed, &v_now_at)?)?) || (rt::truthy(&rt::method(&rt::index(&v_typed, &v_was_at)?, "isalpha", &[], &[])?) && rt::truthy(&rt::method(&rt::method(&rt::method(&rt::index(&v_fixed, &v_now_at)?, "replace", &[rt::k(K + 142 /* ' */).clone(), rt::k(K + 1 /*  */).clone()], &[])?, "replace", &[rt::k(K + 141 /* ’ */).clone(), rt::k(K + 1 /*  */).clone()], &[])?, "isalpha", &[], &[])?))) {
                let _ = rt::method(&v_pairs, "append", &[V::tuple(vec![rt::index(&v_typed, &v_was_at)?, rt::index(&v_fixed, &v_now_at)?])], &[])?;
                let z582 = V::Int(1);
                rt::iadd(&mut v_now_at, &z582)?;
            } else {
                return Ok(v_clean.clone());
            }
        }
        let z583 = V::Int(1);
        rt::iadd(&mut v_was_at, &z583)?;
    }
    if (!rt::eq(&v_was_at, &V::int(rt::len(&v_typed)?)) || !rt::eq(&v_now_at, &V::int(rt::len(&v_fixed)?))) {
        return Ok(v_clean.clone());
    }
    v_words = V::list(vec![]);
    'l585: for x584 in rt::iter(&v_pairs)? {
        let w586 = x584;
        let u586 = rt::unpack(&w586, 2)?;
        v_was = u586[0].clone();
        v_now = u586[1].clone();
        if (!rt::eq(&v_was, &v_now) && rt::truthy(&rt::method(&v_was, "isalpha", &[], &[])?) && (rt::truthy(&rt::method(&rt::method(&rt::method(&v_now, "replace", &[rt::k(K + 142 /* ' */).clone(), rt::k(K + 1 /*  */).clone()], &[])?, "replace", &[rt::k(K + 141 /* ’ */).clone(), rt::k(K + 1 /*  */).clone()], &[])?, "isalpha", &[], &[])?) || rt::contains(&v_now, rt::k(K + 0 /*   */))?) && !rt::eq(&rt::lower(&v_was)?, &rt::lower(&v_now)?)) {
            let _ = rt::method(&v_words, "append", &[if rt::truthy(&rt::method(&rt::slice(&v_was, &V::None, &V::Int(1), &V::None)?, "isupper", &[], &[])?) { rt::add(&rt::method(&rt::slice(&v_now, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_now, &V::Int(1), &V::None, &V::None)?)? } else { v_now.clone() }], &[])?;
        } else {
            let _ = rt::method(&v_words, "append", &[v_was.clone()], &[])?;
        }
    }
    return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[v_words.clone()], &[])?);
}
static SIG__repairs: rt::Sig = rt::Sig { name: "_repairs", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the words left after a repair frame say something, rather than naming a bare value.
///
/// "i got the second interview" is a clause; "three", "the tap" and "caffeine" are the thing the
/// person put in place of another and nothing else. A repair's own verb is kept for those, so the
/// echo does not read "Got it - three", which no longer says three of what.
pub fn _says_something(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_body = a[0].clone();
    return Ok(crate::memory::facts::_tail_has_a_verb(&[rt::b(B::re_findall, &[rt::k(K + 50 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o587 = v_body.clone(); if rt::truthy(&o587) { o587 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?])?);
}
static SIG__says_something: rt::Sig = rt::Sig { name: "_says_something", params: &["body"], positional: 1, vararg: false, kwarg: false };

/// The person the pointer line is about ("wife", "mum", "sister"), or "" for the person
/// talking.
pub fn _the_person_the_pointer_is_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_body = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_found = V::Undef;
    let mut v_word = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    v_found = rt::method(&rt::g(n::G_SOMEONE_ELSE_POINTS_AT_ANOTHER), "search", &[v_body.clone()], &[])?;
    if rt::truthy(&v_found) {
        v_word = rt::lower(&rt::strip(&rt::method(&v_found, "group", &[V::Int(1)], &[])?)?)?;
        return Ok(if rt::contains(rt::k(K + 243), &v_word)? { rt::k(K + 1 /*  */).clone() } else { v_word.clone() });
    }
    if rt::truthy(&rt::method(&rt::g(n::G_PRONOUN_POINTS_AT_ANOTHER), "search", &[v_body.clone()], &[])?) {
        'l590: for x588 in rt::iter(&rt::b(B::reversed, &[rt::slice(&{ let o589 = rt::get(&v_memory, rt::k(K + 11 /* turns */))?; if rt::truthy(&o589) { o589 } else { V::list(vec![]) } }, &V::Int(-3), &V::None, &V::None)?], &[])?)? {
            v_turn = x588;
            if !rt::isa(&v_turn, &[B::dict]) {
                continue 'l590;
            }
            v_said = rt::lower(&rt::str(&{ let o591 = rt::get(&v_turn, rt::k(K + 8 /* user */))?; if rt::truthy(&o591) { o591 } else { rt::k(K + 1 /*  */).clone() } }))?;
            'l593: for x592 in rt::iter(&rt::g(crate::memory::facts::n::G_RELATIONS))? {
                v_word = x592;
                if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 12 /* \\bmy\\s+ */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 13 /* \\b */))?, v_said.clone()], &[])?) {
                    return Ok(v_word.clone());
                }
            }
        }
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__the_person_the_pointer_is_about: rt::Sig = rt::Sig { name: "_the_person_the_pointer_is_about", params: &["body", "memory"], positional: 2, vararg: false, kwarg: false };

/// The thing the chat is about, in the words the person used, whether they said one or
/// several, and the plural: ("puppy", False, "puppies") or ("tomatoes", True, "tomatoes").
/// ("", False, "") when the chat is not about a thing a person can have another of.
///
/// The subject is kept as a stem ("tomatoe"), so the word is looked for again in what the person
/// actually said: a reply that names the thing has to use their word for it, not the stem.
pub fn _the_thing_the_chat_is_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_phrase = V::Undef;
    let mut v_named_words = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_stems = V::Undef;
    let mut v_stem = V::Undef;
    let mut v_word = V::Undef;
    let mut v_said = V::Undef;
    v_phrase = rt::lower(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o594 = crate::memory::topics::subject(&[v_memory.clone()])?; if rt::truthy(&o594) { o594 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)?;
    if !rt::truthy(&v_phrase) {
        return Ok(rt::k(K + 244).clone());
    }
    v_named_words = rt::b(B::set, &[], &[])?;
    'l597: for x595 in rt::iter(&rt::b(B::reversed, &[rt::slice(&{ let o596 = rt::get(&v_memory, rt::k(K + 11 /* turns */))?; if rt::truthy(&o596) { o596 } else { V::list(vec![]) } }, &V::Int(-3), &V::None, &V::None)?], &[])?)? {
        v_turn = x595;
        if rt::isa(&v_turn, &[B::dict]) {
            let _ = rt::method(&v_named_words, "update", &[self::_a_thing_the_line_named(&[rt::get(&v_turn, rt::k(K + 8 /* user */))?])?], &[])?;
        }
    }
    let z598 = rt::g(n::G_NOT_A_SECOND_OF);
    rt::isub(&mut v_named_words, &z598)?;
    if !rt::truthy(&v_named_words) {
        return Ok(rt::k(K + 244).clone());
    }
    v_stems = V::set({ let mut t599 = rt::Set::default();
    for x600 in rt::iter(&v_named_words)? {
    let v_word = x600;
    let y599 = crate::memory::topics::stem(&[v_word.clone()])?;
    rt::set_put(&mut t599, y599)?;
    }
t599 });
    v_stem = rt::k(K + 1 /*  */).clone();
    'l602: for x601 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 245 /* [^a-z]+ */).clone(), v_phrase.clone()], &[])?)? {
        v_word = x601;
        if (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))? && !rt::contains(&rt::g(crate::memory::named::n::G_NOT_THE_THING), &v_word)? && !rt::contains(&rt::g(n::G_NOT_A_THING_TO_HAVE_ANOTHER), &v_word)? && (rt::contains(&v_named_words, &v_word)? || rt::contains(&v_stems, &crate::memory::topics::stem(&[v_word.clone()])?)?)) {
            v_stem = v_word.clone();
        }
    }
    if (!rt::truthy(&v_stem) || rt::contains(&rt::g(n::G_NOT_A_THING_TO_HAVE_ANOTHER), &v_stem)? || rt::contains(&rt::g(crate::memory::facts::n::G_RELATIONS), &v_stem)?) {
        return Ok(rt::k(K + 244).clone());
    }
    if (rt::truthy(&self::_something_they_avoid(&[v_memory.clone(), v_stem.clone()])?) || rt::truthy(&self::_a_name_the_store_holds(&[v_memory.clone(), v_stem.clone()])?)) {
        return Ok(rt::k(K + 244).clone());
    }
    v_said = rt::k(K + 1 /*  */).clone();
    'l605: for x603 in rt::iter(&rt::b(B::reversed, &[rt::slice(&{ let o604 = rt::get(&v_memory, rt::k(K + 11 /* turns */))?; if rt::truthy(&o604) { o604 } else { V::list(vec![]) } }, &V::Int(-3), &V::None, &V::None)?], &[])?)? {
        v_turn = x603;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l605;
        }
        'l608: for x606 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 50 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o607 = rt::get(&v_turn, rt::k(K + 8 /* user */))?; if rt::truthy(&o607) { o607 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)? {
            v_word = x606;
            if (rt::eq(&v_word, &v_stem) || rt::eq(&crate::memory::topics::stem(&[v_word.clone()])?, &v_stem)) {
                v_said = v_word.clone();
                break 'l608;
            }
        }
        if rt::truthy(&v_said) {
            break 'l605;
        }
    }
    v_said = { let o609 = v_said.clone(); if rt::truthy(&o609) { o609 } else { v_stem.clone() } };
    return Ok(V::tuple(vec![v_said.clone(), V::Bool(!rt::eq(&v_said, &v_stem)), self::_plural(&[v_said.clone()])?]));
}
static SIG__the_thing_the_chat_is_on: rt::Sig = rt::Sig { name: "_the_thing_the_chat_is_on", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Whether the word is a name somebody or some animal was given, not a thing of its own.
///
/// "my sister is called meg" then "my brother has one too" was read as a pointer at another
/// one, and named it: "A second meg, then." A name is not a thing a person has another of, so
/// a name the store holds - a pet's, a person's, or one given on the last turn or two - is left
/// to the reader that answers the line as it stands.
pub fn _a_name_the_store_holds(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_stem = a[1].clone();
    let mut v_names = V::Undef;
    let mut v_known = V::Undef;
    let mut v_pet = V::Undef;
    let mut v_other = V::Undef;
    let mut v_person = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_names = V::list(vec![]);
    v_known = if rt::isa(&rt::get(&v_memory, rt::k(K + 8 /* user */))?, &[B::dict]) { rt::get(&v_memory, rt::k(K + 8 /* user */))? } else { V::dict(rt::Dict::default()) };
    'l613: for x611 in rt::iter(&{ let o612 = rt::get(&v_known, rt::k(K + 110 /* pets */))?; if rt::truthy(&o612) { o612 } else { V::list(vec![]) } })? {
        v_pet = x611;
        if (rt::isa(&v_pet, &[B::dict]) && rt::truthy(&rt::get(&v_pet, rt::k(K + 33 /* name */))?)) {
            let _ = rt::method(&v_names, "append", &[rt::str(&rt::index(&v_pet, rt::k(K + 33 /* name */))?)], &[])?;
        }
    }
    'l616: for x614 in rt::iter(&{ let o615 = rt::get(&v_memory, rt::k(K + 223 /* others */))?; if rt::truthy(&o615) { o615 } else { V::list(vec![]) } })? {
        v_other = x614;
        if (rt::isa(&v_other, &[B::dict]) && rt::truthy(&rt::get(&v_other, rt::k(K + 33 /* name */))?)) {
            let _ = rt::method(&v_names, "append", &[rt::str(&rt::index(&v_other, rt::k(K + 33 /* name */))?)], &[])?;
        }
    }
    v_person = rt::get(&v_memory, rt::k(K + 246 /* person */))?;
    if (rt::isa(&v_person, &[B::dict]) && rt::truthy(&rt::get(&v_person, rt::k(K + 33 /* name */))?)) {
        let _ = rt::method(&v_names, "append", &[rt::str(&rt::index(&v_person, rt::k(K + 33 /* name */))?)], &[])?;
    }
    'l619: for x617 in rt::iter(&rt::slice(&{ let o618 = rt::get(&v_memory, rt::k(K + 11 /* turns */))?; if rt::truthy(&o618) { o618 } else { V::list(vec![]) } }, &V::Int(-3), &V::None, &V::None)?)? {
        v_turn = x617;
        v_said = if rt::isa(&v_turn, &[B::dict]) { rt::str(&{ let o620 = rt::get(&{ let o622 = v_turn.clone(); if rt::truthy(&o622) { o622 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* user */))?; if rt::truthy(&o620) { o620 } else { rt::k(K + 1 /*  */).clone() } }) } else { rt::k(K + 1 /*  */).clone() };
        v_found = rt::method(&rt::g(n::G_A_NAME_GIVEN), "search", &[v_said.clone()], &[])?;
        if rt::truthy(&v_found) {
            let _ = rt::method(&v_names, "append", &[rt::method(&v_found, "group", &[V::Int(1)], &[])?], &[])?;
        }
    }
    return Ok(V::Bool({ let mut r623 = false;
    'g623: for x624 in rt::iter(&v_names)? {
    let v_name = x624;
    if !rt::truthy(&v_name) { continue; }
    if rt::eq(&crate::memory::topics::stem(&[v_name.clone()])?, &v_stem) { r623 = true; break 'g623; }
    }
r623 }));
}
static SIG__a_name_the_store_holds: rt::Sig = rt::Sig { name: "_a_name_the_store_holds", params: &["memory", "stem"], positional: 2, vararg: false, kwarg: false };

/// Whether the thing the chat is on is something the person is allergic to or avoiding.
///
/// "im allergic to nuts" then "my son has one too" points at the allergy the son shares, not at
/// more nuts: the "one" the son has is the allergy, and "More nuts?" is the wrong reply to it.
/// A thing the store holds as an allergy or as a food to avoid is not something a person has
/// another of, so the pointer is left to the reader that answers the allergy.
pub fn _something_they_avoid(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_stem = a[1].clone();
    let mut v_known = V::Undef;
    let mut v_meal = V::Undef;
    let mut v_word = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_known = if rt::isa(&rt::get(&v_memory, rt::k(K + 8 /* user */))?, &[B::dict]) { rt::get(&v_memory, rt::k(K + 8 /* user */))? } else { V::dict(rt::Dict::default()) };
    v_meal = if rt::isa(&rt::get(&v_memory, rt::k(K + 247 /* meal */))?, &[B::dict]) { rt::get(&v_memory, rt::k(K + 247 /* meal */))? } else { V::dict(rt::Dict::default()) };
    'l630: for x627 in rt::iter(&rt::add(&rt::b(B::list, &[{ let o628 = rt::get(&v_known, rt::k(K + 135 /* allergies */))?; if rt::truthy(&o628) { o628 } else { V::list(vec![]) } }], &[])?, &rt::b(B::list, &[{ let o629 = rt::get(&v_meal, rt::k(K + 248 /* avoid */))?; if rt::truthy(&o629) { o629 } else { V::list(vec![]) } }], &[])?)?)? {
        v_word = x627;
        if rt::eq(&crate::memory::topics::stem(&[rt::str(&v_word)])?, &v_stem) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__something_they_avoid: rt::Sig = rt::Sig { name: "_something_they_avoid", params: &["memory", "stem"], positional: 2, vararg: false, kwarg: false };

/// The plural of a thing the person named, so a reply can say "two puppies".
pub fn _plural(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    if rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 3 /* s */).clone()], &[])?) {
        return Ok(v_word.clone());
    }
    if rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 249).clone()], &[])?) {
        return Ok(rt::add(&v_word, rt::k(K + 250 /* es */))?);
    }
    if (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))? && rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 251 /* y */).clone()], &[])?) && !rt::contains(rt::k(K + 124 /* aeiou */), &rt::index(&v_word, &V::Int(-2))?)?) {
        return Ok(rt::add(&rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?, rt::k(K + 252 /* ies */))?);
    }
    return Ok(rt::add(&v_word, rt::k(K + 3 /* s */))?);
}
static SIG__plural: rt::Sig = rt::Sig { name: "_plural", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// Whether the word is a contraction ("isn't", "wont", "didnt") rather than a thing.
pub fn _is_a_contraction(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    return Ok(V::Bool((rt::contains(&v_word, rt::k(K + 253 /* n't */))? || rt::contains(&rt::g(n::G_ENDS_THE_THING_VERB), &v_word)?)));
}
static SIG__is_a_contraction: rt::Sig = rt::Sig { name: "_is_a_contraction", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The head words of the noun phrases a line names behind a determiner: "we got a puppy last
/// year" -> {"puppy"}, "i started a new job" -> {"job"}, "we called the puppy rufus" ->
/// {"rufus"} (a name, so the caller stands down on it).
pub fn _a_thing_the_line_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_out = V::Undef;
    let mut v_at = V::Undef;
    let mut v_word = V::Undef;
    let mut v_head = V::Undef;
    let mut v_after = V::Undef;
    v_words = rt::b(B::re_findall, &[rt::k(K + 50 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o631 = v_text.clone(); if rt::truthy(&o631) { o631 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    v_out = rt::b(B::set, &[], &[])?;
    'l633: for x632 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w634 = x632;
        let u634 = rt::unpack(&w634, 2)?;
        v_at = u634[0].clone();
        v_word = u634[1].clone();
        if !rt::truthy(&rt::method(&rt::g(n::G_A_DETERMINER), "fullmatch", &[v_word.clone()], &[])?) {
            continue 'l633;
        }
        v_head = rt::k(K + 1 /*  */).clone();
        'l636: for x635 in rt::iter(&rt::slice(&v_words, &rt::add(&v_at, &V::Int(1))?, &rt::add(&v_at, &V::Int(4))?, &V::None)?)? {
            v_after = x635;
            if (rt::contains(&rt::g(n::G_ENDS_THE_THING), &v_after)? || rt::le(&V::int(rt::len(&v_after)?), &V::Int(2))? || rt::truthy(&self::_is_a_contraction(&[v_after.clone()])?)) {
                break 'l636;
            }
            v_head = v_after.clone();
        }
        if rt::truthy(&v_head) {
            let _ = rt::method(&v_out, "add", &[v_head.clone()], &[])?;
        }
    }
    return Ok(v_out.clone());
}
static SIG__a_thing_the_line_named: rt::Sig = rt::Sig { name: "_a_thing_the_line_named", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether the last turn or two is a death: that turn belongs to the feelings reader.
pub fn _a_loss_just_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 11 /* turns */))? } else { V::None };
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(V::Bool(false));
    }
    'l638: for x637 in rt::iter(&rt::slice(&v_turns, &V::Int(-2), &V::None, &V::None)?)? {
        v_turn = x637;
        if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::method(&rt::g(crate::memory::facts::n::G_DIED), "search", &[rt::str(&{ let o639 = rt::get(&v_turn, rt::k(K + 8 /* user */))?; if rt::truthy(&o639) { o639 } else { rt::k(K + 1 /*  */).clone() } })], &[])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_loss_just_before: rt::Sig = rt::Sig { name: "_a_loss_just_before", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The reply to a line that only points at another of the thing the chat is about, or None.
pub fn _another_of_what_we_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_body = V::Undef;
    let mut v_found = V::Undef;
    let mut v_left = V::Undef;
    let mut v_one = V::Undef;
    let mut v_several = V::Undef;
    let mut v_plural = V::Undef;
    let mut v_person = V::Undef;
    let mut v_pool = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_turns = rt::get(&v_memory, rt::k(K + 11 /* turns */))?;
    v_body = rt::strip(&v_clean)?;
    if (!rt::truthy(&v_body) || rt::contains(&v_body, rt::k(K + 39 /* ? */))? || rt::gt(&V::int(rt::len(&rt::split(&v_body)?)?), &V::Int(8))?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_DECISION), "search", &[v_body.clone()], &[])?) {
        return Ok(V::None);
    }
    v_found = rt::method(&rt::g(n::G_POINTS_AT_ANOTHER), "search", &[v_body.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    v_left = V::list({ let mut l640: Vec<V> = Vec::new();
    for x641 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 50 /* [a-z']+ */).clone(), rt::lower(&rt::method(&rt::g(n::G_POINTS_AT_ANOTHER), "sub", &[rt::k(K + 0 /*   */).clone(), v_body.clone()], &[])?)?], &[])?)? {
    let v_word = x641;
    if !!rt::contains(&rt::g(n::G_POINTER_FILLER), &v_word)? { continue; }
    l640.push(v_word.clone());
    }
l640 });
    if rt::truthy(&v_left) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_REPORTS_AN_ACTION), "search", &[v_body.clone()], &[])?) && !rt::contains(rt::k(K + 254), &rt::lower(&rt::method(&v_found, "group", &[V::Int(0)], &[])?)?)?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_a_loss_just_before(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    let w642 = self::_the_thing_the_chat_is_on(&[v_memory.clone()])?;
    let u642 = rt::unpack(&w642, 3)?;
    v_one = u642[0].clone();
    v_several = u642[1].clone();
    v_plural = u642[2].clone();
    if !rt::truthy(&v_one) {
        return Ok(crate::compose::pick(&[rt::g(n::G_NO_REFERENT), v_memory.clone(), v_body.clone()])?);
    }
    v_person = self::_the_person_the_pointer_is_about(&[v_body.clone(), v_memory.clone()])?;
    if rt::truthy(&v_person) {
        v_pool = if rt::truthy(&v_several) { rt::g(n::G_ANOTHER_SOME_FOR_SOMEONE) } else { rt::g(n::G_ANOTHER_ONE_FOR_SOMEONE) };
        return Ok(rt::method(&crate::compose::pick(&[v_pool.clone(), v_memory.clone(), v_body.clone()])?, "format", &[], &[("person", v_person.clone()), ("thing", v_one.clone()), ("things", v_plural.clone())])?);
    }
    if rt::eq_str(&rt::lower(&rt::method(&v_found, "group", &[V::Int(0)], &[])?)?, "one before") {
        return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_BEFORE_ONE), v_memory.clone(), v_body.clone()])?, "format", &[], &[("thing", v_one.clone())])?);
    }
    if rt::truthy(&v_several) {
        return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_ANOTHER_ONES), v_memory.clone(), v_body.clone()])?, "format", &[], &[("things", v_plural.clone())])?);
    }
    return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_ANOTHER_ONE), v_memory.clone(), v_body.clone()])?, "format", &[], &[("thing", v_one.clone()), ("things", v_plural.clone())])?);
}
static SIG__another_of_what_we_said: rt::Sig = rt::Sig { name: "_another_of_what_we_said", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when `kept` is `body` with nothing in front of it but the correction's own opener.
///
/// The opener is read by the correction reading itself (`facts.is_a_correction_opener`), so every
/// word that announces a correction there - "no", "no wait", "sorry", "actually", "scratch that" -
/// is an opener here too. This list used to be its own pattern that only gave way to a "no", so
/// "wait, four brothers" was said back whole and the person got their own opener handed to them:
/// "Got it - wait, four brothers.".
pub fn _only_the_correction_in_front(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_kept = a[0].clone();
    let mut v_body = a[1].clone();
    let mut v_front = V::Undef;
    v_kept = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o643 = v_kept.clone(); if rt::truthy(&o643) { o643 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    v_body = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o644 = v_body.clone(); if rt::truthy(&o644) { o644 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    if (!rt::truthy(&v_kept) || !rt::truthy(&v_body) || rt::eq(&v_kept, &v_body)) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&rt::method(&rt::lower(&v_kept)?, "endswith", &[rt::lower(&v_body)?], &[])?) {
        return Ok(V::Bool(false));
    }
    v_front = rt::slice(&v_kept, &V::None, &rt::sub(&V::int(rt::len(&v_kept)?), &V::int(rt::len(&v_body)?))?, &V::None)?;
    return Ok(V::Bool((rt::truthy(&rt::strip(&v_front)?) && rt::truthy(&crate::memory::facts::is_a_correction_opener(&[v_front.clone()])?))));
}
static SIG__only_the_correction_in_front: rt::Sig = rt::Sig { name: "_only_the_correction_in_front", params: &["kept", "body"], positional: 2, vararg: false, kwarg: false };

/// What they said, said back and short: "my sister is called Meg" -> "your sister is called
/// Meg".
pub fn _echo(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said_it = V::Undef;
    let mut v_body = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_said = V::Undef;
    let mut v_clauses = V::Undef;
    let mut v_back = V::Undef;
    let mut v_counted = V::Undef;
    v_clean = crate::understanding::normalize::without_a_leading_exclamation(&[v_clean.clone()])?;
    v_said_it = self::_repairs(&[v_clean.clone(), v_memory.clone()])?;
    v_body = self::_strip_lead_in(&[v_said_it.clone(), V::Bool(false)])?;
    if (rt::truthy(&v_body) && !rt::truthy(&self::_says_something(&[v_body.clone()])?)) {
        v_kept = self::_strip_lead_in(&[v_said_it.clone(), V::Bool(true)])?;
        if (!rt::eq(&v_kept, &v_body) && !rt::truthy(&self::_only_the_correction_in_front(&[v_kept.clone(), v_body.clone()])?)) {
            v_body = v_kept.clone();
        }
    }
    if !rt::truthy(&v_body) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_names_nothing(&[v_body.clone()])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__OPENS_WITH_A_LINK), "match", &[v_body.clone()], &[])?) && rt::le(&V::int(rt::len(&rt::split(&v_body)?)?), &V::Int(3))? && !rt::truthy(&rt::method(&rt::g(n::G_MONEY_ONLY), "match", &[rt::method(&v_body, "strip", &[rt::k(K + 103 /*  .,!? */).clone()], &[])?], &[])?)) {
        return Ok(V::None);
    }
    if rt::le(&V::int(rt::len(&v_body)?), &rt::g(n::G_MOST))? {
        v_said = v_body.clone();
    } else {
        v_clauses = V::list({ let mut l645: Vec<V> = Vec::new();
        for x646 in rt::iter(&rt::method(&rt::g(n::G_STOP), "split", &[v_body.clone()], &[])?)? {
        let v_clause = x646;
        if !rt::truthy(&rt::strip(&v_clause)?) { continue; }
        l645.push(rt::strip(&v_clause)?);
        }
l645 });
        v_said = if rt::truthy(&v_clauses) { rt::method(rt::k(K + 45 /* ,  */), "join", &[rt::slice(&v_clauses, &V::None, &rt::g(n::G_CLAUSES), &V::None)?], &[])? } else { v_body.clone() };
    }
    v_said = rt::method(&self::_cut(&[v_said.clone()])?, "strip", &[rt::k(K + 256 /*  ,;:-!?.— */).clone()], &[])?;
    v_said = rt::method(&rt::method(&rt::g(n::G_POLITE), "sub", &[rt::k(K + 1 /*  */).clone(), v_said.clone()], &[])?, "strip", &[rt::k(K + 257 /*  ,;:- */).clone()], &[])?;
    v_said = self::_tail_off(&[v_said.clone()])?;
    v_said = rt::method(&self::_contrast_off(&[v_said.clone()])?, "strip", &[rt::k(K + 257 /*  ,;:- */).clone()], &[])?;
    v_said = rt::method(&self::_reason_off(&[v_said.clone(), v_clean.clone()])?, "strip", &[rt::k(K + 257 /*  ,;:- */).clone()], &[])?;
    v_said = rt::method(&self::_pick_off(&[v_said.clone()])?, "strip", &[rt::k(K + 257 /*  ,;:- */).clone()], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    v_back = self::_tidy(&[rt::method(&rt::g(n::G_KIN_POSSESSIVE), "sub", &[rt::k(K + 258 /* \\1's */).clone(), rt::method(&crate::memory::you(&[self::_spoken(&[v_said.clone()])?])?, "strip", &[rt::k(K + 257 /*  ,;:- */).clone()], &[])?], &[])?])?;
    if !rt::truthy(&v_back) {
        return Ok(V::None);
    }
    v_back = rt::method(&rt::g(n::G_HAVE_GOT), "sub", &[rt::k(K + 259 /* \\1've got */).clone(), v_back.clone()], &[])?;
    v_counted = rt::method(&rt::g(n::G_A_COUNT_NOT_A_STATE), "match", &[v_back.clone()], &[])?;
    if (rt::truthy(&v_counted) && !rt::contains(&rt::g(n::G_UNITS_OF_MEASURE), &rt::lower(&rt::method(&v_counted, "group", &[V::Int(2)], &[])?)?)?) {
        v_back = rt::add(rt::k(K + 260 /* you've got  */), &rt::slice(&v_back, &rt::method(&v_counted, "start", &[V::Int(1)], &[])?, &V::None, &V::None)?)?;
    }
    return Ok(rt::method(&rt::g(n::G_WHOS), "sub", &[rt::k(K + 261 /* who's */).clone(), v_back.clone()], &[])?);
}
static SIG__echo: rt::Sig = rt::Sig { name: "_echo", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// Their line in the bot's own words, short: "i work all day" -> "you work all day".
///
/// The same reading the echo reply is built from, for a module that wants to name what the
/// person said inside a sentence of its own rather than hand it back on its own.
pub fn said_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    return Ok(self::_echo(&[v_clean.clone(), v_memory.clone()])?);
}
static SIG_said_back: rt::Sig = rt::Sig { name: "said_back", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the line is a dislike of a thing and nothing else.
///
/// "hates" and "can't" are in `TROUBLE`, which is there for a person being difficult: "my boss
/// keeps shouting at me" is trouble and must not be filed away. A dislike is the same words about
/// a thing — "i hate cats", "i cant stand cats" — and taking the taste verb out leaves nothing
/// that reads as someone's misbehaviour.
pub fn _only_a_dislike(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_body = a[0].clone();
    let mut v_found = a[1].clone();
    if !rt::truthy(&rt::get(&{ let o648 = v_found.clone(); if rt::truthy(&o648) { o648 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 64 /* tastes */))?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_TROUBLE), "search", &[rt::method(&rt::g(crate::memory::taste::n::G_DISLIKE_IN), "sub", &[rt::k(K + 0 /*   */).clone(), v_body.clone()], &[])?], &[])?)));
}
static SIG__only_a_dislike: rt::Sig = rt::Sig { name: "_only_a_dislike", params: &["body", "found"], positional: 2, vararg: false, kwarg: false };

/// True when the line is a stated dislike of a thing and nothing else.
///
/// "i hate cats" and "i cant stand cats" are facts about the person's taste, and both words are
/// also words for a bad day ("hate", "can't"): read as mood they get "That sounds rough", which
/// is an answer for an event that happened to them, not for a thing they do not like.
pub fn only_a_dislike(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o649 = v_text.clone(); if rt::truthy(&o649) { o649 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_clean) {
        return Ok(V::Bool(false));
    }
    return Ok(self::_only_a_dislike(&[self::_strip_lead_in(&[v_clean.clone(), V::Bool(false)])?, self::_learned(&[v_clean.clone(), v_memory.clone()])?])?);
}
static SIG_only_a_dislike: rt::Sig = rt::Sig { name: "only_a_dislike", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the line can be said back: a state of their world, not someone's misbehaviour.
pub fn _tells_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_found = a[1].clone();
    let mut v_body = V::Undef;
    let mut v_others = V::Undef;
    v_body = self::_strip_lead_in(&[v_clean.clone(), V::Bool(false)])?;
    v_others = V::list({ let mut l650: Vec<V> = Vec::new();
    for x651 in rt::iter(&{ let o652 = rt::get(&{ let o654 = v_found.clone(); if rt::truthy(&o654) { o654 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 223 /* others */))?; if rt::truthy(&o652) { o652 } else { V::list(vec![]) } })? {
    let v_entry = x651;
    if !rt::isa(&v_entry, &[B::dict]) { continue; }
    l650.push(v_entry.clone());
    }
l650 });
    if { let mut r655 = false;
    'g655: for x656 in rt::iter(&v_others)? {
    let v_entry = x656;
    if (rt::contains(&v_entry, rt::k(K + 33 /* name */))? || rt::contains(&v_entry, rt::k(K + 6 /* age */))?) { r655 = true; break 'g655; }
    }
r655 } {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&crate::memory::facts::foods_ruled_out(&[v_found.clone()])?) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_TROUBLE), "search", &[v_body.clone()], &[])?) && !rt::truthy(&self::_a_diet(&[v_found.clone()])?) && !rt::truthy(&self::_only_a_dislike(&[v_body.clone(), v_found.clone()])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::get(&{ let o658 = v_found.clone(); if rt::truthy(&o658) { o658 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 262 /* done */))?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_STATE), "search", &[v_body.clone()], &[])?) || rt::le(&V::int(rt::len(&v_body)?), &rt::g(n::G_FRAGMENT))?)));
}
static SIG__tells_it: rt::Sig = rt::Sig { name: "_tells_it", params: &["clean", "found"], positional: 2, vararg: false, kwarg: false };

/// "she doesn't eat meat" has a "doesn't" in it, but it is what she eats, not what she does
/// to the person: the store read a diet in the line, so the negation is not a complaint.
pub fn _a_diet(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_found = a[0].clone();
    if !rt::isa(&v_found, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::get(&v_found, rt::k(K + 231 /* diet */))?) || rt::truthy(&rt::get(&v_found, rt::k(K + 263 /* no_meat */))?)) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r659 = false;
    'g659: for x660 in rt::iter(&{ let o661 = rt::get(&v_found, rt::k(K + 223 /* others */))?; if rt::truthy(&o661) { o661 } else { V::list(vec![]) } })? {
    let v_entry = x660;
    if !rt::isa(&v_entry, &[B::dict]) { continue; }
    if rt::truthy(&rt::get(&v_entry, rt::k(K + 231 /* diet */))?) { r659 = true; break 'g659; }
    }
r659 }));
}
static SIG__a_diet: rt::Sig = rt::Sig { name: "_a_diet", params: &["found"], positional: 1, vararg: false, kwarg: false };

/// Whether the line says nothing but an age or a height: "im 34", "im 6 foot 2", "im 34 this
/// year". A figure inside a longer sentence is not the thing the sentence is about.
pub fn _only_the_figure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_body = V::Undef;
    let mut v_words = V::Undef;
    v_body = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::method(&rt::g(n::G_FIGURE_LEAD), "sub", &[rt::k(K + 1 /*  */).clone(), self::_strip_lead_in(&[v_clean.clone(), V::Bool(false)])?], &[])?)?], &[])?;
    v_words = V::list({ let mut l662: Vec<V> = Vec::new();
    for x663 in rt::iter(&rt::split(&v_body)?)? {
    let v_word = x663;
    l662.push(rt::method(&v_word, "strip", &[rt::k(K + 264 /* .,!;: */).clone()], &[])?);
    }
l662 });
    v_words = V::list({ let mut l664: Vec<V> = Vec::new();
    for x665 in rt::iter(&v_words)? {
    let v_word = x665;
    if !(rt::truthy(&v_word) && !rt::contains(&rt::g(n::G_FIGURE_FILLER), &rt::lower(&v_word)?)?) { continue; }
    l664.push(v_word.clone());
    }
l664 });
    return Ok(V::Bool({ let mut r666 = true;
    'g666: for x667 in rt::iter(&v_words)? {
    let v_word = x667;
    if !(rt::truthy(&rt::b(B::re_fullmatch, &[rt::k(K + 265 /* \\d{1,3}(?:st|nd|rd|th)?(?:(?:cm|m|ft|in|kg|st|lbs?)s?)? */).clone(), v_word.clone()], &[])?) || rt::contains(&rt::g(n::G_FIGURE_UNIT), &rt::lower(&v_word)?)? || rt::contains(&rt::g(n::G_FIGURE_WORD), &rt::lower(&v_word)?)?) { r666 = false; break 'g666; }
    }
r666 }));
}
static SIG__only_the_figure: rt::Sig = rt::Sig { name: "_only_the_figure", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// Whether the line is the tail of the question before it, with no fact of its own.
///
/// "and the weather there in june" after "whats the capital of australia": a conjunction, a
/// thing and a date, and nothing else. Three things have to hold, because each one alone is
/// wrong somewhere:
///
/// - there is a conjunction ("and", "also", "what about"), so it is the second half of something;
/// - the rest has no verb and nobody in it, so it states nothing: "and i have two cats" and
///   "also my knee is bad" are things they told us, "and the weather there in june" is not;
/// - the line before it asked something. "i have two cats" then "and a dog" is a dog; "whats the
///   capital of australia" then "and the weather there in june" is the rest of that question.
pub fn _the_rest_of_a_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_before = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_match = V::Undef;
    let mut v_rest = V::Undef;
    v_line = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o668 = v_clean.clone(); if rt::truthy(&o668) { o668 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    v_match = rt::method(&rt::g(n::G_A_CONTINUATION), "match", &[v_line.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::Bool(false));
    }
    v_rest = rt::method(&rt::slice(&v_line, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?, "strip", &[rt::k(K + 266 /*  ,.;:-!? */).clone()], &[])?;
    if !rt::truthy(&v_rest) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_CLAUSE), "search", &[v_rest.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_SOMEONE), "search", &[v_rest.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(self::reads_as_an_ask(&[v_before.clone()])?);
}
static SIG__the_rest_of_a_question: rt::Sig = rt::Sig { name: "_the_rest_of_a_question", params: &["clean", "before"], positional: 2, vararg: false, kwarg: false };

/// `text` without a short reaction clause in front of it ("lucky you.", "fair enough,").
pub fn _after_a_reaction(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_words = V::Undef;
    v_match = rt::method(&rt::g(n::G__REACTION_CLAUSE), "match", &[v_text.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(v_text.clone());
    }
    v_clause = rt::lower(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?], &[])?)?;
    v_words = V::list({ let mut l669: Vec<V> = Vec::new();
    for x670 in rt::iter(&rt::split(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?)? {
    let v_word = x670;
    l669.push(rt::method(&v_word, "strip", &[rt::k(K + 267 /* '’ */).clone()], &[])?);
    }
l669 });
    if (!rt::truthy(&v_words) || rt::gt(&V::int(rt::len(&v_words)?), &V::Int(5))?) {
        return Ok(v_text.clone());
    }
    if (!rt::contains(&rt::g(n::G_REACTION_PHRASES), &v_clause)? && !{ let mut r671 = true;
    'g671: for x672 in rt::iter(&v_words)? {
    let v_word = x672;
    if !rt::contains(&rt::g(n::G_REACTION_WORDS), &rt::lower(&v_word)?)? { r671 = false; break 'g671; }
    }
r671 }) {
        return Ok(v_text.clone());
    }
    return Ok(rt::strip(&rt::slice(&v_text, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?)?);
}
static SIG__after_a_reaction: rt::Sig = rt::Sig { name: "_after_a_reaction", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// `clean` without the "hi, so," and the like in front of the fact.
///
/// `keep_the_repair` leaves the repair's own verb on ("you mean three"), for a correction whose
/// fact is a bare number or noun: "Got it - three." is not a sentence and no longer says three
/// what, where "Got it - you mean three." is the person's own frame and still reads.
pub fn _strip_lead_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_keep_the_repair = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_changed = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_low = V::Undef;
    let mut v_done = V::Undef;
    v_text = rt::method(&v_clean, "strip", &[rt::k(K + 257 /*  ,;:- */).clone()], &[])?;
    v_text = rt::method(&rt::g(n::G_NO_THEN_A_LINE_ONLY), "sub", &[rt::k(K + 1 /*  */).clone(), v_text.clone()], &[])?;
    if !rt::truthy(&v_keep_the_repair) {
        v_text = rt::method(&rt::g(n::G_NO_LEAD), "sub", &[rt::k(K + 1 /*  */).clone(), v_text.clone()], &[])?;
    }
    v_changed = V::Bool(true);
    'l673: loop {
        if !rt::truthy(&v_changed) { break 'l673; }
        v_changed = V::Bool(false);
        v_bare = if rt::truthy(&v_keep_the_repair) { v_text.clone() } else { rt::method(&rt::g(n::G_NO_LEAD), "sub", &[rt::k(K + 1 /*  */).clone(), v_text.clone()], &[])? };
        if !rt::eq(&v_bare, &v_text) {
            let p674_0 = v_bare.clone();
            let p674_1 = V::Bool(true);
            v_text = p674_0;
            v_changed = p674_1;
            continue 'l673;
        }
        'l676: for x675 in rt::iter(&rt::b(B::sorted, &[rt::g(n::G_LEAD_IN)], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
            v_lead = x675;
            v_low = rt::lower(&v_text)?;
            if (rt::truthy(&rt::method(&v_low, "startswith", &[v_lead.clone()], &[])?) && rt::contains(rt::k(K + 268), &rt::slice(&v_low, &V::int(rt::len(&v_lead)?), &rt::add(&V::int(rt::len(&v_lead)?), &V::Int(1))?, &V::None)?)?) {
                v_text = rt::method(&rt::slice(&v_text, &V::int(rt::len(&v_lead)?), &V::None, &V::None)?, "lstrip", &[rt::k(K + 269 /*  ,;:-!?. */).clone()], &[])?;
                v_changed = V::Bool(true);
                break 'l676;
            }
        }
        if !rt::truthy(&v_changed) {
            v_done = self::_after_a_reaction(&[v_text.clone()])?;
            if !rt::eq(&v_done, &v_text) {
                let p677_0 = v_done.clone();
                let p677_1 = V::Bool(true);
                v_text = p677_0;
                v_changed = p677_1;
            }
        }
    }
    return Ok(v_text.clone());
}
static SIG__strip_lead_in: rt::Sig = rt::Sig { name: "_strip_lead_in", params: &["clean", "keep_the_repair"], positional: 2, vararg: false, kwarg: false };

/// "sorry, i mean saturday" with the apology and the repair taken off: "saturday".
///
/// For a module that says a correction back in the person's own words: the frame is what they
/// said to steer, not the thing they steered to.
pub fn without_the_frame(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    return Ok(self::_strip_lead_in(&[rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o678 = v_clean.clone(); if rt::truthy(&o678) { o678 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?, V::Bool(false)])?);
}
static SIG_without_the_frame: rt::Sig = rt::Sig { name: "without_the_frame", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// `said` with the chat-speak folded, so the echo does not read "im" or "dont" or "yrs".
pub fn _spoken(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_words = V::Undef;
    let mut v_place = V::Undef;
    let mut v_word = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_after = V::Undef;
    let mut v_before = V::Undef;
    v_said = rt::method(&rt::g(n::G_COUNTED_STARS), "sub", &[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["match"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    Ok(rt::index(&rt::g(n::G_STAR_COUNT), &rt::b(B::int, &[rt::method(&v_match, "group", &[rt::k(K + 183 /* count */).clone()], &[])?], &[])?)?)
}) }, v_said.clone()], &[])?;
    v_said = rt::method(&rt::g(n::G_ONE_STAR), "sub", &[rt::k(K + 270 /* an A* */).clone(), v_said.clone()], &[])?;
    v_said = rt::method(&rt::g(n::G_COUNTED_LETTERS), "sub", &[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["match"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    Ok(rt::add(&rt::add(&rt::add(&rt::index(&rt::g(n::G_LETTER_COUNT), &rt::b(B::int, &[rt::method(&v_match, "group", &[rt::k(K + 183 /* count */).clone()], &[])?], &[])?)?, rt::k(K + 0 /*   */))?, &rt::method(&rt::method(&v_match, "group", &[rt::k(K + 271 /* letter */).clone()], &[])?, "upper", &[], &[])?)?, rt::k(K + 3 /* s */))?)
}) }, v_said.clone()], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G_A_DEGREE), "search", &[v_said.clone()], &[])?) {
        v_said = rt::method(&rt::g(n::G_DEGREE_CLASS), "sub", &[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["match"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v_match = a[0].clone();
        Ok(rt::add(&rt::add(&rt::method(&v_match, "group", &[rt::k(K + 272 /* first */).clone()], &[])?, rt::k(K + 43 /* : */))?, &rt::method(&v_match, "group", &[rt::k(K + 273 /* second */).clone()], &[])?)?)
}) }, v_said.clone()], &[])?;
    }
    v_said = rt::method(&rt::g(n::G_WITH_SLASH), "sub", &[rt::k(K + 274 /* with  */).clone(), v_said.clone()], &[])?;
    v_said = rt::method(&rt::g(n::G_TWO_TO), "sub", &[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["match"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    Ok(rt::add(&rt::slice(&rt::method(&v_match, "group", &[V::Int(0)], &[])?, &V::None, &V::Int(-1), &V::None)?, rt::k(K + 275 /* to */))?)
}) }, v_said.clone()], &[])?;
    v_said = rt::method(&rt::g(n::G_TWO_PLACE), "sub", &[rt::k(K + 276 /* to  */).clone(), v_said.clone()], &[])?;
    v_said = rt::method(&rt::g(n::G_TWO_VERB), "sub", &[rt::k(K + 276 /* to  */).clone(), v_said.clone()], &[])?;
    v_out = V::list(vec![]);
    v_words = rt::split(&v_said)?;
    'l680: for x679 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w681 = x679;
        let u681 = rt::unpack(&w681, 2)?;
        v_place = u681[0].clone();
        v_word = u681[1].clone();
        v_bare = rt::method(&rt::lower(&v_word)?, "strip", &[rt::k(K + 277 /* .,;:!? */).clone()], &[])?;
        v_tail = rt::slice(&v_word, &V::int(rt::len(&rt::method(&v_word, "rstrip", &[rt::k(K + 277 /* .,;:!? */).clone()], &[])?)?), &V::None, &V::None)?;
        v_after = if rt::lt(&rt::add(&v_place, &V::Int(1))?, &V::int(rt::len(&v_words)?))? { rt::method(&rt::lower(&rt::index(&v_words, &rt::add(&v_place, &V::Int(1))?)?)?, "strip", &[rt::k(K + 277 /* .,;:!? */).clone()], &[])? } else { rt::k(K + 1 /*  */).clone() };
        v_before = if rt::truthy(&v_place) { rt::method(&rt::lower(&rt::index(&v_words, &rt::sub(&v_place, &V::Int(1))?)?)?, "strip", &[rt::k(K + 277 /* .,;:!? */).clone()], &[])? } else { rt::k(K + 1 /*  */).clone() };
        if rt::eq_str(&v_bare, "yer") {
            let _ = rt::method(&v_out, "append", &[rt::add(&if (!rt::truthy(&v_after) || rt::contains(&rt::g(n::G_YES_AFTER), &v_after)?) { rt::k(K + 279 /* yeah */).clone() } else { rt::k(K + 280 /* your */).clone() }, &v_tail)?], &[])?;
        } else {
            if (rt::eq_str(&v_bare, "its") && rt::contains(&rt::g(n::G_ITS_OWNS_AFTER), &v_before)?) {
                let _ = rt::method(&v_out, "append", &[v_word.clone()], &[])?;
            } else {
                if rt::contains(&rt::g(n::G_SPEAK), &v_bare)? {
                    let _ = rt::method(&v_out, "append", &[rt::add(&rt::index(&rt::g(n::G_SPEAK), &v_bare)?, &v_tail)?], &[])?;
                } else {
                    if rt::contains(&rt::g(n::G_SHORT), &v_bare)? {
                        let _ = rt::method(&v_out, "append", &[rt::add(&rt::index(&rt::g(n::G_SHORT), &v_bare)?, &v_tail)?], &[])?;
                    } else {
                        let _ = rt::method(&v_out, "append", &[v_word.clone()], &[])?;
                    }
                }
            }
        }
    }
    return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[v_out.clone()], &[])?);
}
static SIG__spoken: rt::Sig = rt::Sig { name: "_spoken", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// `said` without the words that say a choice was made: "lets go with the focus" -> "the
/// focus", "make it a dog" -> "a dog".
///
/// A frame with nothing after it ("lets go with that") is left whole: there is no thing to say
/// back, and the line is not an echo at all.
pub fn _pick_off(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_rest = V::Undef;
    v_match = rt::method(&rt::g(n::G_PICK_FRAME), "match", &[{ let o682 = v_said.clone(); if rt::truthy(&o682) { o682 } else { rt::k(K + 1 /*  */).clone() } }], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(v_said.clone());
    }
    v_rest = rt::method(&rt::slice(&{ let o683 = v_said.clone(); if rt::truthy(&o683) { o683 } else { rt::k(K + 1 /*  */).clone() } }, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?, "strip", &[rt::k(K + 282 /*  ,;:-.!?— */).clone()], &[])?;
    if rt::lt(&V::int(rt::len(&rt::split(&v_rest)?)?), &V::Int(1))? {
        return Ok(v_said.clone());
    }
    return Ok(v_rest.clone());
}
static SIG__pick_off: rt::Sig = rt::Sig { name: "_pick_off", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// `said` without the chat-speak hanging off the end, so the echo is the fact and not the
/// filler: "im veggie tho" -> "you're veggie", "im veggie" unchanged.
pub fn _tail_off(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_low = V::Undef;
    let mut v_cut = V::Undef;
    v_said = crate::memory::filler::without_filler(&[v_said.clone()])?;
    v_words = rt::split(&v_said)?;
    'l684: loop {
        if !rt::truthy(&v_words) { break 'l684; }
        v_low = rt::method(&rt::lower(&rt::method(rt::k(K + 0 /*   */), "join", &[v_words.clone()], &[])?)?, "strip", &[rt::k(K + 257 /*  ,;:- */).clone()], &[])?;
        v_cut = 'n685: {         for x686 in rt::iter(&rt::g(crate::memory::facts::n::G_FILLER_TAIL_PHRASES))? {
        let v_phrase = x686;
        if !rt::truthy(&rt::method(&v_low, "endswith", &[v_phrase.clone()], &[])?) { continue; }
        break 'n685 v_phrase.clone();
        }
V::None };
        if (!rt::truthy(&v_cut) || rt::le(&V::int(rt::len(&v_words)?), &V::int(rt::len(&rt::split(&v_cut)?)?))?) {
            break 'l684;
        }
        v_words = rt::slice(&v_words, &V::None, &rt::neg(&V::int(rt::len(&rt::split(&v_cut)?)?))?, &V::None)?;
    }
    return Ok(rt::method(&rt::method(rt::k(K + 0 /*   */), "join", &[v_words.clone()], &[])?, "strip", &[rt::k(K + 257 /*  ,;:- */).clone()], &[])?);
}
static SIG__tail_off: rt::Sig = rt::Sig { name: "_tail_off", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// `said` without the wrong value it replaced: "my budget is 400 a month not 300" -> "my
/// budget is 400 a month".
///
/// Only a value is taken off. "my sister is not coming" and "my son is not well" carry the same
/// shape and are whole facts, so the cut needs a value on one side of the "not": the number or
/// the day it corrects, on either side of it.
pub fn _contrast_off(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_again = V::Undef;
    let mut v_match = V::Undef;
    let mut v_old = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_restated = V::Undef;
    v_again = rt::method(&rt::g(n::G_CONTRAST_SAID_AGAIN), "match", &[rt::strip(&rt::str(&{ let o687 = v_said.clone(); if rt::truthy(&o687) { o687 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    if (rt::truthy(&v_again) && rt::truthy(&self::_a_value(&[rt::method(&v_again, "group", &[rt::k(K + 283 /* old */).clone()], &[])?])?)) {
        return Ok(rt::rem(rt::k(K + 161 /* %s %s */), &V::tuple(vec![rt::method(&v_again, "group", &[rt::k(K + 60 /* thing */).clone()], &[])?, rt::method(&v_again, "group", &[rt::k(K + 284 /* new */).clone()], &[])?]))?);
    }
    v_match = rt::method(&rt::g(n::G_CONTRAST), "search", &[{ let o688 = v_said.clone(); if rt::truthy(&o688) { o688 } else { rt::k(K + 1 /*  */).clone() } }], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(v_said.clone());
    }
    v_old = V::list({ let mut l689: Vec<V> = Vec::new();
    for x690 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 285 /* \\s+ */).clone(), rt::method(&rt::method(&v_match, "group", &[rt::k(K + 283 /* old */).clone()], &[])?, "strip", &[rt::k(K + 286 /*  .,;:- */).clone()], &[])?], &[])?)? {
    let v_word = x690;
    if !rt::truthy(&v_word) { continue; }
    l689.push(v_word.clone());
    }
l689 });
    if (rt::truthy(&v_old) && rt::contains(rt::k(K + 287), &rt::lower(&rt::index(&v_old, &V::Int(0))?)?)?) {
        v_old = rt::slice(&v_old, &V::Int(1), &V::None, &V::None)?;
    }
    if (!rt::truthy(&v_old) || !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 288 /* [a-z0-9] */).clone(), rt::index(&v_old, &V::Int(0))?, V::Int(2)], &[])?)) {
        return Ok(v_said.clone());
    }
    v_kept = V::list({ let mut l691: Vec<V> = Vec::new();
    for x692 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 285 /* \\s+ */).clone(), rt::method(&rt::slice(&v_said, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?, "strip", &[rt::k(K + 286 /*  .,;:- */).clone()], &[])?], &[])?)? {
    let v_word = x692;
    if !rt::truthy(&v_word) { continue; }
    l691.push(v_word.clone());
    }
l691 });
    if rt::contains(&rt::g(n::G_NOT_A_VALUE), &rt::lower(&rt::index(&v_old, &V::Int(0))?)?)? {
        return Ok(v_said.clone());
    }
    if !(rt::truthy(&self::_a_value(&[rt::index(&v_old, &V::Int(0))?])?) || (rt::truthy(&v_kept) && rt::truthy(&self::_a_value(&[rt::index(&v_kept, &V::Int(-1))?])?))) {
        return Ok(v_said.clone());
    }
    v_restated = self::_the_value_put_right(&[v_said.clone(), v_match.clone()])?;
    if rt::truthy(&v_restated) {
        return Ok(v_restated.clone());
    }
    return Ok(rt::slice(&v_said, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?);
}
static SIG__contrast_off: rt::Sig = rt::Sig { name: "_contrast_off", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// `said` without the reason a correction gave for itself: "you mean 75 because I lost some"
/// -> "you mean 75".
///
/// The reason is the why of the change, not the value that changed, so a reply that names the
/// value says the value: "you said 75 because." is the machine. A line that is not a correction
/// keeps its reason, because there the reason is the fact ("you're tired because you were up all
/// night").
pub fn _reason_off(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_clean = a[1].clone();
    let mut v_match = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G_A_CORRECTION_IN_FRONT), "match", &[{ let o693 = v_clean.clone(); if rt::truthy(&o693) { o693 } else { rt::k(K + 1 /*  */).clone() } }], &[])?) {
        return Ok(v_said.clone());
    }
    v_match = rt::method(&rt::g(n::G_A_REASON_TAIL), "search", &[{ let o694 = v_said.clone(); if rt::truthy(&o694) { o694 } else { rt::k(K + 1 /*  */).clone() } }], &[])?;
    if (!rt::truthy(&v_match) || !rt::truthy(&rt::method(&rt::slice(&v_said, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?, "strip", &[rt::k(K + 257 /*  ,;:- */).clone()], &[])?)) {
        return Ok(v_said.clone());
    }
    return Ok(rt::slice(&v_said, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?);
}
static SIG__reason_off: rt::Sig = rt::Sig { name: "_reason_off", params: &["said", "clean"], positional: 2, vararg: false, kwarg: false };

/// The line with the value a restated correction puts right, or "" for any other shape.
///
/// A correction can put the old value in the middle of the line rather than at its end: "hes not
/// 4 hes 5", "my son is not 4 hes 5". The cut above leaves only what stands in front of the
/// "not", so the person was told "Got it — he's." and "Got it — your son is." - the
/// bot handing back the first half of their sentence with the fact gone. The value the line is
/// corrected to is the last one in the clause, and what is in front of it names the subject
/// without naming a value, so the line goes back together with that value on the end.
pub fn _the_value_put_right(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_match = a[1].clone();
    let mut v_head = V::Undef;
    let mut v_words = V::Undef;
    let mut v_second = V::Undef;
    let mut v_between = V::Undef;
    v_head = rt::method(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::slice(&rt::str(&{ let o695 = v_said.clone(); if rt::truthy(&o695) { o695 } else { rt::k(K + 1 /*  */).clone() } }), &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?)?], &[])?, "strip", &[rt::k(K + 289 /*  ,;:-— */).clone()], &[])?;
    if !rt::truthy(&v_head) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if { let mut r696 = false;
    'g696: for x697 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 285 /* \\s+ */).clone(), v_head.clone()], &[])?)? {
    let v_word = x697;
    if rt::truthy(&self::_a_value(&[v_word.clone()])?) { r696 = true; break 'g696; }
    }
r696 } {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_words = V::list({ let mut l698: Vec<V> = Vec::new();
    for x699 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 285 /* \\s+ */).clone(), rt::method(&rt::method(&v_match, "group", &[rt::k(K + 283 /* old */).clone()], &[])?, "strip", &[rt::k(K + 286 /*  .,;:- */).clone()], &[])?], &[])?)? {
    let v_word = x699;
    if !rt::truthy(&v_word) { continue; }
    l698.push(v_word.clone());
    }
l698 });
    if rt::lt(&V::int(rt::len(&v_words)?), &V::Int(3))? {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_second = 'n700: {     for x701 in rt::iter(&rt::b(B::range, &[V::Int(1), V::int(rt::len(&v_words)?)], &[])?)? {
    let v_at = x701;
    if !rt::truthy(&self::_a_value(&[rt::index(&v_words, &v_at)?])?) { continue; }
    break 'n700 v_at.clone();
    }
V::None };
    if rt::is_none(&v_second) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_between = V::list({ let mut l702: Vec<V> = Vec::new();
    for x703 in rt::iter(&rt::slice(&v_words, &V::Int(1), &v_second, &V::None)?)? {
    let v_word = x703;
    l702.push(rt::method(&rt::lower(&v_word)?, "strip", &[rt::k(K + 106 /* .,!?'’ */).clone()], &[])?);
    }
l702 });
    if (!rt::truthy(&v_between) || { let mut r704 = false;
    'g704: for x705 in rt::iter(&v_between)? {
    let v_word = x705;
    if !rt::contains(&rt::g(n::G_BETWEEN_VALUES), &v_word)? { r704 = true; break 'g704; }
    }
r704 }) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(rt::add(&rt::add(&v_head, rt::k(K + 0 /*   */))?, &rt::method(rt::k(K + 0 /*   */), "join", &[rt::slice(&v_words, &v_second, &V::None, &V::None)?], &[])?)?);
}
static SIG__the_value_put_right: rt::Sig = rt::Sig { name: "_the_value_put_right", params: &["said", "match"], positional: 2, vararg: false, kwarg: false };

/// Whether this word is a value a correction can replace ("300", "june", "£40").
pub fn _a_value(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_low = V::Undef;
    v_low = rt::lower(&rt::method(&rt::str(&{ let o706 = v_word.clone(); if rt::truthy(&o706) { o706 } else { rt::k(K + 1 /*  */).clone() } }), "strip", &[rt::k(K + 290 /*  .,;:!?’' */).clone()], &[])?)?;
    if !rt::truthy(&v_low) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_VALUE), "match", &[v_low.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::contains(&rt::g(n::G_DAYS), &v_low)? || rt::contains(&rt::g(n::G_MONTHS), &v_low)?)));
}
static SIG__a_value: rt::Sig = rt::Sig { name: "_a_value", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// `said` down to MOST characters at a word boundary, so an echo stays an echo.
pub fn _cut(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_kept = V::Undef;
    if rt::le(&V::int(rt::len(&v_said)?), &rt::g(n::G_MOST))? {
        return Ok(v_said.clone());
    }
    v_kept = rt::method(&rt::index(&rt::method(&rt::slice(&v_said, &V::None, &rt::g(n::G_MOST), &V::None)?, "rsplit", &[rt::k(K + 0 /*   */).clone(), V::Int(1)], &[])?, &V::Int(0))?, "rstrip", &[rt::k(K + 257 /*  ,;:- */).clone()], &[])?;
    return Ok(if rt::contains(&v_kept, rt::k(K + 0 /*   */))? { v_kept.clone() } else { rt::slice(&v_said, &V::None, &rt::g(n::G_MOST), &V::None)? });
}
static SIG__cut: rt::Sig = rt::Sig { name: "_cut", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// `text` as one sentence piece: the second person in lower case, and nothing else
/// changed, so a proper name ("Tokyo") keeps the capital the person gave it.
pub fn _tidy(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_out = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_low = V::Undef;
    v_words = rt::split(&v_text)?;
    v_out = V::list(vec![]);
    'l708: for x707 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w709 = x707;
        let u709 = rt::unpack(&w709, 2)?;
        v_index = u709[0].clone();
        v_word = u709[1].clone();
        v_low = rt::lower(&v_word)?;
        if rt::contains(rt::k(K + 291), &v_low)? {
            v_word = v_low.clone();
        } else {
            if (rt::eq(&v_index, &V::Int(0)) && rt::contains(&rt::g(n::G_FIRST_WORD), &v_low)?) {
                v_word = v_low.clone();
            }
        }
        let _ = rt::method(&v_out, "append", &[v_word.clone()], &[])?;
    }
    return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[v_out.clone()], &[])?);
}
static SIG__tidy: rt::Sig = rt::Sig { name: "_tidy", params: &["text"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_loss, rt::import_from(crate::compose::ID, "loss")?);
    rt::gset(n::G_negated, rt::import_from(crate::compose::ID, "negated")?);
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_trouble, rt::import_from(crate::compose::ID, "trouble")?);
    rt::gset(n::G_reads_as_bad_news, rt::import_from(crate::compose::badnews::ID, "reads_as_bad_news")?);
    rt::gset(n::G_reads_for_a_pet, rt::import_from(crate::compose::badnews::ID, "reads_for_a_pet")?);
    rt::gset(n::G_reads_like_a_symptom, rt::import_from(crate::compose::badnews::ID, "reads_like_a_symptom")?);
    rt::gset(n::G_reads_as_good_news, rt::import_from(crate::compose::goodnews::ID, "reads_as_good_news")?);
    rt::gset(n::G_reads_as_settled, rt::import_from(crate::compose::goodnews::ID, "reads_as_settled")?);
    rt::gset(n::G_worry_on_the_table, rt::import_from(crate::compose::goodnews::ID, "worry_on_the_table")?);
    rt::gset(n::G_understanding, rt::import_from(crate::understanding::ID, "understand")?);
    rt::gset(n::G_SHIFT_EARLY, rt::import_from(crate::understanding::kinds::ID, "SHIFT_EARLY")?);
    rt::gset(n::G_SHIFT_LATE, rt::import_from(crate::understanding::kinds::ID, "SHIFT_LATE")?);
    rt::gset(n::G_VERBISH, rt::import_from(crate::understanding::kinds::ID, "VERBISH")?);
    rt::gset(n::G_NUMBER_WORDS, rt::import_from(crate::understanding::topics::ID, "NUMBER_WORDS")?);
    rt::gset(n::G_LEFT_OFF_CONTRACTION, rt::import_from(crate::understanding::normalize::ID, "LEFT_OFF_CONTRACTION")?);
    rt::gset(n::G_LEADERS, rt::import_from(crate::understanding::normalize::ID, "LEADERS")?);
    rt::gset(n::G_opens_without_subject, rt::import_from(crate::understanding::normalize::ID, "opens_without_subject")?);
    rt::gset(n::G_without_a_leading_exclamation, rt::import_from(crate::understanding::normalize::ID, "without_a_leading_exclamation")?);
    rt::gset(n::G_last_user, rt::import_from(crate::memory::ID, "last_user")?);
    rt::gset(n::G_there_is_a_chat, rt::import_from(crate::memory::ID, "there_is_a_chat")?);
    rt::gset(n::G_opening, rt::import_from(crate::memory::ID, "opening")?);
    rt::gset(n::G_say_it_back, rt::import_from(crate::memory::ID, "you")?);
    rt::gset(n::G_facts, rt::import_from(crate::memory::ID, "facts")?);
    rt::gset(n::G_hours_after, rt::import_from(crate::memory::ID, "hours")?);
    rt::gset(n::G_named, rt::import_from(crate::memory::ID, "named")?);
    rt::gset(n::G_narrow, rt::import_from(crate::memory::ID, "narrow")?);
    rt::gset(n::G_not_a_trip, rt::import_from(crate::memory::ID, "not_a_trip")?);
    rt::gset(n::G_taste, rt::import_from(crate::memory::ID, "taste")?);
    rt::gset(n::G_topics, rt::import_from(crate::memory::ID, "topics")?);
    rt::gset(n::G_stuck_line, rt::import_from(crate::memory::ID, "stuck")?);
    rt::gset(n::G_DAYS, rt::import_from(crate::memory::facts::ID, "DAYS")?);
    rt::gset(n::G_MONTHS, rt::import_from(crate::memory::facts::ID, "MONTHS")?);
    rt::gset(n::G_a_limit_on_the_plan, rt::import_from(crate::memory::facts::ID, "a_limit_on_the_plan")?);
    rt::gset(n::G__person_from_pronoun, rt::import_from(crate::memory::relations::ID, "_person_from_pronoun")?);
    rt::gset(n::G__pronoun_fits, rt::import_from(crate::memory::relations::ID, "_pronoun_fits")?);
    rt::gset(n::G_CHILD, rt::import_from(crate::memory::store_lines::ID, "CHILD")?);
    rt::gset(n::G_PERSON_GROUP, rt::import_from(crate::memory::store_lines::ID, "PERSON_GROUP")?);
    rt::gset(n::G_FACTS, rt::k(K + 292).clone());
    rt::gset(n::G_EXPLAIN_TAIL, rt::k(K + 293).clone());
    rt::gset(n::G_HAVE_THING, rt::pattern(rt::k(K + 294), &V::Int(2))?);
    rt::gset(n::G_NOT_A_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 295))?], &[])?);
    rt::gset(n::G_AN_AIM, rt::pattern(rt::k(K + 296), &V::Int(2))?);
    rt::gset(n::G_A_FEELING_ABOUT_IT, rt::pattern(rt::k(K + 297), &V::Int(2))?);
    rt::gset(n::G_SOMEONE_GOOD, rt::pattern(rt::k(K + 298), &V::Int(2))?);
    rt::gset(n::G_SOMEONE_TAIL, rt::k(K + 299).clone());
    rt::gset(n::G_SOMEONE_COMING, rt::pattern(rt::k(K + 300), &V::Int(2))?);
    rt::gset(n::G_NOT_A_VISIT, rt::pattern(rt::k(K + 301), &V::Int(2))?);
    rt::gset(n::G_VISIT_TAIL, rt::k(K + 302).clone());
    rt::gset(n::G_SOMEONE_MILESTONE, rt::pattern(rt::k(K + 303), &V::Int(2))?);
    rt::gset(n::G_SOMEONE_MILESTONE_TAIL, rt::k(K + 304).clone());
    rt::gset(n::G_A_SECOND_PERSON, rt::pattern(rt::k(K + 305), &V::Int(2))?);
    rt::gset(n::G_A_BIRTHDAY_TOLD, rt::pattern(rt::k(K + 306 /* \\b(?:birthday|bday|dob|date of birth)\\b */), &V::Int(2))?);
    rt::gset(n::G_A_PLAN_VERB, rt::pattern(rt::k(K + 307 /* \\b(?:is|are|was|were)\\s+(?P<verb>[a-z]+ing)\\b */), &V::Int(2))?);
    rt::gset(n::G_A_DATE_TOLD, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 308 /* \\b(?: */), &rt::method(rt::k(K + 309 /* | */), "join", &[rt::g_checked(n::G_MONTHS, "MONTHS")?], &[])?)?, rt::k(K + 309 /* | */))?, &rt::method(rt::k(K + 309 /* | */), "join", &[rt::g_checked(n::G_DAYS, "DAYS")?], &[])?)?, rt::k(K + 310))?, &V::Int(2))?);
    rt::gset(n::G__a_relation, rt::def(&SIG__a_relation, vec![], self::_a_relation));
    rt::gset(n::G__the_pronoun, rt::def(&SIG__the_pronoun, vec![], self::_the_pronoun));
    rt::gset(n::G__the_ages_held, rt::def(&SIG__the_ages_held, vec![], self::_the_ages_held));
    rt::gset(n::G__people_in_chat, rt::def(&SIG__people_in_chat, vec![], self::_people_in_chat));
    rt::gset(n::G_a_person_named_alone, rt::def(&SIG_a_person_named_alone, vec![], self::a_person_named_alone));
    rt::gset(n::G__the_question_about, rt::def(&SIG__the_question_about, vec![V::Undef, V::Undef, V::Undef, V::Undef, rt::k(K + 1 /*  */).clone()], self::_the_question_about));
    rt::gset(n::G_A_POINTED_AT, rt::pattern(rt::k(K + 311), &V::Int(0))?);
    rt::gset(n::G_a_person_pointed_at, rt::def(&SIG_a_person_pointed_at, vec![], self::a_person_pointed_at));
    rt::gset(n::G__how_many_people, rt::def(&SIG__how_many_people, vec![], self::_how_many_people));
    rt::gset(n::G__the_people_pointed_at, rt::def(&SIG__the_people_pointed_at, vec![], self::_the_people_pointed_at));
    rt::gset(n::G__an_age_held, rt::def(&SIG__an_age_held, vec![], self::_an_age_held));
    rt::gset(n::G__the_person_pointed_at, rt::def(&SIG__the_person_pointed_at, vec![], self::_the_person_pointed_at));
    rt::gset(n::G_a_second_person, rt::def(&SIG_a_second_person, vec![], self::a_second_person));
    rt::gset(n::G_A_PERSON_ALONE, rt::pattern(rt::k(K + 312), &V::Int(2))?);
    rt::gset(n::G_WHICH_ONE, rt::pattern(rt::k(K + 313), &V::Int(0))?);
    rt::gset(n::G_A_GROUP_ALONE, rt::k(K + 314).clone());
    rt::gset(n::G_A_POSITION, rt::k(K + 315).clone());
    rt::gset(n::G_A_POSITION_MAYBE_A_THING, rt::b(B::frozenset, &[rt::k(K + 316).clone()], &[])?);
    rt::gset(n::G_A_POSITION_LINES, rt::k(K + 317).clone());
    rt::gset(n::G_A_PERSON_ALONE_LINES, rt::k(K + 318).clone());
    rt::gset(n::G_A_KNOWN_AGE_LINES, rt::k(K + 319).clone());
    rt::gset(n::G_A_TWO_ALONE_LINES, rt::k(K + 320).clone());
    rt::gset(n::G_A_GROUP_ALONE_LINES, rt::k(K + 321).clone());
    rt::gset(n::G_FRAMES, rt::k(K + 322).clone());
    rt::gset(n::G_STILL_TO_DO, rt::pattern(rt::k(K + 323), &V::Int(2))?);
    rt::gset(n::G_NOT_ONE_THING, rt::pattern(rt::k(K + 324 /* \\b(?:and|but|so|because|that|if|when|which)\\b */), &V::Int(2))?);
    rt::gset(n::G_THE_LIMIT_GOES_FIRST, rt::k(K + 325).clone());
    rt::gset(n::G__A_PLAN_WAS_GIVEN, rt::pattern(rt::k(K + 326), &V::Int(2))?);
    rt::gset(n::G__the_last_reply_gave_a_plan, rt::def(&SIG__the_last_reply_gave_a_plan, vec![], self::_the_last_reply_gave_a_plan));
    rt::gset(n::G__a_limit_on_the_plan, rt::def(&SIG__a_limit_on_the_plan, vec![], self::_a_limit_on_the_plan));
    rt::gset(n::G_DAY_SOON, rt::pattern(rt::k(K + 327), &V::Int(2))?);
    rt::gset(n::G_DAY_BEEN_AND_GONE, rt::pattern(rt::k(K + 328), &V::Int(2))?);
    rt::gset(n::G_A_DOING, rt::pattern(rt::k(K + 329), &V::Int(2))?);
    rt::gset(n::G_A_FIGURE, rt::pattern(rt::k(K + 330 /* \\b\\d{3,}\\b */), &V::Int(0))?);
    rt::gset(n::G_A_DOING_TURNED_DOWN, rt::pattern(rt::k(K + 331), &V::Int(0))?);
    rt::gset(n::G_DAY_JUST_A_STATE, rt::pattern(rt::k(K + 332), &V::Int(2))?);
    rt::gset(n::G_DAY_FAR, rt::pattern(rt::k(K + 333), &V::Int(2))?);
    rt::gset(n::G_A_DAY_ASKED, rt::pattern(rt::k(K + 334), &V::Int(2))?);
    rt::gset(n::G_NOT_A_DAY_TO_LOOK_FORWARD_TO, rt::pattern(rt::k(K + 335), &V::Int(2))?);
    rt::gset(n::G_SOON_TAIL, rt::k(K + 336).clone());
    rt::gset(n::G_FAR_TAIL, rt::k(K + 337).clone());
    rt::gset(n::G_SORRY_TAIL, rt::k(K + 338).clone());
    rt::gset(n::G__a_day_coming, rt::def(&SIG__a_day_coming, vec![], self::_a_day_coming));
    rt::gset(n::G__SAID_BACK, V::tuple({ let mut l710: Vec<V> = Vec::new();
    for x711 in rt::iter(&rt::g_checked(n::G_FRAMES, "FRAMES")?)? {
    let v_frame = x711;
    l710.push(V::tuple(vec![rt::lower(&rt::strip(&rt::index(&rt::method(&v_frame, "split", &[rt::k(K + 68 /* { */).clone(), V::Int(1)], &[])?, &V::Int(0))?)?)?, rt::lower(&rt::strip(&rt::index(&rt::method(&v_frame, "rsplit", &[rt::k(K + 69 /* } */).clone(), V::Int(1)], &[])?, &V::Int(-1))?)?)?]));
    }
l710 }));
    rt::gset(n::G__SENTENCE, rt::pattern(rt::k(K + 87 /* (?<=[.!?])\\s+ */), &V::Int(0))?);
    rt::gset(n::G__SPACED_DASH, rt::pattern(rt::k(K + 339 /* \\s+(?:\\u2014|\\u2013|-)\\s+ */), &V::Int(0))?);
    rt::gset(n::G_reads_as_a_receipt, rt::def(&SIG_reads_as_a_receipt, vec![], self::reads_as_a_receipt));
    rt::gset(n::G__one_frame, rt::def(&SIG__one_frame, vec![], self::_one_frame));
    rt::gset(n::G_WORK_FRAMES, rt::k(K + 340).clone());
    rt::gset(n::G_WORK_PLACE, rt::b(B::frozenset, &[rt::k(K + 341).clone()], &[])?);
    rt::gset(n::G_HABIT_TAIL, rt::k(K + 342).clone());
    rt::gset(n::G_GOING_TAIL, rt::k(K + 343).clone());
    rt::gset(n::G_TRIP_TAIL, rt::k(K + 344).clone());
    rt::gset(n::G_OCCASION_TAIL, rt::k(K + 345).clone());
    rt::gset(n::G_PET_TAIL_ONE, rt::k(K + 346).clone());
    rt::gset(n::G_PET_TAIL_MANY, rt::k(K + 347).clone());
    rt::gset(n::G_OCCASION_FLAT_TAIL, rt::k(K + 348).clone());
    rt::gset(n::G_DIARY_WORDS, rt::k(K + 349).clone());
    rt::gset(n::G_DIARY_THING, rt::pattern(&rt::add(&rt::add(rt::k(K + 308 /* \\b(?: */), &rt::method(rt::k(K + 309 /* | */), "join", &[rt::g_checked(n::G_DIARY_WORDS, "DIARY_WORDS")?], &[])?)?, rt::k(K + 350 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G_DIARY_TIME, rt::pattern(rt::k(K + 351), &V::Int(2))?);
    rt::gset(n::G_DIARY_TAIL, rt::k(K + 352).clone());
    rt::gset(n::G_DIARY_TIME_TAIL, rt::k(K + 353).clone());
    rt::gset(n::G_MEETING_TAIL, rt::k(K + 354).clone());
    rt::gset(n::G_MEETING_TIME_TAIL, rt::k(K + 355).clone());
    rt::gset(n::G_COMING_TO_STAY, rt::pattern(rt::k(K + 356), &V::Int(2))?);
    rt::gset(n::G_VISIT_TAIL_ONE, rt::k(K + 357).clone());
    rt::gset(n::G_VISIT_TAIL_MANY, rt::k(K + 358).clone());
    rt::gset(n::G_PLURAL_KIN, rt::b(B::frozenset, &[rt::split(rt::k(K + 359))?], &[])?);
    rt::gset(n::G_A_COMING_WORD, rt::pattern(rt::k(K + 360), &V::Int(0))?);
    rt::gset(n::G__more_than_one_coming, rt::def(&SIG__more_than_one_coming, vec![], self::_more_than_one_coming));
    rt::gset(n::G_OCCASIONS, rt::b(B::frozenset, &[rt::k(K + 361).clone()], &[])?);
    rt::gset(n::G_SHOWER, rt::b(B::frozenset, &[rt::k(K + 362).clone()], &[])?);
    rt::gset(n::G_PLACES_WITH_THE, rt::b(B::frozenset, &[rt::k(K + 363).clone()], &[])?);
    rt::gset(n::G_THING_BEFORE, rt::b(B::frozenset, &[rt::k(K + 364).clone()], &[])?);
    rt::gset(n::G_PAST_PLAN, rt::b(B::frozenset, &[rt::split(rt::k(K + 365 /* went was were been came returned back */))?], &[])?);
    rt::gset(n::G_TRIP_VERB, rt::pattern(rt::k(K + 366), &V::Int(2))?);
    rt::gset(n::G_DESTINATION, rt::pattern(rt::k(K + 367), &V::Int(2))?);
    rt::gset(n::G_ARRIVE_VERB, rt::pattern(rt::k(K + 368), &V::Int(2))?);
    rt::gset(n::G_DESTINATION_ARRIVAL, rt::pattern(rt::k(K + 369), &V::Int(2))?);
    rt::gset(n::G_NOT_A_TRIP, rt::b(B::frozenset, &[rt::split(rt::k(K + 370))?], &[])?);
    rt::gset(n::G_DATE_AHEAD, rt::pattern(rt::k(K + 371), &V::Int(2))?);
    rt::gset(n::G_DREADED_OCCASION, rt::pattern(rt::k(K + 372), &V::Int(2))?);
    rt::gset(n::G_HOW_LONG_ALREADY, rt::pattern(rt::k(K + 373), &V::Int(2))?);
    rt::gset(n::G_reads_as_a_trip, rt::def(&SIG_reads_as_a_trip, vec![], self::reads_as_a_trip));
    rt::gset(n::G_HABIT, rt::pattern(rt::k(K + 374), &V::Int(2))?);
    rt::gset(n::G_GOING, rt::pattern(rt::k(K + 375), &V::Int(2))?);
    rt::gset(n::G_OBLIGED, rt::pattern(rt::k(K + 376), &V::Int(2))?);
    rt::gset(n::G_FEELING, rt::pattern(rt::k(K + 377), &V::Int(2))?);
    rt::gset(n::G_GOING_BAD, rt::pattern(rt::k(K + 378), &V::Int(2))?);
    rt::gset(n::G_BUDGET_FRAMES, rt::k(K + 379).clone());
    rt::gset(n::G_PERIOD, rt::pattern(rt::k(K + 380), &V::Int(2))?);
    rt::gset(n::G_A_SPAN_OF_TIME, rt::pattern(rt::k(K + 381), &V::Int(2))?);
    rt::gset(n::G_FOR_A_THING, rt::pattern(rt::k(K + 382), &V::Int(2))?);
    rt::gset(n::G_BUYING, rt::pattern(rt::k(K + 383), &V::Int(2))?);
    rt::gset(n::G_MONEY, rt::pattern(rt::k(K + 384), &V::Int(2))?);
    rt::gset(n::G_SPENDING_FRAMES, rt::k(K + 385).clone());
    rt::gset(n::G_FOOD_FRAMES, rt::k(K + 386).clone());
    rt::gset(n::G_DRINK_FRAMES, rt::k(K + 387).clone());
    rt::gset(n::G_CONDITION_FOOD, rt::k(K + 388).clone());
    rt::gset(n::G_CONDITION_FRAMES, rt::k(K + 389).clone());
    rt::gset(n::G_OTHER_LIMIT_FRAMES, rt::k(K + 390).clone());
    rt::gset(n::G_LIMIT_FRAMES, rt::k(K + 391).clone());
    rt::gset(n::G_A_STAY_PLAN, rt::pattern(rt::k(K + 392), &V::Int(2))?);
    rt::gset(n::G_A_TRIP_PLAN, rt::pattern(rt::k(K + 393), &V::Int(2))?);
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_A_STAY_PERSON, rt::pattern(rt::k(K + 394), &V::Int(2))?);
    rt::gset(n::G__the_plan_in_hand, rt::def(&SIG__the_plan_in_hand, vec![V::Undef, rt::k(K + 1 /*  */).clone()], self::_the_plan_in_hand));
    rt::gset(n::G__LIMIT_ONLY, rt::b(B::frozenset, &[rt::k(K + 395).clone()], &[])?);
    rt::gset(n::G__OPENS_WITH_AN_ASK, rt::pattern(rt::k(K + 396), &V::Int(2))?);
    rt::gset(n::G_LIKES_FRAMES, rt::k(K + 397).clone());
    rt::gset(n::G_A_LIKE_OF_ONE_THING, rt::pattern(rt::k(K + 398), &V::Int(2))?);
    rt::gset(n::G_A_LIKE_ECHO, rt::pattern(rt::k(K + 399), &V::Int(2))?);
    rt::gset(n::G_A_LIKE_WITH_TWO_HALVES, rt::pattern(rt::k(K + 400), &V::Int(2))?);
    rt::gset(n::G_A_PERSON_LIKED, rt::pattern(rt::k(K + 401), &V::Int(2))?);
    rt::gset(n::G__a_like_of_one_thing, rt::def(&SIG__a_like_of_one_thing, vec![V::Undef, V::None], self::_a_like_of_one_thing));
    rt::gset(n::G__only_a_liking, rt::def(&SIG__only_a_liking, vec![], self::_only_a_liking));
    rt::gset(n::G_a_liked_thing, rt::def(&SIG_a_liked_thing, vec![], self::a_liked_thing));
    rt::gset(n::G__AN_ABILITY, rt::pattern(rt::k(K + 402), &V::Int(2))?);
    rt::gset(n::G_PLAN_TURNS, V::Int(3));
    rt::gset(n::G_a_limit_reply, rt::def(&SIG_a_limit_reply, vec![V::Undef, V::None], self::a_limit_reply));
    rt::gset(n::G_WANTS_IT, rt::pattern(rt::k(K + 403), &V::Int(2))?);
    rt::gset(n::G__a_plan_on_the_table, rt::def(&SIG__a_plan_on_the_table, vec![V::Undef, rt::k(K + 1 /*  */).clone()], self::_a_plan_on_the_table));
    rt::gset(n::G_SAID_BACK_WORDS, V::Int(7));
    rt::gset(n::G_LIMIT_AFTER_THE_LINE, rt::k(K + 404).clone());
    rt::gset(n::G__a_limit_reply, rt::def(&SIG__a_limit_reply, vec![], self::_a_limit_reply));
    rt::gset(n::G_a_limit_for_the_plan, rt::def(&SIG_a_limit_for_the_plan, vec![V::Undef, V::None], self::a_limit_for_the_plan));
    rt::gset(n::G_UP_CLOSED, rt::k(K + 405).clone());
    rt::gset(n::G_LEFT_CLOSED, rt::k(K + 406).clone());
    rt::gset(n::G_SEPARATION, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 407 /* \\b(?:left me|leaving me) */), &rt::g_checked(n::G_LEFT_CLOSED, "LEFT_CLOSED")?)?, rt::k(K + 408))?, &rt::g_checked(n::G_UP_CLOSED, "UP_CLOSED")?)?, rt::k(K + 409))?, &V::Int(0))?);
    rt::gset(n::G_HEAVY_TURNS, V::Int(3));
    rt::gset(n::G__NOT_A_BODY_PART, rt::k(K + 410).clone());
    rt::gset(n::G__BULLIED, rt::pattern(rt::k(K + 411), &V::Int(2))?);
    rt::gset(n::G_HURTS_A_PERSON, rt::pattern(rt::k(K + 412), &V::Int(2))?);
    rt::gset(n::G_A_NAME_WAS_VIOLENT, rt::pattern(rt::k(K + 413), &V::Int(2))?);
    rt::gset(n::G_reads_as_cruelty, rt::def(&SIG_reads_as_cruelty, vec![], self::reads_as_cruelty));
    rt::gset(n::G_HEAVY_FRAMES, rt::k(K + 414).clone());
    rt::gset(n::G_STILL_FRAMES, rt::k(K + 415).clone());
    rt::gset(n::G_LEAD_IN, rt::k(K + 416).clone());
    rt::gset(n::G_WANTS_ANSWER, rt::pattern(rt::k(K + 417), &V::Int(2))?);
    rt::gset(n::G_GREETING, rt::pattern(rt::k(K + 418), &V::Int(2))?);
    rt::gset(n::G_DEATH_WORDS, rt::pattern(rt::k(K + 419 /* \\b(?:die|died|dies|dying|death|dead|kill|killed|suicide)\\b */), &V::Int(2))?);
    rt::gset(n::G_ON_NIGHTS, rt::pattern(rt::k(K + 420), &V::Int(2))?);
    rt::gset(n::G_EARLY_RISE, rt::pattern(rt::k(K + 421), &V::Int(2))?);
    rt::gset(n::G_LATE_FINISH, rt::pattern(rt::k(K + 422), &V::Int(2))?);
    rt::gset(n::G_LONG_SHIFT, rt::pattern(rt::k(K + 423), &V::Int(2))?);
    rt::gset(n::G_SHIFTS_ALL_OVER, rt::pattern(rt::k(K + 424), &V::Int(2))?);
    rt::gset(n::G_WORK_FROM_HOME, rt::pattern(rt::k(K + 425 /* \\bwork(?:ing)? from home\\b|\\bwork from home\\b|\\bwfh\\b */), &V::Int(2))?);
    rt::gset(n::G_NIGHT_TAIL, rt::k(K + 426).clone());
    rt::gset(n::G_EARLY_TAIL, rt::k(K + 427).clone());
    rt::gset(n::G_LATE_TAIL, rt::k(K + 428).clone());
    rt::gset(n::G_LONG_TAIL, rt::k(K + 429).clone());
    rt::gset(n::G_SPREAD_TAIL, rt::k(K + 430).clone());
    rt::gset(n::G_HOME_TAIL, rt::k(K + 431).clone());
    rt::gset(n::G_AN_ASK, rt::pattern(rt::k(K + 432), &V::Int(2))?);
    rt::gset(n::G_reads_as_an_ask, rt::def(&SIG_reads_as_an_ask, vec![], self::reads_as_an_ask));
    rt::gset(n::G_NOT_THE_HOURS, rt::pattern(rt::k(K + 433), &V::Int(2))?);
    rt::gset(n::G_WHEN_DETAIL, rt::pattern(rt::k(K + 434), &V::Int(2))?);
    rt::gset(n::G_WHEN_TODAY, rt::pattern(rt::k(K + 435 /* \\b(?:today|tonight|this (?:morning|afternoon|evening))\\b */), &V::Int(2))?);
    rt::gset(n::G_WHEN_TOMORROW, rt::pattern(rt::k(K + 436 /* \\btomorrow\\b */), &V::Int(2))?);
    rt::gset(n::G_WHEN_DAYS, rt::pattern(rt::k(K + 437), &V::Int(2))?);
    rt::gset(n::G_COUNTED, rt::pattern(rt::k(K + 438), &V::Int(2))?);
    rt::gset(n::G_COUNT, rt::k(K + 439).clone());
    rt::gset(n::G__shape_of, rt::def(&SIG__shape_of, vec![], self::_shape_of));
    rt::gset(n::G_WHEN_TODAY_TAIL, rt::k(K + 440).clone());
    rt::gset(n::G_WHEN_TOMORROW_TAIL, rt::k(K + 441).clone());
    rt::gset(n::G_WHEN_DAYS_TAIL, rt::k(K + 442).clone());
    rt::gset(n::G_WHEN_ROOMY_TAIL, rt::k(K + 443).clone());
    rt::gset(n::G_TIME_WORD, rt::k(K + 444).clone());
    rt::gset(n::G_CLOCK_DETAIL, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 445), &rt::g_checked(n::G_TIME_WORD, "TIME_WORD")?)?, rt::k(K + 446 /* |(?:five|ten|twenty|twenty[- ]five)\\s+to\\s+ */))?, &rt::g_checked(n::G_TIME_WORD, "TIME_WORD")?)?, rt::k(K + 309 /* | */))?, &rt::g_checked(n::G_TIME_WORD, "TIME_WORD")?)?, rt::k(K + 447))?, &V::Int(2))?);
    rt::gset(n::G_CLOCK_AT, rt::pattern(&rt::add(&rt::add(rt::k(K + 448), &rt::g_checked(n::G_TIME_WORD, "TIME_WORD")?)?, rt::k(K + 449 /* )(?:\\s*(?:am|pm))?)\\s*[.!]*$ */))?, &V::Int(2))?);
    rt::gset(n::G_CLOCK_MORNING_TAIL, rt::k(K + 450).clone());
    rt::gset(n::G_CLOCK_AFTER_TAIL, rt::k(K + 451).clone());
    rt::gset(n::G_CLOCK_EVENT, rt::pattern(rt::k(K + 452), &V::Int(2))?);
    rt::gset(n::G_CLOCK_FLAT, rt::pattern(rt::k(K + 453), &V::Int(2))?);
    rt::gset(n::G_CLOCK_FLAT_TAIL, rt::k(K + 454).clone());
    rt::gset(n::G_CLOCK_WORDS, rt::k(K + 455).clone());
    rt::gset(n::G__clock_shape, rt::def(&SIG__clock_shape, vec![], self::_clock_shape));
    rt::gset(n::G_STEP_OPENS, rt::pattern(rt::k(K + 456), &V::Int(2))?);
    rt::gset(n::G__tells_them_what_to_do, rt::def(&SIG__tells_them_what_to_do, vec![], self::_tells_them_what_to_do));
    rt::gset(n::G_WOULD_HAVE_BEEN, rt::pattern(rt::k(K + 457 /* \\bwould(?:\\s*have|'ve)?\\s+(?:\\w+\\s+){0,2}been\\b */), &V::Int(2))?);
    rt::gset(n::G_BODY, rt::pattern(rt::k(K + 458), &V::Int(2))?);
    rt::gset(n::G_BODY_STATE_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 459))?], &[])?);
    rt::gset(n::G_BODY_STATE_PHRASES, rt::b(B::frozenset, &[rt::k(K + 460).clone()], &[])?);
    rt::gset(n::G_BODY_STATE_TAIL, rt::b(B::frozenset, &[rt::split(rt::k(K + 461))?], &[])?);
    rt::gset(n::G__a_bare_state, rt::def(&SIG__a_bare_state, vec![], self::_a_bare_state));
    rt::gset(n::G_BLEED, rt::pattern(rt::k(K + 462), &V::Int(2))?);
    rt::gset(n::G_SELF_INTRO, rt::pattern(rt::k(K + 463), &V::Int(0))?);
    rt::gset(n::G_MEET_GREET, rt::pattern(rt::k(K + 464), &V::Int(2))?);
    rt::gset(n::G_SUBJECT, rt::k(K + 465).clone());
    rt::gset(n::G_STOP, rt::pattern(&rt::add(&rt::add(rt::k(K + 466), &rt::g_checked(n::G_SUBJECT, "SUBJECT")?)?, rt::k(K + 467 /* \\b))\\s* */))?, &V::Int(2))?);
    rt::gset(n::G_WORD, rt::pattern(rt::k(K + 468 /* [A-Za-z0-9'\\u2019-]+ */), &V::Int(0))?);
    rt::gset(n::G_POLITE, rt::pattern(rt::k(K + 469 /* [,\\s]+(?:thanks|thank you|cheers|ta|please|thx)\\s*$ */), &V::Int(2))?);
    rt::gset(n::G_TAIL_OFF, rt::import_from(crate::memory::filler::ID, "TAIL_OFF")?);
    rt::gset(n::G_without_filler, rt::import_from(crate::memory::filler::ID, "without_filler")?);
    rt::gset(n::G_STATE, rt::pattern(rt::k(K + 470), &V::Int(2))?);
    rt::gset(n::G_TROUBLE, rt::pattern(rt::k(K + 471), &V::Int(2))?);
    rt::gset(n::G__EMPTY, rt::b(B::frozenset, &[rt::split(rt::k(K + 472))?], &[])?);
    rt::gset(n::G__FEELING_WORDS, rt::k(K + 473).clone());
    rt::gset(n::G_A_FEELING, rt::pattern(&rt::add(&rt::add(rt::k(K + 308 /* \\b(?: */), &rt::g_checked(n::G__FEELING_WORDS, "_FEELING_WORDS")?)?, rt::k(K + 350 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G_GOOD_MOOD, rt::pattern(rt::k(K + 474), &V::Int(2))?);
    rt::gset(n::G_A_EVENT, rt::pattern(rt::k(K + 475), &V::Int(2))?);
    rt::gset(n::G_A_CLEAR, rt::pattern(rt::k(K + 476), &V::Int(2))?);
    rt::gset(n::G_A_RESULT, rt::pattern(rt::k(K + 477), &V::Int(2))?);
    rt::gset(n::G_A_MOVED, rt::pattern(rt::k(K + 478), &V::Int(2))?);
    rt::gset(n::G_has_news, rt::def(&SIG_has_news, vec![], self::has_news));
    rt::gset(n::G_COMPLAINT, rt::pattern(rt::k(K + 479), &V::Int(2))?);
    rt::gset(n::G__NOT_A_DETAIL, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 480), &rt::getattr(&rt::g_checked(n::G_COMPLAINT, "COMPLAINT")?, "pattern")?)?, rt::k(K + 309 /* | */))?, &rt::g_checked(n::G__FEELING_WORDS, "_FEELING_WORDS")?)?, rt::k(K + 350 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G__SAID_YES_NO, rt::pattern(rt::k(K + 481), &V::Int(2))?);
    rt::gset(n::G__ANSWER_OPENER, rt::pattern(rt::k(K + 482 /* ^(?:ok|okay|course|right)\\b[ ,] */), &V::Int(2))?);
    rt::gset(n::G__ASKS_MIDWAY, rt::pattern(rt::k(K + 483), &V::Int(2))?);
    rt::gset(n::G__ASKED_FOR, rt::pattern(rt::k(K + 484), &V::Int(2))?);
    rt::gset(n::G_DIGIT, rt::pattern(rt::k(K + 42 /* \\d */), &V::Int(0))?);
    rt::gset(n::G__FAULT, rt::pattern(rt::k(K + 485), &V::Int(2))?);
    rt::gset(n::G__NOT_A_DETAIL_SUBJECT, rt::pattern(rt::k(K + 486), &V::Int(2))?);
    rt::gset(n::G_FRAGMENT, V::Int(30));
    rt::gset(n::G_WITH_SLASH, rt::pattern(rt::k(K + 487 /* \\bw/\\s* */), &V::Int(2))?);
    rt::gset(n::G_DURATION_UNITS, rt::b(B::frozenset, &[rt::split(rt::k(K + 488))?], &[])?);
    rt::gset(n::G_TWO_TO, rt::pattern(&rt::rem(rt::k(K + 489), &rt::method(rt::k(K + 309 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_DURATION_UNITS, "DURATION_UNITS")?], &[])?], &[])?)?, &V::Int(2))?);
    rt::gset(n::G_TWO_PLACE, rt::pattern(rt::k(K + 490), &V::Int(2))?);
    rt::gset(n::G_TWO_VERB, rt::pattern(rt::k(K + 491), &V::Int(2))?);
    rt::gset(n::G_SPEAK, rt::k(K + 492).clone());
    rt::gset(n::G_ITS_OWNS_AFTER, rt::b(B::frozenset, &[rt::split(rt::k(K + 493))?], &[])?);
    rt::gset(n::G_SHORT, rt::k(K + 494).clone());
    rt::gset(n::G_YES_AFTER, rt::b(B::frozenset, &[rt::split(rt::k(K + 495))?], &[])?);
    rt::gset(n::G_CLAUSES, V::Int(2));
    rt::gset(n::G_MOST, V::Int(90));
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G__repaired, rt::def(&SIG__repaired, vec![], self::_repaired));
    rt::gset(n::G_CORRECTED_WITH_UNIT, rt::k(K + 496).clone());
    rt::gset(n::G_CORRECTED_ALONE, rt::k(K + 497).clone());
    rt::gset(n::G_VALUE_UNIT_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 498))?], &[])?);
    rt::gset(n::G_VALUE_UNIT_GLUED, rt::pattern(rt::k(K + 499 /* ^\\d[\\d,]*(?:\\.\\d+)?([a-z]{1,5})$ */), &V::Int(2))?);
    rt::gset(n::G_A_MEASURE, rt::k(K + 500).clone());
    rt::gset(n::G_WHOLE_FREQUENCY, rt::b(B::frozenset, &[rt::split(rt::k(K + 501))?], &[])?);
    rt::gset(n::G__the_values_measures, rt::def(&SIG__the_values_measures, vec![], self::_the_values_measures));
    rt::gset(n::G__the_units_measure, rt::def(&SIG__the_units_measure, vec![], self::_the_units_measure));
    rt::gset(n::G__the_unit_is_said_twice, rt::def(&SIG__the_unit_is_said_twice, vec![], self::_the_unit_is_said_twice));
    rt::gset(n::G_PUT_RIGHT_LEAD, rt::k(K + 502).clone());
    rt::gset(n::G_PUT_RIGHT_TAIL, rt::k(K + 503).clone());
    rt::gset(n::G__without_a_frame, rt::def(&SIG__without_a_frame, vec![V::Undef, V::Undef, V::Bool(false)], self::_without_a_frame));
    rt::gset(n::G__without_a_not, rt::def(&SIG__without_a_not, vec![], self::_without_a_not));
    rt::gset(n::G__the_bare_value, rt::def(&SIG__the_bare_value, vec![], self::_the_bare_value));
    rt::gset(n::G_value_put_right, rt::def(&SIG_value_put_right, vec![], self::value_put_right));
    rt::gset(n::G__without_a_unit_already_in_the_value, rt::def(&SIG__without_a_unit_already_in_the_value, vec![], self::_without_a_unit_already_in_the_value));
    rt::gset(n::G__the_line_before, rt::def(&SIG__the_line_before, vec![], self::_the_line_before));
    rt::gset(n::G__the_unit_before, rt::def(&SIG__the_unit_before, vec![], self::_the_unit_before));
    rt::gset(n::G_GIVEN_AWAY, rt::pattern(rt::k(K + 504), &V::Int(2))?);
    rt::gset(n::G_GIVEN_ANIMAL, rt::pattern(rt::k(K + 505), &V::Int(2))?);
    rt::gset(n::G_NOT_THEIRS, rt::pattern(rt::k(K + 506), &V::Int(2))?);
    rt::gset(n::G_GIVEN_AWAY_REPLIES, rt::k(K + 507).clone());
    rt::gset(n::G__the_animal_given_away, rt::def(&SIG__the_animal_given_away, vec![V::Undef, V::None], self::_the_animal_given_away));
    rt::gset(n::G_pet_given_away, rt::def(&SIG_pet_given_away, vec![V::Undef, V::None], self::pet_given_away));
    rt::gset(n::G_OFFERS_A_CHAT, rt::pattern(rt::k(K + 508), &V::Int(2))?);
    rt::gset(n::G_CHAT_OFFER_REPLY, rt::k(K + 509).clone());
    rt::gset(n::G__offers_a_chat, rt::def(&SIG__offers_a_chat, vec![V::Undef, V::None], self::_offers_a_chat));
    rt::gset(n::G_A_DATE_ALONE, rt::pattern(rt::k(K + 510), &V::Int(2))?);
    rt::gset(n::G_A_MONTH_ALONE, rt::pattern(rt::k(K + 511), &V::Int(2))?);
    rt::gset(n::G_A_WEEKDAY, rt::pattern(rt::k(K + 512), &V::Int(2))?);
    rt::gset(n::G_A_DATE_ON_A_PLAN, rt::k(K + 513).clone());
    rt::gset(n::G_A_DAY_ON_A_PLAN, rt::k(K + 514).clone());
    rt::gset(n::G_A_WORRIED_ABOUT_IT, rt::pattern(rt::k(K + 515), &V::Int(2))?);
    rt::gset(n::G_A_DATE_ON_A_HARD_PLAN, rt::k(K + 516).clone());
    rt::gset(n::G_A_DAY_ON_A_HARD_PLAN, rt::k(K + 517).clone());
    rt::gset(n::G_A_MILESTONE, rt::pattern(rt::k(K + 518 /* \\b(?:\\d{1,3})(?:st|nd|rd|th)\\b */), &V::Int(2))?);
    rt::gset(n::G__the_plan_a_date_belongs_to, rt::def(&SIG__the_plan_a_date_belongs_to, vec![], self::_the_plan_a_date_belongs_to));
    rt::gset(n::G__a_date_on_the_thing_in_hand, rt::def(&SIG__a_date_on_the_thing_in_hand, vec![], self::_a_date_on_the_thing_in_hand));
    rt::gset(n::G__after_the_hello, rt::def(&SIG__after_the_hello, vec![], self::_after_the_hello));
    rt::gset(n::G_reply, rt::def(&SIG_reply, vec![], self::reply));
    rt::gset(n::G_REMARK_BACK, rt::pattern(rt::k(K + 519), &V::Int(2))?);
    rt::gset(n::G_REMARK_EXPENSE, rt::pattern(rt::k(K + 520), &V::Int(2))?);
    rt::gset(n::G_REMARK_STILL_TO_COME, rt::pattern(rt::k(K + 521), &V::Int(2))?);
    rt::gset(n::G_REMARK_ALREADY_PAID, rt::pattern(rt::k(K + 522), &V::Int(2))?);
    rt::gset(n::G_REMARK_LONG, rt::pattern(rt::k(K + 523), &V::Int(2))?);
    rt::gset(n::G_REMARK_BETTER, rt::pattern(rt::k(K + 524), &V::Int(2))?);
    rt::gset(n::G_REMARK_HARD, rt::pattern(rt::k(K + 525), &V::Int(2))?);
    rt::gset(n::G_REMARK_WORK, rt::pattern(rt::k(K + 526), &V::Int(2))?);
    rt::gset(n::G_REMARK_GONE, rt::pattern(rt::k(K + 527), &V::Int(2))?);
    rt::gset(n::G_GROWING, rt::pattern(rt::k(K + 528), &V::Int(2))?);
    rt::gset(n::G_REMARK_REPLIES, rt::k(K + 529).clone());
    rt::gset(n::G_REMARK_PRICE_AHEAD, rt::k(K + 530).clone());
    rt::gset(n::G_REMARK_TWO_SIDED, rt::pattern(rt::k(K + 531), &V::Int(2))?);
    rt::gset(n::G_REMARK_JUDGES_THE_PRICE, rt::pattern(rt::k(K + 532), &V::Int(2))?);
    rt::gset(n::G_REMARK_FIGURE, rt::pattern(rt::k(K + 533), &V::Int(2))?);
    rt::gset(n::G_REMARK_FIGURE_REPLIES, rt::k(K + 534).clone());
    rt::gset(n::G_REMARK_KINDS, V::tuple(vec![V::tuple(vec![rt::g_checked(n::G_REMARK_EXPENSE, "REMARK_EXPENSE")?, rt::k(K + 146 /* expense */).clone()]), V::tuple(vec![rt::g_checked(n::G_REMARK_LONG, "REMARK_LONG")?, rt::k(K + 174 /* long */).clone()]), V::tuple(vec![rt::g_checked(n::G_REMARK_BETTER, "REMARK_BETTER")?, rt::k(K + 535 /* better */).clone()]), V::tuple(vec![rt::g_checked(n::G_REMARK_HARD, "REMARK_HARD")?, rt::k(K + 536 /* hard */).clone()]), V::tuple(vec![rt::g_checked(n::G_REMARK_WORK, "REMARK_WORK")?, rt::k(K + 537 /* work */).clone()]), V::tuple(vec![rt::g_checked(n::G_REMARK_GONE, "REMARK_GONE")?, rt::k(K + 145 /* gone */).clone()])]));
    rt::gset(n::G__the_opening_instead, rt::def(&SIG__the_opening_instead, vec![], self::_the_opening_instead));
    rt::gset(n::G__a_hand_back, rt::def(&SIG__a_hand_back, vec![], self::_a_hand_back));
    rt::gset(n::G__a_remark_on_what_was_said, rt::def(&SIG__a_remark_on_what_was_said, vec![], self::_a_remark_on_what_was_said));
    rt::gset(n::G__a_price_still_to_come, rt::def(&SIG__a_price_still_to_come, vec![], self::_a_price_still_to_come));
    rt::gset(n::G__a_result_is_on_the_table, rt::def(&SIG__a_result_is_on_the_table, vec![], self::_a_result_is_on_the_table));
    rt::gset(n::G__HOLE, rt::pattern(rt::k(K + 538 /* \\{[^}]*\\} */), &V::Int(0))?);
    rt::gset(n::G__NOT_WORDS, rt::pattern(rt::k(K + 539 /* [^a-z0-9]+ */), &V::Int(0))?);
    rt::gset(n::G__ending_of, rt::def(&SIG__ending_of, vec![], self::_ending_of));
    rt::gset(n::G__pick_ending, rt::def(&SIG__pick_ending, vec![], self::_pick_ending));
    rt::gset(n::G_PERSON_WORDS, rt::bit_or(&rt::b(B::frozenset, &[rt::g_checked(crate::memory::facts::n::G_RELATIONS, "RELATIONS")?], &[])?, &rt::b(B::frozenset, &[rt::k(K + 540).clone()], &[])?)?);
    rt::gset(n::G_A_REASON_MARKER, rt::pattern(rt::k(K + 541), &V::Int(2))?);
    rt::gset(n::G_NO_REASON, rt::pattern(rt::k(K + 542), &V::Int(2))?);
    rt::gset(n::G_A_CLAUSE_OF_ITS_OWN, rt::pattern(rt::k(K + 543), &V::Int(2))?);
    rt::gset(n::G_AN_AGE_ALONE, rt::pattern(rt::k(K + 544), &V::Int(2))?);
    rt::gset(n::G__after_a_feeling, rt::def(&SIG__after_a_feeling, vec![], self::_after_a_feeling));
    rt::gset(n::G__a_heavy_reply_just_before, rt::def(&SIG__a_heavy_reply_just_before, vec![], self::_a_heavy_reply_just_before));
    rt::gset(n::G_THE_STORY_GOES_ON, rt::k(K + 545).clone());
    rt::gset(n::G_THIRD_PERSON, rt::pattern(rt::k(K + 546), &V::Int(2))?);
    rt::gset(n::G__bad_news_just_before, rt::def(&SIG__bad_news_just_before, vec![], self::_bad_news_just_before));
    rt::gset(n::G_carries_the_story_on, rt::def(&SIG_carries_the_story_on, vec![], self::carries_the_story_on));
    rt::gset(n::G_LENGTH_TAIL, rt::k(K + 547).clone());
    rt::gset(n::G_SINCE_TAIL, rt::k(K + 548).clone());
    rt::gset(n::G_LENGTH_KEEPS, rt::b(B::frozenset, &[rt::k(K + 549).clone()], &[])?);
    rt::gset(n::G_THE_OLD_ONE, rt::pattern(rt::k(K + 550), &V::Int(2))?);
    rt::gset(n::G_REPLACING, rt::pattern(rt::k(K + 551), &V::Int(2))?);
    rt::gset(n::G_OLD_ONE_TAIL, rt::k(K + 552).clone());
    rt::gset(n::G_the_old_one_aged, rt::def(&SIG_the_old_one_aged, vec![], self::the_old_one_aged));
    rt::gset(n::G__the_length, rt::def(&SIG__the_length, vec![], self::_the_length));
    rt::gset(n::G__the_hours, rt::def(&SIG__the_hours, vec![], self::_the_hours));
    rt::gset(n::G__a_deadline, rt::def(&SIG__a_deadline, vec![], self::_a_deadline));
    rt::gset(n::G__an_hour_on_the_day, rt::def(&SIG__an_hour_on_the_day, vec![], self::_an_hour_on_the_day));
    rt::gset(n::G_THE_NOUN_IS_AT, rt::pattern(rt::k(K + 553 /* \\bthe\\s+(?P<noun>[a-z'-]+)\\s+is\\s+(?:at|for)\\s+ */), &V::Int(2))?);
    rt::gset(n::G_A_MARKED_HOUR, rt::pattern(&rt::add(&rt::add(rt::k(K + 554), &rt::g_checked(n::G_TIME_WORD, "TIME_WORD")?)?, rt::k(K + 13 /* \\b */))?, &V::Int(2))?);
    rt::gset(n::G__the_figure_is_an_hour, rt::def(&SIG__the_figure_is_an_hour, vec![], self::_the_figure_is_an_hour));
    rt::gset(n::G__a_clock_time, rt::def(&SIG__a_clock_time, vec![], self::_a_clock_time));
    rt::gset(n::G__hours_family, rt::def(&SIG__hours_family, vec![], self::_hours_family));
    rt::gset(n::G_AS_WELL, rt::pattern(rt::k(K + 555 /* \\b(?:as\\s+well|too|also|another)\\b */), &V::Int(2))?);
    rt::gset(n::G_A_CHILD_IN_THE_LINE, rt::pattern(rt::k(K + 556), &V::Int(2))?);
    rt::gset(n::G_PET_ADDED, rt::pattern(rt::k(K + 557), &V::Int(2))?);
    rt::gset(n::G_PET_ALL_RIGHT, rt::pattern(rt::k(K + 558), &V::Int(2))?);
    rt::gset(n::G__a_pet_that_is_all_right, rt::def(&SIG__a_pet_that_is_all_right, vec![], self::_a_pet_that_is_all_right));
    rt::gset(n::G_INTRODUCED_BEFORE, rt::pattern(rt::k(K + 559), &V::Int(2))?);
    rt::gset(n::G_A_NAME_AFTER, rt::pattern(rt::k(K + 560 /* \\s*,?\\s*[a-z][\\w'-]*[.!]?\\Z */), &V::Int(2))?);
    rt::gset(n::G__nothing_added_but_the_pet, rt::def(&SIG__nothing_added_but_the_pet, vec![], self::_nothing_added_but_the_pet));
    rt::gset(n::G_A_VAGUE_MANY, rt::pattern(rt::k(K + 561), &V::Int(2))?);
    rt::gset(n::G_ANIMAL_TAKEN_BACK, rt::k(K + 562).clone());
    rt::gset(n::G_A_WANTED_ANIMAL, rt::pattern(rt::k(K + 563), &V::Int(2))?);
    rt::gset(n::G_A_WANT_TURNED_DOWN, rt::pattern(rt::k(K + 564), &V::Int(2))?);
    rt::gset(n::G_A_HAD_AN_ANIMAL, rt::pattern(rt::k(K + 565), &V::Int(2))?);
    rt::gset(n::G_ANIMAL_HAD_ONCE, rt::k(K + 566).clone());
    rt::gset(n::G_A_PET_WANTED, rt::k(K + 567).clone());
    rt::gset(n::G_A_WANTED_ANIMAL_TAIL, rt::k(K + 568).clone());
    rt::gset(n::G__a_wanted_animal, rt::def(&SIG__a_wanted_animal, vec![], self::_a_wanted_animal));
    rt::gset(n::G__an_animal_wanted, rt::def(&SIG__an_animal_wanted, vec![], self::_an_animal_wanted));
    rt::gset(n::G__an_animal_they_had_once, rt::def(&SIG__an_animal_they_had_once, vec![], self::_an_animal_they_had_once));
    rt::gset(n::G_PET_WORD, rt::pattern(rt::k(K + 569 /* \\b(?:pet|pets)\\b */), &V::Int(2))?);
    rt::gset(n::G__what_a_wanted_animal_needs, rt::def(&SIG__what_a_wanted_animal_needs, vec![], self::_what_a_wanted_animal_needs));
    rt::gset(n::G_ANIMAL_COMING, rt::k(K + 570).clone());
    rt::gset(n::G_PET_TAIL_COMING, rt::k(K + 571).clone());
    rt::gset(n::G_PET_TAIL_COMING_MANY, rt::k(K + 572).clone());
    rt::gset(n::G__the_pets_are_coming, rt::def(&SIG__the_pets_are_coming, vec![], self::_the_pets_are_coming));
    rt::gset(n::G__the_animal_coming, rt::def(&SIG__the_animal_coming, vec![], self::_the_animal_coming));
    rt::gset(n::G__the_taken_back_animal, rt::def(&SIG__the_taken_back_animal, vec![], self::_the_taken_back_animal));
    rt::gset(n::G__an_animal_turned_down, rt::def(&SIG__an_animal_turned_down, vec![], self::_an_animal_turned_down));
    rt::gset(n::G__on_record, rt::def(&SIG__on_record, vec![], self::_on_record));
    rt::gset(n::G_WISH_FOR_AN_ANIMAL, rt::k(K + 573).clone());
    rt::gset(n::G_A_BREED_BEING_CHOSEN, rt::k(K + 574).clone());
    rt::gset(n::G__an_animal_only_planned, rt::def(&SIG__an_animal_only_planned, vec![], self::_an_animal_only_planned));
    rt::gset(n::G__the_wished_animal, rt::def(&SIG__the_wished_animal, vec![V::Undef, rt::k(K + 1 /*  */).clone()], self::_the_wished_animal));
    rt::gset(n::G__only_a_wish, rt::def(&SIG__only_a_wish, vec![], self::_only_a_wish));
    rt::gset(n::G__an_animal_taken_back, rt::def(&SIG__an_animal_taken_back, vec![], self::_an_animal_taken_back));
    rt::gset(n::G__the_pets_said, rt::def(&SIG__the_pets_said, vec![V::Undef, rt::k(K + 1 /*  */).clone()], self::_the_pets_said));
    rt::gset(n::G__plain, rt::def(&SIG__plain, vec![], self::_plain));
    rt::gset(n::G__about_them, rt::def(&SIG__about_them, vec![], self::_about_them));
    rt::gset(n::G_NOBODY_AROUND, rt::pattern(rt::k(K + 575), &V::Int(2))?);
    Ok(())
}

fn init_3() -> R<()> {
    rt::gset(n::G_NOBODY_AROUND_ASK, rt::pattern(rt::k(K + 576 /* \\b(?:who|that)\\s+(?:can|could|would|will|to)\\b */), &V::Int(2))?);
    rt::gset(n::G_ANYBODY_AT_ALL, rt::pattern(rt::k(K + 577), &V::Int(2))?);
    rt::gset(n::G_OTHER_PERSON, rt::b(B::frozenset, &[rt::split(rt::k(K + 578 /* he she they his her their hes shes theyve him them him/her */))?], &[])?);
    rt::gset(n::G_GOING_HOME, rt::pattern(rt::k(K + 579), &V::Int(2))?);
    rt::gset(n::G_ON_THE_MEND, rt::pattern(rt::k(K + 580), &V::Int(2))?);
    rt::gset(n::G_BACK_AT_IT, rt::pattern(rt::k(K + 581), &V::Int(2))?);
    rt::gset(n::G_GOING_HOME_TAIL, rt::k(K + 582).clone());
    rt::gset(n::G_ON_THE_MEND_TAIL, rt::k(K + 583).clone());
    rt::gset(n::G_BACK_AT_IT_TAIL, rt::k(K + 584).clone());
    rt::gset(n::G_GOING_HOME_MINE, rt::k(K + 585).clone());
    rt::gset(n::G_ON_THE_MEND_MINE, rt::k(K + 586).clone());
    rt::gset(n::G_BACK_AT_IT_MINE, rt::k(K + 587).clone());
    rt::gset(n::G_A_RELATION, rt::b(B::frozenset, &[rt::split(rt::k(K + 588))?], &[])?);
    rt::gset(n::G__who_is_getting_better, rt::def(&SIG__who_is_getting_better, vec![], self::_who_is_getting_better));
    rt::gset(n::G_a_person_getting_better, rt::def(&SIG_a_person_getting_better, vec![V::Undef, V::None], self::a_person_getting_better));
    rt::gset(n::G__the_words_of_the_last_two_turns, rt::def(&SIG__the_words_of_the_last_two_turns, vec![], self::_the_words_of_the_last_two_turns));
    rt::gset(n::G__with_the_time, rt::def(&SIG__with_the_time, vec![], self::_with_the_time));
    rt::gset(n::G_A_MOVE, rt::pattern(rt::k(K + 589), &V::Int(2))?);
    rt::gset(n::G_ALONE_AFTER_A_MOVE, rt::k(K + 590).clone());
    rt::gset(n::G_ALONE_TAIL, rt::k(K + 591).clone());
    rt::gset(n::G_ALONE_AFTER_A_LOSS, rt::k(K + 592).clone());
    rt::gset(n::G_nobody_around, rt::def(&SIG_nobody_around, vec![], self::nobody_around));
    rt::gset(n::G__WORDS, rt::pattern(rt::k(K + 50 /* [a-z']+ */), &V::Int(0))?);
    rt::gset(n::G__THE_BOT_AS_SUBJECT, rt::pattern(rt::k(K + 593), &V::Int(2))?);
    rt::gset(n::G__SOMEONE_ELSE_IN_IT, rt::pattern(rt::k(K + 594 /* \\b(?:i|im|i'm|i've|ive|i'd|we|we're|our|my|mine)\\b */), &V::Int(2))?);
    rt::gset(n::G__said_to_the_bot, rt::def(&SIG__said_to_the_bot, vec![], self::_said_to_the_bot));
    rt::gset(n::G__no_subject, rt::def(&SIG__no_subject, vec![V::Undef, V::None], self::_no_subject));
    rt::gset(n::G__asked_last, rt::def(&SIG__asked_last, vec![], self::_asked_last));
    rt::gset(n::G__a_diary_plan, rt::def(&SIG__a_diary_plan, vec![], self::_a_diary_plan));
    rt::gset(n::G__plan_tails, rt::def(&SIG__plan_tails, vec![], self::_plan_tails));
    rt::gset(n::G_PLACED_IN_THE_PAST, rt::pattern(rt::k(K + 595), &V::Int(2))?);
    rt::gset(n::G__about_a_body, rt::def(&SIG__about_a_body, vec![V::Undef, V::None], self::_about_a_body));
    rt::gset(n::G_JOB_TO_DO, rt::pattern(rt::k(K + 596), &V::Int(2))?);
    rt::gset(n::G_JOB_HAS_A_DAY, rt::pattern(rt::k(K + 597), &V::Int(2))?);
    rt::gset(n::G_JOB_TAIL, rt::k(K + 598).clone());
    rt::gset(n::G_JOB_BEFORE, rt::pattern(rt::k(K + 599), &V::Int(2))?);
    rt::gset(n::G_PAST_JOB, rt::k(K + 600).clone());
    rt::gset(n::G_PAST_JOB_PLAIN, rt::k(K + 601).clone());
    rt::gset(n::G_the_job_they_had, rt::def(&SIG_the_job_they_had, vec![], self::the_job_they_had));
    rt::gset(n::G_a_job_to_do, rt::def(&SIG_a_job_to_do, vec![V::Undef, V::None], self::a_job_to_do));
    rt::gset(n::G__a_job_to_do, rt::def(&SIG__a_job_to_do, vec![V::Undef, V::None], self::_a_job_to_do));
    rt::gset(n::G_WHO_THE_FIGURE_IS, rt::k(K + 602).clone());
    rt::gset(n::G_WHO_IS_IT, rt::k(K + 603).clone());
    rt::gset(n::G_WHAT_OF_THEM, rt::k(K + 604).clone());
    rt::gset(n::G_WHICH_ONES, rt::k(K + 605).clone());
    rt::gset(n::G_POINTS_BACK, rt::pattern(rt::k(K + 606 /* \\b(?:them|those|these|ones|it)\\b */), &V::Int(2))?);
    rt::gset(n::G_A_COUNT_OF_THEM, rt::pattern(rt::k(K + 607), &V::Int(2))?);
    rt::gset(n::G_A_DATE_STILL_TO_COME, rt::pattern(rt::k(K + 608), &V::Int(2))?);
    rt::gset(n::G__the_chat_holds_something, rt::def(&SIG__the_chat_holds_something, vec![], self::_the_chat_holds_something));
    rt::gset(n::G__the_pronoun_points_at_somebody, rt::def(&SIG__the_pronoun_points_at_somebody, vec![], self::_the_pronoun_points_at_somebody));
    rt::gset(n::G__somebody_was_being_hurt, rt::def(&SIG__somebody_was_being_hurt, vec![], self::_somebody_was_being_hurt));
    rt::gset(n::G__who_the_figure_is, rt::def(&SIG__who_the_figure_is, vec![], self::_who_the_figure_is));
    rt::gset(n::G__what_the_pointer_is, rt::def(&SIG__what_the_pointer_is, vec![], self::_what_the_pointer_is));
    rt::gset(n::G_A_WONDERED_CONDITION, rt::pattern(rt::k(K + 609), &V::Int(2))?);
    rt::gset(n::G_A_WONDER_SAID_NO, rt::pattern(rt::k(K + 610), &V::Int(2))?);
    rt::gset(n::G_WITH_AN_ARTICLE, rt::b(B::frozenset, &[rt::split(rt::k(K + 611 /* a an the some any my our his her their this that these those */))?], &[])?);
    rt::gset(n::G_A_CONDITION_KIND, rt::pattern(rt::k(K + 612), &V::Int(0))?);
    rt::gset(n::G_CONDITION_INITIALS, rt::b(B::frozenset, &[rt::split(rt::k(K + 613))?], &[])?);
    rt::gset(n::G_CONDITION_FAMILIES, V::tuple(vec![V::tuple(vec![rt::pattern(rt::k(K + 614), &V::Int(0))?, rt::k(K + 615).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 616), &V::Int(0))?, rt::k(K + 617).clone()]), rt::k(K + 618).clone()]));
    rt::gset(n::G__the_route_for, rt::def(&SIG__the_route_for, vec![], self::_the_route_for));
    rt::gset(n::G__the_entry_names, rt::def(&SIG__the_entry_names, vec![], self::_the_entry_names));
    rt::gset(n::G__a_condition_they_wonder_about, rt::def(&SIG__a_condition_they_wonder_about, vec![V::Undef, V::None], self::_a_condition_they_wonder_about));
    rt::gset(n::G__a_thing_they_have, rt::def(&SIG__a_thing_they_have, vec![V::Undef, V::None], self::_a_thing_they_have));
    rt::gset(n::G_RAISED, rt::pattern(rt::k(K + 619), &V::Int(2))?);
    rt::gset(n::G__a_spending_budget, rt::def(&SIG__a_spending_budget, vec![], self::_a_spending_budget));
    rt::gset(n::G__frames, rt::def(&SIG__frames, vec![V::Undef, V::Bool(false), rt::k(K + 1 /*  */).clone(), V::None], self::_frames));
    rt::gset(n::G_THEIRS, rt::pattern(rt::k(K + 620), &V::Int(2))?);
    rt::gset(n::G__about_someone_else, rt::def(&SIG__about_someone_else, vec![V::Undef, rt::k(K + 1 /*  */).clone()], self::_about_someone_else));
    rt::gset(n::G__a_visit, rt::def(&SIG__a_visit, vec![], self::_a_visit));
    rt::gset(n::G__the_milestone, rt::def(&SIG__the_milestone, vec![], self::_the_milestone));
    rt::gset(n::G__a_workplace, rt::def(&SIG__a_workplace, vec![V::Undef, V::Bool(false), V::None], self::_a_workplace));
    rt::gset(n::G_FAMILY, rt::k(K + 233).clone());
    rt::gset(n::G__about_the_family, rt::def(&SIG__about_the_family, vec![], self::_about_the_family));
    rt::gset(n::G__just_a_liking, rt::def(&SIG__just_a_liking, vec![], self::_just_a_liking));
    rt::gset(n::G__heavy, rt::def(&SIG__heavy, vec![], self::_heavy));
    rt::gset(n::G__statement, rt::def(&SIG__statement, vec![], self::_statement));
    rt::gset(n::G__a_loss, rt::def(&SIG__a_loss, vec![], self::_a_loss));
    rt::gset(n::G__learned, rt::def(&SIG__learned, vec![V::Undef, V::None], self::_learned));
    rt::gset(n::G__children_with_ages, rt::def(&SIG__children_with_ages, vec![], self::_children_with_ages));
    rt::gset(n::G__children_said, rt::def(&SIG__children_said, vec![], self::_children_said));
    rt::gset(n::G__adds_one_more_allergen, rt::def(&SIG__adds_one_more_allergen, vec![], self::_adds_one_more_allergen));
    rt::gset(n::G__adds_a_detail, rt::def(&SIG__adds_a_detail, vec![], self::_adds_a_detail));
    rt::gset(n::G_REPAIR_FRAME, rt::pattern(rt::k(K + 621), &V::Int(2))?);
    rt::gset(n::G__words, rt::def(&SIG__words, vec![], self::_words));
    rt::gset(n::G_VAGUE, rt::b(B::frozenset, &[rt::split(rt::k(K + 622))?], &[])?);
    rt::gset(n::G__names_nothing, rt::def(&SIG__names_nothing, vec![], self::_names_nothing));
    rt::gset(n::G__OPENS_WITH_A_LINK, rt::pattern(rt::k(K + 623 /* ^(?:for|about|to|of|with|in|on|at|over|into|like|as)\\b */), &V::Int(2))?);
    rt::gset(n::G_MONEY_ONLY, rt::pattern(rt::k(K + 624), &V::Int(2))?);
    rt::gset(n::G__repairs, rt::def(&SIG__repairs, vec![], self::_repairs));
    rt::gset(n::G_KIN_POSSESSIVE, rt::pattern(rt::k(K + 625), &V::Int(2))?);
    rt::gset(n::G_A_COUNT_NOT_A_STATE, rt::pattern(rt::k(K + 626), &V::Int(2))?);
    rt::gset(n::G_UNITS_OF_MEASURE, rt::b(B::frozenset, &[rt::k(K + 627).clone()], &[])?);
    rt::gset(n::G_WHOS, rt::pattern(rt::k(K + 628 /* \\bwhos\\b */), &V::Int(2))?);
    rt::gset(n::G__says_something, rt::def(&SIG__says_something, vec![], self::_says_something));
    rt::gset(n::G_NO_REFERENT, rt::k(K + 629).clone());
    rt::gset(n::G_POINTS_AT_ANOTHER, rt::pattern(rt::k(K + 630), &V::Int(2))?);
    rt::gset(n::G_A_DECISION, rt::pattern(rt::k(K + 631), &V::Int(2))?);
    rt::gset(n::G_REPORTS_AN_ACTION, rt::pattern(rt::k(K + 632), &V::Int(2))?);
    rt::gset(n::G_POINTER_FILLER, rt::bit_or(&rt::bit_or(&rt::b(B::frozenset, &[rt::split(rt::k(K + 633))?], &[])?, &rt::b(B::frozenset, &[rt::g_checked(crate::memory::facts::n::G_RELATIONS, "RELATIONS")?], &[])?)?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 634))?], &[])?)?);
    rt::gset(n::G_NOT_A_THING_TO_HAVE_ANOTHER, rt::bit_or(&rt::b(B::frozenset, &[rt::split(rt::k(K + 635))?], &[])?, &rt::b(B::frozenset, &[rt::g_checked(crate::memory::facts::n::G_RELATIONS, "RELATIONS")?], &[])?)?);
    rt::gset(n::G_ANOTHER_ONE, rt::k(K + 636).clone());
    rt::gset(n::G_ANOTHER_ONES, rt::k(K + 637).clone());
    rt::gset(n::G_BEFORE_ONE, rt::k(K + 638).clone());
    rt::gset(n::G_SOMEONE_ELSE_POINTS_AT_ANOTHER, rt::pattern(rt::k(K + 639), &V::Int(2))?);
    rt::gset(n::G_PRONOUN_POINTS_AT_ANOTHER, rt::pattern(rt::k(K + 640), &V::Int(2))?);
    rt::gset(n::G_ANOTHER_ONE_FOR_SOMEONE, rt::k(K + 641).clone());
    rt::gset(n::G_ANOTHER_SOME_FOR_SOMEONE, rt::k(K + 642).clone());
    rt::gset(n::G__the_person_the_pointer_is_about, rt::def(&SIG__the_person_the_pointer_is_about, vec![], self::_the_person_the_pointer_is_about));
    rt::gset(n::G__the_thing_the_chat_is_on, rt::def(&SIG__the_thing_the_chat_is_on, vec![], self::_the_thing_the_chat_is_on));
    rt::gset(n::G_A_NAME_GIVEN, rt::pattern(rt::k(K + 643 /* \\b(?:called|named|name is|name's|names)\\s+([a-z']+) */), &V::Int(2))?);
    rt::gset(n::G__a_name_the_store_holds, rt::def(&SIG__a_name_the_store_holds, vec![], self::_a_name_the_store_holds));
    rt::gset(n::G__something_they_avoid, rt::def(&SIG__something_they_avoid, vec![], self::_something_they_avoid));
    rt::gset(n::G__plural, rt::def(&SIG__plural, vec![], self::_plural));
    rt::gset(n::G_ENDS_THE_THING_VERB, rt::b(B::frozenset, &[rt::split(rt::k(K + 644))?], &[])?);
    rt::gset(n::G__is_a_contraction, rt::def(&SIG__is_a_contraction, vec![], self::_is_a_contraction));
    rt::gset(n::G_A_DETERMINER, rt::pattern(rt::k(K + 645), &V::Int(2))?);
    rt::gset(n::G_ENDS_THE_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 646))?], &[])?);
    rt::gset(n::G_NOT_A_SECOND_OF, rt::b(B::frozenset, &[rt::split(rt::k(K + 647))?], &[])?);
    rt::gset(n::G__a_thing_the_line_named, rt::def(&SIG__a_thing_the_line_named, vec![], self::_a_thing_the_line_named));
    rt::gset(n::G__a_loss_just_before, rt::def(&SIG__a_loss_just_before, vec![], self::_a_loss_just_before));
    rt::gset(n::G__another_of_what_we_said, rt::def(&SIG__another_of_what_we_said, vec![], self::_another_of_what_we_said));
    rt::gset(n::G__only_the_correction_in_front, rt::def(&SIG__only_the_correction_in_front, vec![], self::_only_the_correction_in_front));
    rt::gset(n::G_HAVE_GOT, rt::pattern(rt::k(K + 648 /* \\b(you|we)\\s+have\\s+got\\b */), &V::Int(2))?);
    rt::gset(n::G_HAVE_A, rt::pattern(rt::k(K + 649 /* \\b(You|you|We|we)\\s+have\\s+a\\b */), &V::Int(0))?);
    rt::gset(n::G__echo, rt::def(&SIG__echo, vec![V::Undef, V::None], self::_echo));
    rt::gset(n::G_said_back, rt::def(&SIG_said_back, vec![V::Undef, V::None], self::said_back));
    rt::gset(n::G__only_a_dislike, rt::def(&SIG__only_a_dislike, vec![], self::_only_a_dislike));
    rt::gset(n::G_only_a_dislike, rt::def(&SIG_only_a_dislike, vec![V::Undef, V::None], self::only_a_dislike));
    rt::gset(n::G__tells_it, rt::def(&SIG__tells_it, vec![V::Undef, V::None], self::_tells_it));
    rt::gset(n::G__a_diet, rt::def(&SIG__a_diet, vec![], self::_a_diet));
    rt::gset(n::G_FIGURE_LEAD, rt::pattern(rt::k(K + 650), &V::Int(2))?);
    rt::gset(n::G_FIGURE_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 651 /* year years yrs yr old this now today already and */))?], &[])?);
    rt::gset(n::G_FIGURE_UNIT, rt::b(B::frozenset, &[rt::split(rt::k(K + 652))?], &[])?);
    rt::gset(n::G_FIGURE_WORD, rt::b(B::frozenset, &[rt::split(rt::k(K + 653 /* one two three four five six seven eight nine ten eleven */))?], &[])?);
    rt::gset(n::G__only_the_figure, rt::def(&SIG__only_the_figure, vec![], self::_only_the_figure));
    rt::gset(n::G_A_CONTINUATION, rt::pattern(rt::k(K + 654 /* ^(?:and|also|plus|or|what about|how about|and what about)\\b */), &V::Int(2))?);
    rt::gset(n::G_A_CLAUSE, rt::pattern(rt::k(K + 655), &V::Int(2))?);
    rt::gset(n::G_A_SOMEONE, rt::pattern(rt::k(K + 656), &V::Int(2))?);
    rt::gset(n::G__the_rest_of_a_question, rt::def(&SIG__the_rest_of_a_question, vec![V::Undef, rt::k(K + 1 /*  */).clone()], self::_the_rest_of_a_question));
    rt::gset(n::G_the_rest_of_a_question, rt::g(n::G__the_rest_of_a_question));
    rt::gset(n::G_NO_THEN_A_LINE, rt::k(K + 657).clone());
    rt::gset(n::G_NO_THEN_A_LINE_ONLY, rt::pattern(&rt::add(rt::k(K + 658 /* ^\\s* */), &rt::g_checked(n::G_NO_THEN_A_LINE, "NO_THEN_A_LINE")?)?, &V::Int(2))?);
    rt::gset(n::G_NO_LEAD, rt::pattern(&rt::add(&rt::add(rt::k(K + 659 /* ^\\s*(?:(?:no\\s*,| */), &rt::g_checked(n::G_NO_THEN_A_LINE, "NO_THEN_A_LINE")?)?, rt::k(K + 660))?, &V::Int(2))?);
    rt::gset(n::G_REACTION_PHRASES, rt::b(B::frozenset, &[rt::k(K + 661).clone()], &[])?);
    rt::gset(n::G_REACTION_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 662))?], &[])?);
    rt::gset(n::G__REACTION_CLAUSE, rt::pattern(rt::k(K + 663 /* ^([^.?!,;:]{1,32})[.?!,;:]+\\s*(?=\\S) */), &V::Int(0))?);
    rt::gset(n::G__after_a_reaction, rt::def(&SIG__after_a_reaction, vec![], self::_after_a_reaction));
    rt::gset(n::G__strip_lead_in, rt::def(&SIG__strip_lead_in, vec![V::Undef, V::Bool(false)], self::_strip_lead_in));
    rt::gset(n::G_without_the_frame, rt::def(&SIG_without_the_frame, vec![], self::without_the_frame));
    rt::gset(n::G_COUNTED_STARS, rt::pattern(rt::k(K + 664), &V::Int(2))?);
    rt::gset(n::G_ONE_STAR, rt::pattern(rt::k(K + 665 /* \\b(?:an?|one)\\s+a[\\s*-]?star\\b */), &V::Int(2))?);
    rt::gset(n::G_STAR_COUNT, rt::k(K + 666).clone());
    rt::gset(n::G_COUNTED_LETTERS, rt::pattern(rt::k(K + 667), &V::Int(2))?);
    rt::gset(n::G_LETTER_COUNT, rt::k(K + 668).clone());
    rt::gset(n::G_A_DEGREE, rt::pattern(rt::k(K + 669), &V::Int(2))?);
    rt::gset(n::G_DEGREE_CLASS, rt::pattern(rt::k(K + 670 /* \\b(?P<first>[12])\\s*[:.\\- ]\\s*(?P<second>[12])\\b */), &V::Int(0))?);
    rt::gset(n::G__spoken, rt::def(&SIG__spoken, vec![], self::_spoken));
    rt::gset(n::G_CONTRAST, rt::pattern(rt::k(K + 671), &V::Int(2))?);
    rt::gset(n::G_CONTRAST_SAID_AGAIN, rt::pattern(rt::k(K + 672), &V::Int(2))?);
    Ok(())
}

fn init_4() -> R<()> {
    rt::gset(n::G_NOT_A_VALUE, rt::b(B::frozenset, &[rt::split(rt::k(K + 673))?], &[])?);
    rt::gset(n::G_PICK_FRAME, rt::pattern(rt::k(K + 674), &V::Int(2))?);
    rt::gset(n::G__pick_off, rt::def(&SIG__pick_off, vec![], self::_pick_off));
    rt::gset(n::G__tail_off, rt::def(&SIG__tail_off, vec![], self::_tail_off));
    rt::gset(n::G__contrast_off, rt::def(&SIG__contrast_off, vec![], self::_contrast_off));
    rt::gset(n::G_A_REASON_TAIL, rt::pattern(rt::k(K + 675 /* \\s+(?:because|cos|coz|cuz|'cause|since)\\b[^.!?]* */), &V::Int(2))?);
    rt::gset(n::G_A_CORRECTION_IN_FRONT, rt::pattern(rt::k(K + 676), &V::Int(2))?);
    rt::gset(n::G__reason_off, rt::def(&SIG__reason_off, vec![], self::_reason_off));
    rt::gset(n::G_BETWEEN_VALUES, rt::b(B::frozenset, &[rt::split(rt::k(K + 677))?], &[])?);
    rt::gset(n::G__the_value_put_right, rt::def(&SIG__the_value_put_right, vec![], self::_the_value_put_right));
    rt::gset(n::G_VALUE, rt::pattern(rt::k(K + 678), &V::Int(2))?);
    rt::gset(n::G_MAKE_A_VALUE, rt::pattern(rt::k(K + 679), &V::Int(2))?);
    rt::gset(n::G_VALUE_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 680))?], &[])?);
    rt::gset(n::G_UNITS_AFTER, rt::b(B::frozenset, &[rt::split(rt::k(K + 681))?], &[])?);
    rt::gset(n::G__a_value, rt::def(&SIG__a_value, vec![], self::_a_value));
    rt::gset(n::G__cut, rt::def(&SIG__cut, vec![], self::_cut));
    rt::gset(n::G_FIRST_WORD, rt::b(B::frozenset, &[rt::k(K + 682).clone()], &[])?);
    rt::gset(n::G__tidy, rt::def(&SIG__tidy, vec![], self::_tidy));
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
