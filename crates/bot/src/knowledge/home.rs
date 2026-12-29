//! Generated from `bot/knowledge/home.py` by tools/py2rs.py.
//!
//! Home and DIY: the jobs around a flat or house people ask about most.
//!
//! The answers lane owns this domain. Entries are keyed by the thing and the problem (the
//! radiator, the blocked sink, the mould) rather than by wording, so the same advice
//! answers "how do I..." and "my X is doing Y". Everything here is the ordinary version
//! of the job: the steps a careful neighbour would give, plus when to stop and call
//! someone qualified (gas, mains electrics, anything you can't isolate).

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 192;
const K: u32 = 30385;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 16584;
    pub const G_pick: u32 = 16585;
    pub const G_JOB_GUARD: u32 = 16586;
    pub const G_entry: u32 = 16587;
    pub const G_the_fault: u32 = 16588;
    pub const G_the_thing_has_gone: u32 = 16589;
    pub const G_A_JOB_LEFT_UNDONE: u32 = 16590;
    pub const G_MACHINE_SOUNDS: u32 = 16591;
    pub const G_NOISE_WORDS: u32 = 16592;
    pub const G_THING_PARTS: u32 = 16593;
    pub const G__a_thing_owns_the_part: u32 = 16594;
    pub const G_the_stomach_is_what_it_is_about: u32 = 16595;
    pub const G_cook_ask: u32 = 16596;
    pub const G_ANSWERS: u32 = 16597;
    pub const G_FIRST_NIGHT_BOX: u32 = 16598;
    pub const G_SMALL_APPLIANCES: u32 = 16599;
    pub const G_GARDEN_MACHINES: u32 = 16600;
    pub const G_WHITE_GOODS: u32 = 16601;
    pub const G_APPLIANCE_DOOR_WORDS: u32 = 16602;
    pub const G_DECIDING_NOW: u32 = 16603;
    pub const G_SHOPPING_NOW: u32 = 16604;
    pub const G_KEEPING_NOW: u32 = 16605;
    pub const G_NEED_A_NEW: u32 = 16606;
    pub const G_CHOOSING: u32 = 16607;
    pub const G_OWNED_NOW: u32 = 16608;
    pub const G_FAULT_NOW: u32 = 16609;
    pub const G_YEARS_OLD: u32 = 16610;
    pub const G__SMOKING_THING: u32 = 16611;
    pub const G__CHEMICAL_CHILD: u32 = 16612;
    pub const G__CHEMICAL_EXPECTING: u32 = 16613;
    pub const G__CHEMICAL_PET: u32 = 16614;
    pub const G__CHEMICAL_BAIT: u32 = 16615;
    pub const G__CHEMICAL_PELLETS: u32 = 16616;
    pub const G__CHEMICAL_POWDER: u32 = 16617;
    pub const G__CHEMICAL_SPRAY: u32 = 16618;
    pub const G__CHEMICAL_TRAP: u32 = 16619;
    pub const G__CHEMICAL_CLEANER: u32 = 16620;
    pub const G__CHEMICAL_AIR: u32 = 16621;
    pub const G__CHEMICAL_AEROSOL: u32 = 16622;
    pub const G__CHEMICAL_FOGGER: u32 = 16623;
    pub const G__CHEMICAL_ANTIFREEZE: u32 = 16624;
    pub const G__CHEMICAL_CLASSES: u32 = 16625;
    pub const G__CHEMICAL_CHILD_RING: u32 = 16626;
    pub const G__CHEMICAL_PET_RING: u32 = 16627;
    pub const G__CHEMICAL_EXPECTING_RING: u32 = 16628;
    pub const G__the_space_in_the_house: u32 = 16629;
    pub const G__chemical_safety: u32 = 16630;
    pub const G__place_smell: u32 = 16631;
    pub const G__soft_smell: u32 = 16632;
    pub const G__age_in: u32 = 16633;
    pub const G__words_of_age: u32 = 16634;
    pub const G__named: u32 = 16635;
    pub const G__small_appliance: u32 = 16636;
    pub const G__garden_machine: u32 = 16637;
    pub const G_TROUBLE_NOW: u32 = 16638;
    pub const G_CALLING_SOMEONE: u32 = 16639;
    pub const G_WHO_TO_CALL: u32 = 16640;
    pub const G_FOLLOWING_IT: u32 = 16641;
    pub const G_SELF_JOB_NOW: u32 = 16642;
    pub const G_WORTH_NOW: u32 = 16643;
    pub const G_DIY_PARTS: u32 = 16644;
    pub const G_MACHINE_WORD: u32 = 16645;
    pub const G_machine_named: u32 = 16646;
    pub const G_machine_before: u32 = 16647;
    pub const G__machine_turn: u32 = 16648;
    pub const G_the_machine_decision: u32 = 16649;
    pub const G__diy_decision: u32 = 16650;
    pub const G__repair_judgement: u32 = 16651;
    pub const G_BODY_WORDS: u32 = 16652;
    pub const G_LIFESPAN: u32 = 16653;
    pub const G_LIFE_RULE: u32 = 16654;
    pub const G_LIFE_NAMES: u32 = 16655;
    pub const G_LIFE_ASK: u32 = 16656;
    pub const G_LIFE_GUARD: u32 = 16657;
    pub const G__spans_plural: u32 = 16658;
    pub const G__longest_row: u32 = 16659;
    pub const G__FIRST_PERSON: u32 = 16660;
    pub const G__HOLDS: u32 = 16661;
    pub const G__HOLDS_A_THING: u32 = 16662;
    pub const G__A_LIFE: u32 = 16663;
    pub const G__WHEN_TO_REPLACE: u32 = 16664;
    pub const G__lifespan: u32 = 16665;
    pub const G_RUNNING: u32 = 16666;
    pub const G_PRICE_OF: u32 = 16667;
    pub const G_RUNNING_WORDS: u32 = 16668;
    pub const G_COST_WORDS: u32 = 16669;
    pub const G_RUNNING_TAIL: u32 = 16670;
    pub const G_COOKING: u32 = 16671;
    pub const G__spans: u32 = 16672;
    pub const G_running_costs: u32 = 16673;
    pub const G__GOING_TO_THE_LOO: u32 = 16674;
    pub const G__IN_AND_OUT_OF_THE_LOO: u32 = 16675;
    pub const G__EVERY_FEW_MINUTES: u32 = 16676;
    pub const G__going_to_the_loo: u32 = 16677;
    pub const G__WHAT_IT_IS_FOR: u32 = 16678;
    pub const G__A_COMPARISON: u32 = 16679;
    pub const G__A_COMPARISON_SAID: u32 = 16680;
    pub const G__WHAT_IT_IS_FOR_SAID: u32 = 16681;
    pub const G__THE_PRICE_OF: u32 = 16682;
    pub const G__names_the_thing: u32 = 16683;
    pub const G__asks_the_price: u32 = 16684;
    pub const G__running: u32 = 16685;
    pub const G_LETTING: u32 = 16686;
    pub const G_NOISE_KINDS: u32 = 16687;
    pub const G_NOISE_TABLE: u32 = 16688;
    pub const G__says: u32 = 16689;
    pub const G__noise_kind: u32 = 16690;
    pub const G__WASHER_SOUND_ANSWERS: u32 = 16691;
    pub const G__WASHER_SOUND_STEMS: u32 = 16692;
    pub const G__washer_sound_fault: u32 = 16693;
    pub const G__a_dryer_is_not_a_washer: u32 = 16694;
    pub const G__A_BANG_IS_A_FAULT: u32 = 16695;
    pub const G__appliance_noise: u32 = 16696;
    pub const G__ELSEWHERE_KEY: u32 = 16697;
    pub const G__NAMES_A_LOCK: u32 = 16698;
    pub const G__recent_said: u32 = 16699;
    pub const G_LOCK_STIFF_REPLY: u32 = 16700;
    pub const G_CAR_KEY_LOST_RE: u32 = 16701;
    pub const G_LOST_HOUSE_KEYS_REPLY: u32 = 16702;
    pub const G_LOST_CAR_KEYS_REPLY: u32 = 16703;
    pub const G_KEYS_AGAIN_RE: u32 = 16704;
    pub const G_KEYS_AGAIN_REPLY: u32 = 16705;
    pub const G_CAR_KEYS_AGAIN_REPLY: u32 = 16706;
    pub const G_KEYS_KEPT_SOMEWHERE_RE: u32 = 16707;
    pub const G__lost_keys: u32 = 16708;
    pub const G__door_lock_stiff: u32 = 16709;
    pub const G_MOULD_IN_THE_BATHROOM: u32 = 16710;
    pub const G__MOULD_ROOM: u32 = 16711;
    pub const G_CUTTING_OUT: u32 = 16712;
    pub const G_NORMAL_CUTOUT: u32 = 16713;
    pub const G_MACHINE_BURNING: u32 = 16714;
    pub const G_MACHINE_DEAD: u32 = 16715;
    pub const G_MACHINE_LEAKING: u32 = 16716;
    pub const G_LEAK_CHECKS: u32 = 16717;
    pub const G_FALLBACK_LEAK: u32 = 16718;
    pub const G_MACHINE_CHECKS: u32 = 16719;
    pub const G_FALLBACK_BURNING: u32 = 16720;
    pub const G_FALLBACK_DEAD: u32 = 16721;
    pub const G_DEAD_ALREADY_ANSWERED: u32 = 16722;
    pub const G_BURNING_ALREADY_ANSWERED: u32 = 16723;
    pub const G__machine_fault: u32 = 16724;
    pub const G_FALLBACK_CUT_OUT: u32 = 16725;
    pub const G__appliance_cutting_out: u32 = 16726;
    pub const G__KETTLE_WILL_NOT_STOP: u32 = 16727;
    pub const G__kettle_will_not_stop: u32 = 16728;
    pub const G_MOULD_DEVICE: u32 = 16729;
    pub const G_MOULD_BODY: u32 = 16730;
    pub const G_MOULD_SURFACE: u32 = 16731;
    pub const G__the_black_is_not_a_body: u32 = 16732;
    pub const G_MOULD_SAID: u32 = 16733;
    pub const G__MOULD_DEVICE_REPLY: u32 = 16734;
    pub const G__mould: u32 = 16735;
    pub const G__pipes: u32 = 16736;
    pub const G_UNIT_WHERE: u32 = 16737;
    pub const G_UNIT_RESET: u32 = 16738;
    pub const G_UNIT_GONE: u32 = 16739;
    pub const G_UNIT_WET: u32 = 16740;
    pub const G__consumer_unit: u32 = 16741;
    pub const G_SHUTOFF_WHERE: u32 = 16742;
    pub const G_SHUTOFF_ON: u32 = 16743;
    pub const G_SHUTOFF_FAULT: u32 = 16744;
    pub const G__water_off: u32 = 16745;
    pub const G_COLOUR_PARTNERS: u32 = 16746;
    pub const G_COLOUR_NEUTRAL: u32 = 16747;
    pub const G_COLOUR_WARM: u32 = 16748;
    pub const G_COLOUR_COOL: u32 = 16749;
    pub const G__colours_in: u32 = 16750;
    pub const G__colour_advice: u32 = 16751;
    pub const G__OUTBUILDING: u32 = 16752;
    pub const G__roof_leak: u32 = 16753;
    pub const G_A_MARK_WORD: u32 = 16754;
    pub const G_THE_WATER_IS_MOVING: u32 = 16755;
    pub const G__a_mark_that_is_live: u32 = 16756;
    pub const G__pressure_weak: u32 = 16757;
    pub const G__SMOKE_COMPUTER: u32 = 16758;
    pub const G__SMOKE_MACHINE: u32 = 16759;
    pub const G__SMOKE_CRUMBS: u32 = 16760;
    pub const G__SMOKE_HEATER: u32 = 16761;
    pub const G__smoking_appliance: u32 = 16762;
    pub const G__ALARM_STEAM: u32 = 16763;
    pub const G__ALARM_NO_CAUSE: u32 = 16764;
    pub const G__alarm_nuisance: u32 = 16765;
    pub const G__HOB_INDUCTION: u32 = 16766;
    pub const G__HOB_GAS: u32 = 16767;
    pub const G__IRON_COLD: u32 = 16768;
    pub const G__IRON_SCALE: u32 = 16769;
    pub const G__HOB_PERSON: u32 = 16770;
    pub const G__HOB_THE_PHONE: u32 = 16771;
    pub const G__a_person_not_a_hob: u32 = 16772;
    pub const G__hob_heat: u32 = 16773;
    pub const G__iron_fault: u32 = 16774;
    pub const G__HEAT_CHEM: u32 = 16775;
    pub const G__small_appliance_not_heating: u32 = 16776;
    pub const G__dryer_heat: u32 = 16777;
    pub const G__DIY_ANSWER: u32 = 16778;
    pub const G__DIY_AVOID: u32 = 16779;
    pub const G__DIY_EARLIER: u32 = 16780;
    pub const G__diy: u32 = 16781;
    pub const G_APPLIANCE_LIFE: u32 = 16782;
    pub const G_LIFE_WORDS: u32 = 16783;
    pub const G_LIFE_THINGS: u32 = 16784;
    pub const G__longest_named: u32 = 16785;
    pub const G__named_as_a_place: u32 = 16786;
    pub const G_MACHINE_TAKES: u32 = 16787;
    pub const G__TAKE_WORDS: u32 = 16788;
    pub const G_TAKES_THINGS: u32 = 16789;
    pub const G__how_long_a_machine_takes: u32 = 16790;
    pub const G__the_job_needed_twice: u32 = 16791;
    pub const G__machine_takes: u32 = 16792;
    pub const G__appliance_life: u32 = 16793;
    pub const G_SCREW_HOLE: u32 = 16794;
    pub const G_FITTING_TEXT: u32 = 16795;
    pub const G__OVEN_PART: u32 = 16796;
    pub const G_FITTING_STANDDOWN: u32 = 16797;
    pub const G_FITTING_SHARED_STANDDOWN: u32 = 16798;
    pub const G__CUPBOARD_WORDS: u32 = 16799;
    pub const G__names_a_cupboard: u32 = 16800;
    pub const G__FITTING_ORDER: u32 = 16801;
    pub const G__FITTING_WORDS: u32 = 16802;
    pub const G__STAY_SHUT: u32 = 16803;
    pub const G__CROOKED: u32 = 16804;
    pub const G__fitting_repair: u32 = 16805;
    pub const G__BATH_CITY: u32 = 16806;
    pub const G__BATH_EVERYDAY: u32 = 16807;
    pub const G__bath_length: u32 = 16808;
    pub const G__WINDOW_COST: u32 = 16809;
    pub const G__WINDOW_SAFE: u32 = 16810;
    pub const G__WINDOW_COST_RE: u32 = 16811;
    pub const G__WINDOW_ASKS: u32 = 16812;
    pub const G__broken_window: u32 = 16813;
    pub const G_TRADE_ASKS: u32 = 16814;
    pub const G_TRADES: u32 = 16815;
    pub const G_NOT_A_TRADE_WORDS: u32 = 16816;
    pub const G_NOT_A_TRADE: u32 = 16817;
    pub const G_the_trade_to_call: u32 = 16818;
    pub const G__trade_for: u32 = 16819;
    pub const G_NOT_A_FENCE_JOB: u32 = 16820;
    pub const G__A_FENCE_WORD: u32 = 16821;
    pub const G_BOILER_IS_WRONG: u32 = 16822;
    pub const G_A_THING_TO_BUY: u32 = 16823;
    pub const G_A_THING_TO_BUY_NAMED_FIRST: u32 = 16824;
    pub const G_THE_THING_IN_HAND: u32 = 16825;
    pub const G_A_VISITOR: u32 = 16826;
    pub const G_A_FAULT_TO_CALL_SOMEONE_ABOUT: u32 = 16827;
    pub const G_A_WORK_DONE_TO_THE_THING: u32 = 16828;
    pub const G__a_visit_not_a_purchase: u32 = 16829;
    pub const G__the_boiler_is_not_the_fault: u32 = 16830;
    pub const G_HOME_SIZE: u32 = 16831;
    pub const G_HOME_SIZE_OPENER: u32 = 16832;
    pub const G_HOME_SIZE_CARRIED: u32 = 16833;
    pub const G__HEAT_OR_WARM_A_THING: u32 = 16834;
    pub const G__A_BODY_PART_BEING_WARMED: u32 = 16835;
    pub const G__a_room_being_heated: u32 = 16836;
    pub const G__not_a_size_of_a_home: u32 = 16837;
    pub const G__a_fence_is_named: u32 = 16838;
    pub const G__TAKING_PAINT_OFF: u32 = 16839;
    pub const G__WASHER_NEW: u32 = 16840;
    pub const G__washer_price: u32 = 16841;
    pub const G_RADIATOR_WHOLE_HOUSE: u32 = 16842;
    pub const G_RADIATOR_ONE: u32 = 16843;
    pub const G_RADIATOR_ALREADY_BLED: u32 = 16844;
    pub const G_RADIATOR_UP: u32 = 16845;
    pub const G_RADIATOR_DOWN: u32 = 16846;
    pub const G_RADIATOR_COLD: u32 = 16847;
    pub const G_RADIATOR_WARM: u32 = 16848;
    pub const G_RADIATOR_TOO_HOT: u32 = 16849;
    pub const G_RADIATOR_SAYS_COLD: u32 = 16850;
    pub const G__radiator_floor: u32 = 16851;
    pub const G__radiator_not_hot: u32 = 16852;
    pub const G_UPSTAIRS_ITEMS: u32 = 16853;
    pub const G__furniture_upstairs: u32 = 16854;
    pub const G__not_a_cook_ask: u32 = 16855;
    pub const G_LANDLORD_REPAIR_LETTER: u32 = 16856;
    pub const G_LANDLORD_JOB_FITTINGS: u32 = 16857;
    pub const G__paint_brush_care: u32 = 16858;
    pub const G_WASHING_MACHINE_FILTER: u32 = 16859;
    pub const G_TUMBLE_DRYER_FILTER: u32 = 16860;
    pub const G_EXTRACTOR_GREASE_FILTER: u32 = 16861;
    pub const G_FILTER_TURNS: u32 = 16862;
    pub const G_the_filter_of: u32 = 16863;
    pub const G__CEILING_COLOUR_WORDS: u32 = 16864;
    pub const G__CEILING_HOW_TO: u32 = 16865;
    pub const G__asks_the_ceiling_colour: u32 = 16866;
    pub const G__the_paper_is_in_the_line: u32 = 16867;
    pub const G_A_SOUND_NAMED: u32 = 16868;
    pub const G__A_SOUND_STEM: u32 = 16869;
    pub const G_a_sound_is_named: u32 = 16870;
    pub const G_not_a_sound: u32 = 16871;
    pub const G__boiler_noise: u32 = 16872;
    pub const G__heating_goes_cold: u32 = 16873;
    pub const G__a_safety_ask: u32 = 16874;
    pub const G__A_BOILER_TOO: u32 = 16875;
    pub const G__WEIGHING_THE_TWO: u32 = 16876;
    pub const G__HEAT_PUMP_OR_BOILER: u32 = 16877;
    pub const G__HEAT_PUMP_MECHANICS: u32 = 16878;
    pub const G__heat_pump_answer: u32 = 16879;
    pub const G__OWN_BOUNDARY: u32 = 16880;
    pub const G__PUBLIC_WAY: u32 = 16881;
    pub const G__BLOCKED_DRAIN: u32 = 16882;
    pub const G__a_blocked_drain_of_your_own: u32 = 16883;
    pub const G__CAME_DOWN: u32 = 16884;
    pub const G__CAME_DOWN_ON: u32 = 16885;
    pub const G__STORM_LANDED: u32 = 16886;
    pub const G__STORM_TAKEN_OFF: u32 = 16887;
    pub const G__STORM_FELL_IN: u32 = 16888;
    pub const G__STORM_WEATHER: u32 = 16889;
    pub const G__storm_damage: u32 = 16890;
    pub const G_ENTRIES: u32 = 16891;
    pub const G__A_DISHWASHER: u32 = 16892;
    pub const G__A_WASHER: u32 = 16893;
    pub const G__ONLY_A_MACHINE: u32 = 16894;
    pub const G__A_RESTOCK: u32 = 16895;
    pub const G__A_WHERE_IT_GOES: u32 = 16896;
    pub const G__a_machine_consumable: u32 = 16897;
    pub const G__WASHER_DRAWER: u32 = 16898;
    pub const G__DISHWASHER_COMPARTMENTS: u32 = 16899;
    pub const G__CONSUMABLE_WORDS: u32 = 16900;
    pub const G__leading_sentence: u32 = 16901;
    pub const G__where_the_consumable_goes: u32 = 16902;
    pub const G_WATER_USE: u32 = 16903;
    pub const G__water_use: u32 = 16904;
    pub const G__A_LENGTH_OF_STAY_ASK: u32 = 16905;
    pub const G__not_a_length_of_stay: u32 = 16906;
    pub const G_HOME_ROOM_WORDS: u32 = 16907;
    pub const G_NO_ROOM_WORDS: u32 = 16908;
    pub const G_WEARS_OUT: u32 = 16909;
    pub const G__WEAR_ASK: u32 = 16910;
    pub const G__NOT_A_WEAR: u32 = 16911;
    pub const G__a_wear: u32 = 16912;
    pub const G__worn_out_avoid: u32 = 16913;
    pub const G_RUN_OUT_WORDS: u32 = 16914;
    pub const G_RUN_OUT_ROWS: u32 = 16915;
    pub const G__run_out_basics: u32 = 16916;
    pub const G__MACHINE_FAULT: u32 = 16917;
    pub const G__MACHINE_WORDS: u32 = 16918;
    pub const G__MACHINE_DECISION: u32 = 16919;
    pub const G__COLD_STOP: u32 = 16920;
    pub const G__NOT_A_MACHINE: u32 = 16921;
    pub const G__GONE_WORDS: u32 = 16922;
    pub const G__OTHER_FAULT: u32 = 16923;
    pub const G__AN_ANIMAL_IN_THE_MACHINE: u32 = 16924;
    pub const G__A_SYMPTOM: u32 = 16925;
    pub const G__ASKS_HOW: u32 = 16926;
    pub const G__A_PART_OF_A_PERSON: u32 = 16927;
    pub const G__not_a_machine_that_has_gone: u32 = 16928;
    pub const G__machine_broke: u32 = 16929;
    pub const G__A_DRAIN_FAULT: u32 = 16930;
    pub const G__MACHINE_PARTS: u32 = 16931;
    pub const G__DRYER_KINDS: u32 = 16932;
    pub const G__CHOOSING_WORDS: u32 = 16933;
    pub const G__PUMP_FAULT: u32 = 16934;
    pub const G__MACHINE_PART_TEXT: u32 = 16935;
    pub const G__machine_part: u32 = 16936;
    pub const G__the_washers_drain_has_its_own_answer: u32 = 16937;
    pub const G__GARMENT_IN_THE_LINE: u32 = 16938;
    pub const G__MOWER_PETROL: u32 = 16939;
    pub const G__MOWER_BLADE: u32 = 16940;
    pub const G__MOWER_SERVICE: u32 = 16941;
    pub const G__MOWER_CORDLESS: u32 = 16942;
    pub const G__MOWER_BATTERY_BUY: u32 = 16943;
    pub const G__MOWER_BATTERY: u32 = 16944;
    pub const G__mower: u32 = 16945;
    pub const G_CRAFT_KINDS: u32 = 16946;
    pub const G_KNITTING_MEANINGS: u32 = 16947;
    pub const G__read_pattern: u32 = 16948;
    pub const G__A_PURL: u32 = 16949;
    pub const G__A_SEWING_MACHINE: u32 = 16950;
    pub const G__A_PATCH: u32 = 16951;
    pub const G__A_THREAD_NEEDLE: u32 = 16952;
    pub const G__A_POM_POM: u32 = 16953;
    pub const G__A_IN_THE_ROUND: u32 = 16954;
    pub const G__A_A_SOCK: u32 = 16955;
    pub const G__A_JOIN_WOOL: u32 = 16956;
    pub const G__A_NEEDLE_SIZE: u32 = 16957;
    pub const G__A_DEFINITION_ASK: u32 = 16958;
    pub const G__A_GETTING_INTO: u32 = 16959;
    pub const G__start_craft_applies: u32 = 16960;
    pub const G__start_craft: u32 = 16961;
    pub const G__read_tape: u32 = 16962;
    pub const G__read_level: u32 = 16963;
    pub const G_WHITE_ONLY: u32 = 16964;
    pub const G_SCRATCH_WORDS: u32 = 16965;
    pub const G__not_only_a_white_mark: u32 = 16966;
    pub const G__FUEL_HOB: u32 = 16967;
    pub const G_APPLIANCE_HEAT: u32 = 16968;
    pub const G__HEAT_ASK: u32 = 16969;
    pub const G__HEAT_NOT_FOOD: u32 = 16970;
    pub const G__heat_row: u32 = 16971;
    pub const G__names: u32 = 16972;
    pub const G__slug: u32 = 16973;
    pub const G__said: u32 = 16974;
    pub const G_A_SOFTENER_SALT_WORD: u32 = 16975;
    pub const G__not_the_buying_question: u32 = 16976;
    pub const G__chip_says: u32 = 16977;
    pub const G__a_chip_in_it: u32 = 16978;
    pub const G__HOT_FAULT_LEAK: u32 = 16979;
    pub const G__HOT_FAULT_COLD: u32 = 16980;
    pub const G__HOT_FAULT_LEAK_ANSWER: u32 = 16981;
    pub const G__HOT_FAULT_COLD_ANSWER: u32 = 16982;
    pub const G__HOT_FAULT_TEST: u32 = 16983;
    pub const G__HOT_FAULT_TEST_ANSWER: u32 = 16984;
    pub const G__HOT_FAULT_TRIP_ANSWER: u32 = 16985;
    pub const G__hot_water_fault: u32 = 16986;
    pub const G__SERVICE_WORDS: u32 = 16987;
    pub const G__service_machine: u32 = 16988;
    pub const G__a_service_worth: u32 = 16989;
    pub const G__PROPERTY_WORDS: u32 = 16990;
    pub const G_PROPERTY_DEFINITION_ASKS: u32 = 16991;
    pub const G_PROPERTY_SERVICE_WORDS: u32 = 16992;
    pub const G_PROPERTY_SERVICE_CONTEXT: u32 = 16993;
    pub const G__property_word: u32 = 16994;
    pub const G__MACHINE_KEEPS: u32 = 16995;
    pub const G__A_PAIR_OF_GLASSES: u32 = 16996;
    pub const G__not_a_pair_of_glasses: u32 = 16997;
    pub const G__NEED_A_TRADE_ASK: u32 = 16998;
    pub const G__PAPER_THINGS: u32 = 16999;
    pub const G__PAPER_AGEING: u32 = 17000;
    pub const G__PAPER_PHOTOS: u32 = 17001;
    pub const G__PAPER_SMELL: u32 = 17002;
    pub const G__keeping_paper: u32 = 17003;
    pub const G__craft_entries: u32 = 17004;
    pub const G__A_BOUNDARY_THING: u32 = 17005;
    pub const G__not_a_boundary: u32 = 17006;
    pub const G__HOME_WORDS_2: u32 = 17007;
    pub const G_HOME_DEFINITION_ASKS_2: u32 = 17008;
    pub const G__home_word_2: u32 = 17009;
    pub const G__METRE: u32 = 17010;
    pub const G__SAID_NUMBER: u32 = 17011;
    pub const G__A_NUMBER: u32 = 17012;
    pub const G__A_UNIT: u32 = 17013;
    pub const G__SIDE_BY_SIDE: u32 = 17014;
    pub const G__A_SQUARE: u32 = 17015;
    pub const G__A_LENGTH: u32 = 17016;
    pub const G__A_LONG_AND_HIGH: u32 = 17017;
    pub const G__A_HIGH_AND_LONG: u32 = 17018;
    pub const G__A_CEILING_BEFORE: u32 = 17019;
    pub const G__A_CEILING_AFTER: u32 = 17020;
    pub const G__A_CEILING_THING: u32 = 17021;
    pub const G__DEFAULT_CEILING: u32 = 17022;
    pub const G__said_number: u32 = 17023;
    pub const G__in_metres: u32 = 17024;
    pub const G__measurements: u32 = 17025;
    pub const G__the_ceiling: u32 = 17026;
    pub const G__ONE_SURFACE: u32 = 17027;
    pub const G__A_ROOM: u32 = 17028;
    pub const G__wall_area: u32 = 17029;
    pub const G__the_line: u32 = 17030;
    pub const G__wall_width_and_height: u32 = 17031;
    pub const G__the_size_said_before: u32 = 17032;
    pub const G__SURFACE_WORD: u32 = 17033;
    pub const G__sized_by_the_chat_before: u32 = 17034;
    pub const G__the_surface: u32 = 17035;
    pub const G__a_lay_size: u32 = 17036;
    pub const G__a_piece: u32 = 17037;
    pub const G__up: u32 = 17038;
    pub const G__boxes: u32 = 17039;
    pub const G__counted: u32 = 17040;
    pub const G__about_the_area: u32 = 17041;
    pub const G__how_many_tiles: u32 = 17042;
    pub const G__how_many_decking: u32 = 17043;
    pub const G__how_many_fence: u32 = 17044;
    pub const G__how_many_bricks: u32 = 17045;
    pub const G__how_many_floorboards: u32 = 17046;
    pub const G__how_many_skirting: u32 = 17047;
    pub const G__how_many_plasterboard: u32 = 17048;
    pub const G__NOT_A_TASK: u32 = 17049;
    pub const G__DOUBLE_DUTY: u32 = 17050;
    pub const G__A_SUBJECT_OR_MODAL: u32 = 17051;
    pub const G__OURS: u32 = 17052;
    pub const G__A_JOB_WORD: u32 = 17053;
    pub const G__A_UNIT_WORD: u32 = 17054;
    pub const G__A_CAME_AWAY: u32 = 17055;
    pub const G__A_LOOKING_BACK: u32 = 17056;
    pub const G__the_material_is_the_subject: u32 = 17057;
    pub const G_PLUG_ANSWER: u32 = 17058;
    pub const G_SHELF_ANSWER: u32 = 17059;
    pub const G__FIXING_WORDS: u32 = 17060;
    pub const G__FIXING_ASK: u32 = 17061;
    pub const G_NUT_ANSWER: u32 = 17062;
    pub const G__A_REPAIR_VERB: u32 = 17063;
    pub const G__A_NEEDS_MENDING: u32 = 17064;
    pub const G__WASHER_WORDS: u32 = 17065;
    pub const G__A_FIXING_TO_PUT_IT_ON: u32 = 17066;
    pub const G__a_washer_is_the_fixing: u32 = 17067;
    pub const G__a_repair_job_is_not_a_fixing: u32 = 17068;
    pub const G__A_WASHER_AT_A_JOINT: u32 = 17069;
    pub const G__a_washer_names_its_joint: u32 = 17070;
    pub const G__a_fixing_is_the_question: u32 = 17071;
    pub const G__a_fixing: u32 = 17072;
    pub const G__BED_SIZES: u32 = 17073;
    pub const G__a_bed_size: u32 = 17074;
}


/// False when the "room" in the line is a bed for the night rather than space at home.
///
/// The row below answers where the things go, and "the hotel has no room for us" is a booking
/// problem. Which one the line means is not in the word: it is the rest of the sentence
/// ("kitchen", "cupboard", "put" against "hotel", "booking", "two nights"), so the reading says
/// it once for every row that needs it (bot/understanding/senses.py) and this row reads it here.
/// A line that says neither keeps its storage answer, which is what it had before.
pub fn _the_space_in_the_house(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_sense = V::Undef;
    v_sense = { let o2 = rt::get(&{ let o4 = v_understood.clone(); if rt::truthy(&o4) { o4 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 0 /* sense */))?; if rt::truthy(&o2) { o2 } else { V::dict(rt::Dict::default()) } };
    return Ok(V::Bool(!rt::eq_str(&rt::get(&v_sense, rt::k(K + 2 /* room */))?, "booking")));
}
static SIG__the_space_in_the_house: rt::Sig = rt::Sig { name: "_the_space_in_the_house", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A poison, a powder or a cleaner, answered by who is in the house.
pub fn _chemical_safety(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    let mut v_named = V::Undef;
    let mut v_hazard = V::Undef;
    let mut v_best = V::Undef;
    let mut v_names = V::Undef;
    let mut v_answer = V::Undef;
    let mut v_name = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_child = V::Undef;
    let mut v_pet = V::Undef;
    let mut v_expecting = V::Undef;
    v_words = V::list({ let mut l5: Vec<V> = Vec::new();
    for x6 in rt::iter(&{ let o7 = rt::get(&{ let o9 = v_understood.clone(); if rt::truthy(&o9) { o9 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* words */))?; if rt::truthy(&o7) { o7 } else { V::list(vec![]) } })? {
    let v_word = x6;
    l5.push(rt::lower(&rt::str(&v_word))?);
    }
l5 });
    if !rt::truthy(&v_words) {
        return Ok(V::None);
    }
    v_said = rt::method(rt::k(K + 4 /*   */), "join", &[v_words.clone()], &[])?;
    v_named = { static SIG: rt::Sig = rt::Sig { name: "named", params: &["names"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_said = v_said.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_names = a[0].clone();
    return Ok(V::Bool({ let mut r10 = false;
    'g10: for x11 in rt::iter(&v_names)? {
    let v_name = x11;
    if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 5 /* \\b */), &rt::b(B::re_escape, &[v_name.clone()], &[])?)?, rt::k(K + 5 /* \\b */))?, v_said.clone()], &[])?) { r10 = true; break 'g10; }
    }
r10 }));
}) };
    v_hazard = V::None;
    v_best = V::Int(0);
    'l13: for x12 in rt::iter(&rt::g(n::G__CHEMICAL_CLASSES))? {
        let w14 = x12;
        let u14 = rt::unpack(&w14, 2)?;
        v_names = u14[0].clone();
        v_answer = u14[1].clone();
        'l16: for x15 in rt::iter(&v_names)? {
            v_name = x15;
            if (rt::gt(&V::int(rt::len(&v_name)?), &v_best)? && rt::truthy(&rt::call(&v_named.clone(), &[V::tuple(vec![v_name.clone()])], &[])?)) {
                v_best = V::int(rt::len(&v_name)?);
                v_hazard = v_answer.clone();
            }
        }
    }
    if rt::is_none(&v_hazard) {
        v_hazard = rt::g(n::G__CHEMICAL_CLEANER);
    }
    v_parts = V::list(vec![v_hazard.clone()]);
    v_child = rt::call(&v_named.clone(), &[rt::g(n::G__CHEMICAL_CHILD)], &[])?;
    v_pet = rt::call(&v_named.clone(), &[rt::g(n::G__CHEMICAL_PET)], &[])?;
    v_expecting = rt::call(&v_named.clone(), &[rt::g(n::G__CHEMICAL_EXPECTING)], &[])?;
    if rt::truthy(&v_child) {
        let _ = rt::method(&v_parts, "append", &[rt::g(n::G__CHEMICAL_CHILD_RING)], &[])?;
    }
    if rt::truthy(&v_pet) {
        let _ = rt::method(&v_parts, "append", &[rt::g(n::G__CHEMICAL_PET_RING)], &[])?;
    }
    if rt::truthy(&v_expecting) {
        let _ = rt::method(&v_parts, "append", &[rt::g(n::G__CHEMICAL_EXPECTING_RING)], &[])?;
    }
    if !(rt::truthy(&v_child) || rt::truthy(&v_pet) || rt::truthy(&v_expecting)) {
        return Ok(V::None);
    }
    return Ok(rt::method(rt::k(K + 4 /*   */), "join", &[v_parts.clone()], &[])?);
}
static SIG__chemical_safety: rt::Sig = rt::Sig { name: "_chemical_safety", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A smell in a place: the source first, then the cleaner that works on that source.
pub fn _place_smell(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    v_line = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o20 = rt::get(&{ let o22 = v_understood.clone(); if rt::truthy(&o22) { o22 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o20) { o20 } else { { let o17 = rt::get(&{ let o19 = v_understood.clone(); if rt::truthy(&o19) { o19 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o17) { o17 } else { rt::k(K + 6 /*  */).clone() } } } }))?)?], &[])?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 9 /* \\b(mice|mouse|rodent|rodents|rats|rat)\\b */).clone(), v_line.clone()], &[])?) {
        return Ok(rt::k(K + 10).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 11 /* \\b(wee|urine|peed|peeing|pee|piss)\\b */).clone(), v_line.clone()], &[])?) {
        return Ok(rt::k(K + 12).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 13).clone(), v_line.clone()], &[])?) {
        return Ok(rt::k(K + 14).clone());
    }
    return Ok(rt::k(K + 15).clone());
}
static SIG__place_smell: rt::Sig = rt::Sig { name: "_place_smell", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A soft thing or a car seat that has taken a smell up: the cleaner, then how to dry it.
pub fn _soft_smell(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    return Ok(rt::k(K + 16).clone());
}
static SIG__soft_smell: rt::Sig = rt::Sig { name: "_soft_smell", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The age the line gives, or None: "my 15 year old washing machine", "it is 12 years old".
pub fn _age_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_match = V::Undef;
    v_match = { let o23 = rt::method(&rt::g(n::G_YEARS_OLD), "search", &[v_line.clone()], &[])?; if rt::truthy(&o23) { o23 } else { rt::b(B::re_search, &[rt::k(K + 17 /* \\b(\\d{1,2})\\s*(?:year|yr)s?\\b */).clone(), v_line.clone()], &[])? } };
    return Ok(if rt::truthy(&v_match) { rt::b(B::int, &[rt::method(&v_match, "group", &[V::Int(1)], &[])?], &[])? } else { V::None });
}
static SIG__age_in: rt::Sig = rt::Sig { name: "_age_in", params: &["line"], positional: 1, vararg: false, kwarg: false };

pub fn _words_of_age(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_age = a[0].clone();
    return Ok(rt::method(&{ let mut d24 = rt::Dict::default();
rt::dict_put(&mut d24, V::Int(1), rt::k(K + 18 /* a year */).clone())?;
rt::dict_put(&mut d24, V::Int(2), rt::k(K + 19 /* two years */).clone())?;
rt::dict_put(&mut d24, V::Int(3), rt::k(K + 20 /* three years */).clone())?;
rt::dict_put(&mut d24, V::Int(4), rt::k(K + 21 /* four years */).clone())?;
rt::dict_put(&mut d24, V::Int(5), rt::k(K + 22 /* five years */).clone())?;
rt::dict_put(&mut d24, V::Int(6), rt::k(K + 23 /* six years */).clone())?;
rt::dict_put(&mut d24, V::Int(7), rt::k(K + 24 /* seven years */).clone())?;
rt::dict_put(&mut d24, V::Int(8), rt::k(K + 25 /* eight years */).clone())?;
rt::dict_put(&mut d24, V::Int(9), rt::k(K + 26 /* nine years */).clone())?;
rt::dict_put(&mut d24, V::Int(10), rt::k(K + 27 /* ten years */).clone())?;
rt::dict_put(&mut d24, V::Int(11), rt::k(K + 28 /* eleven years */).clone())?;
rt::dict_put(&mut d24, V::Int(12), rt::k(K + 29 /* twelve years */).clone())?;
rt::dict_put(&mut d24, V::Int(13), rt::k(K + 30 /* thirteen years */).clone())?;
rt::dict_put(&mut d24, V::Int(14), rt::k(K + 31 /* fourteen years */).clone())?;
rt::dict_put(&mut d24, V::Int(15), rt::k(K + 32 /* fifteen years */).clone())?;
rt::dict_put(&mut d24, V::Int(16), rt::k(K + 33 /* sixteen years */).clone())?;
rt::dict_put(&mut d24, V::Int(17), rt::k(K + 34 /* seventeen years */).clone())?;
rt::dict_put(&mut d24, V::Int(18), rt::k(K + 35 /* eighteen years */).clone())?;
rt::dict_put(&mut d24, V::Int(19), rt::k(K + 36 /* nineteen years */).clone())?;
rt::dict_put(&mut d24, V::Int(20), rt::k(K + 37 /* twenty years */).clone())?;
V::dict(d24) }, "get", &[v_age.clone(), rt::rem(rt::k(K + 38 /* %d years */), &v_age)?], &[])?);
}
static SIG__words_of_age: rt::Sig = rt::Sig { name: "_words_of_age", params: &["age"], positional: 1, vararg: false, kwarg: false };

/// The machine the line names, read as whole words so "iron" is not "ironing".
pub fn _named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_table = a[1].clone();
    let mut v_default = a[2].clone();
    let mut v_word = V::Undef;
    let mut v_name = V::Undef;
    'l26: for x25 in rt::iter(&v_table)? {
        let w27 = x25;
        let u27 = rt::unpack(&w27, 2)?;
        v_word = u27[0].clone();
        v_name = u27[1].clone();
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 5 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 39 /* s?\\b */))?, v_said.clone()], &[])?) {
            return Ok(v_name.clone());
        }
    }
    return Ok(v_default.clone());
}
static SIG__named: rt::Sig = rt::Sig { name: "_named", params: &["said", "table", "default"], positional: 3, vararg: false, kwarg: false };

pub fn _small_appliance(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_article = V::Undef;
    v_article = if rt::contains(rt::k(K + 40 /* aeiou */), &rt::index(&v_thing, &V::Int(0))?)? { rt::k(K + 41 /* an */).clone() } else { rt::k(K + 42 /* a */).clone() };
    return Ok(crate::compose::pick(&[V::list(vec![rt::add(&rt::add(&rt::add(&rt::method(&v_article, "capitalize", &[], &[])?, rt::k(K + 4 /*   */))?, &v_thing)?, rt::k(K + 43))?, rt::add(&rt::add(rt::k(K + 44 /* Replace the  */), &v_thing)?, rt::k(K + 45))?]), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
}
static SIG__small_appliance: rt::Sig = rt::Sig { name: "_small_appliance", params: &["thing", "memory"], positional: 2, vararg: false, kwarg: false };

pub fn _garden_machine(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_article = V::Undef;
    v_article = if rt::contains(rt::k(K + 40 /* aeiou */), &rt::index(&v_thing, &V::Int(0))?)? { rt::k(K + 41 /* an */).clone() } else { rt::k(K + 42 /* a */).clone() };
    return Ok(crate::compose::pick(&[V::list(vec![rt::add(&rt::add(&rt::add(&rt::method(&v_article, "capitalize", &[], &[])?, rt::k(K + 4 /*   */))?, &v_thing)?, rt::k(K + 46))?, rt::add(&rt::add(rt::k(K + 47 /* Service the  */), &v_thing)?, rt::k(K + 48))?]), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
}
static SIG__garden_machine: rt::Sig = rt::Sig { name: "_garden_machine", params: &["thing", "memory"], positional: 2, vararg: false, kwarg: false };

/// The machine a line names, or "" -- "washing machine", "coffee machine", "lawnmower".
pub fn machine_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    v_said = rt::lower(&rt::str(&{ let o28 = v_said.clone(); if rt::truthy(&o28) { o28 } else { rt::k(K + 6 /*  */).clone() } }))?;
    return Ok({ let o31 = self::_named(&[v_said.clone(), rt::g(n::G_SMALL_APPLIANCES), V::None])?; if rt::truthy(&o31) { o31 } else { { let o30 = self::_named(&[v_said.clone(), rt::g(n::G_GARDEN_MACHINES), V::None])?; if rt::truthy(&o30) { o30 } else { { let o29 = self::_named(&[v_said.clone(), rt::g(n::G_WHITE_GOODS), V::None])?; if rt::truthy(&o29) { o29 } else { rt::k(K + 6 /*  */).clone() } } } } } });
}
static SIG_machine_named: rt::Sig = rt::Sig { name: "machine_named", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The line before, when it named a machine and said something was wrong with it.
///
/// Only the turn immediately before, and only with a machine and a fault in it together: a
/// machine that dropped out of the conversation three turns ago is not what "is it worth getting
/// someone in" is about, and "i'm exhausted" is not a fault. answers.py asks for this before it
/// answers a line that names no machine of its own.
pub fn machine_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_earlier = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 49 /* turns */))? } else { V::None };
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(rt::k(K + 6 /*  */).clone());
    }
    v_earlier = rt::lower(&rt::strip(&rt::str(&{ let o32 = rt::get(&{ let o34 = rt::index(&v_turns, &V::Int(-1))?; if rt::truthy(&o34) { o34 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 50 /* user */))?; if rt::truthy(&o32) { o32 } else { rt::k(K + 6 /*  */).clone() } }))?)?;
    if !rt::truthy(&self::_machine_turn(&[v_earlier.clone()])?) {
        return Ok(rt::k(K + 6 /*  */).clone());
    }
    return Ok(v_earlier.clone());
}
static SIG_machine_before: rt::Sig = rt::Sig { name: "machine_before", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the line says something is wrong with a machine ("the kettle is leaking").
pub fn _machine_turn(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    v_line = rt::lower(&rt::str(&{ let o35 = v_line.clone(); if rt::truthy(&o35) { o35 } else { rt::k(K + 6 /*  */).clone() } }))?;
    if !rt::truthy(&rt::method(&rt::g(n::G_TROUBLE_NOW), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&self::machine_named(&[v_line.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_MACHINE_WORD), "search", &[v_line.clone()], &[])?))));
}
static SIG__machine_turn: rt::Sig = rt::Sig { name: "_machine_turn", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The repair rule for the machine the line before named, when this line asks about it.
///
/// "the washing machine smells of damp" then "is it worth getting someone in": the machine and
/// the fault are in the first line, the decision in the second, so the rule is asked about both.
/// Empty when the rule does not apply, so the caller can answer the line another way.
pub fn the_machine_decision(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_earlier = a[1].clone();
    let mut v_line = a[2].clone();
    let mut v_heard = V::Undef;
    let mut v_named = V::Undef;
    let mut v_maker = V::Undef;
    let mut v_reading = V::Undef;
    if !rt::truthy(&self::_machine_turn(&[v_earlier.clone()])?) {
        return Ok(rt::k(K + 6 /*  */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_WHO_TO_CALL), "search", &[rt::lower(&rt::str(&{ let o36 = v_line.clone(); if rt::truthy(&o36) { o36 } else { rt::k(K + 6 /*  */).clone() } }))?], &[])?) {
        if rt::truthy(&self::_trade_for(&[rt::lower(&rt::str(&{ let o37 = v_line.clone(); if rt::truthy(&o37) { o37 } else { rt::k(K + 6 /*  */).clone() } }))?])?) {
            return Ok(rt::k(K + 6 /*  */).clone());
        }
        v_heard = rt::lower(&rt::str(&{ let o38 = v_earlier.clone(); if rt::truthy(&o38) { o38 } else { rt::k(K + 6 /*  */).clone() } }))?;
        if rt::contains(rt::k(K + 51), &self::_named(&[v_heard.clone(), rt::g(n::G_WHITE_GOODS), V::None])?)? {
            return Ok(rt::k(K + 52).clone());
        }
        v_named = self::machine_named(&[v_heard.clone()])?;
        v_maker = if rt::truthy(&v_named) { rt::add(rt::k(K + 53 /* the  */), &v_named)? } else { rt::k(K + 54 /* the machine */).clone() };
        return Ok(rt::add(&rt::add(rt::k(K + 55 /* Look for a repair engineer who covers  */), &v_maker)?, rt::k(K + 56))?);
    }
    v_reading = { let mut d39 = rt::Dict::default();
rt::dict_put(&mut d39, rt::k(K + 7 /* text */).clone(), rt::lower(&rt::str(&{ let o40 = v_line.clone(); if rt::truthy(&o40) { o40 } else { rt::k(K + 6 /*  */).clone() } }))?)?;
rt::dict_put(&mut d39, rt::k(K + 8 /* clean */).clone(), rt::lower(&rt::strip(&rt::add(&rt::add(&rt::str(&{ let o41 = v_earlier.clone(); if rt::truthy(&o41) { o41 } else { rt::k(K + 6 /*  */).clone() } }), rt::k(K + 4 /*   */))?, &rt::str(&{ let o42 = v_line.clone(); if rt::truthy(&o42) { o42 } else { rt::k(K + 6 /*  */).clone() } }))?)?)?)?;
rt::dict_put(&mut d39, rt::k(K + 57 /* earlier */).clone(), rt::lower(&rt::strip(&rt::str(&{ let o43 = v_earlier.clone(); if rt::truthy(&o43) { o43 } else { rt::k(K + 6 /*  */).clone() } }))?)?)?;
rt::dict_put(&mut d39, rt::k(K + 58 /* fault */).clone(), V::Bool(true))?;
rt::dict_put(&mut d39, rt::k(K + 59 /* calling */).clone(), V::Bool(rt::truthy(&rt::method(&rt::g(n::G_CALLING_SOMEONE), "search", &[rt::lower(&rt::str(&{ let o44 = v_line.clone(); if rt::truthy(&o44) { o44 } else { rt::k(K + 6 /*  */).clone() } }))?], &[])?)))?;
V::dict(d39) };
    return Ok(self::_repair_judgement(&[v_memory.clone(), v_reading.clone()])?);
}
static SIG_the_machine_decision: rt::Sig = rt::Sig { name: "the_machine_decision", params: &["memory", "earlier", "line"], positional: 3, vararg: false, kwarg: false };

/// The skill question answered for the machine the conversation is about.
///
/// "can i fix it myself" after a fault is a question about the person's own hands, so the answer
/// is the list of parts a swap each way round: the maker's manual gives the part number, and the
/// rest is an engineer's. A machine with no parts worth swapping says so instead - a cheap one is
/// replaced, and a microwave is never opened.
pub fn _diy_decision(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_thing = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_article = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o45 = v_said.clone(); if rt::truthy(&o45) { o45 } else { rt::k(K + 6 /*  */).clone() } }))?;
    v_thing = { let o48 = self::machine_named(&[v_said.clone()])?; if rt::truthy(&o48) { o48 } else { { let o47 = self::_named(&[v_said.clone(), rt::g(n::G_SMALL_APPLIANCES), V::None])?; if rt::truthy(&o47) { o47 } else { { let o46 = self::_named(&[v_said.clone(), rt::g(n::G_GARDEN_MACHINES), V::None])?; if rt::truthy(&o46) { o46 } else { rt::k(K + 6 /*  */).clone() } } } } } };
    if !rt::truthy(&v_thing) {
        v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 49 /* turns */))? } else { V::None };
        v_last = if rt::truthy(&v_turns) { rt::str(&{ let o49 = rt::get(&{ let o51 = rt::index(&{ let o53 = v_turns.clone(); if rt::truthy(&o53) { o53 } else { V::list(vec![V::dict(rt::Dict::default())]) } }, &V::Int(-1))?; if rt::truthy(&o51) { o51 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 50 /* user */))?; if rt::truthy(&o49) { o49 } else { rt::k(K + 6 /*  */).clone() } }) } else { rt::k(K + 6 /*  */).clone() };
        v_thing = { let o54 = self::machine_named(&[self::machine_before(&[v_memory.clone()])?])?; if rt::truthy(&o54) { o54 } else { self::machine_named(&[v_last.clone()])? } };
    }
    if rt::contains(rt::k(K + 60), &v_thing)? {
        return Ok(rt::k(K + 61).clone());
    }
    v_parts = rt::get(&rt::g(n::G_DIY_PARTS), &v_thing)?;
    if rt::truthy(&v_parts) {
        v_article = if rt::contains(rt::k(K + 40 /* aeiou */), &rt::index(&v_thing, &V::Int(0))?)? { rt::k(K + 62 /* an  */).clone() } else { rt::k(K + 63 /* a  */).clone() };
        return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 64 /* For  */), &v_article)?, &v_thing)?, rt::k(K + 65 /* ,  */))?, &v_parts)?, rt::k(K + 66))?);
    }
    if rt::truthy(&v_thing) {
        v_article = if rt::contains(rt::k(K + 40 /* aeiou */), &rt::index(&v_thing, &V::Int(0))?)? { rt::k(K + 62 /* an  */).clone() } else { rt::k(K + 63 /* a  */).clone() };
        return Ok(rt::add(&rt::add(&rt::add(rt::k(K + 67 /* On  */), &v_article)?, &v_thing)?, rt::k(K + 68))?);
    }
    return Ok(rt::k(K + 69).clone());
}
static SIG__diy_decision: rt::Sig = rt::Sig { name: "_diy_decision", params: &["said", "memory"], positional: 2, vararg: false, kwarg: false };

/// The money rule for a broken appliance, worded for the machine the line names.
pub fn _repair_judgement(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_reading = V::Undef;
    let mut v_line = V::Undef;
    let mut v_choosing = V::Undef;
    let mut v_need_new = V::Undef;
    let mut v_asking = V::Undef;
    let mut v_shopping = V::Undef;
    let mut v_earlier = V::Undef;
    let mut v_said = V::Undef;
    let mut v_skill = V::Undef;
    let mut v_small = V::Undef;
    let mut v_garden = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_name = V::Undef;
    let mut v_article = V::Undef;
    let mut v_age = V::Undef;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_line = rt::lower(&rt::str(&{ let o57 = rt::get(&v_reading, rt::k(K + 7 /* text */))?; if rt::truthy(&o57) { o57 } else { { let o56 = rt::get(&v_reading, rt::k(K + 8 /* clean */))?; if rt::truthy(&o56) { o56 } else { rt::k(K + 6 /*  */).clone() } } } }))?;
    v_choosing = rt::method(&rt::g(n::G_CHOOSING), "search", &[v_line.clone()], &[])?;
    v_need_new = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_NEED_A_NEW), "search", &[v_line.clone()], &[])?));
    v_asking = { let o60 = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_DECIDING_NOW), "search", &[v_line.clone()], &[])?)); if rt::truthy(&o60) { o60 } else { { let o59 = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_SELF_JOB_NOW), "search", &[v_line.clone()], &[])?)); if rt::truthy(&o59) { o59 } else { { let o58 = v_need_new.clone(); if rt::truthy(&o58) { o58 } else { V::Bool((rt::truthy(&rt::get(&v_reading, rt::k(K + 59 /* calling */))?) && rt::truthy(&rt::method(&rt::g(n::G_CALLING_SOMEONE), "search", &[v_line.clone()], &[])?))) } } } } } };
    v_shopping = { let o61 = rt::method(&rt::g(n::G_SHOPPING_NOW), "search", &[v_line.clone()], &[])?; if !rt::truthy(&o61) { o61 } else { V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_CALLING_SOMEONE), "search", &[v_line.clone()], &[])?)) } };
    if (!rt::truthy(&v_asking) || (rt::truthy(&v_shopping) && !rt::truthy(&v_choosing) && !rt::truthy(&rt::method(&rt::g(n::G_FAULT_NOW), "search", &[v_line.clone()], &[])?))) {
        return Ok(rt::k(K + 6 /*  */).clone());
    }
    v_earlier = rt::lower(&rt::strip(&rt::str(&{ let o62 = rt::get(&v_reading, rt::k(K + 57 /* earlier */))?; if rt::truthy(&o62) { o62 } else { rt::k(K + 6 /*  */).clone() } }))?)?;
    if (!(rt::truthy(&rt::method(&rt::g(n::G_OWNED_NOW), "search", &[v_line.clone()], &[])?) || rt::truthy(&v_need_new)) && !(rt::truthy(&rt::method(&rt::g(n::G_FAULT_NOW), "search", &[v_line.clone()], &[])?) || (rt::truthy(&v_earlier) && rt::truthy(&rt::method(&rt::g(n::G_FAULT_NOW), "search", &[v_earlier.clone()], &[])?)))) {
        return Ok(rt::k(K + 6 /*  */).clone());
    }
    v_said = rt::lower(&rt::str(&{ let o63 = rt::get(&v_reading, rt::k(K + 8 /* clean */))?; if rt::truthy(&o63) { o63 } else { rt::k(K + 6 /*  */).clone() } }))?;
    v_skill = { let o64 = rt::method(&rt::g(n::G_SELF_JOB_NOW), "search", &[v_line.clone()], &[])?; if !rt::truthy(&o64) { o64 } else { V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_WORTH_NOW), "search", &[v_line.clone()], &[])?)) } };
    if rt::truthy(&v_earlier) {
        v_said = rt::add(&rt::add(&v_earlier, rt::k(K + 4 /*   */))?, &v_said)?;
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G_FAULT_NOW), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_FAULT_NOW), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_KEEPING_NOW), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::get(&v_reading, rt::k(K + 58 /* fault */))?) || rt::truthy(&v_skill) || rt::truthy(&v_need_new)) {
        return Ok(rt::k(K + 6 /*  */).clone());
    }
    v_small = { let o65 = self::_named(&[v_line.clone(), rt::g(n::G_SMALL_APPLIANCES), V::None])?; if rt::truthy(&o65) { o65 } else { self::_named(&[v_said.clone(), rt::g(n::G_SMALL_APPLIANCES), V::None])? } };
    if rt::truthy(&v_small) {
        return Ok(self::_small_appliance(&[v_small.clone(), v_memory.clone()])?);
    }
    v_garden = { let o66 = self::_named(&[v_line.clone(), rt::g(n::G_GARDEN_MACHINES), V::None])?; if rt::truthy(&o66) { o66 } else { self::_named(&[v_said.clone(), rt::g(n::G_GARDEN_MACHINES), V::None])? } };
    if rt::truthy(&v_garden) {
        return Ok(self::_garden_machine(&[v_garden.clone(), v_memory.clone()])?);
    }
    if rt::truthy(&v_skill) {
        return Ok(self::_diy_decision(&[v_said.clone(), v_memory.clone()])?);
    }
    v_thing = self::_named(&[v_said.clone(), rt::g(n::G_WHITE_GOODS), V::None])?;
    v_name = { let o67 = v_thing.clone(); if rt::truthy(&o67) { o67 } else { rt::k(K + 70 /* machine */).clone() } };
    v_article = if rt::contains(rt::k(K + 40 /* aeiou */), &rt::index(&v_name, &V::Int(0))?)? { rt::k(K + 41 /* an */).clone() } else { rt::k(K + 42 /* a */).clone() };
    if rt::eq_str(&v_thing, "boiler") {
        return Ok(rt::k(K + 72).clone());
    }
    v_age = { let o68 = self::_age_in(&[v_line.clone()])?; if rt::truthy(&o68) { o68 } else { self::_age_in(&[v_said.clone()])? } };
    if (rt::truthy(&v_age) && rt::ge(&v_age, &V::Int(8))?) {
        return Ok(crate::compose::pick(&[V::list(vec![rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 73 /* At  */), &self::_words_of_age(&[v_age.clone()])?)?, rt::k(K + 74 /*  the  */))?, &v_name)?, rt::k(K + 75))?, rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 44 /* Replace the  */), &v_name)?, rt::k(K + 76 /* : at  */))?, &self::_words_of_age(&[v_age.clone()])?)?, rt::k(K + 77))?, &v_name)?, rt::k(K + 78 /*  are lower too. */))?]), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    return Ok(crate::compose::pick(&[V::list(vec![rt::add(&rt::add(&rt::add(&rt::method(&v_article, "capitalize", &[], &[])?, rt::k(K + 4 /*   */))?, &v_name)?, rt::k(K + 79))?, rt::add(&rt::add(rt::k(K + 80 /* Repair the  */), &v_name)?, rt::k(K + 81))?, rt::add(&rt::add(rt::k(K + 82 /* The rule of thumb is half and six: repair the  */), &v_name)?, rt::k(K + 83))?]), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
}
static SIG__repair_judgement: rt::Sig = rt::Sig { name: "_repair_judgement", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// _spans, but "washing machines" names a washing machine.
pub fn _spans_plural(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_names = a[1].clone();
    return Ok(self::_spans(&[v_text.clone(), V::tuple({ let mut l69: Vec<V> = Vec::new();
    for x70 in rt::iter(&v_names)? {
    let v_base = x70;
    for x71 in rt::iter(&V::tuple(vec![v_base.clone(), rt::add(&v_base, rt::k(K + 84 /* s */))?, rt::add(&v_base, rt::k(K + 85 /* es */))?]))? {
    let v_name = x71;
    l69.push(v_name.clone());
    }
    }
l69 })])?);
}
static SIG__spans_plural: rt::Sig = rt::Sig { name: "_spans_plural", params: &["text", "names"], positional: 2, vararg: false, kwarg: false };

/// The row whose name covers the most of the line, so an alias cannot stand in front.
///
/// The table keeps short aliases beside the full names - "dryer" for a tumble dryer, "washer"
/// for a washing machine - and the first match in table order reads the alias inside a longer
/// name: "how long does a hair dryer last" was answered about a tumble dryer, because bare
/// "dryer" comes first and matches inside "hair dryer". Longest wins, and a tie keeps table
/// order, which is how "fridge freezer" beats the bare "fridge" in the same row.
pub fn _longest_row(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_table = a[1].clone();
    let mut v_best = V::Undef;
    let mut v_found = V::Undef;
    let mut v_row = V::Undef;
    let mut v_name = V::Undef;
    let p72_0 = rt::k(K + 6 /*  */).clone();
    let p72_1 = V::None;
    v_best = p72_0;
    v_found = p72_1;
    'l74: for x73 in rt::iter(&v_table)? {
        v_row = x73;
        'l76: for x75 in rt::iter(&rt::index(&v_row, &V::Int(0))?)? {
            v_name = x75;
            if (rt::gt(&V::int(rt::len(&v_name)?), &V::int(rt::len(&v_best)?))? && rt::truthy(&self::_spans_plural(&[v_text.clone(), V::tuple(vec![v_name.clone()])])?)) {
                let p77_0 = v_name.clone();
                let p77_1 = v_row.clone();
                v_best = p77_0;
                v_found = p77_1;
            }
        }
    }
    return Ok(v_found.clone());
}
static SIG__longest_row: rt::Sig = rt::Sig { name: "_longest_row", params: &["text", "table"], positional: 2, vararg: false, kwarg: false };

/// How long the appliance lasts, from the one table.
///
/// The machine has to be named in this line. A follow-up is read with the turns before it put
/// back in, so "and how long does fitting take" after a boiler question was answered with the
/// washing machine's lifespan: the boiler was in the memory, not in the question.
pub fn _lifespan(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_earlier = V::Undef;
    let mut v_row = V::Undef;
    let mut v_rule = V::Undef;
    v_line = rt::str(&{ let o79 = rt::get(&v_understood, rt::k(K + 7 /* text */))?; if rt::truthy(&o79) { o79 } else { { let o78 = rt::get(&v_understood, rt::k(K + 8 /* clean */))?; if rt::truthy(&o78) { o78 } else { rt::k(K + 6 /*  */).clone() } } } });
    v_earlier = rt::str(&{ let o80 = rt::get(&v_understood, rt::k(K + 57 /* earlier */))?; if rt::truthy(&o80) { o80 } else { rt::k(K + 6 /*  */).clone() } });
    if (rt::truthy(&rt::method(&rt::g(n::G__FIRST_PERSON), "search", &[v_line.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__A_LIFE), "search", &[v_line.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__WHEN_TO_REPLACE), "search", &[v_line.clone()], &[])?) && !rt::truthy(&self::_spans_plural(&[v_line.clone(), rt::k(K + 86).clone()])?)) {
        return Ok(rt::k(K + 6 /*  */).clone());
    }
    if rt::truthy(&self::_named_as_a_place(&[rt::lower(&v_line)?, V::tuple({ let mut l81: Vec<V> = Vec::new();
    for x82 in rt::iter(&rt::add(&rt::g(n::G_WHITE_GOODS), &rt::g(n::G_SMALL_APPLIANCES))?)? {
    let u83 = rt::unpack(&x82, 2)?;
    let v_word = u83[0].clone();
    let v__called = u83[1].clone();
    l81.push(v_word.clone());
    }
l81 })])?) {
        return Ok(rt::k(K + 6 /*  */).clone());
    }
    if (rt::truthy(&rt::b(B::re_search, &[rt::k(K + 87 /* \\bbe\\b\\s*\\??\\s*$ */).clone(), rt::lower(&v_line)?], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__A_LIFE), "search", &[v_line.clone()], &[])?)) {
        return Ok(rt::k(K + 6 /*  */).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__HOLDS), "search", &[v_line.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__HOLDS_A_THING), "search", &[v_line.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__A_LIFE), "search", &[v_line.clone()], &[])?)) {
        return Ok(rt::k(K + 6 /*  */).clone());
    }
    v_row = self::_longest_row(&[v_line.clone(), rt::g(n::G_LIFESPAN)])?;
    if (rt::is_none(&v_row) && rt::truthy(&v_earlier)) {
        v_row = self::_longest_row(&[v_earlier.clone(), rt::g(n::G_LIFESPAN)])?;
    }
    if (rt::is_none(&v_row) && !rt::truthy(&self::_spans_plural(&[v_line.clone(), rt::k(K + 88).clone()])?)) {
        return Ok(rt::k(K + 6 /*  */).clone());
    }
    v_rule = rt::k(K + 89).clone();
    if (rt::truthy(&v_row) && rt::contains(&rt::g(n::G_LIFE_RULE), &rt::index(&v_row, &V::Int(1))?)?) {
        v_rule = rt::index(&rt::g(n::G_LIFE_RULE), &rt::index(&v_row, &V::Int(1))?)?;
    }
    if rt::truthy(&v_row) {
        return Ok(crate::compose::pick(&[V::list(vec![rt::add(&{ let mut s84 = String::new(); rt::push_str(&mut s84, &rt::method(&rt::index(&v_row, &V::Int(1))?, "capitalize", &[], &[])?); s84.push_str(" lasts about "); rt::push_str(&mut s84, &rt::index(&v_row, &V::Int(2))?); s84.push_str(" if it is looked after: "); rt::push_str(&mut s84, &rt::index(&v_row, &V::Int(3))?); s84.push_str(". "); V::from(s84) }, &v_rule)?, rt::add(&{ let mut s85 = String::new(); s85.push_str("Expect "); rt::push_str(&mut s85, &rt::index(&v_row, &V::Int(1))?); s85.push_str(" to last about "); rt::push_str(&mut s85, &rt::index(&v_row, &V::Int(2))?); s85.push_str(" - "); rt::push_str(&mut s85, &rt::index(&v_row, &V::Int(3))?); s85.push_str(". "); V::from(s85) }, &v_rule)?]), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    return Ok(rt::add(rt::k(K + 90), &v_rule)?);
}
static SIG__lifespan: rt::Sig = rt::Sig { name: "_lifespan", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// (start, end) of the longest name in the line, or None.
pub fn _spans(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_names = a[1].clone();
    let mut v_best = V::Undef;
    let mut v_name = V::Undef;
    let mut v_match = V::Undef;
    v_best = V::None;
    'l87: for x86 in rt::iter(&v_names)? {
        v_name = x86;
        v_match = rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 91 /* (?<![a-z]) */), &rt::b(B::re_escape, &[v_name.clone()], &[])?)?, rt::k(K + 92 /* (?![a-z]) */))?, v_text.clone()], &[])?;
        if (rt::truthy(&v_match) && (rt::is_none(&v_best) || rt::gt(&rt::sub(&rt::method(&v_match, "end", &[], &[])?, &rt::method(&v_match, "start", &[], &[])?)?, &rt::sub(&rt::index(&v_best, &V::Int(1))?, &rt::index(&v_best, &V::Int(0))?)?)?)) {
            v_best = V::tuple(vec![rt::method(&v_match, "start", &[], &[])?, rt::method(&v_match, "end", &[], &[])?]);
        }
    }
    return Ok(v_best.clone());
}
static SIG__spans: rt::Sig = rt::Sig { name: "_spans", params: &["text", "names"], positional: 2, vararg: false, kwarg: false };

/// The RUNNING rows the line names, in the order it names them.
pub fn running_costs(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_row = V::Undef;
    let mut v_span = V::Undef;
    let mut v_kept = V::Undef;
    v_found = V::list(vec![]);
    'l89: for x88 in rt::iter(&rt::g(n::G_RUNNING))? {
        v_row = x88;
        v_span = self::_spans(&[v_text.clone(), rt::index(&v_row, &V::Int(0))?])?;
        if rt::truthy(&v_span) {
            let _ = rt::method(&v_found, "append", &[V::tuple(vec![v_span.clone(), v_row.clone()])], &[])?;
        }
    }
    v_kept = V::list({ let mut l90: Vec<V> = Vec::new();
    for x91 in rt::iter(&v_found)? {
    let v_item = x91;
    if !!{ let mut r92 = false;
    'g92: for x93 in rt::iter(&v_found)? {
    let v_other = x93;
    if (rt::le(&rt::index(&rt::index(&v_other, &V::Int(0))?, &V::Int(0))?, &rt::index(&rt::index(&v_item, &V::Int(0))?, &V::Int(0))?)? && rt::le(&rt::index(&rt::index(&v_item, &V::Int(0))?, &V::Int(1))?, &rt::index(&rt::index(&v_other, &V::Int(0))?, &V::Int(1))?)? && !rt::eq(&rt::index(&v_other, &V::Int(0))?, &rt::index(&v_item, &V::Int(0))?)) { r92 = true; break 'g92; }
    }
r92 } { continue; }
    l90.push(v_item.clone());
    }
l90 });
    let _ = rt::method(&v_kept, "sort", &[], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["item"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    Ok(rt::index(&rt::index(&v_item, &V::Int(0))?, &V::Int(0))?)
}) })])?;
    return Ok(V::list({ let mut l94: Vec<V> = Vec::new();
    for x95 in rt::iter(&v_kept)? {
    let u96 = rt::unpack(&x95, 2)?;
    let v__span = u96[0].clone();
    let v_row = u96[1].clone();
    l94.push(v_row.clone());
    }
l94 }));
}
static SIG_running_costs: rt::Sig = rt::Sig { name: "running_costs", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// False when the line is about the person going to the loo, not about the cistern.
pub fn _going_to_the_loo(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::str(&{ let o100 = rt::get(&{ let o102 = v_understood.clone(); if rt::truthy(&o102) { o102 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o100) { o100 } else { { let o97 = rt::get(&{ let o99 = v_understood.clone(); if rt::truthy(&o99) { o99 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o97) { o97 } else { rt::k(K + 6 /*  */).clone() } } } });
    return Ok(V::Bool(!(rt::truthy(&rt::method(&rt::g(n::G__GOING_TO_THE_LOO), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__IN_AND_OUT_OF_THE_LOO), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__EVERY_FEW_MINUTES), "search", &[v_clean.clone()], &[])?))));
}
static SIG__going_to_the_loo: rt::Sig = rt::Sig { name: "_going_to_the_loo", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line says the thing the band is for, not a word that merely resembles it.
///
/// The chat writes its subject back into a follow-up ("how much do they cost" after a washing
/// machine has gone arrives as "how much do my washing cost"), so a row that matched on one loose
/// word was enough to answer a question about a launderette with the price of a machine. Every
/// word of the band's own name has to be said: "washing" alone is not "a washing machine".
pub fn _names_the_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_label = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_text = V::Undef;
    v_words = V::list({ let mut l103: Vec<V> = Vec::new();
    for x104 in rt::iter(&rt::split(&rt::lower(&rt::str(&{ let o105 = v_label.clone(); if rt::truthy(&o105) { o105 } else { rt::k(K + 6 /*  */).clone() } }))?)?)? {
    let v_word = x104;
    if !!rt::contains(rt::k(K + 93), &v_word)? { continue; }
    l103.push(v_word.clone());
    }
l103 });
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(false));
    }
    v_text = rt::add(&rt::add(rt::k(K + 4 /*   */), &rt::lower(&rt::str(&{ let o106 = v_clean.clone(); if rt::truthy(&o106) { o106 } else { rt::k(K + 6 /*  */).clone() } }))?)?, rt::k(K + 4 /*   */))?;
    return Ok(V::Bool({ let mut r107 = true;
    'g107: for x108 in rt::iter(&v_words)? {
    let v_word = x108;
    if !rt::truthy(&rt::b(B::re_search, &[rt::add(rt::k(K + 91 /* (?<![a-z]) */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, v_text.clone()], &[])?) { r107 = false; break 'g107; }
    }
r107 }));
}
static SIG__names_the_thing: rt::Sig = rt::Sig { name: "_names_the_thing", params: &["clean", "label"], positional: 2, vararg: false, kwarg: false };

/// True when the line is the price of the thing, not the price of running it.
pub fn _asks_the_price(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::add(&rt::add(rt::k(K + 4 /*   */), &rt::lower(&{ let o109 = v_text.clone(); if rt::truthy(&o109) { o109 } else { rt::k(K + 6 /*  */).clone() } })?)?, rt::k(K + 4 /*   */))?;
    if !rt::truthy(&rt::method(&rt::g(n::G__THE_PRICE_OF), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_COMPARISON_SAID), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__WHAT_IT_IS_FOR_SAID), "search", &[v_clean.clone()], &[])?)));
}
static SIG__asks_the_price: rt::Sig = rt::Sig { name: "_asks_the_price", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Compare the running costs of the things the line names, or give one thing its figure.
pub fn _running(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_rows = V::Undef;
    let mut v_first = V::Undef;
    let mut v_band = V::Undef;
    let mut v_second = V::Undef;
    let mut v_cheaper = V::Undef;
    let mut v_dearer = V::Undef;
    let mut v_tail = V::Undef;
    v_clean = { let o110 = rt::get(&v_understood, rt::k(K + 8 /* clean */))?; if rt::truthy(&o110) { o110 } else { rt::k(K + 6 /*  */).clone() } };
    v_rows = self::running_costs(&[v_clean.clone()])?;
    if !rt::truthy(&v_rows) {
        return Ok(V::None);
    }
    v_first = rt::index(&v_rows, &V::Int(0))?;
    if rt::eq(&V::int(rt::len(&v_rows)?), &V::Int(1)) {
        v_band = rt::get(&rt::g(n::G_PRICE_OF), &rt::index(&v_first, &V::Int(2))?)?;
        if (rt::truthy(&v_band) && rt::truthy(&self::_asks_the_price(&[v_clean.clone()])?) && rt::truthy(&self::_names_the_thing(&[v_clean.clone(), rt::index(&v_first, &V::Int(2))?])?)) {
            return Ok({ let mut s111 = String::new(); rt::push_str(&mut s111, &v_band); s111.push_str(" To run it, it is "); rt::push_str(&mut s111, &rt::index(&v_first, &V::Int(3))?); s111.push_str("."); V::from(s111) });
        }
        return Ok({ let mut s112 = String::new(); rt::push_str(&mut s112, &rt::method(&rt::index(&v_first, &V::Int(2))?, "capitalize", &[], &[])?); s112.push_str(" is "); rt::push_str(&mut s112, &rt::index(&v_first, &V::Int(3))?); s112.push_str("."); V::from(s112) });
    }
    v_second = rt::index(&v_rows, &V::Int(1))?;
    let w113 = if rt::le(&rt::index(&v_first, &V::Int(1))?, &rt::index(&v_second, &V::Int(1))?)? { V::tuple(vec![v_first.clone(), v_second.clone()]) } else { V::tuple(vec![v_second.clone(), v_first.clone()]) };
    let u113 = rt::unpack(&w113, 2)?;
    v_cheaper = u113[0].clone();
    v_dearer = u113[1].clone();
    v_tail = if (rt::contains(&rt::g(n::G_COOKING), &rt::index(&v_cheaper, &V::Int(2))?)? && rt::contains(&rt::g(n::G_COOKING), &rt::index(&v_dearer, &V::Int(2))?)?) { { let mut s114 = String::new(); s114.push_str(" "); rt::push_str(&mut s114, &rt::g(n::G_RUNNING_TAIL)); V::from(s114) } } else { rt::k(K + 6 /*  */).clone() };
    return Ok({ let mut s115 = String::new(); rt::push_str(&mut s115, &rt::method(&rt::index(&v_cheaper, &V::Int(2))?, "capitalize", &[], &[])?); s115.push_str(" is the cheaper one, "); rt::push_str(&mut s115, &rt::index(&v_cheaper, &V::Int(3))?); s115.push_str("; "); rt::push_str(&mut s115, &rt::index(&v_dearer, &V::Int(2))?); s115.push_str(" is "); rt::push_str(&mut s115, &rt::index(&v_dearer, &V::Int(3))?); s115.push_str("."); rt::push_str(&mut s115, &v_tail); V::from(s115) });
}
static SIG__running: rt::Sig = rt::Sig { name: "_running", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _says(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_word = a[1].clone();
    return Ok(V::Bool(!rt::is_none(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 5 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 5 /* \\b */))?, v_said.clone()], &[])?)));
}
static SIG__says: rt::Sig = rt::Sig { name: "_says", params: &["said", "word"], positional: 2, vararg: false, kwarg: false };

pub fn _noise_kind(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_record = a[1].clone();
    let mut v_kind = V::Undef;
    let mut v_stems = V::Undef;
    let mut v_stem = V::Undef;
    'l119: for x116 in rt::iter(&rt::method(&{ let o118 = v_record.clone(); if rt::truthy(&o118) { o118 } else { V::dict(rt::Dict::default()) } }, "get", &[rt::k(K + 94 /* first */).clone(), rt::k(K + 95).clone()], &[])?)? {
        let w120 = x116;
        let u120 = rt::unpack(&w120, 2)?;
        v_kind = u120[0].clone();
        v_stems = u120[1].clone();
        'l122: for x121 in rt::iter(&v_stems)? {
            v_stem = x121;
            if rt::truthy(&rt::b(B::re_search, &[rt::add(rt::k(K + 5 /* \\b */), &v_stem)?, v_said.clone()], &[])?) {
                return Ok(v_kind.clone());
            }
        }
    }
    'l124: for x123 in rt::iter(&rt::g(n::G_NOISE_KINDS))? {
        let w125 = x123;
        let u125 = rt::unpack(&w125, 2)?;
        v_kind = u125[0].clone();
        v_stems = u125[1].clone();
        'l127: for x126 in rt::iter(&v_stems)? {
            v_stem = x126;
            if rt::truthy(&rt::b(B::re_search, &[rt::add(rt::k(K + 5 /* \\b */), &v_stem)?, v_said.clone()], &[])?) {
                return Ok(v_kind.clone());
            }
        }
    }
    return Ok(rt::k(K + 6 /*  */).clone());
}
static SIG__noise_kind: rt::Sig = rt::Sig { name: "_noise_kind", params: &["said", "record"], positional: 2, vararg: false, kwarg: false };

/// Which fault a washing machine's sound names, or the grind when it names none of them.
pub fn _washer_sound_fault(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_stems = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o128 = rt::get(&{ let o130 = v_understood.clone(); if rt::truthy(&o130) { o130 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o128) { o128 } else { rt::k(K + 6 /*  */).clone() } }))?;
    'l132: for x131 in rt::iter(&rt::g(n::G__WASHER_SOUND_STEMS))? {
        let w133 = x131;
        let u133 = rt::unpack(&w133, 2)?;
        v_kind = u133[0].clone();
        v_stems = u133[1].clone();
        if { let mut r134 = false;
        'g134: for x135 in rt::iter(&v_stems)? {
        let v_stem = x135;
        if rt::truthy(&rt::b(B::re_search, &[rt::add(rt::k(K + 5 /* \\b */), &v_stem)?, v_said.clone()], &[])?) { r134 = true; break 'g134; }
        }
r134 } {
            return Ok(rt::index(&rt::g(n::G__WASHER_SOUND_ANSWERS), &v_kind)?);
        }
    }
    return Ok(rt::index(&rt::g(n::G__WASHER_SOUND_ANSWERS), rt::k(K + 96 /* grind */))?);
}
static SIG__washer_sound_fault: rt::Sig = rt::Sig { name: "_washer_sound_fault", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the machine whose drum is making the sound is a washing machine.
///
/// "drum" is one of the row's key words, and a tumble dryer and a dishwasher have a drum too, so
/// `the drum in my tumble dryer is grinding` was given the washer's answer: it says to empty the
/// coin trap behind the kick plate, and a dryer has no kick plate. A line that names a washer
/// dryer keeps the row, because the washing half of it is the same machine.
pub fn _a_dryer_is_not_a_washer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 4 /*   */), &rt::lower(&rt::str(&{ let o136 = rt::get(&{ let o138 = v_understood.clone(); if rt::truthy(&o138) { o138 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o136) { o136 } else { rt::k(K + 6 /*  */).clone() } }))?)?, rt::k(K + 4 /*   */))?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 97 /* \\b(washer|washing)\\b */).clone(), v_said.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!{ let mut r139 = false;
    'g139: for x140 in rt::iter(rt::k(K + 98))? {
    let v_word = x140;
    if rt::contains(&v_said, &v_word)? { r139 = true; break 'g139; }
    }
r139 }));
}
static SIG__a_dryer_is_not_a_washer: rt::Sig = rt::Sig { name: "_a_dryer_is_not_a_washer", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// What the noise means for the appliance the line names.
///
/// A line that names the sound gets the sentence for that sound first - it is the question -
/// and the ordinary sounds after it, so the fault is not buried under what is normal. A line
/// that only says "noisy" or "loud" has named nothing, so the ordinary sounds come first.
pub fn _appliance_noise(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_record = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_advice = V::Undef;
    let mut v_parts = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o141 = rt::get(&{ let o143 = v_understood.clone(); if rt::truthy(&o143) { o143 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o141) { o141 } else { rt::k(K + 6 /*  */).clone() } }))?;
    let mut else145 = true;
    'l145: for x144 in rt::iter(&rt::g(n::G_NOISE_TABLE))? {
        v_record = x144;
        if { let mut r146 = false;
        'g146: for x147 in rt::iter(&rt::index(&v_record, rt::k(K + 3 /* words */))?)? {
        let v_word = x147;
        if rt::truthy(&self::_says(&[v_said.clone(), v_word.clone()])?) { r146 = true; break 'g146; }
        }
r146 } {
            else145 = false;
            break 'l145;
        }
    }
    if else145 {
        return Ok(V::None);
    }
    v_kind = self::_noise_kind(&[v_said.clone(), rt::bound(&v_record, "record")?])?;
    v_advice = if rt::truthy(&v_kind) { rt::get(&rt::index(&rt::bound(&v_record, "record")?, rt::k(K + 99 /* kinds */))?, &v_kind)? } else { V::None };
    if (!rt::truthy(&v_advice) && rt::eq_str(&v_kind, "knock")) {
        v_advice = rt::g(n::G__A_BANG_IS_A_FAULT);
    }
    if (rt::truthy(&v_advice) && !rt::eq_str(&v_kind, "loud")) {
        v_parts = V::list(vec![v_advice.clone(), rt::index(&rt::bound(&v_record, "record")?, rt::k(K + 102 /* normal */))?]);
    } else {
        v_parts = rt::add(&V::list(vec![rt::index(&rt::bound(&v_record, "record")?, rt::k(K + 102 /* normal */))?]), &if rt::truthy(&v_advice) { V::list(vec![v_advice.clone()]) } else { V::list(vec![]) })?;
    }
    let _ = rt::method(&v_parts, "append", &[rt::index(&rt::bound(&v_record, "record")?, rt::k(K + 103 /* urgent */))?], &[])?;
    return Ok(rt::method(rt::k(K + 4 /*   */), "join", &[v_parts.clone()], &[])?);
}
static SIG__appliance_noise: rt::Sig = rt::Sig { name: "_appliance_noise", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Everything the last few turns and the running topic said, lower case, as one string.
pub fn _recent_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_parts = V::Undef;
    let mut v_topic = V::Undef;
    let mut v_history = V::Undef;
    let mut v_one = V::Undef;
    v_parts = V::list(vec![]);
    v_topic = rt::get(&v_memory, rt::k(K + 104 /* topic */))?;
    if rt::isa(&v_topic, &[B::dict]) {
        let _ = rt::method(&v_parts, "append", &[rt::str(&{ let o148 = rt::get(&v_topic, rt::k(K + 7 /* text */))?; if rt::truthy(&o148) { o148 } else { rt::k(K + 6 /*  */).clone() } })], &[])?;
        let _ = rt::method(&v_parts, "extend", &[rt::generator({ let mut l149: Vec<V> = Vec::new();
        for x150 in rt::iter(&{ let o151 = rt::get(&v_topic, rt::k(K + 3 /* words */))?; if rt::truthy(&o151) { o151 } else { rt::k(K + 95).clone() } })? {
        let v_word = x150;
        l149.push(rt::str(&v_word));
        }
l149 })], &[])?;
    }
    v_history = { let o152 = rt::get(&v_memory, rt::k(K + 49 /* turns */))?; if rt::truthy(&o152) { o152 } else { V::list(vec![]) } };
    'l154: for x153 in rt::iter(&rt::slice(&v_history, &V::Int(-4), &V::None, &V::None)?)? {
        v_one = x153;
        if rt::isa(&v_one, &[B::dict]) {
            let _ = rt::method(&v_parts, "append", &[rt::str(&{ let o155 = rt::get(&v_one, rt::k(K + 50 /* user */))?; if rt::truthy(&o155) { o155 } else { rt::k(K + 6 /*  */).clone() } })], &[])?;
        }
    }
    return Ok(rt::lower(&rt::method(rt::k(K + 4 /*   */), "join", &[v_parts.clone()], &[])?)?);
}
static SIG__recent_said: rt::Sig = rt::Sig { name: "_recent_said", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The keys answer for the thing they open: a house barrel or a car's coding.
pub fn _lost_keys(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_car = V::Undef;
    v_text = rt::str(&{ let o157 = rt::get(&v_understood, rt::k(K + 8 /* clean */))?; if rt::truthy(&o157) { o157 } else { { let o156 = rt::get(&v_understood, rt::k(K + 7 /* text */))?; if rt::truthy(&o156) { o156 } else { rt::k(K + 6 /*  */).clone() } } } });
    v_car = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_CAR_KEY_LOST_RE), "search", &[v_text.clone()], &[])?));
    if (rt::truthy(&rt::method(&rt::g(n::G_KEYS_AGAIN_RE), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_KEYS_KEPT_SOMEWHERE_RE), "search", &[v_text.clone()], &[])?)) {
        return Ok(if rt::truthy(&v_car) { rt::g(n::G_CAR_KEYS_AGAIN_REPLY) } else { rt::g(n::G_KEYS_AGAIN_REPLY) });
    }
    if rt::truthy(&v_car) {
        return Ok(rt::g(n::G_LOST_CAR_KEYS_REPLY));
    }
    return Ok(rt::g(n::G_LOST_HOUSE_KEYS_REPLY));
}
static SIG__lost_keys: rt::Sig = rt::Sig { name: "_lost_keys", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The graphite answer, unless the key being talked about belongs to something else.
pub fn _door_lock_stiff(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_recent = V::Undef;
    v_words = rt::split(&rt::lower(&rt::join(rt::k(K + 4 /*   */), { let mut l158: Vec<V> = Vec::new();
    for x159 in rt::iter(&{ let o160 = rt::get(&v_understood, rt::k(K + 3 /* words */))?; if rt::truthy(&o160) { o160 } else { rt::k(K + 95).clone() } })? {
    let v_word = x159;
    l158.push(rt::str(&v_word));
    }
l158 })?)?)?;
    if !{ let mut r161 = false;
    'g161: for x162 in rt::iter(&rt::g(n::G__NAMES_A_LOCK))? {
    let v_word = x162;
    if rt::contains(&v_words, &v_word)? { r161 = true; break 'g161; }
    }
r161 } {
        v_recent = rt::split(&self::_recent_said(&[v_memory.clone()])?)?;
        if { let mut r163 = false;
        'g163: for x164 in rt::iter(&rt::g(n::G__ELSEWHERE_KEY))? {
        let v_word = x164;
        if rt::contains(&v_recent, &v_word)? { r163 = true; break 'g163; }
        }
r163 } {
            return Ok(rt::k(K + 6 /*  */).clone());
        }
    }
    return Ok(rt::g(n::G_LOCK_STIFF_REPLY));
}
static SIG__door_lock_stiff: rt::Sig = rt::Sig { name: "_door_lock_stiff", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The named machine's own answer for the kind of fault the line describes.
pub fn _machine_fault(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_burning = V::Undef;
    let mut v_words = V::Undef;
    let mut v_hot = V::Undef;
    let mut v_dead = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o168 = rt::get(&{ let o170 = v_understood.clone(); if rt::truthy(&o170) { o170 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o168) { o168 } else { { let o165 = rt::get(&{ let o167 = v_understood.clone(); if rt::truthy(&o167) { o167 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 105 /* norm_text */))?; if rt::truthy(&o165) { o165 } else { rt::k(K + 6 /*  */).clone() } } } }))?;
    v_burning = V::Bool({ let mut r171 = false;
    'g171: for x172 in rt::iter(&rt::g(n::G_MACHINE_BURNING))? {
    let v_word = x172;
    if rt::truthy(&self::_says(&[v_said.clone(), v_word.clone()])?) { r171 = true; break 'g171; }
    }
r171 });
    if ({ let mut r173 = false;
    'g173: for x174 in rt::iter(&rt::g(n::G_MACHINE_LEAKING))? {
    let v_word = x174;
    if rt::truthy(&self::_says(&[v_said.clone(), v_word.clone()])?) { r173 = true; break 'g173; }
    }
r173 } && !rt::truthy(&v_burning)) {
        return Ok('n175: {         for x176 in rt::iter(&rt::g(n::G_LEAK_CHECKS))? {
        let u177 = rt::unpack(&x176, 2)?;
        let v_words = u177[0].clone();
        let v_text = u177[1].clone();
        if !{ let mut r178 = false;
        'g178: for x179 in rt::iter(&v_words)? {
        let v_word = x179;
        if rt::truthy(&self::_says(&[v_said.clone(), v_word.clone()])?) { r178 = true; break 'g178; }
        }
r178 } { continue; }
        break 'n175 v_text.clone();
        }
rt::g(n::G_FALLBACK_LEAK) });
    }
    if (rt::truthy(&v_burning) && { let mut r180 = false;
    'g180: for x181 in rt::iter(&rt::g(n::G_BURNING_ALREADY_ANSWERED))? {
    let v_word = x181;
    if rt::truthy(&self::_says(&[v_said.clone(), v_word.clone()])?) { r180 = true; break 'g180; }
    }
r180 }) {
        return Ok(rt::k(K + 6 /*  */).clone());
    }
    if (!rt::truthy(&v_burning) && { let mut r182 = false;
    'g182: for x183 in rt::iter(&rt::g(n::G_DEAD_ALREADY_ANSWERED))? {
    let v_word = x183;
    if rt::truthy(&self::_says(&[v_said.clone(), v_word.clone()])?) { r182 = true; break 'g182; }
    }
r182 }) {
        return Ok(rt::k(K + 6 /*  */).clone());
    }
    'l185: for x184 in rt::iter(&rt::g(n::G_MACHINE_CHECKS))? {
        let w186 = x184;
        let u186 = rt::unpack(&w186, 3)?;
        v_words = u186[0].clone();
        v_hot = u186[1].clone();
        v_dead = u186[2].clone();
        if { let mut r187 = false;
        'g187: for x188 in rt::iter(&v_words)? {
        let v_word = x188;
        if rt::truthy(&self::_says(&[v_said.clone(), v_word.clone()])?) { r187 = true; break 'g187; }
        }
r187 } {
            return Ok(if rt::truthy(&v_burning) { v_hot.clone() } else { v_dead.clone() });
        }
    }
    return Ok(if rt::truthy(&v_burning) { rt::g(n::G_FALLBACK_BURNING) } else { rt::g(n::G_FALLBACK_DEAD) });
}
static SIG__machine_fault: rt::Sig = rt::Sig { name: "_machine_fault", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The sentence for the appliance the line names, then the two checks that fit most of them.
///
/// "My kettle keeps switching off before it boils" and "my washer stops mid-cycle" are the
/// same shape and different faults, so the answer for the appliance named comes first: a
/// person reading a descaling method for their washing machine has to go and ask again.
pub fn _appliance_cutting_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_close = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o189 = rt::get(&{ let o191 = v_understood.clone(); if rt::truthy(&o191) { o191 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o189) { o189 } else { rt::k(K + 6 /*  */).clone() } }))?;
    v_lead = 'n192: {     for x193 in rt::iter(&rt::g(n::G_CUTTING_OUT))? {
    let u194 = rt::unpack(&x193, 2)?;
    let v_words = u194[0].clone();
    let v_text = u194[1].clone();
    if !{ let mut r195 = false;
    'g195: for x196 in rt::iter(&v_words)? {
    let v_word = x196;
    if rt::truthy(&self::_says(&[v_said.clone(), v_word.clone()])?) { r195 = true; break 'g195; }
    }
r195 } { continue; }
    break 'n192 v_text.clone();
    }
rt::g(n::G_FALLBACK_CUT_OUT) };
    v_close = rt::k(K + 106).clone();
    return Ok(rt::add(&rt::add(&v_lead, rt::k(K + 4 /*   */))?, &v_close)?);
}
static SIG__appliance_cutting_out: rt::Sig = rt::Sig { name: "_appliance_cutting_out", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _kettle_will_not_stop(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    return Ok(rt::g(n::G__KETTLE_WILL_NOT_STOP));
}
static SIG__kettle_will_not_stop: rt::Sig = rt::Sig { name: "_kettle_will_not_stop", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A colour a body has changed to is the body's question, not a wall's.
///
/// The mould row is the one place the shape "gone black" is a key word rather than a mould word,
/// because people say "the wall has gone black" and never the word mould. A bruise says the same
/// thing, so a line that names a body part or a bruise hands the line back unless it also says
/// mould or names something in the house (a wall, a window, a shower, a case).
pub fn _the_black_is_not_a_body(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o203 = rt::get(&{ let o205 = v_understood.clone(); if rt::truthy(&o205) { o205 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o203) { o203 } else { { let o200 = rt::get(&{ let o202 = v_understood.clone(); if rt::truthy(&o202) { o202 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o200) { o200 } else { { let o197 = rt::get(&{ let o199 = v_understood.clone(); if rt::truthy(&o199) { o199 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 105 /* norm_text */))?; if rt::truthy(&o197) { o197 } else { rt::k(K + 6 /*  */).clone() } } } } } }))?;
    if !{ let mut r206 = false;
    'g206: for x207 in rt::iter(&rt::g(n::G_MOULD_BODY))? {
    let v_word = x207;
    if rt::truthy(&self::_says(&[v_said.clone(), v_word.clone()])?) { r206 = true; break 'g206; }
    }
r206 } {
        return Ok(V::Bool(true));
    }
    if { let mut r208 = false;
    'g208: for x209 in rt::iter(&rt::g(n::G_MOULD_SAID))? {
    let v_word = x209;
    if rt::truthy(&self::_says(&[v_said.clone(), v_word.clone()])?) { r208 = true; break 'g208; }
    }
r208 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r210 = false;
    'g210: for x211 in rt::iter(&rt::g(n::G_MOULD_SURFACE))? {
    let v_word = x211;
    if rt::truthy(&self::_says(&[v_said.clone(), v_word.clone()])?) { r210 = true; break 'g210; }
    }
r210 }));
}
static SIG__the_black_is_not_a_body: rt::Sig = rt::Sig { name: "_the_black_is_not_a_body", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The bathroom cure where the steam is made, the room cure everywhere else.
pub fn _mould(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = { let o213 = rt::get(&v_understood, rt::k(K + 105 /* norm_text */))?; if rt::truthy(&o213) { o213 } else { { let o212 = rt::get(&v_understood, rt::k(K + 7 /* text */))?; if rt::truthy(&o212) { o212 } else { rt::k(K + 6 /*  */).clone() } } } };
    if ({ let mut r214 = false;
    'g214: for x215 in rt::iter(&rt::g(n::G_MOULD_DEVICE))? {
    let v_word = x215;
    if rt::truthy(&self::_says(&[v_said.clone(), v_word.clone()])?) { r214 = true; break 'g214; }
    }
r214 } && !{ let mut r216 = false;
    'g216: for x217 in rt::iter(&rt::g(n::G_MOULD_SURFACE))? {
    let v_word = x217;
    if rt::truthy(&self::_says(&[v_said.clone(), v_word.clone()])?) { r216 = true; break 'g216; }
    }
r216 } && !{ let mut r218 = false;
    'g218: for x219 in rt::iter(&rt::g(n::G_MOULD_SAID))? {
    let v_word = x219;
    if rt::truthy(&self::_says(&[v_said.clone(), v_word.clone()])?) { r218 = true; break 'g218; }
    }
r218 }) {
        return Ok(rt::k(K + 6 /*  */).clone());
    }
    if ({ let mut r220 = false;
    'g220: for x221 in rt::iter(&rt::g(n::G_MOULD_DEVICE))? {
    let v_word = x221;
    if rt::truthy(&self::_says(&[v_said.clone(), v_word.clone()])?) { r220 = true; break 'g220; }
    }
r220 } && !{ let mut r222 = false;
    'g222: for x223 in rt::iter(&rt::g(n::G_MOULD_SURFACE))? {
    let v_word = x223;
    if rt::truthy(&self::_says(&[v_said.clone(), v_word.clone()])?) { r222 = true; break 'g222; }
    }
r222 }) {
        return Ok(rt::g(n::G__MOULD_DEVICE_REPLY));
    }
    if (!{ let mut r224 = false;
    'g224: for x225 in rt::iter(&rt::g(n::G_MOULD_SAID))? {
    let v_word = x225;
    if rt::truthy(&self::_says(&[v_said.clone(), v_word.clone()])?) { r224 = true; break 'g224; }
    }
r224 } && !{ let mut r226 = false;
    'g226: for x227 in rt::iter(&rt::g(n::G_MOULD_SURFACE))? {
    let v_word = x227;
    if rt::truthy(&self::_says(&[v_said.clone(), v_word.clone()])?) { r226 = true; break 'g226; }
    }
r226 } && { let mut r228 = false;
    'g228: for x229 in rt::iter(&rt::g(n::G_MOULD_BODY))? {
    let v_word = x229;
    if rt::truthy(&self::_says(&[self::_recent_said(&[v_memory.clone()])?, v_word.clone()])?) { r228 = true; break 'g228; }
    }
r228 }) {
        return Ok(rt::k(K + 6 /*  */).clone());
    }
    if { let mut r230 = false;
    'g230: for x231 in rt::iter(&rt::g(n::G_MOULD_IN_THE_BATHROOM))? {
    let v_word = x231;
    if rt::truthy(&self::_says(&[v_said.clone(), v_word.clone()])?) { r230 = true; break 'g230; }
    }
r230 } {
        return Ok(rt::k(K + 107).clone());
    }
    return Ok(rt::g(n::G__MOULD_ROOM));
}
static SIG__mould: rt::Sig = rt::Sig { name: "_mould", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A pipe that has already frozen needs the thaw first; a cold snap needs the prevention.
pub fn _pipes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_thaw = V::Undef;
    let mut v_prevent = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o233 = rt::get(&v_understood, rt::k(K + 8 /* clean */))?; if rt::truthy(&o233) { o233 } else { rt::method(rt::k(K + 4 /*   */), "join", &[{ let o232 = rt::get(&v_understood, rt::k(K + 3 /* words */))?; if rt::truthy(&o232) { o232 } else { V::list(vec![]) } }], &[])? } }))?;
    v_thaw = rt::k(K + 108).clone();
    v_prevent = rt::k(K + 109).clone();
    if { let mut r234 = false;
    'g234: for x235 in rt::iter(rt::k(K + 110))? {
    let v_word = x235;
    if rt::contains(&v_text, &v_word)? { r234 = true; break 'g234; }
    }
r234 } {
        return Ok(rt::add(&rt::add(&v_thaw, rt::k(K + 4 /*   */))?, &v_prevent)?);
    }
    return Ok(rt::add(&rt::add(&v_prevent, rt::k(K + 4 /*   */))?, &v_thaw)?);
}
static SIG__pipes: rt::Sig = rt::Sig { name: "_pipes", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Where the consumer unit is, how to reset it, and how to turn the power off at it.
pub fn _consumer_unit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_where = V::Undef;
    let mut v_reset = V::Undef;
    let mut v_gone = V::Undef;
    let mut v_off = V::Undef;
    let mut v_wet = V::Undef;
    v_said = rt::str(&{ let o239 = rt::get(&{ let o241 = v_understood.clone(); if rt::truthy(&o241) { o241 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o239) { o239 } else { rt::method(rt::k(K + 4 /*   */), "join", &[{ let o236 = rt::get(&{ let o238 = v_understood.clone(); if rt::truthy(&o238) { o238 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* words */))?; if rt::truthy(&o236) { o236 } else { V::list(vec![]) } }], &[])? } });
    v_said = rt::lower(&v_said)?;
    v_where = rt::k(K + 111).clone();
    v_reset = rt::k(K + 112).clone();
    v_gone = rt::k(K + 113).clone();
    v_off = rt::k(K + 114).clone();
    v_wet = rt::k(K + 115).clone();
    if rt::truthy(&rt::method(&rt::g(n::G_UNIT_WHERE), "search", &[v_said.clone()], &[])?) {
        return Ok(v_where.clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_UNIT_WET), "search", &[v_said.clone()], &[])?) {
        return Ok(v_wet.clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_UNIT_RESET), "search", &[v_said.clone()], &[])?) {
        return Ok(v_reset.clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_UNIT_GONE), "search", &[v_said.clone()], &[])?) {
        return Ok(v_gone.clone());
    }
    return Ok(v_off.clone());
}
static SIG__consumer_unit: rt::Sig = rt::Sig { name: "_consumer_unit", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Where the stopcock is, how to shut the water off, and what to do when it will not stop.
pub fn _water_off(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_where = V::Undef;
    let mut v_how = V::Undef;
    let mut v_on = V::Undef;
    let mut v_fault = V::Undef;
    v_said = rt::str(&{ let o245 = rt::get(&{ let o247 = v_understood.clone(); if rt::truthy(&o247) { o247 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o245) { o245 } else { rt::method(rt::k(K + 4 /*   */), "join", &[{ let o242 = rt::get(&{ let o244 = v_understood.clone(); if rt::truthy(&o244) { o244 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* words */))?; if rt::truthy(&o242) { o242 } else { V::list(vec![]) } }], &[])? } });
    v_said = rt::lower(&v_said)?;
    v_where = rt::k(K + 116).clone();
    v_how = rt::k(K + 117).clone();
    v_on = rt::k(K + 118).clone();
    v_fault = rt::k(K + 119).clone();
    if (rt::truthy(&rt::method(&rt::g(n::G_SHUTOFF_ON), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_SHUTOFF_WHERE), "search", &[v_said.clone()], &[])?)) {
        return Ok(v_on.clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_SHUTOFF_FAULT), "search", &[v_said.clone()], &[])?) {
        return Ok(v_fault.clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_SHUTOFF_WHERE), "search", &[v_said.clone()], &[])?) {
        return Ok(v_where.clone());
    }
    return Ok(v_how.clone());
}
static SIG__water_off: rt::Sig = rt::Sig { name: "_water_off", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Every colour the line names, in the order it names them, without repeats.
pub fn _colours_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_word = V::Undef;
    v_found = V::list(vec![]);
    'l249: for x248 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 120 /* [a-z']+ */).clone(), rt::lower(&v_line)?], &[])?)? {
        v_word = x248;
        if (rt::contains(&rt::g(n::G_COLOUR_PARTNERS), &v_word)? && !rt::contains(&v_found, &v_word)?) {
            let _ = rt::method(&v_found, "append", &[v_word.clone()], &[])?;
        }
    }
    return Ok(v_found.clone());
}
static SIG__colours_in: rt::Sig = rt::Sig { name: "_colours_in", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// What to put a named colour with, or the rule when the line names none.
pub fn _colour_advice(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_colours = V::Undef;
    let mut v_first = V::Undef;
    let mut v_second = V::Undef;
    let mut v_both_neutral = V::Undef;
    let mut v_mixed = V::Undef;
    let mut v_name = V::Undef;
    v_line = { let o251 = rt::get(&v_understood, rt::k(K + 7 /* text */))?; if rt::truthy(&o251) { o251 } else { { let o250 = rt::get(&v_understood, rt::k(K + 8 /* clean */))?; if rt::truthy(&o250) { o250 } else { rt::k(K + 6 /*  */).clone() } } } };
    v_colours = self::_colours_in(&[v_line.clone()])?;
    if rt::ge(&V::int(rt::len(&v_colours)?), &V::Int(2))? {
        let p252_0 = rt::index(&v_colours, &V::Int(0))?;
        let p252_1 = rt::index(&v_colours, &V::Int(1))?;
        v_first = p252_0;
        v_second = p252_1;
        v_both_neutral = V::Bool((rt::contains(&rt::g(n::G_COLOUR_NEUTRAL), &v_first)? && rt::contains(&rt::g(n::G_COLOUR_NEUTRAL), &v_second)?));
        v_mixed = V::Bool(!rt::eq(&V::Bool(rt::contains(&rt::g(n::G_COLOUR_WARM), &v_first)?), &V::Bool(rt::contains(&rt::g(n::G_COLOUR_WARM), &v_second)?)));
        if (rt::truthy(&v_both_neutral) && rt::truthy(&v_mixed)) {
            return Ok({ let mut s253 = String::new(); rt::push_str(&mut s253, &rt::method(&v_first, "title", &[], &[])?); s253.push_str(" and "); rt::push_str(&mut s253, &v_second); s253.push_str(" work together, and that is the point: one is warm and one is cool, so the room has depth. Anchor them with a wood, a metal and texture - a rug, a throw - because two neutrals alone look unfinished, and put one deeper tone in the cushions."); V::from(s253) });
        }
        if rt::truthy(&v_both_neutral) {
            return Ok({ let mut s254 = String::new(); rt::push_str(&mut s254, &rt::method(&v_first, "title", &[], &[])?); s254.push_str(" and "); rt::push_str(&mut s254, &v_second); s254.push_str(" are both quiet, so nothing in the room is doing the work: add a third colour you actually like - green, mustard or rust - plus a wood and a texture, or it will look like a show home."); V::from(s254) });
        }
        return Ok({ let mut s255 = String::new(); s255.push_str("They go together if one stays big and the other stays small: let "); rt::push_str(&mut s255, &v_first); s255.push_str(" be the walls or the sofa, and keep "); rt::push_str(&mut s255, &v_second); s255.push_str(" to cushions, a rug or a picture. Two strong colours at the same size fight, and a cream or white between them settles it."); V::from(s255) });
    }
    if rt::truthy(&v_colours) {
        v_name = rt::index(&v_colours, &V::Int(0))?;
        return Ok({ let mut s256 = String::new(); rt::push_str(&mut s256, &rt::index(&rt::g(n::G_COLOUR_PARTNERS), &v_name)?); s256.push_str(" Sample it before you buy with a patch on the wall or a cushion taken home, because "); rt::push_str(&mut s256, &v_name); s256.push_str(" changes with the light, and keep the rest of the room quiet so the one colour has somewhere to sit."); V::from(s256) });
    }
    return Ok(rt::k(K + 121).clone());
}
static SIG__colour_advice: rt::Sig = rt::Sig { name: "_colour_advice", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The steps for a live leak, shorter when the roof is not over anybody's head.
pub fn _roof_leak(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    v_line = rt::lower(&{ let o258 = rt::get(&v_understood, rt::k(K + 8 /* clean */))?; if rt::truthy(&o258) { o258 } else { { let o257 = rt::get(&v_understood, rt::k(K + 7 /* text */))?; if rt::truthy(&o257) { o257 } else { rt::k(K + 6 /*  */).clone() } } } })?;
    if { let mut r259 = false;
    'g259: for x260 in rt::iter(&rt::g(n::G__OUTBUILDING))? {
    let v_word = x260;
    if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 5 /* \\b */), &v_word)?, rt::k(K + 5 /* \\b */))?, v_line.clone()], &[])?) { r259 = true; break 'g259; }
    }
r259 } {
        return Ok(rt::k(K + 122).clone());
    }
    return Ok(rt::k(K + 123).clone());
}
static SIG__roof_leak: rt::Sig = rt::Sig { name: "_roof_leak", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The live-leak row keeps a mark that is wet, and leaves a dried one to the ceiling patch.
pub fn _a_mark_that_is_live(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    v_line = rt::lower(&{ let o262 = rt::get(&v_understood, rt::k(K + 8 /* clean */))?; if rt::truthy(&o262) { o262 } else { { let o261 = rt::get(&v_understood, rt::k(K + 7 /* text */))?; if rt::truthy(&o261) { o261 } else { rt::k(K + 6 /*  */).clone() } } } })?;
    if !rt::truthy(&rt::b(B::re_search, &[rt::g(n::G_A_MARK_WORD), v_line.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::g(n::G_THE_WATER_IS_MOVING), v_line.clone()], &[])?)));
}
static SIG__a_mark_that_is_live: rt::Sig = rt::Sig { name: "_a_mark_that_is_live", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Weak water at a shower and weak water at a tap.
///
/// One entry answers both, because the cause is usually the same - scale at the outlet, then the
/// supply - but the outlet is not the same thing in the two lines. STYLE asks for the answer in
/// the first sentence, and a person whose shower has lost its force does not want a paragraph
/// about aerators: their head is the part that unscrews. A line naming a shower gets the head
/// first; everything else keeps the tap answer unchanged.
pub fn _pressure_weak(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_words = V::Undef;
    v_words = rt::b(B::set, &[{ let o263 = rt::get(&v_reading, rt::k(K + 3 /* words */))?; if rt::truthy(&o263) { o263 } else { rt::k(K + 95).clone() } }], &[])?;
    if rt::meets(&v_words, &rt::const_set(rt::k(K + 124), true))? {
        return Ok(rt::k(K + 125).clone());
    }
    return Ok(rt::k(K + 126).clone());
}
static SIG__pressure_weak: rt::Sig = rt::Sig { name: "_pressure_weak", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// Smoke out of one thing, with the cause that thing actually gives.
///
/// The opening and the close are the same for every appliance, because the danger is: a
/// smouldering element or a trapped wire is a fire waiting to happen. What sits between them
/// cannot be, because an oven smokes for a different reason than a laptop, and the reply used to
/// name the oven to people whose toaster, or whose phone, was the thing smoking. A cause sentence
/// about the wrong appliance is worse than none: it hides the thing to check.
pub fn _smoking_appliance(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_end = V::Undef;
    v_clean = { let o264 = rt::get(&v_reading, rt::k(K + 8 /* clean */))?; if rt::truthy(&o264) { o264 } else { rt::k(K + 6 /*  */).clone() } };
    v_lead = rt::k(K + 127).clone();
    v_end = rt::k(K + 128).clone();
    if rt::truthy(&rt::method(&rt::g(n::G__SMOKE_COMPUTER), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::add(&rt::add(&v_lead, rt::k(K + 129))?, &v_end)?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__SMOKE_MACHINE), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::add(&rt::add(&v_lead, rt::k(K + 130))?, &v_end)?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__SMOKE_HEATER), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::add(&rt::add(&v_lead, rt::k(K + 131))?, &v_end)?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__SMOKE_CRUMBS), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::add(&rt::add(&v_lead, rt::k(K + 132))?, &v_end)?);
    }
    return Ok(rt::add(&rt::add(&v_lead, rt::k(K + 133))?, &v_end)?);
}
static SIG__smoking_appliance: rt::Sig = rt::Sig { name: "_smoking_appliance", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// An alarm that goes off for something that is not a fire, blamed on the right cause.
///
/// Which way to move it depends on what sets it off: an alarm above the hob wants to go a couple
/// of metres along the ceiling, one outside a bathroom wants to go past the door, since steam
/// off a shower is what a smoke sensor cannot tell from smoke. One sentence naming both was
/// advice for a kitchen given to people standing in a bathroom.
pub fn _alarm_nuisance(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_cause = V::Undef;
    let mut v_quiet = V::Undef;
    v_clean = { let o265 = rt::get(&v_reading, rt::k(K + 8 /* clean */))?; if rt::truthy(&o265) { o265 } else { rt::k(K + 6 /*  */).clone() } };
    if (rt::truthy(&rt::method(&rt::g(n::G__ALARM_NO_CAUSE), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__ALARM_STEAM), "search", &[v_clean.clone()], &[])?)) {
        return Ok(rt::k(K + 134).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__ALARM_STEAM), "search", &[v_clean.clone()], &[])?) {
        v_cause = rt::k(K + 135).clone();
    } else {
        v_cause = rt::k(K + 136).clone();
    }
    v_quiet = if rt::truthy(&rt::method(&rt::g(n::G__ALARM_STEAM), "search", &[v_clean.clone()], &[])?) { rt::k(K + 137 /* nothing is running at all */).clone() } else { rt::k(K + 138 /* nothing is cooking */).clone() };
    return Ok(rt::add(&rt::add(&rt::add(&v_cause, rt::k(K + 139))?, &v_quiet)?, rt::k(K + 140))?);
}
static SIG__alarm_nuisance: rt::Sig = rt::Sig { name: "_alarm_nuisance", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// False for "my mum wont stop ringing me", true for "the ring takes ages to heat".
pub fn _a_person_not_a_hob(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o266 = rt::get(&{ let o268 = v_understood.clone(); if rt::truthy(&o268) { o268 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o266) { o266 } else { rt::k(K + 6 /*  */).clone() } }))?)?], &[])?;
    return Ok(V::Bool(!(rt::truthy(&rt::method(&rt::g(n::G__HOB_PERSON), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__HOB_THE_PHONE), "search", &[v_clean.clone()], &[])?))));
}
static SIG__a_person_not_a_hob: rt::Sig = rt::Sig { name: "_a_person_not_a_hob", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A hob that is slow, or a ring that has stopped, answered for the hob the person has.
///
/// Which check comes first is not the same on gas, induction and a ceramic top: a gas ring that
/// will not light is a wet cap or a blocked jet, an induction ring that will not heat is usually
/// the pan rather than the hob, and a ceramic ring that heats slowly is the element on its way
/// out. One answer naming all three hides the one thing to check, so the sentence that opens
/// says the thing to do first for the hob that was actually mentioned.
pub fn _hob_heat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_clean = V::Undef;
    v_clean = { let o269 = rt::get(&v_reading, rt::k(K + 8 /* clean */))?; if rt::truthy(&o269) { o269 } else { rt::k(K + 6 /*  */).clone() } };
    if rt::truthy(&rt::method(&rt::g(n::G__HOB_INDUCTION), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 141).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__HOB_GAS), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 142).clone());
    }
    return Ok(rt::k(K + 143).clone());
}
static SIG__hob_heat: rt::Sig = rt::Sig { name: "_hob_heat", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// An iron that spits, drips, leaves marks or will not heat, told apart by what it does.
///
/// Water coming out is the iron too cool for steam, or filled past the line: below the steam
/// setting the water is pumped at a soleplate that cannot turn it to steam and it comes out as
/// droplets. Brown or white marks are scale, which is a cleaning job on the same appliance. A
/// soleplate that never gets hot is a different fault with a different first check, so the
/// opening sentence says which one the line is about.
pub fn _iron_fault(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_clean = V::Undef;
    v_clean = { let o270 = rt::get(&v_reading, rt::k(K + 8 /* clean */))?; if rt::truthy(&o270) { o270 } else { rt::k(K + 6 /*  */).clone() } };
    if rt::truthy(&rt::method(&rt::g(n::G__IRON_SCALE), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 144).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__IRON_COLD), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 145).clone());
    }
    return Ok(rt::k(K + 146).clone());
}
static SIG__iron_fault: rt::Sig = rt::Sig { name: "_iron_fault", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// A microwave, a kettle or a toaster that will not heat, each with its own first check.
///
/// They fail the same way and have different cheap fixes, so the appliance the line names
/// picks the sentence. A microwave that lights up and runs but leaves the food cold is the
/// magnetron or its high-voltage fuse, which is not a job for anyone without the meter and the
/// knowledge, because the capacitor holds a charge after it is unplugged. A kettle that will
/// not heat is usually the base contacts or the plug fuse, and a new kettle is cheaper than a
/// repair. A toaster that will not heat is a broken element or a timer.
pub fn _small_appliance_not_heating(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o271 = rt::get(&{ let o273 = v_reading.clone(); if rt::truthy(&o273) { o273 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o271) { o271 } else { rt::k(K + 6 /*  */).clone() } }))?;
    if { let mut r274 = false;
    'g274: for x275 in rt::iter(rt::k(K + 147))? {
    let v_word = x275;
    if rt::truthy(&self::_says(&[v_said.clone(), v_word.clone()])?) { r274 = true; break 'g274; }
    }
r274 } {
        return Ok(rt::k(K + 148).clone());
    }
    if { let mut r276 = false;
    'g276: for x277 in rt::iter(rt::k(K + 149))? {
    let v_word = x277;
    if rt::truthy(&self::_says(&[v_said.clone(), v_word.clone()])?) { r276 = true; break 'g276; }
    }
r276 } {
        return Ok(rt::k(K + 150).clone());
    }
    return Ok(rt::k(K + 151).clone());
}
static SIG__small_appliance_not_heating: rt::Sig = rt::Sig { name: "_small_appliance_not_heating", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// A dryer that will not heat, said as cold air or as clothes that take three goes.
///
/// Both are one fault (the air cannot get through, or the heat is not being asked for), but the
/// first thing to check is not the same for both: a slow dryer is nearly always the airflow, and
/// a cold one is often the dial on a cool-down phase before it is any part at all. STYLE asks for
/// the answer in the first sentence, so the sentence that opens says the thing to do first for
/// the line that was actually sent.
pub fn _dryer_heat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_slow = V::Undef;
    v_words = rt::b(B::set, &[{ let o278 = rt::get(&v_reading, rt::k(K + 3 /* words */))?; if rt::truthy(&o278) { o278 } else { rt::k(K + 95).clone() } }], &[])?;
    v_slow = rt::const_set(rt::k(K + 152), true);
    if rt::meets(&v_words, &v_slow)? {
        return Ok(rt::k(K + 153).clone());
    }
    return Ok(rt::k(K + 154).clone());
}
static SIG__dryer_heat: rt::Sig = rt::Sig { name: "_dryer_heat", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// The do-it-yourself answer, unless the turn before named a job with an answer of its own.
///
/// The line being answered is the question ("can i fix it myself", "can i replace a tap washer
/// myself"), so the job it names is this entry's business - otherwise the entry would answer
/// every "myself" in the language, which the avoid list stops on the line itself. What it must
/// not do is take a turn that is following on from one of those: "can i bleed it myself" after a
/// cold radiator, "can i do it myself" after a diet. The words are looked for in the earlier
/// turns only, so a line that names its own job is still answered here.
pub fn _diy(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_line = V::Undef;
    v_turns = rt::get(&{ let o280 = v_memory.clone(); if rt::truthy(&o280) { o280 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 49 /* turns */))?;
    if rt::isa(&v_turns, &[B::list]) {
        'l282: for x281 in rt::iter(&rt::slice(&v_turns, &V::Int(-2), &V::None, &V::None)?)? {
            v_turn = x281;
            v_said = rt::lower(&rt::str(&if rt::isa(&v_turn, &[B::dict]) { rt::get(&{ let o284 = v_turn.clone(); if rt::truthy(&o284) { o284 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 50 /* user */))? } else { rt::k(K + 6 /*  */).clone() }))?;
            v_line = rt::add(&rt::add(rt::k(K + 4 /*   */), &rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&v_said)?], &[])?)?, rt::k(K + 4 /*   */))?;
            if { let mut r285 = false;
            'g285: for x286 in rt::iter(&rt::g(n::G__DIY_EARLIER))? {
            let v_word = x286;
            if rt::contains(&v_line, &v_word)? { r285 = true; break 'g285; }
            }
r285 } {
                return Ok(V::None);
            }
        }
    }
    return Ok(rt::g(n::G__DIY_ANSWER));
}
static SIG__diy: rt::Sig = rt::Sig { name: "_diy", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// The longest name the line holds, so a short alias cannot stand in front of the thing.
///
/// The tables keep short aliases beside the full names - "dryer" for a tumble dryer, "washer"
/// for a washing machine - and the first match in table order reads the alias inside a longer
/// name: "how long does a hair dryer last" answered about a tumble dryer, because bare "dryer"
/// comes first and matches inside "hair dryer". Longest wins, and a tie keeps table order.
pub fn _longest_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_table = a[1].clone();
    let mut v_best = V::Undef;
    let mut v_name = V::Undef;
    let mut v_word = V::Undef;
    let mut v_called = V::Undef;
    v_best = rt::k(K + 6 /*  */).clone();
    v_name = V::None;
    'l288: for x287 in rt::iter(&v_table)? {
        let w289 = x287;
        let u289 = rt::unpack(&w289, 2)?;
        v_word = u289[0].clone();
        v_called = u289[1].clone();
        if (rt::gt(&V::int(rt::len(&v_word)?), &V::int(rt::len(&v_best)?))? && rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 5 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 39 /* s?\\b */))?, v_said.clone()], &[])?)) {
            let p290_0 = v_word.clone();
            let p290_1 = v_called.clone();
            v_best = p290_0;
            v_name = p290_1;
        }
    }
    return Ok(v_name.clone());
}
static SIG__longest_named: rt::Sig = rt::Sig { name: "_longest_named", params: &["said", "table"], positional: 2, vararg: false, kwarg: false };

/// True when one of `names` follows "in the"/"out of the"/"from the": the fridge as a place.
///
/// "how long does spinach last in the fridge" asks about spinach that is in the fridge, not
/// about the fridge lasting, and the same shape covers every food nobody listed: "in the oven",
/// "in the freezer", "in the cupboard". A line that asks how long the machine lasts ("how long
/// does the fridge last") has no such phrase in it and is answered as before.
pub fn _named_as_a_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_names = a[1].clone();
    let mut v_match = V::Undef;
    let mut v_after = V::Undef;
    let mut v_name = V::Undef;
    'l292: for x291 in rt::iter(&rt::b(B::re_finditer, &[rt::k(K + 155).clone(), v_said.clone()], &[])?)? {
        v_match = x291;
        v_after = rt::method(&v_match, "group", &[V::Int(1)], &[])?;
        'l294: for x293 in rt::iter(&v_names)? {
            v_name = x293;
            if (rt::eq(&v_after, &v_name) || rt::truthy(&rt::method(&v_after, "startswith", &[rt::add(&v_name, rt::k(K + 4 /*   */))?], &[])?) || rt::truthy(&rt::method(&v_name, "startswith", &[rt::add(&v_after, rt::k(K + 4 /*   */))?], &[])?)) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__named_as_a_place: rt::Sig = rt::Sig { name: "_named_as_a_place", params: &["said", "names"], positional: 2, vararg: false, kwarg: false };

/// The machine whose turn-round time this line asks for, or "" - the food in it is not it.
///
/// The longest name wins, so "how long does a hair dryer take" is not read as the alias "dryer"
/// inside it and given the tumble dryer's hour or two.
pub fn _how_long_a_machine_takes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_best = V::Undef;
    let mut v_found = V::Undef;
    let mut v_word = V::Undef;
    let mut v_called = V::Undef;
    let mut v_match = V::Undef;
    let mut v_words = V::Undef;
    let mut v_ahead = V::Undef;
    let p295_0 = rt::k(K + 6 /*  */).clone();
    let p295_1 = rt::k(K + 6 /*  */).clone();
    v_best = p295_0;
    v_found = p295_1;
    'l297: for x296 in rt::iter(&rt::add(&rt::g(n::G_WHITE_GOODS), &rt::g(n::G_SMALL_APPLIANCES))?)? {
        let w298 = x296;
        let u298 = rt::unpack(&w298, 2)?;
        v_word = u298[0].clone();
        v_called = u298[1].clone();
        if rt::le(&V::int(rt::len(&v_word)?), &V::int(rt::len(&v_best)?))? {
            continue 'l297;
        }
        'l300: for x299 in rt::iter(&rt::b(B::re_finditer, &[rt::add(&rt::add(rt::k(K + 5 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 5 /* \\b */))?, v_said.clone()], &[])?)? {
            v_match = x299;
            v_words = rt::b(B::re_findall, &[rt::k(K + 156 /* [a-z]+ */).clone(), rt::slice(&v_said, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?], &[])?;
            v_ahead = rt::b(B::re_findall, &[rt::k(K + 156 /* [a-z]+ */).clone(), rt::slice(&v_said, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?], &[])?;
            if ((rt::truthy(&v_words) || rt::truthy(&v_ahead)) && (rt::contains(&rt::add(&v_words, &v_ahead)?, rt::k(K + 157 /* take */))? || rt::contains(&rt::add(&v_words, &v_ahead)?, rt::k(K + 158 /* takes */))?) && { let mut r301 = true;
            'g301: for x302 in rt::iter(&rt::add(&v_words, &v_ahead)?)? {
            let v_w = x302;
            if !rt::contains(&rt::g(n::G__TAKE_WORDS), &v_w)? { r301 = false; break 'g301; }
            }
r301 }) {
                let p303_0 = v_word.clone();
                let p303_1 = v_called.clone();
                v_best = p303_0;
                v_found = p303_1;
                break 'l300;
            }
        }
    }
    return Ok(if rt::contains(&rt::g(n::G_MACHINE_TAKES), &v_found)? { v_found.clone() } else { rt::k(K + 6 /*  */).clone() });
}
static SIG__how_long_a_machine_takes: rt::Sig = rt::Sig { name: "_how_long_a_machine_takes", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The fault answer for a machine that had to do the job twice, or left it undone.
pub fn _the_job_needed_twice(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_said = a[2].clone();
    let mut v_machine = V::Undef;
    if !{ let mut r304 = false;
    'g304: for x305 in rt::iter(&rt::g(n::G_A_JOB_LEFT_UNDONE))? {
    let v_phrase = x305;
    if rt::contains(&v_said, &v_phrase)? { r304 = true; break 'g304; }
    }
r304 } {
        return Ok(rt::k(K + 6 /*  */).clone());
    }
    v_machine = self::_longest_named(&[v_said.clone(), rt::add(&rt::g(n::G_WHITE_GOODS), &rt::g(n::G_SMALL_APPLIANCES))?])?;
    if rt::eq_str(&v_machine, "tumble dryer") {
        return Ok(self::_dryer_heat(&[v_memory.clone(), v_reading.clone()])?);
    }
    return Ok(rt::k(K + 6 /*  */).clone());
}
static SIG__the_job_needed_twice: rt::Sig = rt::Sig { name: "_the_job_needed_twice", params: &["memory", "reading", "said"], positional: 3, vararg: false, kwarg: false };

pub fn _machine_takes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_reading = V::Undef;
    let mut v_said = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_takes = V::Undef;
    let mut v_tip = V::Undef;
    let mut v_article = V::Undef;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_said = rt::lower(&rt::str(&{ let o308 = rt::get(&v_reading, rt::k(K + 8 /* clean */))?; if rt::truthy(&o308) { o308 } else { { let o307 = rt::get(&v_reading, rt::k(K + 160 /* plain */))?; if rt::truthy(&o307) { o307 } else { rt::k(K + 6 /*  */).clone() } } } }))?;
    v_thing = self::_how_long_a_machine_takes(&[v_said.clone()])?;
    if !rt::truthy(&v_thing) {
        return Ok(self::_the_job_needed_twice(&[v_memory.clone(), v_reading.clone(), v_said.clone()])?);
    }
    let w309 = rt::index(&rt::g(n::G_MACHINE_TAKES), &v_thing)?;
    let u309 = rt::unpack(&w309, 2)?;
    v_takes = u309[0].clone();
    v_tip = u309[1].clone();
    v_article = if rt::contains(rt::k(K + 40 /* aeiou */), &rt::index(&v_thing, &V::Int(0))?)? { rt::k(K + 161 /* An */).clone() } else { rt::k(K + 162 /* A */).clone() };
    return Ok(rt::rem(rt::k(K + 163 /* %s %s takes %s. %s. */), &V::tuple(vec![v_article.clone(), v_thing.clone(), v_takes.clone(), rt::add(&rt::method(&rt::index(&v_tip, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_tip, &V::Int(1), &V::None, &V::None)?)?]))?);
}
static SIG__machine_takes: rt::Sig = rt::Sig { name: "_machine_takes", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The years the named machine is good for, and the habit that decides which end of them.
pub fn _appliance_life(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_reading = V::Undef;
    let mut v_said = V::Undef;
    let mut v_names = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_years = V::Undef;
    let mut v_habit = V::Undef;
    let mut v_article = V::Undef;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_said = rt::lower(&rt::str(&{ let o312 = rt::get(&v_reading, rt::k(K + 8 /* clean */))?; if rt::truthy(&o312) { o312 } else { { let o311 = rt::get(&v_reading, rt::k(K + 160 /* plain */))?; if rt::truthy(&o311) { o311 } else { rt::k(K + 6 /*  */).clone() } } } }))?;
    v_names = V::tuple({ let mut l313: Vec<V> = Vec::new();
    for x314 in rt::iter(&rt::add(&rt::g(n::G_WHITE_GOODS), &rt::g(n::G_SMALL_APPLIANCES))?)? {
    let u315 = rt::unpack(&x314, 2)?;
    let v_word = u315[0].clone();
    let v__called = u315[1].clone();
    l313.push(v_word.clone());
    }
l313 });
    if rt::truthy(&self::_named_as_a_place(&[v_said.clone(), rt::add(&v_names, rt::k(K + 164))?])?) {
        return Ok(rt::k(K + 6 /*  */).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__FIRST_PERSON), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__A_LIFE), "search", &[v_said.clone()], &[])?) && !rt::truthy(&self::_spans_plural(&[v_said.clone(), rt::k(K + 86).clone()])?)) {
        return Ok(rt::k(K + 6 /*  */).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__HOLDS), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__HOLDS_A_THING), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__A_LIFE), "search", &[v_said.clone()], &[])?)) {
        return Ok(rt::k(K + 6 /*  */).clone());
    }
    if rt::truthy(&self::_longest_row(&[v_said.clone(), rt::g(n::G_LIFESPAN)])?) {
        return Ok(self::_lifespan(&[v_memory.clone(), v_understood.clone()])?);
    }
    v_thing = self::_longest_named(&[v_said.clone(), rt::add(&rt::add(&rt::g(n::G_WHITE_GOODS), &rt::g(n::G_SMALL_APPLIANCES))?, rt::k(K + 165))?])?;
    if (!rt::truthy(&v_thing) || !rt::contains(&rt::g(n::G_APPLIANCE_LIFE), &v_thing)?) {
        return Ok(rt::k(K + 6 /*  */).clone());
    }
    let w316 = rt::index(&rt::g(n::G_APPLIANCE_LIFE), &v_thing)?;
    let u316 = rt::unpack(&w316, 2)?;
    v_years = u316[0].clone();
    v_habit = u316[1].clone();
    v_article = if rt::contains(rt::k(K + 40 /* aeiou */), &rt::index(&v_thing, &V::Int(0))?)? { rt::k(K + 161 /* An */).clone() } else { rt::k(K + 162 /* A */).clone() };
    return Ok(rt::rem(rt::k(K + 166), &V::tuple(vec![v_article.clone(), v_thing.clone(), v_years.clone(), v_habit.clone()]))?);
}
static SIG__appliance_life: rt::Sig = rt::Sig { name: "_appliance_life", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Whether the line has a word in it that a cupboard can be the answer to.
pub fn _names_a_cupboard(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    v_said = rt::lower(&rt::str(&{ let o317 = v_said.clone(); if rt::truthy(&o317) { o317 } else { rt::k(K + 6 /*  */).clone() } }))?;
    return Ok(V::Bool({ let mut r318 = false;
    'g318: for x319 in rt::iter(&rt::g(n::G__CUPBOARD_WORDS))? {
    let v_word = x319;
    if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 5 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 5 /* \\b */))?, v_said.clone()], &[])?) { r318 = true; break 'g318; }
    }
r318 }));
}
static SIG__names_a_cupboard: rt::Sig = rt::Sig { name: "_names_a_cupboard", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The part behind the fitting the line names, or None when that job is another entry's.
pub fn _fitting_repair(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_name = V::Undef;
    let mut v_named = V::Undef;
    let mut v_text = V::Undef;
    v_said = rt::lower(&rt::join(rt::k(K + 4 /*   */), { let mut l320: Vec<V> = Vec::new();
    for x321 in rt::iter(&V::tuple(vec![rt::get(&{ let o323 = v_understood.clone(); if rt::truthy(&o323) { o323 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?, rt::get(&{ let o325 = v_understood.clone(); if rt::truthy(&o325) { o325 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?, rt::method(rt::k(K + 4 /*   */), "join", &[{ let o326 = rt::get(&{ let o328 = v_understood.clone(); if rt::truthy(&o328) { o328 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* words */))?; if rt::truthy(&o326) { o326 } else { rt::k(K + 95).clone() } }], &[])?]))? {
    let v_part = x321;
    l320.push(rt::str(&v_part));
    }
l320 })?)?;
    v_kind = V::None;
    'l330: for x329 in rt::iter(&rt::g(n::G__FITTING_ORDER))? {
        v_name = x329;
        if { let mut r331 = false;
        'g331: for x332 in rt::iter(&rt::index(&rt::g(n::G__FITTING_WORDS), &v_name)?)? {
        let v_word = x332;
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 5 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 5 /* \\b */))?, v_said.clone()], &[])?) { r331 = true; break 'g331; }
        }
r331 } {
            v_kind = v_name.clone();
            break 'l330;
        }
    }
    if rt::is_none(&v_kind) {
        v_named = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 156 /* [a-z]+ */).clone(), rt::lower(&rt::str(&{ let o333 = rt::get(&{ let o335 = v_understood.clone(); if rt::truthy(&o335) { o335 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 167 /* subject */))?; if rt::truthy(&o333) { o333 } else { rt::k(K + 6 /*  */).clone() } }))?], &[])?], &[])?;
        'l337: for x336 in rt::iter(&rt::g(n::G__FITTING_ORDER))? {
            v_name = x336;
            if rt::meets(&v_named, &rt::b(B::set, &[rt::index(&rt::g(n::G__FITTING_WORDS), &v_name)?], &[])?)? {
                v_kind = v_name.clone();
                break 'l337;
            }
        }
    }
    if rt::is_none(&v_kind) {
        if { let mut r338 = false;
        'g338: for x339 in rt::iter(&rt::g(n::G__STAY_SHUT))? {
        let v_phrase = x339;
        if rt::contains(&v_said, &v_phrase)? { r338 = true; break 'g338; }
        }
r338 } {
            v_kind = rt::k(K + 168 /* catch */).clone();
        } else {
            if { let mut r340 = false;
            'g340: for x341 in rt::iter(&rt::g(n::G__CROOKED))? {
            let v_phrase = x341;
            if rt::contains(&v_said, &v_phrase)? { r340 = true; break 'g340; }
            }
r340 } {
                v_kind = rt::k(K + 169 /* crooked */).clone();
            } else {
                if rt::truthy(&self::_names_a_cupboard(&[v_said.clone()])?) {
                    v_kind = rt::k(K + 170 /* cupboard */).clone();
                } else {
                    return Ok(V::None);
                }
            }
        }
    }
    if rt::truthy(&rt::method(&rt::g(n::G_TRADE_ASKS), "search", &[v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    if (rt::eq_str(&v_kind, "oven") && !{ let mut r342 = false;
    'g342: for x343 in rt::iter(&rt::g(n::G__OVEN_PART))? {
    let v_word = x343;
    if rt::contains(&v_said, &v_word)? { r342 = true; break 'g342; }
    }
r342 }) {
        return Ok(V::None);
    }
    if { let mut r344 = false;
    'g344: for x345 in rt::iter(&rt::method(&rt::g(n::G_FITTING_STANDDOWN), "get", &[v_kind.clone(), rt::k(K + 95).clone()], &[])?)? {
    let v_word = x345;
    if rt::contains(&v_said, &v_word)? { r344 = true; break 'g344; }
    }
r344 } {
        return Ok(V::None);
    }
    if { let mut r346 = false;
    'g346: for x347 in rt::iter(&rt::g(n::G_FITTING_SHARED_STANDDOWN))? {
    let v_phrase = x347;
    if rt::contains(&v_said, &v_phrase)? { r346 = true; break 'g346; }
    }
r346 } {
        return Ok(V::None);
    }
    v_text = rt::index(&rt::g(n::G_FITTING_TEXT), &v_kind)?;
    if rt::eq_str(&v_kind, "cupboard") {
        v_text = rt::add(&rt::add(&v_text, rt::k(K + 4 /*   */))?, &rt::g(n::G_SCREW_HOLE))?;
    }
    return Ok(v_text.clone());
}
static SIG__fitting_repair: rt::Sig = rt::Sig { name: "_fitting_repair", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _bath_length(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = rt::str(&{ let o351 = rt::get(&{ let o353 = v_understood.clone(); if rt::truthy(&o353) { o353 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 105 /* norm_text */))?; if rt::truthy(&o351) { o351 } else { { let o348 = rt::get(&{ let o350 = v_understood.clone(); if rt::truthy(&o350) { o350 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o348) { o348 } else { rt::k(K + 6 /*  */).clone() } } } });
    if { let mut r354 = false;
    'g354: for x355 in rt::iter(&rt::g(n::G__BATH_EVERYDAY))? {
    let v_word = x355;
    if rt::contains(&v_text, &v_word)? { r354 = true; break 'g354; }
    }
r354 } {
        return Ok(rt::k(K + 172).clone());
    }
    if (rt::contains(&v_text, rt::k(K + 173 /* shower */))? && !rt::contains(&v_text, rt::k(K + 174 /* bath */))?) {
        return Ok(rt::k(K + 175).clone());
    }
    return Ok(rt::k(K + 176).clone());
}
static SIG__bath_length: rt::Sig = rt::Sig { name: "_bath_length", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The same answer, with the price first when the line is asking what it costs.
pub fn _broken_window(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_asked_price = V::Undef;
    v_clean = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&{ let o356 = rt::get(&v_understood, rt::k(K + 8 /* clean */))?; if rt::truthy(&o356) { o356 } else { rt::k(K + 6 /*  */).clone() } })?)?], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G_TRADE_ASKS), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    v_asked_price = V::Bool((rt::truthy(&rt::method(&rt::g(n::G__WINDOW_COST_RE), "search", &[v_clean.clone()], &[])?) || { let mut r359 = false;
    'g359: for x360 in rt::iter(&rt::g(n::G__WINDOW_ASKS))? {
    let v_phrase = x360;
    if rt::contains(&v_clean, &v_phrase)? { r359 = true; break 'g359; }
    }
r359 }));
    return Ok(if rt::truthy(&v_asked_price) { rt::add(&rt::g(n::G__WINDOW_COST), &rt::g(n::G__WINDOW_SAFE))? } else { rt::g(n::G__WINDOW_SAFE) });
}
static SIG__broken_window: rt::Sig = rt::Sig { name: "_broken_window", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The trade for a "who do i call about X" line, or "" when the line does not ask that.
pub fn the_trade_to_call(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understanding = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_earlier = V::Undef;
    let mut v_topics = V::Undef;
    let mut v_last_turn = V::Undef;
    let mut v_leans_on = V::Undef;
    let mut v_leans_on_line = V::Undef;
    let mut v_prior = V::Undef;
    v_line = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o364 = rt::get(&{ let o366 = v_understanding.clone(); if rt::truthy(&o366) { o366 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o364) { o364 } else { { let o361 = rt::get(&{ let o363 = v_understanding.clone(); if rt::truthy(&o363) { o363 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o361) { o361 } else { rt::k(K + 6 /*  */).clone() } } } }))?)?], &[])?;
    if !rt::truthy(&rt::method(&rt::g(n::G_TRADE_ASKS), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::k(K + 6 /*  */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_NOT_A_TRADE), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::k(K + 6 /*  */).clone());
    }
    v_reply = self::_trade_for(&[v_line.clone()])?;
    if rt::truthy(&v_reply) {
        return Ok(v_reply.clone());
    }
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&{ let o368 = v_memory.clone(); if rt::truthy(&o368) { o368 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 49 /* turns */))? } else { V::None };
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(rt::k(K + 6 /*  */).clone());
    }
    v_earlier = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o369 = rt::get(&{ let o371 = rt::index(&v_turns, &V::Int(-1))?; if rt::truthy(&o371) { o371 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 50 /* user */))?; if rt::truthy(&o369) { o369 } else { rt::k(K + 6 /*  */).clone() } }))?)?], &[])?;
    if (rt::truthy(&v_earlier) && !rt::truthy(&rt::method(&rt::g(n::G_NOT_A_TRADE), "search", &[v_earlier.clone()], &[])?)) {
        v_reply = self::_trade_for(&[v_earlier.clone()])?;
        if rt::truthy(&v_reply) {
            return Ok(v_reply.clone());
        }
    }
    v_topics = if rt::isa(&v_memory, &[B::dict]) { rt::get(&{ let o373 = v_memory.clone(); if rt::truthy(&o373) { o373 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 177 /* topics */))? } else { V::None };
    v_last_turn = rt::sub(&V::int(rt::len(&v_turns)?), &V::Int(1))?;
    if (rt::isa(&v_topics, &[B::list]) && { let mut r374 = false;
    'g374: for x375 in rt::iter(&v_topics)? {
    let v_one = x375;
    if (rt::isa(&v_one, &[B::dict]) && rt::eq(&rt::get(&v_one, rt::k(K + 178 /* turn */))?, &v_last_turn)) { r374 = true; break 'g374; }
    }
r374 }) {
        return Ok(rt::k(K + 6 /*  */).clone());
    }
    v_leans_on = if rt::isa(&v_understanding, &[B::dict]) { rt::get(&{ let o377 = v_understanding.clone(); if rt::truthy(&o377) { o377 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 179 /* leans_on */))? } else { V::None };
    if (rt::isa(&v_leans_on, &[B::dict]) && rt::truthy(&rt::get(&v_leans_on, rt::k(K + 7 /* text */))?)) {
        v_leans_on_line = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&rt::index(&v_leans_on, rt::k(K + 7 /* text */))?))?)?], &[])?;
        if (rt::truthy(&v_leans_on_line) && !rt::truthy(&rt::method(&rt::g(n::G_NOT_A_TRADE), "search", &[v_leans_on_line.clone()], &[])?)) {
            v_reply = self::_trade_for(&[v_leans_on_line.clone()])?;
            if rt::truthy(&v_reply) {
                return Ok(v_reply.clone());
            }
        }
    }
    if rt::ge(&V::int(rt::len(&v_turns)?), &V::Int(2))? {
        v_prior = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o378 = rt::get(&{ let o380 = rt::index(&v_turns, &V::Int(-2))?; if rt::truthy(&o380) { o380 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 50 /* user */))?; if rt::truthy(&o378) { o378 } else { rt::k(K + 6 /*  */).clone() } }))?)?], &[])?;
        if (rt::truthy(&v_prior) && !rt::truthy(&rt::method(&rt::g(n::G_NOT_A_TRADE), "search", &[v_prior.clone()], &[])?)) {
            return Ok(self::_trade_for(&[v_prior.clone()])?);
        }
    }
    return Ok(rt::k(K + 6 /*  */).clone());
}
static SIG_the_trade_to_call: rt::Sig = rt::Sig { name: "the_trade_to_call", params: &["memory", "understanding"], positional: 2, vararg: false, kwarg: false };

/// The reply of the first trade row whose words are in the line, or "".
pub fn _trade_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_names = V::Undef;
    let mut v_reply = V::Undef;
    'l382: for x381 in rt::iter(&rt::g(n::G_TRADES))? {
        let w383 = x381;
        let u383 = rt::unpack(&w383, 2)?;
        v_names = u383[0].clone();
        v_reply = u383[1].clone();
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 180 /* \\b(?: */), &rt::join(rt::k(K + 181 /* | */), { let mut l384: Vec<V> = Vec::new();
        for x385 in rt::iter(&v_names)? {
        let v_name = x385;
        l384.push(rt::b(B::re_escape, &[v_name.clone()], &[])?);
        }
l384 })?)?, rt::k(K + 182 /* )\\b */))?, v_line.clone()], &[])?) {
            return Ok(v_reply.clone());
        }
    }
    return Ok(rt::k(K + 6 /*  */).clone());
}
static SIG__trade_for: rt::Sig = rt::Sig { name: "_trade_for", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The callout row answers a visit: "is it worth getting a heat pump" is a purchase.
///
/// `boiler-callout` keys "worth getting" because "is it worth getting someone out" is its
/// question, and the bare phrase also matched "is it worth getting a heat pump" and "is a heat
/// pump worth getting". Both were told to check the pressure gauge and ring a Gas Safe engineer,
/// over the card that says whether a heat pump is worth it at all. A heat pump is electric and a
/// heat pump drier is a drier, so there is no list of appliances that would fix this: the buying
/// is the shape, and the line answers the callout row only when it names a visitor or a fault.
pub fn _a_visit_not_a_purchase(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_bits = V::Undef;
    let mut v_text = V::Undef;
    v_bits = V::list({ let mut l386: Vec<V> = Vec::new();
    for x387 in rt::iter(rt::k(K + 183))? {
    let v_key = x387;
    l386.push(rt::str(&{ let o388 = rt::get(&{ let o390 = v_understood.clone(); if rt::truthy(&o390) { o390 } else { V::dict(rt::Dict::default()) } }, &v_key)?; if rt::truthy(&o388) { o388 } else { rt::k(K + 6 /*  */).clone() } }));
    }
l386 });
    v_text = rt::lower(&rt::method(rt::k(K + 4 /*   */), "join", &[v_bits.clone()], &[])?)?;
    if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 184 /* \\bworth\\b */).clone(), v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_THE_THING_IN_HAND), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_VISITOR), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_FAULT_TO_CALL_SOMEONE_ABOUT), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_WORK_DONE_TO_THE_THING), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!(rt::truthy(&rt::method(&rt::g(n::G_A_THING_TO_BUY), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_THING_TO_BUY_NAMED_FIRST), "search", &[v_text.clone()], &[])?))));
}
static SIG__a_visit_not_a_purchase: rt::Sig = rt::Sig { name: "_a_visit_not_a_purchase", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A boiler named as the thing that is fine is not a reason to drop the radiator's answer.
///
/// #6487 put the bare word "boiler" in this row's `avoid`, which held the bleed card out of every
/// line that mentioned the boiler at all. People mention it to rule it out - "my radiator is cold
/// at the top, the boiler pressure is fine" - and those lines lost the answer they need and were
/// told to top the pressure up through the filling loop, or got the cold-and-flu card. A boiler
/// named with something wrong with it is still the boiler's answer, so the row stands down only
/// then.
pub fn _the_boiler_is_not_the_fault(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_bits = V::Undef;
    let mut v_words = V::Undef;
    let mut v_text = V::Undef;
    v_bits = V::list({ let mut l391: Vec<V> = Vec::new();
    for x392 in rt::iter(rt::k(K + 183))? {
    let v_key = x392;
    l391.push(rt::str(&{ let o393 = rt::get(&{ let o395 = v_understood.clone(); if rt::truthy(&o395) { o395 } else { V::dict(rt::Dict::default()) } }, &v_key)?; if rt::truthy(&o393) { o393 } else { rt::k(K + 6 /*  */).clone() } }));
    }
l391 });
    v_words = { let o396 = rt::get(&{ let o398 = v_understood.clone(); if rt::truthy(&o398) { o398 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* words */))?; if rt::truthy(&o396) { o396 } else { rt::k(K + 95).clone() } };
    v_text = rt::lower(&rt::method(rt::k(K + 4 /*   */), "join", &[rt::add(&v_bits, &V::list({ let mut l399: Vec<V> = Vec::new();
    for x400 in rt::iter(&v_words)? {
    let v_word = x400;
    l399.push(rt::str(&v_word));
    }
l399 }))?], &[])?)?;
    if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 185 /* \\b(?:boiler|boilers|combi)\\b */).clone(), v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_BOILER_IS_WRONG), "search", &[v_text.clone()], &[])?)));
}
static SIG__the_boiler_is_not_the_fault: rt::Sig = rt::Sig { name: "_the_boiler_is_not_the_fault", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True unless the line heats a body part, which is the compress card's question.
pub fn _a_room_being_heated(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_reading = V::Undef;
    let mut v_line = V::Undef;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_line = rt::lower(&rt::str(&{ let o403 = rt::get(&v_reading, rt::k(K + 8 /* clean */))?; if rt::truthy(&o403) { o403 } else { { let o402 = rt::get(&v_reading, rt::k(K + 7 /* text */))?; if rt::truthy(&o402) { o402 } else { rt::k(K + 6 /*  */).clone() } } } }))?;
    return Ok(V::Bool(!{ let mut r404 = false;
    'g404: for x405 in rt::iter(&rt::method(&rt::g(n::G__HEAT_OR_WARM_A_THING), "findall", &[v_line.clone()], &[])?)? {
    let v_thing = x405;
    if rt::contains(&rt::g(n::G__A_BODY_PART_BEING_WARMED), &v_thing)? { r404 = true; break 'g404; }
    }
r404 }));
}
static SIG__a_room_being_heated: rt::Sig = rt::Sig { name: "_a_room_being_heated", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A line that tells the bot the home's size is not a line about carrying a bed upstairs.
///
/// `furniture-upstairs` keys the word "bed", and the second part of its key is the whole move -
/// "we're moving house in 6 weeks" met it, so the next line, "its a 3 bed with a garden", was
/// answered "Measure first: the stairwell's width ... the narrowest side of the bed" (#mtl-14).
/// Standing down on the size alone is too wide, though: "a 4 bed mattress", "a 2 bed settee" and
/// "how do i move a 5 bed house on my own" all want the measuring card, so the row stands down
/// only when the line describes the place - an opener, then the count, and nothing being carried.
pub fn _not_a_size_of_a_home(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_size = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 4 /*   */), &rt::lower(&{ let o406 = rt::get(&{ let o408 = v_understood.clone(); if rt::truthy(&o408) { o408 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o406) { o406 } else { rt::k(K + 6 /*  */).clone() } })?)?, rt::k(K + 4 /*   */))?;
    v_size = rt::method(&rt::g(n::G_HOME_SIZE), "search", &[v_text.clone()], &[])?;
    if rt::is_none(&v_size) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_HOME_SIZE_CARRIED), "search", &[rt::add(&rt::add(&rt::slice(&v_text, &V::None, &rt::method(&v_size, "start", &[], &[])?, &V::None)?, rt::k(K + 4 /*   */))?, &rt::slice(&v_text, &rt::method(&v_size, "end", &[], &[])?, &V::None, &V::None)?)?], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_HOME_SIZE_OPENER), "search", &[rt::slice(&v_text, &V::None, &rt::method(&v_size, "start", &[], &[])?, &V::None)?], &[])?)));
}
static SIG__not_a_size_of_a_home: rt::Sig = rt::Sig { name: "_not_a_size_of_a_home", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// "where do i start" is a way of asking, not a thing, so the fence row wants a fence word.
///
/// "where do i start" and "where do i begin" sit in the build row's first key group, and a
/// phrasing in the first group counts as the subject of the line. So every line that says "where
/// do i start" - "my laptop has got really slow, where do i start", "i want to learn to code,
/// where do i start", "the house is a mess and my in laws come tomorrow, where do i start" - was
/// answered with how to set fence posts. The row now also needs a fence or garden word said
/// somewhere in the line, which every real fence ask has and none of those lines do.
pub fn _a_fence_is_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_bits = V::Undef;
    let mut v_words = V::Undef;
    let mut v_text = V::Undef;
    v_bits = V::list({ let mut l409: Vec<V> = Vec::new();
    for x410 in rt::iter(rt::k(K + 183))? {
    let v_key = x410;
    l409.push(rt::str(&{ let o411 = rt::get(&{ let o413 = v_understood.clone(); if rt::truthy(&o413) { o413 } else { V::dict(rt::Dict::default()) } }, &v_key)?; if rt::truthy(&o411) { o411 } else { rt::k(K + 6 /*  */).clone() } }));
    }
l409 });
    v_words = { let o414 = rt::get(&{ let o416 = v_understood.clone(); if rt::truthy(&o416) { o416 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* words */))?; if rt::truthy(&o414) { o414 } else { rt::k(K + 95).clone() } };
    v_text = rt::method(rt::k(K + 4 /*   */), "join", &[rt::add(&v_bits, &V::list({ let mut l417: Vec<V> = Vec::new();
    for x418 in rt::iter(&v_words)? {
    let v_word = x418;
    l417.push(rt::str(&v_word));
    }
l417 }))?], &[])?;
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_FENCE_WORD), "search", &[v_text.clone()], &[])?)));
}
static SIG__a_fence_is_named: rt::Sig = rt::Sig { name: "_a_fence_is_named", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// What a washer costs, led by the kind the line asks about.
///
/// The answer opened on private-sale prices, so "how much is a new washing machine" was told that
/// one costs 80 to 150 pounds, which is the second-hand price. The facts are the same three
/// tiers; which one is said first is the whole of the fix.
pub fn _washer_price(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_clean = V::Undef;
    v_clean = { let o419 = rt::get(&{ let o421 = v_reading.clone(); if rt::truthy(&o421) { o421 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o419) { o419 } else { rt::k(K + 6 /*  */).clone() } };
    if ({ let mut r422 = false;
    'g422: for x423 in rt::iter(&rt::g(n::G__WASHER_NEW))? {
    let v_word = x423;
    if rt::contains(&v_clean, &v_word)? { r422 = true; break 'g422; }
    }
r422 } && !{ let mut r424 = false;
    'g424: for x425 in rt::iter(rt::k(K + 186))? {
    let v_word = x425;
    if rt::contains(&v_clean, &v_word)? { r424 = true; break 'g424; }
    }
r424 }) {
        return Ok(rt::k(K + 187).clone());
    }
    return Ok(rt::k(K + 188).clone());
}
static SIG__washer_price: rt::Sig = rt::Sig { name: "_washer_price", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// Which floor is the cold one: "up", "down", "both" or None.
///
/// "my radiators are cold upstairs" and "my radiators are cold but downstairs is warm" are the
/// same fault, and a plain keyword check reads the second one backwards, since "downstairs" is
/// the word it finds first. So each floor is read by the state word nearest to it.
pub fn _radiator_floor(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_nearest = V::Undef;
    let mut v_cold_up = V::Undef;
    let mut v_cold_down = V::Undef;
    let mut v_i = V::Undef;
    let mut v_word = V::Undef;
    let mut v_cold = V::Undef;
    let mut v_warm = V::Undef;
    let mut v_is_cold = V::Undef;
    let mut v_is_warm = V::Undef;
    v_words = rt::split(&rt::method(&rt::method(&v_said, "replace", &[rt::k(K + 189 /* , */).clone(), rt::k(K + 4 /*   */).clone()], &[])?, "replace", &[rt::k(K + 190 /* . */).clone(), rt::k(K + 4 /*   */).clone()], &[])?)?;
    if !rt::truthy(&v_words) {
        return Ok(V::None);
    }
    v_nearest = { static SIG: rt::Sig = rt::Sig { name: "nearest", params: &["index", "marks"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; let v_words = v_words.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_index = a[0].clone();
    let mut v_marks = a[1].clone();
    let mut v_after = V::Undef;
    let mut v_before = V::Undef;
    v_after = V::list({ let mut l426: Vec<V> = Vec::new();
    for x427 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
    let u428 = rt::unpack(&x427, 2)?;
    let v_i = u428[0].clone();
    let v_word = u428[1].clone();
    if !(rt::contains(&v_marks, &v_word)? && rt::gt(&v_i, &v_index)?) { continue; }
    l426.push(V::tuple(vec![rt::sub(&v_i, &v_index)?, V::Int(0)]));
    }
l426 });
    if rt::truthy(&v_after) {
        return Ok(rt::b(B::min, &[v_after.clone()], &[])?);
    }
    v_before = V::list({ let mut l429: Vec<V> = Vec::new();
    for x430 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
    let u431 = rt::unpack(&x430, 2)?;
    let v_i = u431[0].clone();
    let v_word = u431[1].clone();
    if !(rt::contains(&v_marks, &v_word)? && rt::lt(&v_i, &v_index)?) { continue; }
    l429.push(V::tuple(vec![rt::sub(&v_index, &v_i)?, V::Int(1)]));
    }
l429 });
    return Ok(if rt::truthy(&v_before) { rt::b(B::min, &[v_before.clone()], &[])? } else { V::None });
}) };
    let q432 = V::Int(0);
    v_cold_up = q432.clone();
    v_cold_down = q432.clone();
    'l434: for x433 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w435 = x433;
        let u435 = rt::unpack(&w435, 2)?;
        v_i = u435[0].clone();
        v_word = u435[1].clone();
        if (!rt::contains(&rt::g(n::G_RADIATOR_UP), &v_word)? && !rt::contains(&rt::g(n::G_RADIATOR_DOWN), &v_word)?) {
            continue 'l434;
        }
        let p436_0 = rt::call(&v_nearest.clone(), &[v_i.clone(), rt::g(n::G_RADIATOR_COLD)], &[])?;
        let p436_1 = rt::call(&v_nearest.clone(), &[v_i.clone(), rt::g(n::G_RADIATOR_WARM)], &[])?;
        v_cold = p436_0;
        v_warm = p436_1;
        if (rt::is_none(&v_cold) && rt::is_none(&v_warm)) {
            continue 'l434;
        }
        v_is_cold = { let o437 = V::Bool(!rt::is_none(&v_cold)); if !rt::truthy(&o437) { o437 } else { V::Bool((rt::is_none(&v_warm) || rt::lt(&v_cold, &v_warm)?)) } };
        v_is_warm = { let o438 = V::Bool(!rt::is_none(&v_warm)); if !rt::truthy(&o438) { o438 } else { V::Bool((rt::is_none(&v_cold) || rt::lt(&v_warm, &v_cold)?)) } };
        if rt::contains(&rt::g(n::G_RADIATOR_UP), &v_word)? {
            let z439 = if rt::truthy(&v_is_cold) { V::Int(1) } else { V::Int(0) };
            rt::iadd(&mut v_cold_up, &z439)?;
            let z440 = if rt::truthy(&v_is_warm) { V::Int(1) } else { V::Int(0) };
            rt::iadd(&mut v_cold_down, &z440)?;
        } else {
            let z441 = if rt::truthy(&v_is_cold) { V::Int(1) } else { V::Int(0) };
            rt::iadd(&mut v_cold_down, &z441)?;
            let z442 = if rt::truthy(&v_is_warm) { V::Int(1) } else { V::Int(0) };
            rt::iadd(&mut v_cold_up, &z442)?;
        }
    }
    if (rt::truthy(&v_cold_up) && rt::truthy(&v_cold_down)) {
        return Ok(rt::k(K + 191 /* both */).clone());
    }
    if rt::truthy(&v_cold_up) {
        return Ok(rt::k(K + 192 /* up */).clone());
    }
    if rt::truthy(&v_cold_down) {
        return Ok(rt::k(K + 193 /* down */).clone());
    }
    return Ok(V::None);
}
static SIG__radiator_floor: rt::Sig = rt::Sig { name: "_radiator_floor", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The one cold radiator, the radiator already bled, or the whole house.
///
/// The plural is the tell for the house: "my radiators wont heat up" is not one radiator with a
/// stuck valve, it is the boiler or the pump, and that is the card `no-heating` already gives.
/// A line can name both ("my heating is on but one radiator is cold"), so the one radiator wins.
///
/// The row keys on where the radiator is rather than on what is wrong with it, so a radiator that
/// is stuck open, or turned up too far, reads as this row's line. A line that says the radiator is
/// too hot and never says it is cold is the valve's own question, and the row below answers it.
/// "cannot sleep" counts as too hot here because that is the line people bring, and a cold
/// radiator is already covered by RADIATOR_SAYS_COLD.
pub fn _radiator_not_hot(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_too_hot = V::Undef;
    let mut v_one = V::Undef;
    let mut v_bled = V::Undef;
    let mut v_floor = V::Undef;
    let mut v_house = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o444 = rt::get(&v_understood, rt::k(K + 8 /* clean */))?; if rt::truthy(&o444) { o444 } else { rt::method(rt::k(K + 4 /*   */), "join", &[{ let o443 = rt::get(&v_understood, rt::k(K + 3 /* words */))?; if rt::truthy(&o443) { o443 } else { V::list(vec![]) } }], &[])? } }))?;
    v_too_hot = V::Bool({ let mut r445 = false;
    'g445: for x446 in rt::iter(&rt::g(n::G_RADIATOR_TOO_HOT))? {
    let v_phrase = x446;
    if (rt::truthy(&self::_says(&[v_said.clone(), v_phrase.clone()])?) || rt::contains(&v_said, &v_phrase)?) { r445 = true; break 'g445; }
    }
r445 });
    if (rt::truthy(&v_too_hot) && !{ let mut r447 = false;
    'g447: for x448 in rt::iter(&rt::g(n::G_RADIATOR_SAYS_COLD))? {
    let v_word = x448;
    if rt::contains(&v_said, &v_word)? { r447 = true; break 'g447; }
    }
r447 }) {
        return Ok(V::None);
    }
    v_one = V::Bool({ let mut r449 = false;
    'g449: for x450 in rt::iter(&rt::g(n::G_RADIATOR_ONE))? {
    let v_phrase = x450;
    if (rt::truthy(&self::_says(&[v_said.clone(), v_phrase.clone()])?) || rt::contains(&v_said, &v_phrase)?) { r449 = true; break 'g449; }
    }
r449 });
    v_bled = V::Bool({ let mut r451 = false;
    'g451: for x452 in rt::iter(&rt::g(n::G_RADIATOR_ALREADY_BLED))? {
    let v_word = x452;
    if (rt::truthy(&self::_says(&[v_said.clone(), v_word.clone()])?) || rt::contains(&v_said, &v_word)?) { r451 = true; break 'g451; }
    }
r451 });
    v_floor = self::_radiator_floor(&[v_said.clone()])?;
    if (rt::truthy(&v_floor) && rt::is(&v_one, &V::Bool(false)) && rt::is(&v_bled, &V::Bool(false))) {
        if !rt::eq_str(&v_floor, "both") {
            if rt::eq_str(&v_floor, "down") {
                return Ok(rt::k(K + 194).clone());
            }
            return Ok(rt::k(K + 195).clone());
        }
    }
    v_house = { let o460 = V::Bool(rt::is(&v_one, &V::Bool(false))); if !rt::truthy(&o460) { o460 } else { { let o459 = V::Bool(rt::is(&v_bled, &V::Bool(false))); if !rt::truthy(&o459) { o459 } else { V::Bool(({ let mut r455 = false;
    'g455: for x456 in rt::iter(&rt::g(n::G_RADIATOR_WHOLE_HOUSE))? {
    let v_phrase = x456;
    if (rt::truthy(&self::_says(&[v_said.clone(), v_phrase.clone()])?) || rt::contains(&v_said, &v_phrase)?) { r455 = true; break 'g455; }
    }
r455 } || { let mut r457 = false;
    'g457: for x458 in rt::iter(rt::k(K + 196))? {
    let v_word = x458;
    if rt::truthy(&self::_says(&[v_said.clone(), v_word.clone()])?) { r457 = true; break 'g457; }
    }
r457 })) } } } };
    if rt::truthy(&v_house) {
        return Ok(rt::k(K + 197).clone());
    }
    if rt::truthy(&v_bled) {
        return Ok(rt::k(K + 198).clone());
    }
    return Ok(rt::k(K + 199).clone());
}
static SIG__radiator_not_hot: rt::Sig = rt::Sig { name: "_radiator_not_hot", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Name the thing being moved and its own first move, then the measuring advice.
pub fn _furniture_upstairs(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_first = V::Undef;
    let mut v_words = V::Undef;
    let mut v_name = V::Undef;
    let mut v_move = V::Undef;
    let mut v_said = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 4 /*   */), &rt::lower(&{ let o461 = rt::get(&{ let o463 = v_understood.clone(); if rt::truthy(&o463) { o463 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o461) { o461 } else { rt::k(K + 6 /*  */).clone() } })?)?, rt::k(K + 4 /*   */))?;
    v_kind = rt::k(K + 200 /* furniture */).clone();
    v_first = rt::index(&rt::index(&rt::g(n::G_UPSTAIRS_ITEMS), &V::Int(-1))?, &V::Int(2))?;
    'l465: for x464 in rt::iter(&rt::g(n::G_UPSTAIRS_ITEMS))? {
        let w466 = x464;
        let u466 = rt::unpack(&w466, 3)?;
        v_words = u466[0].clone();
        v_name = u466[1].clone();
        v_move = u466[2].clone();
        v_said = V::list({ let mut l467: Vec<V> = Vec::new();
        for x468 in rt::iter(&v_words)? {
        let v_word = x468;
        if !rt::contains(&v_text, &rt::add(rt::k(K + 4 /*   */), &v_word)?)? { continue; }
        l467.push(v_word.clone());
        }
l467 });
        if rt::truthy(&v_said) {
            let p469_0 = rt::b(B::max, &[v_said.clone()], &[("key", V::Builtin(B::len))])?;
            let p469_1 = v_move.clone();
            v_kind = p469_0;
            v_first = p469_1;
            break 'l465;
        }
    }
    return Ok(rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 201), &v_kind)?, rt::k(K + 202 /* .  */))?, &v_first)?, rt::k(K + 203))?);
}
static SIG__furniture_upstairs: rt::Sig = rt::Sig { name: "_furniture_upstairs", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// False when the line asks what to cook with a food it names, so this row stands down.
pub fn _not_a_cook_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool(!rt::truthy(&crate::knowledge::dishes::cook_ask(&[v_understood.clone()])?)));
}
static SIG__not_a_cook_ask: rt::Sig = rt::Sig { name: "_not_a_cook_ask", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Keeping a brush usable: between coats, overnight, or after it has gone hard.
///
/// One card, because it is one tool and one rule - the paint must not dry in the bristles - and
/// the line picks which sentence leads. A brush that has already gone hard is the only case that
/// wants the rescue first.
pub fn _paint_brush_care(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_read = V::Undef;
    let mut v_line = V::Undef;
    let mut v_oil = V::Undef;
    let mut v_roller = V::Undef;
    let mut v_brush = V::Undef;
    v_read = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_line = rt::add(&rt::add(rt::k(K + 4 /*   */), &rt::lower(&rt::str(&{ let o472 = rt::get(&v_read, rt::k(K + 8 /* clean */))?; if rt::truthy(&o472) { o472 } else { { let o471 = rt::get(&v_read, rt::k(K + 7 /* text */))?; if rt::truthy(&o471) { o471 } else { rt::k(K + 6 /*  */).clone() } } } }))?)?, rt::k(K + 4 /*   */))?;
    v_oil = V::Bool({ let mut r473 = false;
    'g473: for x474 in rt::iter(rt::k(K + 204))? {
    let v_word = x474;
    if rt::contains(&v_line, &v_word)? { r473 = true; break 'g473; }
    }
r473 });
    if { let mut r475 = false;
    'g475: for x476 in rt::iter(rt::k(K + 205))? {
    let v_word = x476;
    if rt::contains(&v_line, &v_word)? { r475 = true; break 'g475; }
    }
r475 } {
        if { let mut r477 = false;
        'g477: for x478 in rt::iter(rt::k(K + 206))? {
        let v_word = x478;
        if rt::contains(&v_line, &v_word)? { r477 = true; break 'g477; }
        }
r477 } {
            return Ok(rt::k(K + 207).clone());
        }
        return Ok(rt::k(K + 208).clone());
    }
    if { let mut r479 = false;
    'g479: for x480 in rt::iter(rt::k(K + 209))? {
    let v_word = x480;
    if rt::contains(&v_line, &v_word)? { r479 = true; break 'g479; }
    }
r479 } {
        return Ok(rt::k(K + 210).clone());
    }
    v_roller = V::Bool({ let mut r481 = false;
    'g481: for x482 in rt::iter(rt::k(K + 206))? {
    let v_word = x482;
    if rt::contains(&v_line, &v_word)? { r481 = true; break 'g481; }
    }
r481 });
    v_brush = V::Bool((rt::contains(&v_line, rt::k(K + 212 /* brush */))? || rt::contains(&v_line, rt::k(K + 211 /* bristle */))?));
    if (rt::truthy(&v_roller) && !rt::truthy(&v_brush)) {
        if ({ let mut r483 = false;
        'g483: for x484 in rt::iter(rt::k(K + 213))? {
        let v_word = x484;
        if rt::contains(&v_line, &v_word)? { r483 = true; break 'g483; }
        }
r483 } && !{ let mut r485 = false;
        'g485: for x486 in rt::iter(rt::k(K + 214))? {
        let v_word = x486;
        if rt::contains(&v_line, &v_word)? { r485 = true; break 'g485; }
        }
r485 }) {
            return Ok(rt::k(K + 215).clone());
        }
        if rt::truthy(&v_oil) {
            return Ok(rt::k(K + 216).clone());
        }
        return Ok(rt::k(K + 217).clone());
    }
    if { let mut r487 = false;
    'g487: for x488 in rt::iter(rt::k(K + 218))? {
    let v_word = x488;
    if rt::contains(&v_line, &v_word)? { r487 = true; break 'g487; }
    }
r487 } {
        if rt::truthy(&v_oil) {
            return Ok(rt::k(K + 219).clone());
        }
        return Ok(rt::k(K + 220).clone());
    }
    if { let mut r489 = false;
    'g489: for x490 in rt::iter(rt::k(K + 221))? {
    let v_word = x490;
    if rt::contains(&v_line, &v_word)? { r489 = true; break 'g489; }
    }
r489 } {
        return Ok(rt::k(K + 222).clone());
    }
    return Ok(rt::k(K + 223).clone());
}
static SIG__paint_brush_care: rt::Sig = rt::Sig { name: "_paint_brush_care", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// An Entry reply for a machine's filter row that also answers a bare "filter".
pub fn the_filter_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_patterns = V::Undef;
    let mut v_reply = V::Undef;
    v_patterns = V::list({ let mut l491: Vec<V> = Vec::new();
    for x492 in rt::iter(&v_words)? {
    let v_word = x492;
    l491.push(rt::b(B::re_compile, &[rt::add(&rt::add(rt::k(K + 224 /* (?<![a-z0-9]) */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 225 /* (?![a-z0-9]) */))?], &[])?);
    }
l491 });
    v_reply = { static SIG: rt::Sig = rt::Sig { name: "reply", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; let v_patterns = v_patterns.clone(); let v_text = v_text.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_heard = V::Undef;
    v_line = rt::lower(&rt::str(&{ let o496 = rt::get(&{ let o498 = v_reading.clone(); if rt::truthy(&o498) { o498 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o496) { o496 } else { { let o493 = rt::get(&{ let o495 = v_reading.clone(); if rt::truthy(&o495) { o495 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o493) { o493 } else { rt::k(K + 6 /*  */).clone() } } } }))?;
    if { let mut r499 = false;
    'g499: for x500 in rt::iter(&v_patterns)? {
    let v_pattern = x500;
    if rt::truthy(&rt::method(&v_pattern, "search", &[v_line.clone()], &[])?) { r499 = true; break 'g499; }
    }
r499 } {
        return Ok(v_text.clone());
    }
    let r501: Result<(), rt::Exc> = 't501: {
        let _ = rt::tr!('t501, rt::import_from(crate::memory::ID, "topics"));
        v_heard = rt::tr!('t501, rt::lower(&rt::tr!('t501, rt::method(rt::k(K + 4 /*   */), "join", &[rt::tr!('t501, crate::memory::topics::context(&[v_memory.clone(), rt::g(n::G_FILTER_TURNS)]))], &[]))));
        Ok(())
    };
    if let Err(e501) = r501 {
        {
            v_heard = rt::k(K + 6 /*  */).clone();
        }
    }
    if { let mut r502 = false;
    'g502: for x503 in rt::iter(&v_patterns)? {
    let v_pattern = x503;
    if rt::truthy(&rt::method(&v_pattern, "search", &[v_heard.clone()], &[])?) { r502 = true; break 'g502; }
    }
r502 } {
        return Ok(v_text.clone());
    }
    return Ok(rt::k(K + 6 /*  */).clone());
}) };
    return Ok(v_reply.clone());
}
static SIG_the_filter_of: rt::Sig = rt::Sig { name: "the_filter_of", params: &["words", "text"], positional: 2, vararg: false, kwarg: false };

/// True for a ceiling question that is about the colour, not about how to paint it.
pub fn _asks_the_ceiling_colour(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    v_line = rt::add(&rt::add(rt::k(K + 4 /*   */), &rt::lower(&rt::str(&{ let o504 = rt::get(&{ let o506 = v_understood.clone(); if rt::truthy(&o506) { o506 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o504) { o504 } else { rt::k(K + 6 /*  */).clone() } }))?)?, rt::k(K + 4 /*   */))?;
    if { let mut r507 = false;
    'g507: for x508 in rt::iter(&rt::g(n::G__CEILING_HOW_TO))? {
    let v_how = x508;
    if rt::contains(&v_line, &v_how)? { r507 = true; break 'g507; }
    }
r507 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r509 = false;
    'g509: for x510 in rt::iter(&rt::g(n::G__CEILING_COLOUR_WORDS))? {
    let v_word = x510;
    if (rt::contains(&v_line, &rt::rem(rt::k(K + 226 /*  %s  */), &v_word)?)? || rt::contains(&v_line, &rt::rem(rt::k(K + 227 /*  %s */), &v_word)?)?) { r509 = true; break 'g509; }
    }
r509 }));
}
static SIG__asks_the_ceiling_colour: rt::Sig = rt::Sig { name: "_asks_the_ceiling_colour", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line names the paper this job hangs, and not just the hanging.
///
/// "hang" and "put up" are the verbs of half the wall jobs there are - a picture, a mirror, a
/// shelf, a telly, a curtain rail - so those are held off by the list below. Laundry was the
/// one this row had no answer for: after a washing question, "i hang it in the spare room" read
/// "hang" and "room" as two parts of this job and was told how to size a wall and paste a drop.
/// The paper is what makes the verb this row's, so the paper is what has to be said.
pub fn _the_paper_is_in_the_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    v_line = rt::lower(&rt::str(&{ let o512 = rt::get(&v_understood, rt::k(K + 7 /* text */))?; if rt::truthy(&o512) { o512 } else { { let o511 = rt::get(&v_understood, rt::k(K + 8 /* clean */))?; if rt::truthy(&o511) { o511 } else { rt::k(K + 6 /*  */).clone() } } } }))?;
    return Ok(V::Bool({ let mut r513 = false;
    'g513: for x514 in rt::iter(rt::k(K + 228))? {
    let v_word = x514;
    if rt::contains(&v_line, &v_word)? { r513 = true; break 'g513; }
    }
r513 }));
}
static SIG__the_paper_is_in_the_line: rt::Sig = rt::Sig { name: "_the_paper_is_in_the_line", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line names the sound a thing is making, not what it costs or how it is set.
pub fn a_sound_is_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_read = V::Undef;
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    v_read = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_words = V::set({ let mut t516 = rt::Set::default();
    for x517 in rt::iter(&{ let o518 = rt::get(&v_read, rt::k(K + 3 /* words */))?; if rt::truthy(&o518) { o518 } else { V::list(vec![]) } })? {
    let v_word = x517;
    let y516 = rt::lower(&rt::str(&v_word))?;
    rt::set_put(&mut t516, y516)?;
    }
t516 });
    if rt::meets(&v_words, &rt::b(B::set, &[rt::g(n::G_A_SOUND_NAMED)], &[])?)? {
        return Ok(V::Bool(true));
    }
    v_said = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o520 = rt::get(&v_read, rt::k(K + 8 /* clean */))?; if rt::truthy(&o520) { o520 } else { { let o519 = rt::get(&v_read, rt::k(K + 7 /* text */))?; if rt::truthy(&o519) { o519 } else { rt::k(K + 6 /*  */).clone() } } } }))?)?], &[])?;
    return Ok(V::Bool({ let mut r521 = false;
    'g521: for x522 in rt::iter(&rt::g(n::G__A_SOUND_STEM))? {
    let v_stem = x522;
    if rt::contains(&v_said, &v_stem)? { r521 = true; break 'g521; }
    }
r521 }));
}
static SIG_a_sound_is_named: rt::Sig = rt::Sig { name: "a_sound_is_named", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The guard for a row about a cost, a setting or a temperature: a named sound stands it down.
pub fn not_a_sound(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool(!rt::truthy(&self::a_sound_is_named(&[v_understood.clone()])?)));
}
static SIG_not_a_sound: rt::Sig = rt::Sig { name: "not_a_sound", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A noise in a boiler, with the cause that noise actually has.
///
/// One card answered a whine, a hum, a whistle and a bang with the banging answer, and each of
/// the four has its own first move: air, vibration, a restriction, expansion.
pub fn _boiler_noise(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    v_line = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o529 = rt::get(&{ let o531 = v_understood.clone(); if rt::truthy(&o531) { o531 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 160 /* plain */))?; if rt::truthy(&o529) { o529 } else { { let o526 = rt::get(&{ let o528 = v_understood.clone(); if rt::truthy(&o528) { o528 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o526) { o526 } else { { let o523 = rt::get(&{ let o525 = v_understood.clone(); if rt::truthy(&o525) { o525 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o523) { o523 } else { rt::k(K + 6 /*  */).clone() } } } } } }))?)?], &[])?;
    v_words = V::set({ let mut t532 = rt::Set::default();
    for x533 in rt::iter(&{ let o534 = rt::get(&{ let o536 = v_understood.clone(); if rt::truthy(&o536) { o536 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* words */))?; if rt::truthy(&o534) { o534 } else { V::list(vec![]) } })? {
    let v_word = x533;
    let y532 = rt::lower(&rt::str(&v_word))?;
    rt::set_put(&mut t532, y532)?;
    }
t532 });
    v_said = { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &[], positional: 0, vararg: true, kwarg: false }; let defaults = vec![]; let v_line = v_line.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_names = a[0].clone();
    Ok(V::Bool({ let mut r537 = false;
    'g537: for x538 in rt::iter(&v_names)? {
    let v_name = x538;
    if rt::contains(&v_line, &v_name)? { r537 = true; break 'g537; }
    }
r537 }))
}) };
    if (rt::truthy(&rt::call(&v_said.clone(), &[rt::k(K + 229 /* humming */).clone(), rt::k(K + 230 /* hummed */).clone(), rt::k(K + 231 /* buzzing */).clone(), rt::k(K + 232 /* buzzed */).clone(), rt::k(K + 233 /* vibrating */).clone(), rt::k(K + 234 /* droning */).clone()], &[])?) || rt::meets(&v_words, &rt::const_set(rt::k(K + 235), true))?) {
        return Ok(rt::k(K + 236).clone());
    }
    if (rt::truthy(&rt::call(&v_said.clone(), &[rt::k(K + 237 /* whistl */).clone(), rt::k(K + 238 /* whine */).clone(), rt::k(K + 239 /* whining */).clone(), rt::k(K + 240 /* squeal */).clone(), rt::k(K + 241 /* squeak */).clone(), rt::k(K + 242 /* screech */).clone(), rt::k(K + 243 /* hiss */).clone(), rt::k(K + 244 /* shriek */).clone()], &[])?) || rt::meets(&v_words, &rt::const_set(rt::k(K + 245), true))?) {
        return Ok(rt::k(K + 246).clone());
    }
    if rt::truthy(&rt::call(&v_said.clone(), &[rt::k(K + 247 /* gurgl */).clone(), rt::k(K + 248 /* gurgling */).clone(), rt::k(K + 249 /* glug */).clone()], &[])?) {
        return Ok(rt::k(K + 250).clone());
    }
    if rt::truthy(&rt::call(&v_said.clone(), &[rt::k(K + 251 /* tap */).clone(), rt::k(K + 252 /* tapping */).clone(), rt::k(K + 253 /* tick */).clone(), rt::k(K + 254 /* ticking */).clone(), rt::k(K + 255 /* click */).clone()], &[])?) {
        return Ok(rt::k(K + 256).clone());
    }
    if (rt::truthy(&rt::call(&v_said.clone(), &[rt::k(K + 96 /* grind */).clone(), rt::k(K + 257 /* grinding */).clone(), rt::k(K + 258 /* scraping */).clone()], &[])?) || rt::meets(&v_words, &rt::const_set(rt::k(K + 259), true))?) {
        return Ok(rt::k(K + 260).clone());
    }
    return Ok(rt::k(K + 261).clone());
}
static SIG__boiler_noise: rt::Sig = rt::Sig { name: "_boiler_noise", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The answer to a heating or a hot water that keeps going cold, by which one was named.
pub fn _heating_goes_cold(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o542 = rt::get(&{ let o544 = v_understood.clone(); if rt::truthy(&o544) { o544 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o542) { o542 } else { { let o539 = rt::get(&{ let o541 = v_understood.clone(); if rt::truthy(&o541) { o541 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o539) { o539 } else { rt::k(K + 6 /*  */).clone() } } } }))?;
    if { let mut r545 = false;
    'g545: for x546 in rt::iter(rt::k(K + 262))? {
    let v_word = x546;
    if rt::contains(&v_said, &v_word)? { r545 = true; break 'g545; }
    }
r545 } {
        return Ok(rt::k(K + 263).clone());
    }
    return Ok(rt::k(K + 264).clone());
}
static SIG__heating_goes_cold: rt::Sig = rt::Sig { name: "_heating_goes_cold", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A boiler, or a line that asks whether something is safe.
///
/// "can i leave the heating on all night" is the cost question and stays with the heating row;
/// "is it safe to leave the heating on all night" is about the flame, and comes here.
pub fn _a_safety_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 4 /*   */), &rt::lower(&rt::str(&{ let o548 = rt::get(&v_understood, rt::k(K + 8 /* clean */))?; if rt::truthy(&o548) { o548 } else { { let o547 = rt::get(&v_understood, rt::k(K + 105 /* norm_text */))?; if rt::truthy(&o547) { o547 } else { rt::k(K + 6 /*  */).clone() } } } }))?)?, rt::k(K + 4 /*   */))?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 265 /* \\b(boiler|combi|back boiler|gas fire|gas boiler|flue)\\b */).clone(), v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 266).clone(), v_text.clone()], &[])?)));
}
static SIG__a_safety_ask: rt::Sig = rt::Sig { name: "_a_safety_ask", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The heat pump's own answer, or the pick when the line weighs it against a boiler.
pub fn _heat_pump_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_said = V::Undef;
    v_reading = if rt::isa(&v_reading, &[B::dict]) { v_reading.clone() } else { V::dict(rt::Dict::default()) };
    v_said = rt::join(rt::k(K + 4 /*   */), { let mut l550: Vec<V> = Vec::new();
    for x551 in rt::iter(&{ let o552 = rt::get(&v_reading, rt::k(K + 3 /* words */))?; if rt::truthy(&o552) { o552 } else { rt::k(K + 95).clone() } })? {
    let v_one = x551;
    l550.push(rt::str(&v_one));
    }
l550 })?;
    if !rt::truthy(&v_said) {
        v_said = rt::str(&{ let o554 = rt::get(&v_reading, rt::k(K + 8 /* clean */))?; if rt::truthy(&o554) { o554 } else { { let o553 = rt::get(&v_reading, rt::k(K + 7 /* text */))?; if rt::truthy(&o553) { o553 } else { rt::k(K + 6 /*  */).clone() } } } });
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__A_BOILER_TOO), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__WEIGHING_THE_TWO), "search", &[v_said.clone()], &[])?)) {
        return Ok(rt::g(n::G__HEAT_PUMP_OR_BOILER));
    }
    return Ok(rt::g(n::G__HEAT_PUMP_MECHANICS));
}
static SIG__heat_pump_answer: rt::Sig = rt::Sig { name: "_heat_pump_answer", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// True when the line is a blocked drain on the person's own side of the boundary.
pub fn _a_blocked_drain_of_your_own(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o555 = rt::get(&{ let o557 = v_understood.clone(); if rt::truthy(&o557) { o557 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o555) { o555 } else { rt::k(K + 6 /*  */).clone() } }))?)?], &[])?;
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__BLOCKED_DRAIN), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__OWN_BOUNDARY), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__PUBLIC_WAY), "search", &[v_said.clone()], &[])?))));
}
static SIG__a_blocked_drain_of_your_own: rt::Sig = rt::Sig { name: "_a_blocked_drain_of_your_own", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line says something came down on the person's roof, fence, shed or car.
pub fn _storm_damage(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    v_line = rt::str(&{ let o561 = rt::get(&{ let o563 = v_understood.clone(); if rt::truthy(&o563) { o563 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o561) { o561 } else { { let o558 = rt::get(&{ let o560 = v_understood.clone(); if rt::truthy(&o560) { o560 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 160 /* plain */))?; if rt::truthy(&o558) { o558 } else { rt::k(K + 6 /*  */).clone() } } } });
    if !(rt::truthy(&rt::method(&rt::g(n::G__CAME_DOWN), "search", &[v_line.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__CAME_DOWN_ON), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__STORM_WEATHER), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__STORM_LANDED), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__STORM_TAKEN_OFF), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__STORM_FELL_IN), "search", &[v_line.clone()], &[])?))));
}
static SIG__storm_damage: rt::Sig = rt::Sig { name: "_storm_damage", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks where the salt, powder, tablet or rinse aid of a machine goes.
///
/// The consumables are the words a person uses for a machine's own compartments - "where do i put
/// the salt in the dishwasher" - and on their own they are cooking and shopping words, so the
/// machine has to be named in the line as well: "where do i put the salt" is the kitchen's
/// question, and "where do i put the salt in the dishwasher" is not.
pub fn _a_machine_consumable(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::str(&{ let o567 = rt::get(&{ let o569 = v_understood.clone(); if rt::truthy(&o569) { o569 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 160 /* plain */))?; if rt::truthy(&o567) { o567 } else { { let o564 = rt::get(&{ let o566 = v_understood.clone(); if rt::truthy(&o566) { o566 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o564) { o564 } else { rt::k(K + 6 /*  */).clone() } } } });
    if (rt::truthy(&rt::method(&rt::g(n::G__A_RESTOCK), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__A_WHERE_IT_GOES), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__A_DISHWASHER), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_WASHER), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r570 = false;
    'g570: for x571 in rt::iter(&rt::g(n::G__ONLY_A_MACHINE))? {
    let v_word = x571;
    if rt::contains(&v_said, &v_word)? { r570 = true; break 'g570; }
    }
r570 }));
}
static SIG__a_machine_consumable: rt::Sig = rt::Sig { name: "_a_machine_consumable", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The card's sentence that names the consumable asked about, then the rest of the card.
pub fn _leading_sentence(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_asked = V::Undef;
    let mut v_sentences = V::Undef;
    let mut v_best = V::Undef;
    let mut v_score = V::Undef;
    let mut v_index = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_here = V::Undef;
    let mut v_hits = V::Undef;
    v_asked = rt::lower(&v_said)?;
    v_sentences = V::list({ let mut l572: Vec<V> = Vec::new();
    for x573 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 267 /* (?<=\\.)\\s+ */).clone(), v_text.clone()], &[])?)? {
    let v_part = x573;
    if !rt::truthy(&rt::strip(&v_part)?) { continue; }
    l572.push(rt::strip(&v_part)?);
    }
l572 });
    if rt::lt(&V::int(rt::len(&v_sentences)?), &V::Int(2))? {
        return Ok(v_text.clone());
    }
    let p574_0 = V::Int(0);
    let p574_1 = V::Int(0);
    v_best = p574_0;
    v_score = p574_1;
    'l576: for x575 in rt::iter(&rt::b(B::enumerate, &[v_sentences.clone()], &[])?)? {
        let w577 = x575;
        let u577 = rt::unpack(&w577, 2)?;
        v_index = u577[0].clone();
        v_sentence = u577[1].clone();
        v_here = rt::lower(&v_sentence)?;
        v_hits = rt::b(B::sum, &[rt::generator({ let mut l578: Vec<V> = Vec::new();
        for x579 in rt::iter(&rt::g(n::G__CONSUMABLE_WORDS))? {
        let v_words = x579;
        for x580 in rt::iter(&v_words)? {
        let v_word = x580;
        if !(rt::contains(&v_asked, &v_word)? && rt::contains(&v_here, &v_word)?) { continue; }
        l578.push(V::Int(1));
        }
        }
l578 })], &[])?;
        if rt::gt(&v_hits, &v_score)? {
            let p581_0 = v_index.clone();
            let p581_1 = v_hits.clone();
            v_best = p581_0;
            v_score = p581_1;
        }
    }
    if !rt::truthy(&v_score) {
        return Ok(v_text.clone());
    }
    return Ok(rt::method(rt::k(K + 4 /*   */), "join", &[rt::add(&V::list(vec![rt::index(&v_sentences, &v_best)?]), &V::list({ let mut l582: Vec<V> = Vec::new();
    for x583 in rt::iter(&rt::b(B::enumerate, &[v_sentences.clone()], &[])?)? {
    let u584 = rt::unpack(&x583, 2)?;
    let v_index = u584[0].clone();
    let v_one = u584[1].clone();
    if !!rt::eq(&v_index, &v_best) { continue; }
    l582.push(v_one.clone());
    }
l582 }))?], &[])?);
}
static SIG__leading_sentence: rt::Sig = rt::Sig { name: "_leading_sentence", params: &["text", "said"], positional: 2, vararg: false, kwarg: false };

/// The compartment each consumable belongs in, for the machine the line named.
pub fn _where_the_consumable_goes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::str(&{ let o588 = rt::get(&{ let o590 = v_understood.clone(); if rt::truthy(&o590) { o590 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 160 /* plain */))?; if rt::truthy(&o588) { o588 } else { { let o585 = rt::get(&{ let o587 = v_understood.clone(); if rt::truthy(&o587) { o587 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o585) { o585 } else { rt::k(K + 6 /*  */).clone() } } } });
    if (rt::truthy(&rt::method(&rt::g(n::G__A_WASHER), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__A_DISHWASHER), "search", &[v_said.clone()], &[])?)) {
        return Ok(self::_leading_sentence(&[rt::g(n::G__WASHER_DRAWER), v_said.clone()])?);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__A_DISHWASHER), "search", &[v_said.clone()], &[])?) || rt::contains(&v_said, rt::k(K + 268 /* rinse aid */))? || rt::contains(&v_said, rt::k(K + 269 /* rinse-aid */))?) {
        return Ok(self::_leading_sentence(&[rt::g(n::G__DISHWASHER_COMPARTMENTS), v_said.clone()])?);
    }
    return Ok(self::_leading_sentence(&[rt::g(n::G__WASHER_DRAWER), v_said.clone()])?);
}
static SIG__where_the_consumable_goes: rt::Sig = rt::Sig { name: "_where_the_consumable_goes", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Litres for the thing that holds or uses the water, read from one table.
pub fn _water_use(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_row = V::Undef;
    v_line = rt::str(&{ let o592 = rt::get(&v_understood, rt::k(K + 7 /* text */))?; if rt::truthy(&o592) { o592 } else { { let o591 = rt::get(&v_understood, rt::k(K + 8 /* clean */))?; if rt::truthy(&o591) { o591 } else { rt::k(K + 6 /*  */).clone() } } } });
    v_row = self::_longest_row(&[v_line.clone(), rt::g(n::G_WATER_USE)])?;
    if !rt::is_none(&v_row) {
        return Ok(rt::index(&v_row, &V::Int(1))?);
    }
    return Ok(rt::k(K + 270).clone());
}
static SIG__water_use: rt::Sig = rt::Sig { name: "_water_use", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// False when the line is a length of stay in a city the travel table knows.
pub fn _not_a_length_of_stay(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    let _ = rt::import_from(crate::knowledge::lookup::ID, "the_line")?;
    let _ = rt::import_from(crate::knowledge::travel::ID, "CITY_DAYS")?;
    let _ = rt::import_from(crate::knowledge::travel::ID, "_find_in")?;
    v_line = crate::knowledge::lookup::the_line(&[v_understood.clone()])?;
    if !rt::truthy(&rt::method(&rt::g(n::G__A_LENGTH_OF_STAY_ASK), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::truthy(&crate::knowledge::travel::_find_in(&[v_line.clone(), rt::g(crate::knowledge::travel::n::G_CITY_DAYS)])?)));
}
static SIG__not_a_length_of_stay: rt::Sig = rt::Sig { name: "_not_a_length_of_stay", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The interval and the sign, for the thing the line names.
pub fn _a_wear(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_reading = V::Undef;
    let mut v_said = V::Undef;
    let mut v_best = V::Undef;
    let mut v_row = V::Undef;
    let mut v_candidate = V::Undef;
    let mut v_name = V::Undef;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_said = rt::lower(&rt::str(&{ let o595 = rt::get(&v_reading, rt::k(K + 8 /* clean */))?; if rt::truthy(&o595) { o595 } else { { let o594 = rt::get(&v_reading, rt::k(K + 160 /* plain */))?; if rt::truthy(&o594) { o594 } else { rt::k(K + 6 /*  */).clone() } } } }))?;
    let p596_0 = rt::k(K + 6 /*  */).clone();
    let p596_1 = V::None;
    v_best = p596_0;
    v_row = p596_1;
    'l598: for x597 in rt::iter(&rt::g(n::G_WEARS_OUT))? {
        v_candidate = x597;
        'l600: for x599 in rt::iter(&rt::index(&v_candidate, rt::k(K + 271 /* names */))?)? {
            v_name = x599;
            if (rt::gt(&V::int(rt::len(&v_name)?), &V::int(rt::len(&v_best)?))? && rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 5 /* \\b */), &rt::b(B::re_escape, &[v_name.clone()], &[])?)?, rt::k(K + 5 /* \\b */))?, v_said.clone()], &[])?)) {
                let p601_0 = v_name.clone();
                let p601_1 = v_candidate.clone();
                v_best = p601_0;
                v_row = p601_1;
            }
        }
    }
    if rt::is_none(&v_row) {
        return Ok(rt::k(K + 6 /*  */).clone());
    }
    return Ok(rt::rem(rt::k(K + 272 /* Replace %s %s: %s. */), &V::tuple(vec![rt::index(&v_row, rt::k(K + 273 /* called */))?, rt::index(&v_row, rt::k(K + 274 /* span */))?, rt::index(&v_row, rt::k(K + 275 /* sign */))?]))?);
}
static SIG__a_wear: rt::Sig = rt::Sig { name: "_a_wear", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The words that stand the whole table down, from the shared list and each row's own.
///
/// A word that is the name of some thing in the table is not one of them: the smoke alarm's
/// "battery" and the phone battery's "battery" are the same word, and standing the table down on
/// it would leave both questions to the chirp card and the drain tips.
pub fn _worn_out_avoid(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_names = V::Undef;
    let mut v_words = V::Undef;
    let mut v_row = V::Undef;
    let mut v_word = V::Undef;
    v_names = V::set({ let mut t602 = rt::Set::default();
    for x603 in rt::iter(&rt::g(n::G_WEARS_OUT))? {
    let v_row = x603;
    for x604 in rt::iter(&rt::index(&v_row, rt::k(K + 271 /* names */))?)? {
    let v_name = x604;
    let y602 = v_name.clone();
    rt::set_put(&mut t602, y602)?;
    }
    }
t602 });
    v_words = rt::b(B::list, &[rt::g(n::G__NOT_A_WEAR)], &[])?;
    'l606: for x605 in rt::iter(&rt::g(n::G_WEARS_OUT))? {
        v_row = x605;
        'l608: for x607 in rt::iter(&rt::method(&v_row, "get", &[rt::k(K + 276 /* avoid */).clone(), rt::k(K + 95).clone()], &[])?)? {
            v_word = x607;
            if (!rt::contains(&v_names, &v_word)? && !rt::contains(&v_words, &v_word)?) {
                let _ = rt::method(&v_words, "append", &[v_word.clone()], &[])?;
            }
        }
    }
    return Ok(rt::b(B::tuple, &[v_words.clone()], &[])?);
}
static SIG__worn_out_avoid: rt::Sig = rt::Sig { name: "_worn_out_avoid", params: &[], positional: 0, vararg: false, kwarg: false };

/// The row for the household thing the line has run out of, or None when it names none.
pub fn _run_out_basics(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_reading = V::Undef;
    let mut v_said = V::Undef;
    let mut v_best = V::Undef;
    let mut v_longest = V::Undef;
    let mut v_names = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_name = V::Undef;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_said = rt::lower(&rt::join(rt::k(K + 4 /*   */), { let mut l610: Vec<V> = Vec::new();
    for x611 in rt::iter(&V::tuple(vec![rt::get(&v_reading, rt::k(K + 8 /* clean */))?, rt::get(&v_reading, rt::k(K + 7 /* text */))?, rt::method(rt::k(K + 4 /*   */), "join", &[{ let o612 = rt::get(&v_reading, rt::k(K + 3 /* words */))?; if rt::truthy(&o612) { o612 } else { rt::k(K + 95).clone() } }], &[])?]))? {
    let v_part = x611;
    l610.push(rt::str(&v_part));
    }
l610 })?)?;
    let p613_0 = V::None;
    let p613_1 = V::Int(-1);
    v_best = p613_0;
    v_longest = p613_1;
    'l615: for x614 in rt::iter(&rt::g(n::G_RUN_OUT_ROWS))? {
        let w616 = x614;
        let u616 = rt::unpack(&w616, 2)?;
        v_names = u616[0].clone();
        v_reply = u616[1].clone();
        'l618: for x617 in rt::iter(&v_names)? {
            v_name = x617;
            if (rt::gt(&V::int(rt::len(&v_name)?), &v_longest)? && rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 5 /* \\b */), &rt::b(B::re_escape, &[v_name.clone()], &[])?)?, rt::k(K + 5 /* \\b */))?, v_said.clone()], &[])?)) {
                let p619_0 = v_reply.clone();
                let p619_1 = V::int(rt::len(&v_name)?);
                v_best = p619_0;
                v_longest = p619_1;
            }
        }
    }
    return Ok(v_best.clone());
}
static SIG__run_out_basics: rt::Sig = rt::Sig { name: "_run_out_basics", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Whether this is any line but "the machine has gone", which is a repair and not a how-to.
///
/// "The washing machine has gone and its not a year old" was answered with the cycle and the
/// detergent dose, because "the washing" is in the how-to-run-a-wash row's key. A thing that has
/// gone is `machine-stopped`'s question, and the rows that describe how to use it stand down.
/// A pet in the drum is not a load of washing either, and that card stands down for it too.
pub fn _not_a_machine_that_has_gone(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_reading = V::Undef;
    let mut v_line = V::Undef;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_line = rt::lower(&rt::add(&rt::add(&rt::str(&{ let o621 = rt::get(&v_reading, rt::k(K + 7 /* text */))?; if rt::truthy(&o621) { o621 } else { rt::k(K + 6 /*  */).clone() } }), rt::k(K + 4 /*   */))?, &rt::str(&{ let o622 = rt::get(&v_reading, rt::k(K + 8 /* clean */))?; if rt::truthy(&o622) { o622 } else { rt::k(K + 6 /*  */).clone() } }))?)?;
    if rt::truthy(&rt::method(&rt::g(n::G__AN_ANIMAL_IN_THE_MACHINE), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_PART_OF_A_PERSON), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if ((rt::truthy(&rt::method(&rt::g(n::G__OTHER_FAULT), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_SYMPTOM), "search", &[v_line.clone()], &[])?)) && !rt::truthy(&rt::method(&rt::g(n::G__ASKS_HOW), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&crate::knowledge::lookup::the_thing_has_gone(&[v_reading.clone()])?)));
}
static SIG__not_a_machine_that_has_gone: rt::Sig = rt::Sig { name: "_not_a_machine_that_has_gone", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The machine named in the line, if this is a fault statement rather than a decision.
pub fn _machine_broke(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_reading = V::Undef;
    let mut v_line = V::Undef;
    let mut v_small = V::Undef;
    let mut v_cold = V::Undef;
    let mut v_article = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_label = V::Undef;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_line = rt::lower(&rt::add(&rt::add(&rt::str(&{ let o624 = rt::get(&v_reading, rt::k(K + 7 /* text */))?; if rt::truthy(&o624) { o624 } else { rt::k(K + 6 /*  */).clone() } }), rt::k(K + 4 /*   */))?, &rt::str(&{ let o625 = rt::get(&v_reading, rt::k(K + 8 /* clean */))?; if rt::truthy(&o625) { o625 } else { rt::k(K + 6 /*  */).clone() } }))?)?;
    if { let mut r626 = false;
    'g626: for x627 in rt::iter(&rt::g(n::G__NOT_A_MACHINE))? {
    let v_word = x627;
    if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 5 /* \\b */), &v_word)?, rt::k(K + 5 /* \\b */))?, v_line.clone()], &[])?) { r626 = true; break 'g626; }
    }
r626 } {
        return Ok(rt::k(K + 6 /*  */).clone());
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G__OTHER_FAULT), "search", &[v_line.clone()], &[])?) && !rt::truthy(&crate::knowledge::lookup::the_thing_has_gone(&[v_reading.clone()])?)) {
        return Ok(rt::k(K + 6 /*  */).clone());
    }
    v_small = self::_named(&[v_line.clone(), rt::g(n::G_SMALL_APPLIANCES), V::None])?;
    v_cold = { let o629 = v_small.clone(); if rt::truthy(&o629) { o629 } else { { let o628 = self::_named(&[v_line.clone(), rt::g(n::G_WHITE_GOODS), V::None])?; if rt::truthy(&o628) { o628 } else { rt::k(K + 6 /*  */).clone() } } } };
    if ((rt::contains(&v_cold, rt::k(K + 277 /* fridge */))? || rt::contains(&v_cold, rt::k(K + 278 /* freezer */))?) && rt::truthy(&rt::method(&rt::g(n::G__COLD_STOP), "search", &[v_line.clone()], &[])?)) {
        return Ok(rt::k(K + 6 /*  */).clone());
    }
    if (!rt::truthy(&v_cold) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 279 /* \\b(machine|machines|appliance|appliances)\\b */).clone(), v_line.clone()], &[])?)) {
        return Ok(rt::k(K + 6 /*  */).clone());
    }
    if rt::truthy(&v_small) {
        v_article = if rt::contains(rt::k(K + 40 /* aeiou */), &rt::index(&v_small, &V::Int(0))?)? { rt::k(K + 41 /* an */).clone() } else { rt::k(K + 42 /* a */).clone() };
        return Ok(crate::compose::pick(&[V::list(vec![rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 280), &v_article)?, rt::k(K + 4 /*   */))?, &v_small)?, rt::k(K + 281))?, &v_small)?, rt::k(K + 282))?, rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 67 /* On  */), &v_article)?, rt::k(K + 4 /*   */))?, &v_small)?, rt::k(K + 283))?, &v_small)?, rt::k(K + 284))?]), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    v_thing = self::_named(&[v_line.clone(), rt::g(n::G_WHITE_GOODS), V::None])?;
    v_label = if rt::truthy(&v_thing) { rt::add(&v_thing, rt::k(K + 84 /* s */))? } else { rt::k(K + 285 /* machines */).clone() };
    return Ok(crate::compose::pick(&[V::list(vec![rt::add(&rt::add(rt::k(K + 286), &v_label)?, rt::k(K + 287))?, rt::add(&rt::add(rt::k(K + 288), &v_label)?, rt::k(K + 289))?]), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
}
static SIG__machine_broke: rt::Sig = rt::Sig { name: "_machine_broke", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Which part of which machine failed, and what to do about the part.
pub fn _machine_part(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_reading = V::Undef;
    let mut v_line = V::Undef;
    let mut v_part = V::Undef;
    let mut v_names = V::Undef;
    let mut v_machine = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_said_the_pump = V::Undef;
    let mut v_text = V::Undef;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_line = rt::add(&rt::add(rt::k(K + 4 /*   */), &rt::join(rt::k(K + 4 /*   */), { let mut l631: Vec<V> = Vec::new();
    for x632 in rt::iter(&{ let o633 = rt::get(&v_reading, rt::k(K + 3 /* words */))?; if rt::truthy(&o633) { o633 } else { V::list(vec![]) } })? {
    let v_word = x632;
    l631.push(rt::lower(&rt::str(&v_word))?);
    }
l631 })?)?, rt::k(K + 4 /*   */))?;
    v_part = rt::k(K + 6 /*  */).clone();
    'l635: for x634 in rt::iter(&rt::g(n::G__MACHINE_PARTS))? {
        v_names = x634;
        if { let mut r636 = false;
        'g636: for x637 in rt::iter(&v_names)? {
        let v_name = x637;
        if (rt::contains(&v_line, &rt::add(&rt::add(rt::k(K + 4 /*   */), &v_name)?, rt::k(K + 4 /*   */))?)? || rt::contains(&v_line, &rt::add(&rt::add(rt::k(K + 4 /*   */), &v_name)?, rt::k(K + 290 /* s  */))?)?) { r636 = true; break 'g636; }
        }
r636 } {
            v_part = rt::index(&v_names, &V::Int(0))?;
            break 'l635;
        }
    }
    if !rt::truthy(&v_part) {
        return Ok(V::None);
    }
    v_machine = { let o638 = self::_named(&[v_line.clone(), rt::g(n::G_WHITE_GOODS), rt::k(K + 6 /*  */).clone()])?; if rt::truthy(&o638) { o638 } else { self::_named(&[v_line.clone(), rt::k(K + 291).clone(), rt::k(K + 6 /*  */).clone()])? } };
    if !rt::truthy(&v_machine) {
        return Ok(rt::k(K + 6 /*  */).clone());
    }
    if (rt::eq_str(&v_part, "pump") && { let mut r639 = false;
    'g639: for x640 in rt::iter(&rt::g(n::G__DRYER_KINDS))? {
    let v_kind = x640;
    if rt::contains(&v_line, &v_kind)? { r639 = true; break 'g639; }
    }
r639 }) {
        v_rest = v_line.clone();
        'l642: for x641 in rt::iter(&rt::g(n::G__DRYER_KINDS))? {
            v_kind = x641;
            v_rest = rt::method(&v_rest, "replace", &[v_kind.clone(), rt::k(K + 4 /*   */).clone()], &[])?;
        }
        v_said_the_pump = V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 293 /* \\bpumps?\\b */).clone(), v_rest.clone()], &[])?));
        if (!rt::truthy(&v_said_the_pump) && !{ let mut r643 = false;
        'g643: for x644 in rt::iter(&rt::g(n::G__A_DRAIN_FAULT))? {
        let v_word = x644;
        if rt::contains(&v_line, &v_word)? { r643 = true; break 'g643; }
        }
r643 }) {
            return Ok(rt::k(K + 6 /*  */).clone());
        }
    }
    v_text = rt::index(&rt::g(n::G__MACHINE_PART_TEXT), &v_part)?;
    if rt::eq_str(&v_machine, "machine") {
        let z645 = rt::k(K + 294).clone();
        rt::iadd(&mut v_text, &z645)?;
    } else {
        let z646 = rt::add(&rt::add(rt::k(K + 295 /*  Yours is a  */), &v_machine)?, rt::k(K + 296))?;
        rt::iadd(&mut v_text, &z646)?;
    }
    return Ok(v_text.clone());
}
static SIG__machine_part: rt::Sig = rt::Sig { name: "_machine_part", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _the_washers_drain_has_its_own_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    v_line = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o650 = rt::get(&{ let o652 = v_understood.clone(); if rt::truthy(&o652) { o652 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o650) { o650 } else { { let o647 = rt::get(&{ let o649 = v_understood.clone(); if rt::truthy(&o649) { o649 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o647) { o647 } else { rt::k(K + 6 /*  */).clone() } } } }))?)?], &[])?;
    if !{ let mut r653 = false;
    'g653: for x654 in rt::iter(&rt::g(n::G__A_DRAIN_FAULT))? {
    let v_word = x654;
    if rt::contains(&v_line, &v_word)? { r653 = true; break 'g653; }
    }
r653 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!(rt::contains(&v_line, rt::k(K + 297 /* washing machine */))? || rt::contains(&v_line, rt::k(K + 298 /* washer */))?)));
}
static SIG__the_washers_drain_has_its_own_answer: rt::Sig = rt::Sig { name: "_the_washers_drain_has_its_own_answer", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A mower that will not start, a blunt blade, a filter or an oil change.
pub fn _mower(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_reading = V::Undef;
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    let mut v_line = V::Undef;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_said = V::list({ let mut l656: Vec<V> = Vec::new();
    for x657 in rt::iter(&{ let o658 = rt::get(&v_reading, rt::k(K + 3 /* words */))?; if rt::truthy(&o658) { o658 } else { V::list(vec![]) } })? {
    let v_word = x657;
    l656.push(rt::lower(&rt::str(&v_word))?);
    }
l656 });
    v_words = rt::b(B::set, &[v_said.clone()], &[])?;
    v_line = rt::add(&rt::add(rt::k(K + 4 /*   */), &rt::method(rt::k(K + 4 /*   */), "join", &[v_said.clone()], &[])?)?, rt::k(K + 4 /*   */))?;
    if { let mut r659 = false;
    'g659: for x660 in rt::iter(&rt::g(n::G__MOWER_CORDLESS))? {
    let v_phrase = x660;
    if rt::contains(&v_line, &rt::add(&rt::add(rt::k(K + 4 /*   */), &v_phrase)?, rt::k(K + 4 /*   */))?)? { r659 = true; break 'g659; }
    }
r659 } {
        return Ok(rt::k(K + 299).clone());
    }
    if { let mut r661 = false;
    'g661: for x662 in rt::iter(&rt::g(n::G__MOWER_BATTERY_BUY))? {
    let v_phrase = x662;
    if rt::contains(&v_line, &rt::add(&rt::add(rt::k(K + 4 /*   */), &v_phrase)?, rt::k(K + 4 /*   */))?)? { r661 = true; break 'g661; }
    }
r661 } {
        return Ok(rt::k(K + 300).clone());
    }
    if (rt::meets(&v_words, &rt::b(B::set, &[rt::g(n::G__MOWER_BATTERY)], &[])?)? || { let mut r663 = false;
    'g663: for x664 in rt::iter(&rt::g(n::G__MOWER_BATTERY))? {
    let v_phrase = x664;
    if rt::contains(&v_line, &rt::add(&rt::add(rt::k(K + 4 /*   */), &v_phrase)?, rt::k(K + 4 /*   */))?)? { r663 = true; break 'g663; }
    }
r663 }) {
        return Ok(rt::k(K + 301).clone());
    }
    if { let mut r665 = false;
    'g665: for x666 in rt::iter(&rt::g(n::G__MOWER_PETROL))? {
    let v_phrase = x666;
    if rt::contains(&v_line, &rt::add(&rt::add(rt::k(K + 4 /*   */), &v_phrase)?, rt::k(K + 4 /*   */))?)? { r665 = true; break 'g665; }
    }
r665 } {
        return Ok(rt::k(K + 302).clone());
    }
    if { let mut r667 = false;
    'g667: for x668 in rt::iter(&rt::g(n::G__MOWER_BLADE))? {
    let v_phrase = x668;
    if rt::contains(&v_line, &rt::add(&rt::add(rt::k(K + 4 /*   */), &v_phrase)?, rt::k(K + 4 /*   */))?)? { r667 = true; break 'g667; }
    }
r667 } {
        return Ok(rt::k(K + 303).clone());
    }
    if (rt::meets(&v_words, &rt::const_set(rt::k(K + 304), false))? || rt::contains(&v_line, rt::k(K + 305 /* change the oil */))?) {
        return Ok(rt::k(K + 306).clone());
    }
    return Ok(rt::k(K + 307).clone());
}
static SIG__mower: rt::Sig = rt::Sig { name: "_mower", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The craft named in the line, so a knitter is not read the sewing answer.
pub fn _read_pattern(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_reading = V::Undef;
    let mut v_line = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_meaning = V::Undef;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_line = rt::lower(&rt::add(&rt::add(&rt::str(&{ let o670 = rt::get(&v_reading, rt::k(K + 7 /* text */))?; if rt::truthy(&o670) { o670 } else { rt::k(K + 6 /*  */).clone() } }), rt::k(K + 4 /*   */))?, &rt::str(&{ let o671 = rt::get(&v_reading, rt::k(K + 8 /* clean */))?; if rt::truthy(&o671) { o671 } else { rt::k(K + 6 /*  */).clone() } }))?)?;
    v_kind = self::_named(&[v_line.clone(), rt::g(n::G_CRAFT_KINDS), rt::k(K + 308 /* knitting */).clone()])?;
    v_meaning = self::_named(&[v_line.clone(), rt::g(n::G_KNITTING_MEANINGS), rt::k(K + 6 /*  */).clone()])?;
    if rt::truthy(&v_meaning) {
        return Ok(v_meaning.clone());
    }
    if (rt::eq_str(&v_kind, "knitting") && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 309 /* \\bcast(?:ing)?\\s+on\\b */).clone(), v_line.clone()], &[])?)) {
        return Ok(crate::compose::pick(&[V::list(vec![rt::k(K + 310).clone(), rt::k(K + 311).clone()]), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    if rt::eq_str(&v_kind, "crochet") {
        return Ok(crate::compose::pick(&[V::list(vec![rt::k(K + 313).clone(), rt::k(K + 314).clone()]), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    if rt::eq_str(&v_kind, "sewing") {
        return Ok(crate::compose::pick(&[V::list(vec![rt::k(K + 316).clone(), rt::k(K + 317).clone()]), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    return Ok(crate::compose::pick(&[V::list(vec![rt::k(K + 318).clone(), rt::k(K + 319).clone()]), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
}
static SIG__read_pattern: rt::Sig = rt::Sig { name: "_read_pattern", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Not for a definition ("what is double knit wool") or a wish to take a craft up.
pub fn _start_craft_applies(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_line = V::Undef;
    v_line = rt::str(&{ let o675 = rt::get(&{ let o677 = v_reading.clone(); if rt::truthy(&o677) { o677 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o675) { o675 } else { { let o672 = rt::get(&{ let o674 = v_reading.clone(); if rt::truthy(&o674) { o674 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o672) { o672 } else { rt::k(K + 6 /*  */).clone() } } } });
    if rt::truthy(&rt::method(&rt::g(n::G__A_DEFINITION_ASK), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__A_GETTING_INTO), "search", &[v_line.clone()], &[])?)));
}
static SIG__start_craft_applies: rt::Sig = rt::Sig { name: "_start_craft_applies", params: &["reading"], positional: 1, vararg: false, kwarg: false };

/// The first small thing that finishes today, in the craft the line names.
pub fn _start_craft(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_reading = V::Undef;
    let mut v_line = V::Undef;
    let mut v_kind = V::Undef;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_line = rt::lower(&rt::add(&rt::add(&rt::str(&{ let o679 = rt::get(&v_reading, rt::k(K + 7 /* text */))?; if rt::truthy(&o679) { o679 } else { rt::k(K + 6 /*  */).clone() } }), rt::k(K + 4 /*   */))?, &rt::str(&{ let o680 = rt::get(&v_reading, rt::k(K + 8 /* clean */))?; if rt::truthy(&o680) { o680 } else { rt::k(K + 6 /*  */).clone() } }))?)?;
    v_kind = self::_named(&[v_line.clone(), rt::g(n::G_CRAFT_KINDS), rt::k(K + 308 /* knitting */).clone()])?;
    if rt::truthy(&rt::method(&rt::g(n::G__A_A_SOCK), "search", &[v_line.clone()], &[])?) {
        return Ok(crate::compose::pick(&[V::list(vec![rt::k(K + 320).clone(), rt::k(K + 321).clone()]), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_JOIN_WOOL), "search", &[v_line.clone()], &[])?) {
        return Ok(crate::compose::pick(&[V::list(vec![rt::k(K + 322).clone(), rt::k(K + 323).clone()]), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_IN_THE_ROUND), "search", &[v_line.clone()], &[])?) {
        return Ok(crate::compose::pick(&[V::list(vec![rt::k(K + 324).clone(), rt::k(K + 325).clone()]), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_SEWING_MACHINE), "search", &[v_line.clone()], &[])?) {
        return Ok(crate::compose::pick(&[V::list(vec![rt::k(K + 326).clone(), rt::k(K + 327).clone()]), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_THREAD_NEEDLE), "search", &[v_line.clone()], &[])?) {
        return Ok(crate::compose::pick(&[V::list(vec![rt::k(K + 328).clone(), rt::k(K + 329).clone()]), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_POM_POM), "search", &[v_line.clone()], &[])?) {
        return Ok(crate::compose::pick(&[V::list(vec![rt::k(K + 330).clone(), rt::k(K + 331).clone()]), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_PATCH), "search", &[v_line.clone()], &[])?) {
        return Ok(crate::compose::pick(&[V::list(vec![rt::k(K + 332).clone(), rt::k(K + 333).clone()]), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    if rt::eq_str(&v_kind, "sewing") {
        return Ok(crate::compose::pick(&[V::list(vec![rt::k(K + 334).clone(), rt::k(K + 335).clone()]), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_NEEDLE_SIZE), "search", &[v_line.clone()], &[])?) {
        return Ok(crate::compose::pick(&[V::list(vec![rt::k(K + 336).clone(), rt::k(K + 337).clone()]), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    if rt::eq_str(&v_kind, "crochet") {
        return Ok(crate::compose::pick(&[V::list(vec![rt::k(K + 338).clone(), rt::k(K + 339).clone()]), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_PURL), "search", &[v_line.clone()], &[])?) {
        return Ok(crate::compose::pick(&[V::list(vec![rt::k(K + 340).clone(), rt::k(K + 341).clone()]), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    return Ok(crate::compose::pick(&[V::list(vec![rt::k(K + 342).clone(), rt::k(K + 343).clone()]), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
}
static SIG__start_craft: rt::Sig = rt::Sig { name: "_start_craft", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// What the marks on a tape mean, and the one thing that makes the number wrong.
pub fn _read_tape(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    return Ok(crate::compose::pick(&[V::list(vec![rt::k(K + 344).clone(), rt::k(K + 345).clone()]), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
}
static SIG__read_tape: rt::Sig = rt::Sig { name: "_read_tape", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The bubble, the check in both directions, and the check on the tool itself.
pub fn _read_level(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_reading = V::Undef;
    let mut v_line = V::Undef;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_line = rt::lower(&rt::add(&rt::add(&rt::str(&{ let o682 = rt::get(&v_reading, rt::k(K + 7 /* text */))?; if rt::truthy(&o682) { o682 } else { rt::k(K + 6 /*  */).clone() } }), rt::k(K + 4 /*   */))?, &rt::str(&{ let o683 = rt::get(&v_reading, rt::k(K + 8 /* clean */))?; if rt::truthy(&o683) { o683 } else { rt::k(K + 6 /*  */).clone() } }))?)?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 346 /* \\blaser\\b */).clone(), v_line.clone()], &[])?) {
        return Ok(crate::compose::pick(&[V::list(vec![rt::k(K + 347).clone(), rt::k(K + 348).clone()]), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    return Ok(crate::compose::pick(&[V::list(vec![rt::k(K + 349).clone(), rt::k(K + 350).clone()]), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
}
static SIG__read_level: rt::Sig = rt::Sig { name: "_read_level", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A white ring or a water mark on its own is the stain card's question, not the scratch.
pub fn _not_only_a_white_mark(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_line = V::Undef;
    v_reading = if rt::isa(&v_reading, &[B::dict]) { v_reading.clone() } else { V::dict(rt::Dict::default()) };
    v_line = rt::lower(&rt::str(&{ let o687 = rt::get(&v_reading, rt::k(K + 7 /* text */))?; if rt::truthy(&o687) { o687 } else { { let o686 = rt::get(&v_reading, rt::k(K + 8 /* clean */))?; if rt::truthy(&o686) { o686 } else { { let o685 = rt::get(&v_reading, rt::k(K + 160 /* plain */))?; if rt::truthy(&o685) { o685 } else { rt::k(K + 6 /*  */).clone() } } } } } }))?;
    if { let mut r688 = false;
    'g688: for x689 in rt::iter(&rt::g(n::G_SCRATCH_WORDS))? {
    let v_word = x689;
    if rt::contains(&v_line, &v_word)? { r688 = true; break 'g688; }
    }
r688 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!{ let mut r690 = false;
    'g690: for x691 in rt::iter(&rt::g(n::G_WHITE_ONLY))? {
    let v_word = x691;
    if rt::contains(&v_line, &v_word)? { r690 = true; break 'g690; }
    }
r690 }));
}
static SIG__not_only_a_white_mark: rt::Sig = rt::Sig { name: "_not_only_a_white_mark", params: &["reading"], positional: 1, vararg: false, kwarg: false };

/// One appliance temperature, keyed by the appliance and asked about the heat of it.
pub fn _heat_row(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_names = a[0].clone();
    let mut v_slug = a[1].clone();
    let mut v_said = a[2].clone();
    return Ok(crate::knowledge::lookup::entry(&[rt::add(rt::k(K + 351 /* appliance-heat- */), &v_slug)?, V::tuple(vec![v_names.clone(), rt::g(n::G__HEAT_ASK)]), v_said.clone(), rt::g(n::G__HEAT_NOT_FOOD), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
}
static SIG__heat_row: rt::Sig = rt::Sig { name: "_heat_row", params: &["names", "slug", "said"], positional: 3, vararg: false, kwarg: false };

/// True unless the line asks whether to have a softener rather than how to fill one.
pub fn _not_the_buying_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o692 = rt::get(&{ let o694 = v_understood.clone(); if rt::truthy(&o694) { o694 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o692) { o692 } else { rt::k(K + 6 /*  */).clone() } }))?;
    if { let mut r695 = false;
    'g695: for x696 in rt::iter(&rt::g(n::G_A_SOFTENER_SALT_WORD))? {
    let v_word = x696;
    if rt::contains(&v_said, &v_word)? { r695 = true; break 'g695; }
    }
r695 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::truthy(&rt::b(B::re_search, &[rt::k(K + 352).clone(), v_said.clone()], &[])?)));
}
static SIG__not_the_buying_question: rt::Sig = rt::Sig { name: "_not_the_buying_question", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when one of the words is said as a word, or the phrase as a phrase.
///
/// A plain `word in said` reads "bath" out of "bathroom" and "hob" out of "hobby", so a
/// chipped tile in the bathroom was getting the enamel-bath repair. The words are matched
/// whole, and a phrase is matched as it is written.
pub fn _chip_says(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_word = V::Undef;
    'l698: for x697 in rt::iter(&v_words)? {
        v_word = x697;
        if rt::contains(&v_word, rt::k(K + 4 /*   */))? {
            if rt::contains(&v_said, &v_word)? {
                return Ok(V::Bool(true));
            }
        } else {
            if rt::truthy(&rt::b(B::re_search, &[rt::rem(rt::k(K + 353 /* \\b%s\\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, v_said.clone()], &[])?) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__chip_says: rt::Sig = rt::Sig { name: "_chip_says", params: &["said", "words"], positional: 2, vararg: false, kwarg: false };

/// The repair for a chip, by what has been chipped.
pub fn _a_chip_in_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o702 = rt::get(&{ let o704 = v_understood.clone(); if rt::truthy(&o704) { o704 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o702) { o702 } else { { let o699 = rt::get(&{ let o701 = v_understood.clone(); if rt::truthy(&o701) { o701 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o699) { o699 } else { rt::k(K + 6 /*  */).clone() } } } }))?;
    if rt::truthy(&self::_chip_says(&[v_said.clone(), rt::k(K + 354).clone()])?) {
        return Ok(rt::k(K + 355).clone());
    }
    if rt::truthy(&self::_chip_says(&[v_said.clone(), rt::k(K + 356).clone()])?) {
        return Ok(rt::k(K + 357).clone());
    }
    if rt::truthy(&self::_chip_says(&[v_said.clone(), rt::k(K + 358).clone()])?) {
        return Ok(rt::k(K + 359).clone());
    }
    if rt::truthy(&self::_chip_says(&[v_said.clone(), rt::k(K + 360).clone()])?) {
        return Ok(rt::k(K + 361).clone());
    }
    if rt::truthy(&self::_chip_says(&[v_said.clone(), rt::k(K + 362).clone()])?) {
        return Ok(rt::k(K + 363).clone());
    }
    if rt::truthy(&self::_chip_says(&[v_said.clone(), rt::k(K + 364).clone()])?) {
        return Ok(rt::k(K + 365).clone());
    }
    if rt::truthy(&self::_chip_says(&[v_said.clone(), rt::k(K + 366).clone()])?) {
        return Ok(rt::k(K + 367).clone());
    }
    if rt::truthy(&self::_chip_says(&[v_said.clone(), rt::k(K + 368).clone()])?) {
        return Ok(rt::k(K + 369).clone());
    }
    if rt::truthy(&self::_chip_says(&[v_said.clone(), rt::k(K + 370).clone()])?) {
        return Ok(rt::k(K + 371).clone());
    }
    return Ok(rt::k(K + 372).clone());
}
static SIG__a_chip_in_it: rt::Sig = rt::Sig { name: "_a_chip_in_it", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A leak, no heat, or an element that trips the fuse: three faults with three answers.
pub fn _hot_water_fault(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 4 /*   */), &rt::lower(&rt::str(&{ let o708 = rt::get(&{ let o710 = v_reading.clone(); if rt::truthy(&o710) { o710 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o708) { o708 } else { { let o705 = rt::get(&{ let o707 = v_reading.clone(); if rt::truthy(&o707) { o707 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o705) { o705 } else { rt::k(K + 6 /*  */).clone() } } } }))?)?, rt::k(K + 4 /*   */))?;
    if { let mut r711 = false;
    'g711: for x712 in rt::iter(&rt::g(n::G__HOT_FAULT_LEAK))? {
    let v_w = x712;
    if rt::contains(&v_said, &rt::add(&rt::add(rt::k(K + 4 /*   */), &v_w)?, rt::k(K + 4 /*   */))?)? { r711 = true; break 'g711; }
    }
r711 } {
        return Ok(rt::g(n::G__HOT_FAULT_LEAK_ANSWER));
    }
    if { let mut r713 = false;
    'g713: for x714 in rt::iter(&rt::g(n::G__HOT_FAULT_TEST))? {
    let v_w = x714;
    if rt::contains(&v_said, &rt::add(&rt::add(rt::k(K + 4 /*   */), &v_w)?, rt::k(K + 4 /*   */))?)? { r713 = true; break 'g713; }
    }
r713 } {
        return Ok(rt::g(n::G__HOT_FAULT_TEST_ANSWER));
    }
    if { let mut r715 = false;
    'g715: for x716 in rt::iter(rt::k(K + 373))? {
    let v_w = x716;
    if rt::contains(&v_said, &rt::add(&rt::add(rt::k(K + 4 /*   */), &v_w)?, rt::k(K + 4 /*   */))?)? { r715 = true; break 'g715; }
    }
r715 } {
        return Ok(rt::g(n::G__HOT_FAULT_TRIP_ANSWER));
    }
    return Ok(rt::g(n::G__HOT_FAULT_COLD_ANSWER));
}
static SIG__hot_water_fault: rt::Sig = rt::Sig { name: "_hot_water_fault", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// The machine a service question is about, or "" when it names none of ours.
pub fn _service_machine(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_name = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 4 /*   */), &rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::str(&{ let o717 = rt::get(&v_reading, rt::k(K + 8 /* clean */))?; if rt::truthy(&o717) { o717 } else { rt::k(K + 6 /*  */).clone() } }))?], &[])?)?, rt::k(K + 4 /*   */))?;
    'l719: for x718 in rt::iter(rt::k(K + 374))? {
        v_name = x718;
        if !rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 5 /* \\b */), &rt::b(B::re_escape, &[v_name.clone()], &[])?)?, rt::k(K + 39 /* s?\\b */))?, v_said.clone()], &[])?) {
            continue 'l719;
        }
        if rt::eq_str(&v_name, "washer") {
            return Ok(rt::k(K + 297 /* washing machine */).clone());
        }
        if rt::eq_str(&v_name, "dryer") {
            return Ok(rt::k(K + 159 /* tumble dryer */).clone());
        }
        return Ok(v_name.clone());
    }
    return Ok(rt::k(K + 6 /*  */).clone());
}
static SIG__service_machine: rt::Sig = rt::Sig { name: "_service_machine", params: &["reading"], positional: 1, vararg: false, kwarg: false };

/// The verdict, or the interval, for servicing the machine the line names.
pub fn _a_service_worth(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_asks = V::Undef;
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    let mut v_machine = V::Undef;
    let mut v_often = V::Undef;
    v_asks = rt::b(B::set, &[{ let o720 = rt::get(&v_reading, rt::k(K + 376 /* asks */))?; if rt::truthy(&o720) { o720 } else { rt::k(K + 95).clone() } }], &[])?;
    v_words = rt::b(B::set, &[{ let o721 = rt::get(&v_reading, rt::k(K + 3 /* words */))?; if rt::truthy(&o721) { o721 } else { rt::k(K + 95).clone() } }], &[])?;
    v_said = rt::str(&{ let o722 = rt::get(&v_reading, rt::k(K + 8 /* clean */))?; if rt::truthy(&o722) { o722 } else { rt::k(K + 6 /*  */).clone() } });
    if (rt::contains(&v_asks, rt::k(K + 377 /* how_much */))? || rt::contains(&v_said, rt::k(K + 378 /* how do i */))? || rt::contains(&v_said, rt::k(K + 379 /* how can i */))?) {
        return Ok(V::None);
    }
    if !(rt::meets(&v_asks, &rt::const_set(rt::k(K + 380), true))? || rt::contains(&v_words, rt::k(K + 381 /* worth */))? || rt::contains(&v_words, rt::k(K + 382 /* worthwhile */))? || rt::contains(&v_words, rt::k(K + 383 /* point */))?) {
        return Ok(V::None);
    }
    v_machine = self::_service_machine(&[v_reading.clone()])?;
    v_often = V::Bool((rt::contains(&v_asks, rt::k(K + 385 /* how_often */))? || rt::contains(&v_said, rt::k(K + 384 /* how often */))?));
    if rt::eq_str(&v_machine, "washing machine") {
        if rt::truthy(&v_often) {
            return Ok(rt::k(K + 386).clone());
        }
        return Ok(rt::k(K + 387).clone());
    }
    if rt::eq_str(&v_machine, "dishwasher") {
        if rt::truthy(&v_often) {
            return Ok(rt::k(K + 389).clone());
        }
        return Ok(rt::k(K + 390).clone());
    }
    if rt::eq_str(&v_machine, "tumble dryer") {
        if rt::truthy(&v_often) {
            return Ok(rt::k(K + 391).clone());
        }
        return Ok(rt::k(K + 392).clone());
    }
    if rt::contains(rt::k(K + 393), &v_machine)? {
        if rt::eq_str(&v_machine, "oven") {
            if rt::truthy(&v_often) {
                return Ok(rt::k(K + 394).clone());
            }
            return Ok(rt::k(K + 395).clone());
        }
        if rt::truthy(&v_often) {
            return Ok(rt::k(K + 396).clone());
        }
        return Ok(rt::k(K + 397).clone());
    }
    Ok(V::None)
}
static SIG__a_service_worth: rt::Sig = rt::Sig { name: "_a_service_worth", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// The word the line asks about, answered in the first sentence.
pub fn _property_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_text = V::Undef;
    let mut v_keys = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_key = V::Undef;
    v_words = V::list({ let mut l723: Vec<V> = Vec::new();
    for x724 in rt::iter(&{ let o725 = rt::get(&{ let o727 = v_understood.clone(); if rt::truthy(&o727) { o727 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* words */))?; if rt::truthy(&o725) { o725 } else { rt::k(K + 95).clone() } })? {
    let v_word = x724;
    l723.push(rt::lower(&rt::str(&v_word))?);
    }
l723 });
    v_text = rt::method(rt::k(K + 4 /*   */), "join", &[v_words.clone()], &[])?;
    'l729: for x728 in rt::iter(&rt::g(n::G__PROPERTY_WORDS))? {
        let w730 = x728;
        let u730 = rt::unpack(&w730, 2)?;
        v_keys = u730[0].clone();
        v_reply = u730[1].clone();
        'l732: for x731 in rt::iter(&v_keys)? {
            v_key = x731;
            if (!(rt::contains(&v_key, rt::k(K + 4 /*   */))? && rt::contains(&v_text, &v_key)?) && !rt::contains(&v_words, &v_key)?) {
                continue 'l732;
            }
            if (rt::contains(&rt::g(n::G_PROPERTY_SERVICE_WORDS), &v_key)? && !{ let mut r733 = false;
            'g733: for x734 in rt::iter(&rt::g(n::G_PROPERTY_SERVICE_CONTEXT))? {
            let v_word = x734;
            if (rt::contains(&v_words, &v_word)? || (rt::contains(&v_word, rt::k(K + 4 /*   */))? && rt::contains(&v_text, &v_word)?)) { r733 = true; break 'g733; }
            }
r733 }) {
                continue 'l732;
            }
            return Ok(v_reply.clone());
        }
    }
    return Ok(V::None);
}
static SIG__property_word: rt::Sig = rt::Sig { name: "_property_word", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the line is about spectacles rather than the glass somebody was drinking from.
pub fn _not_a_pair_of_glasses(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::join(rt::k(K + 4 /*   */), { let mut l735: Vec<V> = Vec::new();
    for x736 in rt::iter(rt::k(K + 398))? {
    let v_key = x736;
    l735.push(rt::str(&{ let o737 = rt::get(&{ let o739 = v_understood.clone(); if rt::truthy(&o739) { o739 } else { V::dict(rt::Dict::default()) } }, &v_key)?; if rt::truthy(&o737) { o737 } else { rt::k(K + 6 /*  */).clone() } }));
    }
l735 })?)?;
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__A_PAIR_OF_GLASSES), "search", &[v_said.clone()], &[])?)));
}
static SIG__not_a_pair_of_glasses: rt::Sig = rt::Sig { name: "_not_a_pair_of_glasses", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _keeping_paper(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    v_line = rt::add(&rt::add(rt::k(K + 4 /*   */), &rt::lower(&rt::str(&{ let o743 = rt::get(&{ let o745 = v_understood.clone(); if rt::truthy(&o745) { o745 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o743) { o743 } else { { let o740 = rt::get(&{ let o742 = v_understood.clone(); if rt::truthy(&o742) { o742 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o740) { o740 } else { rt::k(K + 6 /*  */).clone() } } } }))?)?, rt::k(K + 4 /*   */))?;
    if { let mut r746 = false;
    'g746: for x747 in rt::iter(&rt::g(n::G__PAPER_SMELL))? {
    let v_word = x747;
    if (rt::contains(&v_line, &rt::add(&rt::add(rt::k(K + 4 /*   */), &v_word)?, rt::k(K + 4 /*   */))?)? || rt::truthy(&rt::method(&rt::method(&v_line, "rstrip", &[], &[])?, "endswith", &[rt::add(rt::k(K + 4 /*   */), &v_word)?], &[])?)) { r746 = true; break 'g746; }
    }
r746 } {
        return Ok(rt::k(K + 399).clone());
    }
    if { let mut r748 = false;
    'g748: for x749 in rt::iter(&rt::g(n::G__PAPER_PHOTOS))? {
    let v_word = x749;
    if (rt::contains(&v_line, &rt::add(&rt::add(rt::k(K + 4 /*   */), &v_word)?, rt::k(K + 4 /*   */))?)? || rt::truthy(&rt::method(&rt::method(&v_line, "rstrip", &[], &[])?, "endswith", &[rt::add(rt::k(K + 4 /*   */), &v_word)?], &[])?)) { r748 = true; break 'g748; }
    }
r748 } {
        return Ok(rt::k(K + 400).clone());
    }
    return Ok(rt::k(K + 401).clone());
}
static SIG__keeping_paper: rt::Sig = rt::Sig { name: "_keeping_paper", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// False when the line is about a fence, a hedge or a garden wall rather than a party wall.
pub fn _not_a_boundary(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clean = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_clean = rt::str(&{ let o751 = rt::get(&v_understood, rt::k(K + 8 /* clean */))?; if rt::truthy(&o751) { o751 } else { { let o750 = rt::get(&v_understood, rt::k(K + 7 /* text */))?; if rt::truthy(&o750) { o750 } else { rt::k(K + 6 /*  */).clone() } } } });
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__A_BOUNDARY_THING), "search", &[v_clean.clone()], &[])?)));
}
static SIG__not_a_boundary: rt::Sig = rt::Sig { name: "_not_a_boundary", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _home_word_2(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    let mut v_keys = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_avoid = V::Undef;
    v_text = { let o752 = rt::get(&v_understood, rt::k(K + 8 /* clean */))?; if rt::truthy(&o752) { o752 } else { rt::k(K + 6 /*  */).clone() } };
    v_words = { let o753 = rt::get(&v_understood, rt::k(K + 3 /* words */))?; if rt::truthy(&o753) { o753 } else { V::list(vec![]) } };
    'l755: for x754 in rt::iter(&rt::g(n::G__HOME_WORDS_2))? {
        let w756 = x754;
        let u756 = rt::unpack(&w756, 3)?;
        v_keys = u756[0].clone();
        v_reply = u756[1].clone();
        v_avoid = u756[2].clone();
        if !{ let mut r757 = false;
        'g757: for x758 in rt::iter(&v_keys)? {
        let v_key = x758;
        if (rt::contains(&v_text, &v_key)? || rt::contains(&v_words, &v_key)?) { r757 = true; break 'g757; }
        }
r757 } {
            continue 'l755;
        }
        if { let mut r759 = false;
        'g759: for x760 in rt::iter(&v_avoid)? {
        let v_word = x760;
        if (rt::contains(&v_text, &v_word)? || rt::contains(&v_words, &v_word)?) { r759 = true; break 'g759; }
        }
r759 } {
            continue 'l755;
        }
        return Ok(v_reply.clone());
    }
    return Ok(V::None);
}
static SIG__home_word_2: rt::Sig = rt::Sig { name: "_home_word_2", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The value of a number as typed or as said ("3", "three"), or None.
pub fn _said_number(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_raw = a[0].clone();
    v_raw = rt::lower(&rt::strip(&rt::str(&{ let o761 = v_raw.clone(); if rt::truthy(&o761) { o761 } else { rt::k(K + 6 /*  */).clone() } }))?)?;
    if rt::contains(&rt::g(n::G__SAID_NUMBER), &v_raw)? {
        return Ok(rt::b(B::float, &[rt::index(&rt::g(n::G__SAID_NUMBER), &v_raw)?], &[])?);
    }
    let r762: Result<(), rt::Exc> = 't762: {
        return Ok(rt::tr!('t762, rt::b(B::float, &[rt::tr!('t762, rt::method(&v_raw, "replace", &[rt::k(K + 189 /* , */).clone(), rt::k(K + 6 /*  */).clone()], &[]))], &[])));
        Ok(())
    };
    if let Err(e762) = r762 {
        if e762.is(&[rt::Kind::ValueError]) {
            return Ok(V::None);
        } else
        {
        return Err(e762);
        }
    }
    unreachable!();
}
static SIG__said_number: rt::Sig = rt::Sig { name: "_said_number", params: &["raw"], positional: 1, vararg: false, kwarg: false };

/// A value in metres: the unit as a person writes it ("metres", "m", "ft"), default metres.
pub fn _in_metres(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_raw = a[0].clone();
    let mut v_unit = a[1].clone();
    let mut v_value = V::Undef;
    v_value = self::_said_number(&[v_raw.clone()])?;
    if rt::is_none(&v_value) {
        return Ok(V::None);
    }
    v_unit = rt::lower(&rt::strip(&rt::str(&{ let o763 = v_unit.clone(); if rt::truthy(&o763) { o763 } else { rt::k(K + 402 /* m */).clone() } }))?)?;
    return Ok(rt::mul(&v_value, &rt::method(&rt::g(n::G__METRE), "get", &[v_unit.clone(), rt::method(&rt::g(n::G__METRE), "get", &[rt::method(&v_unit, "rstrip", &[rt::k(K + 84 /* s */).clone()], &[])?, V::Float(1.0)], &[])?], &[])?)?);
}
static SIG__in_metres: rt::Sig = rt::Sig { name: "_in_metres", params: &["raw", "unit"], positional: 2, vararg: false, kwarg: false };

/// (area in square metres or None, one length or perimeter in metres or None) from the line.
///
/// A pair of sides is a room when both are a size a room is; "600 by 600" beside "300mm tiles"
/// is a tile, so it is read as the size of the thing being laid rather than of the floor, and a
/// line with only a tile size in it is left with no measurement to work from.
pub fn _measurements(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_first = V::Undef;
    let mut v_second = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_height_first = V::Undef;
    let mut v_run = V::Undef;
    let mut v_height = V::Undef;
    let mut v_value = V::Undef;
    let mut v_unit = V::Undef;
    'l765: for x764 in rt::iter(&rt::method(&rt::g(n::G__SIDE_BY_SIDE), "finditer", &[v_clean.clone()], &[])?)? {
        v_found = x764;
        v_first = self::_in_metres(&[rt::method(&v_found, "group", &[V::Int(1)], &[])?, rt::method(&v_found, "group", &[V::Int(2)], &[])?])?;
        v_second = self::_in_metres(&[rt::method(&v_found, "group", &[V::Int(3)], &[])?, { let o766 = rt::method(&v_found, "group", &[V::Int(4)], &[])?; if rt::truthy(&o766) { o766 } else { rt::method(&v_found, "group", &[V::Int(2)], &[])? } }])?;
        if (!rt::truthy(&v_first) || !rt::truthy(&v_second)) {
            continue 'l765;
        }
        if ({ let c767_0 = V::Float(0.3); let c767_1 = v_first.clone(); rt::le(&c767_0, &c767_1)? && { let c767_2 = V::Int(40); rt::le(&c767_1, &c767_2)? } } && { let c768_0 = V::Float(0.3); let c768_1 = v_second.clone(); rt::le(&c768_0, &c768_1)? && { let c768_2 = V::Int(40); rt::le(&c768_1, &c768_2)? } }) {
            return Ok(V::tuple(vec![rt::b(B::round, &[rt::mul(&v_first, &v_second)?, V::Int(2)], &[])?, rt::b(B::round, &[rt::mul(&V::Int(2), &rt::add(&v_first, &v_second)?)?, V::Int(2)], &[])?]));
        }
    }
    'l770: for x769 in rt::iter(&V::tuple(vec![V::tuple(vec![rt::g(n::G__A_LONG_AND_HIGH), V::Bool(false)]), V::tuple(vec![rt::g(n::G__A_HIGH_AND_LONG), V::Bool(true)])]))? {
        let w771 = x769;
        let u771 = rt::unpack(&w771, 2)?;
        v_pattern = u771[0].clone();
        v_height_first = u771[1].clone();
        v_found = rt::method(&v_pattern, "search", &[v_clean.clone()], &[])?;
        if !rt::truthy(&v_found) {
            continue 'l770;
        }
        v_first = self::_in_metres(&[rt::method(&v_found, "group", &[V::Int(1)], &[])?, rt::method(&v_found, "group", &[V::Int(2)], &[])?])?;
        v_second = self::_in_metres(&[rt::method(&v_found, "group", &[V::Int(3)], &[])?, rt::method(&v_found, "group", &[V::Int(4)], &[])?])?;
        if (!rt::truthy(&v_first) || !rt::truthy(&v_second)) {
            continue 'l770;
        }
        let w772 = if rt::truthy(&v_height_first) { V::tuple(vec![v_second.clone(), v_first.clone()]) } else { V::tuple(vec![v_first.clone(), v_second.clone()]) };
        let u772 = rt::unpack(&w772, 2)?;
        v_run = u772[0].clone();
        v_height = u772[1].clone();
        if ({ let c773_0 = V::Float(0.3); let c773_1 = v_run.clone(); rt::le(&c773_0, &c773_1)? && { let c773_2 = V::Int(40); rt::le(&c773_1, &c773_2)? } } && { let c774_0 = V::Float(0.3); let c774_1 = v_height.clone(); rt::le(&c774_0, &c774_1)? && { let c774_2 = V::Int(40); rt::le(&c774_1, &c774_2)? } }) {
            return Ok(V::tuple(vec![rt::b(B::round, &[rt::mul(&v_run, &v_height)?, V::Int(2)], &[])?, rt::b(B::round, &[v_run.clone(), V::Int(2)], &[])?]));
        }
    }
    v_found = rt::method(&rt::g(n::G__A_SQUARE), "search", &[v_clean.clone()], &[])?;
    if rt::truthy(&v_found) {
        v_value = self::_said_number(&[rt::method(&v_found, "group", &[V::Int(1)], &[])?])?;
        v_unit = { let o776 = rt::method(&v_found, "group", &[V::Int(2)], &[])?; if rt::truthy(&o776) { o776 } else { { let o775 = rt::method(&v_found, "group", &[V::Int(3)], &[])?; if rt::truthy(&o775) { o775 } else { rt::k(K + 402 /* m */).clone() } } } };
        if rt::truthy(&v_value) {
            return Ok(V::tuple(vec![rt::b(B::round, &[rt::mul(&v_value, &rt::pow(&self::_in_metres(&[V::Int(1), v_unit.clone()])?, &V::Int(2))?)?, V::Int(2)], &[])?, V::None]));
        }
    }
    v_found = rt::method(&rt::g(n::G__A_LENGTH), "search", &[v_clean.clone()], &[])?;
    if rt::truthy(&v_found) {
        v_value = self::_in_metres(&[rt::method(&v_found, "group", &[V::Int(1)], &[])?, rt::method(&v_found, "group", &[V::Int(2)], &[])?])?;
        if rt::truthy(&v_value) {
            return Ok(V::tuple(vec![V::None, rt::b(B::round, &[v_value.clone(), V::Int(2)], &[])?]));
        }
    }
    return Ok(rt::k(K + 403).clone());
}
static SIG__measurements: rt::Sig = rt::Sig { name: "_measurements", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The ceiling height the line names in metres, or None.
pub fn _the_ceiling(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_pattern = V::Undef;
    let mut v_found = V::Undef;
    let mut v_value = V::Undef;
    'l778: for x777 in rt::iter(&V::tuple(vec![rt::g(n::G__A_CEILING_BEFORE), rt::g(n::G__A_CEILING_AFTER)]))? {
        v_pattern = x777;
        v_found = rt::method(&v_pattern, "search", &[v_clean.clone()], &[])?;
        if !rt::truthy(&v_found) {
            continue 'l778;
        }
        v_value = self::_in_metres(&[rt::method(&v_found, "group", &[V::Int(1)], &[])?, rt::method(&v_found, "group", &[V::Int(2)], &[])?])?;
        if (rt::truthy(&v_value) && { let c779_0 = V::Float(1.8); let c779_1 = v_value.clone(); rt::le(&c779_0, &c779_1)? && { let c779_2 = V::Int(5); rt::le(&c779_1, &c779_2)? } }) {
            return Ok(rt::b(B::round, &[v_value.clone(), V::Int(2)], &[])?);
        }
    }
    return Ok(V::None);
}
static SIG__the_ceiling: rt::Sig = rt::Sig { name: "_the_ceiling", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// (square metres to paint, the ceiling height used or None, what is painted) from the line.
///
/// A wall said with two dimensions gives its own area: "a wall 6 metres long and 2.5 high" is
/// 15 square metres. A room said as two sides gives the floor area and the perimeter, and what
/// is painted is the perimeter times the ceiling height - the height the line names, or 2.4m
/// when it names none, which is what the paint card's own worked example assumes. An area
/// already worked out ("a 15 square metre wall") or a ceiling said as two sides is one flat
/// surface, so its own area is what wants the paint. A follow-up that leaves the size out ("and
/// how much paint for that") is sized by the turn that gave it, the way the tile and slab rows
/// already are. A line with no size anywhere gets nothing, and the paint row answers that one
/// with the method.
///
/// The third thing is what the figure is about, because a ceiling is not a room's walls: "how
/// much paint for a ceiling 4m by 3m" is 12 square metres over the head, not 14 metres round
/// times a ceiling height read off the ceiling's own width.
pub fn _wall_area(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_earlier = V::Undef;
    let mut v_remembered = V::Undef;
    let mut v_text = V::Undef;
    let mut v_area = V::Undef;
    let mut v_run = V::Undef;
    let mut v_ceiling = V::Undef;
    v_clean = self::_the_line(&[v_understood.clone()])?;
    v_earlier = V::None;
    if !rt::truthy(&rt::b(B::any, &[self::_measurements(&[v_clean.clone()])?], &[])?) {
        v_remembered = if rt::truthy(&v_memory) { self::_the_size_said_before(&[v_memory.clone(), v_clean.clone()])? } else { V::None };
        v_earlier = if rt::truthy(&v_remembered) { rt::lower(&rt::str(&rt::index(&v_remembered, &V::Int(2))?))? } else { V::None };
    }
    'l781: for x780 in rt::iter(&V::tuple(vec![v_clean.clone(), v_earlier.clone()]))? {
        v_text = x780;
        if !rt::truthy(&v_text) {
            continue 'l781;
        }
        let w782 = self::_measurements(&[v_text.clone()])?;
        let u782 = rt::unpack(&w782, 2)?;
        v_area = u782[0].clone();
        v_run = u782[1].clone();
        if (!rt::truthy(&v_area) && !rt::truthy(&v_run)) {
            continue 'l781;
        }
        if (rt::truthy(&rt::method(&rt::g(n::G__A_LONG_AND_HIGH), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_HIGH_AND_LONG), "search", &[v_text.clone()], &[])?)) {
            return Ok(if rt::truthy(&v_area) { V::tuple(vec![v_area.clone(), V::None, rt::k(K + 404 /* wall */).clone()]) } else { rt::k(K + 405).clone() });
        }
        if (rt::truthy(&v_area) && rt::is_none(&v_run)) {
            return Ok(V::tuple(vec![v_area.clone(), V::None, rt::k(K + 404 /* wall */).clone()]));
        }
        if (!rt::truthy(&v_area) || !rt::truthy(&v_run)) {
            return Ok(rt::k(K + 405).clone());
        }
        if (rt::truthy(&rt::method(&rt::g(n::G__A_CEILING_THING), "search", &[v_text.clone()], &[])?) && rt::is_none(&self::_the_ceiling(&[v_text.clone()])?) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 406 /* \\brooms?\\b|\\bwalls?\\b */).clone(), v_text.clone()], &[])?)) {
            return Ok(V::tuple(vec![v_area.clone(), V::None, rt::k(K + 407 /* ceiling */).clone()]));
        }
        if (rt::truthy(&rt::method(&rt::g(n::G__ONE_SURFACE), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__A_ROOM), "search", &[v_text.clone()], &[])?)) {
            return Ok(V::tuple(vec![v_area.clone(), V::None, rt::k(K + 404 /* wall */).clone()]));
        }
        v_ceiling = { let o783 = self::_the_ceiling(&[v_text.clone()])?; if rt::truthy(&o783) { o783 } else { rt::g(n::G__DEFAULT_CEILING) } };
        return Ok(V::tuple(vec![rt::b(B::round, &[rt::mul(&v_run, &v_ceiling)?, V::Int(2)], &[])?, v_ceiling.clone(), rt::k(K + 2 /* room */).clone()]));
    }
    return Ok(rt::k(K + 405).clone());
}
static SIG__wall_area: rt::Sig = rt::Sig { name: "_wall_area", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

/// The line as typed, or as tidied when there is nothing typed.
///
/// The typed line comes first: the tidied one repairs a wrong word, but it also writes a
/// number it reads as a homophone the other way round ("a 5 by 4 lawn" came back as "a 5 by
/// for lawn"), and a measurement is the one thing this row cannot do without.
pub fn _the_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_reading = V::Undef;
    v_reading = { let o785 = v_understood.clone(); if rt::truthy(&o785) { o785 } else { V::dict(rt::Dict::default()) } };
    return Ok(rt::lower(&rt::str(&{ let o788 = rt::get(&v_reading, rt::k(K + 8 /* clean */))?; if rt::truthy(&o788) { o788 } else { { let o787 = rt::get(&v_reading, rt::k(K + 160 /* plain */))?; if rt::truthy(&o787) { o787 } else { { let o786 = rt::get(&v_reading, rt::k(K + 7 /* text */))?; if rt::truthy(&o786) { o786 } else { rt::k(K + 6 /*  */).clone() } } } } } }))?);
}
static SIG__the_line: rt::Sig = rt::Sig { name: "_the_line", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// (width, height) of the one wall the line gives, or (None, None).
///
/// Wallpaper is counted in drops along the wall, so the paper row needs the width rather than the
/// area the paint row works with: "a wall 1m by 1m" is two drops of a 52cm roll, and a wall 6
/// metres long and 2.5 high is twelve. The pair is read here the way `_measurements` reads it,
/// but kept as the two sides rather than turned into an area and a perimeter, which is what a
/// room needs. A room is not a wall, and a wall said only as an area has no width to count along,
/// so both of those keep the method the card teaches.
pub fn _wall_width_and_height(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_text = V::Undef;
    let mut v_carried = V::Undef;
    let mut v_remembered = V::Undef;
    let mut v_found = V::Undef;
    let mut v_first = V::Undef;
    let mut v_second = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_height_first = V::Undef;
    let mut v_width = V::Undef;
    let mut v_height = V::Undef;
    v_clean = self::_the_line(&[v_understood.clone()])?;
    let p789_0 = v_clean.clone();
    let p789_1 = V::Bool(false);
    v_text = p789_0;
    v_carried = p789_1;
    if !rt::truthy(&rt::b(B::any, &[self::_measurements(&[v_clean.clone()])?], &[])?) {
        v_remembered = if rt::truthy(&v_memory) { self::_the_size_said_before(&[v_memory.clone(), v_clean.clone()])? } else { V::None };
        let p790_0 = if rt::truthy(&v_remembered) { rt::lower(&rt::str(&rt::index(&v_remembered, &V::Int(2))?))? } else { rt::k(K + 6 /*  */).clone() };
        let p790_1 = V::Bool(true);
        v_text = p790_0;
        v_carried = p790_1;
    }
    if !rt::truthy(&v_text) {
        return Ok(rt::k(K + 403).clone());
    }
    if !rt::truthy(&v_carried) {
        if (rt::truthy(&rt::method(&rt::g(n::G__A_CEILING_THING), "search", &[v_text.clone()], &[])?) && rt::is_none(&self::_the_ceiling(&[v_text.clone()])?)) {
            return Ok(rt::k(K + 403).clone());
        }
        if (!rt::truthy(&rt::method(&rt::g(n::G__ONE_SURFACE), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_ROOM), "search", &[v_text.clone()], &[])?)) {
            return Ok(rt::k(K + 403).clone());
        }
    }
    'l792: for x791 in rt::iter(&rt::method(&rt::g(n::G__SIDE_BY_SIDE), "finditer", &[v_text.clone()], &[])?)? {
        v_found = x791;
        v_first = self::_in_metres(&[rt::method(&v_found, "group", &[V::Int(1)], &[])?, rt::method(&v_found, "group", &[V::Int(2)], &[])?])?;
        v_second = self::_in_metres(&[rt::method(&v_found, "group", &[V::Int(3)], &[])?, { let o793 = rt::method(&v_found, "group", &[V::Int(4)], &[])?; if rt::truthy(&o793) { o793 } else { rt::method(&v_found, "group", &[V::Int(2)], &[])? } }])?;
        if (rt::truthy(&v_first) && rt::truthy(&v_second) && { let c794_0 = V::Float(0.3); let c794_1 = v_first.clone(); rt::le(&c794_0, &c794_1)? && { let c794_2 = V::Int(40); rt::le(&c794_1, &c794_2)? } } && { let c795_0 = V::Float(0.3); let c795_1 = v_second.clone(); rt::le(&c795_0, &c795_1)? && { let c795_2 = V::Int(40); rt::le(&c795_1, &c795_2)? } }) {
            return Ok(V::tuple(vec![rt::b(B::round, &[v_first.clone(), V::Int(2)], &[])?, rt::b(B::round, &[v_second.clone(), V::Int(2)], &[])?]));
        }
    }
    'l797: for x796 in rt::iter(&V::tuple(vec![V::tuple(vec![rt::g(n::G__A_LONG_AND_HIGH), V::Bool(false)]), V::tuple(vec![rt::g(n::G__A_HIGH_AND_LONG), V::Bool(true)])]))? {
        let w798 = x796;
        let u798 = rt::unpack(&w798, 2)?;
        v_pattern = u798[0].clone();
        v_height_first = u798[1].clone();
        v_found = rt::method(&v_pattern, "search", &[v_text.clone()], &[])?;
        if !rt::truthy(&v_found) {
            continue 'l797;
        }
        v_first = self::_in_metres(&[rt::method(&v_found, "group", &[V::Int(1)], &[])?, rt::method(&v_found, "group", &[V::Int(2)], &[])?])?;
        v_second = self::_in_metres(&[rt::method(&v_found, "group", &[V::Int(3)], &[])?, rt::method(&v_found, "group", &[V::Int(4)], &[])?])?;
        if (!rt::truthy(&v_first) || !rt::truthy(&v_second)) {
            continue 'l797;
        }
        let w799 = if rt::truthy(&v_height_first) { V::tuple(vec![v_second.clone(), v_first.clone()]) } else { V::tuple(vec![v_first.clone(), v_second.clone()]) };
        let u799 = rt::unpack(&w799, 2)?;
        v_width = u799[0].clone();
        v_height = u799[1].clone();
        if ({ let c800_0 = V::Float(0.3); let c800_1 = v_width.clone(); rt::le(&c800_0, &c800_1)? && { let c800_2 = V::Int(40); rt::le(&c800_1, &c800_2)? } } && { let c801_0 = V::Float(0.3); let c801_1 = v_height.clone(); rt::le(&c801_0, &c801_1)? && { let c801_2 = V::Int(40); rt::le(&c801_1, &c801_2)? } }) {
            return Ok(V::tuple(vec![rt::b(B::round, &[v_width.clone(), V::Int(2)], &[])?, rt::b(B::round, &[v_height.clone(), V::Int(2)], &[])?]));
        }
    }
    return Ok(rt::k(K + 403).clone());
}
static SIG__wall_width_and_height: rt::Sig = rt::Sig { name: "_wall_width_and_height", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

/// (area, run, the earlier line) when this line leaves the size out and the chat gave it.
///
/// "and how much grout for that" is the same floor as the turn before, and asking for its
/// length and width again reads as if the bot had not listened. Only a line that names no size
/// of its own is filled in, and only from the last few turns.
pub fn _the_size_said_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_clean = a[1].clone();
    let mut v_area = V::Undef;
    let mut v_run = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_before = V::Undef;
    let mut v_before_run = V::Undef;
    let w802 = self::_measurements(&[v_clean.clone()])?;
    let u802 = rt::unpack(&w802, 2)?;
    v_area = u802[0].clone();
    v_run = u802[1].clone();
    if (rt::truthy(&v_area) || rt::truthy(&v_run)) {
        return Ok(V::None);
    }
    'l807: for x803 in rt::iter(&rt::b(B::reversed, &[rt::slice(&{ let o804 = rt::get(&{ let o806 = v_memory.clone(); if rt::truthy(&o806) { o806 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 49 /* turns */))?; if rt::truthy(&o804) { o804 } else { V::list(vec![]) } }, &V::Int(-4), &V::None, &V::None)?], &[])?)? {
        v_turn = x803;
        v_said = rt::str(&{ let o808 = rt::get(&v_turn, rt::k(K + 50 /* user */))?; if rt::truthy(&o808) { o808 } else { rt::k(K + 6 /*  */).clone() } });
        if !rt::truthy(&v_said) {
            continue 'l807;
        }
        let w809 = self::_measurements(&[rt::lower(&v_said)?])?;
        let u809 = rt::unpack(&w809, 2)?;
        v_before = u809[0].clone();
        v_before_run = u809[1].clone();
        if (rt::truthy(&v_before) || rt::truthy(&v_before_run)) {
            return Ok(V::tuple(vec![v_before.clone(), v_before_run.clone(), rt::strip(&v_said)?]));
        }
    }
    return Ok(V::None);
}
static SIG__the_size_said_before: rt::Sig = rt::Sig { name: "_the_size_said_before", params: &["memory", "clean"], positional: 2, vararg: false, kwarg: false };

/// A follow-up that leaves the size out is sized by the line before it.
///
/// "and how much grout for that" is the same floor as the turn before; asking for its length
/// and width again reads as if the bot had not listened. A line that names its own size is
/// left alone, and the size is only read from the four turns before this one.
pub fn _sized_by_the_chat_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_answered = V::Undef;
    v_answered = { static SIG: rt::Sig = rt::Sig { name: "answered", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; let v_reply = v_reply.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_earlier = V::Undef;
    let mut v_under = V::Undef;
    v_earlier = self::_the_size_said_before(&[v_memory.clone(), self::_the_line(&[v_understood.clone()])?])?;
    if rt::truthy(&v_earlier) {
        v_under = rt::b(B::dict, &[{ let o811 = v_understood.clone(); if rt::truthy(&o811) { o811 } else { V::dict(rt::Dict::default()) } }], &[])?;
        let w813 = rt::strip(&{ let mut s812 = String::new(); rt::push_str(&mut s812, &self::_the_line(&[v_understood.clone()])?); s812.push_str(" "); rt::push_str(&mut s812, &rt::index(&v_earlier, &V::Int(2))?); V::from(s812) })?;
        rt::set_index(&v_under, rt::k(K + 8 /* clean */), w813)?;
        return Ok(rt::call(&v_reply.clone(), &[v_memory.clone(), v_under.clone()], &[])?);
    }
    return Ok(rt::call(&v_reply.clone(), &[v_memory.clone(), v_understood.clone()], &[])?);
}) };
    let w814 = rt::b(B::getattr_, &[v_reply.clone(), rt::k(K + 408 /* __name__ */).clone(), rt::k(K + 409 /* answered */).clone()], &[])?;
    rt::setattr(&v_answered, "__name__", w814)?;
    let w815 = rt::b(B::getattr_, &[v_reply.clone(), rt::k(K + 410 /* __doc__ */).clone(), V::None], &[])?;
    rt::setattr(&v_answered, "__doc__", w815)?;
    return Ok(v_answered.clone());
}
static SIG__sized_by_the_chat_before: rt::Sig = rt::Sig { name: "_sized_by_the_chat_before", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// The word for the thing being measured, as the line named it, or the row's own default.
pub fn _the_surface(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_default = a[1].clone();
    let mut v_word = V::Undef;
    let mut v_said = V::Undef;
    'l817: for x816 in rt::iter(&rt::g(n::G__SURFACE_WORD))? {
        let w818 = x816;
        let u818 = rt::unpack(&w818, 2)?;
        v_word = u818[0].clone();
        v_said = u818[1].clone();
        if rt::truthy(&rt::b(B::re_search, &[{ let mut s819 = String::new(); s819.push_str("\\b"); rt::push_str(&mut s819, &v_word); s819.push_str("\\b"); V::from(s819) }, v_clean.clone()], &[])?) {
            return Ok(v_said.clone());
        }
    }
    return Ok(v_default.clone());
}
static SIG__the_surface: rt::Sig = rt::Sig { name: "_the_surface", params: &["clean", "default"], positional: 2, vararg: false, kwarg: false };

/// The size of the tile or slab being laid, when the line names one: "600 by 600 tiles".
///
/// A pair too small to be a room is the piece being laid, not the surface it goes on, which is
/// how "how many 600 by 600 tiles for a 3 by 2 metre floor" asks two things at once.
pub fn _a_lay_size(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_first = V::Undef;
    let mut v_second = V::Undef;
    'l821: for x820 in rt::iter(&rt::method(&rt::g(n::G__SIDE_BY_SIDE), "finditer", &[v_clean.clone()], &[])?)? {
        v_found = x820;
        v_first = self::_in_metres(&[rt::method(&v_found, "group", &[V::Int(1)], &[])?, rt::method(&v_found, "group", &[V::Int(2)], &[])?])?;
        v_second = self::_in_metres(&[rt::method(&v_found, "group", &[V::Int(3)], &[])?, { let o822 = rt::method(&v_found, "group", &[V::Int(4)], &[])?; if rt::truthy(&o822) { o822 } else { rt::method(&v_found, "group", &[V::Int(2)], &[])? } }])?;
        if (!rt::truthy(&v_first) || !rt::truthy(&v_second)) {
            continue 'l821;
        }
        if (!(rt::truthy(&rt::method(&v_found, "group", &[V::Int(2)], &[])?) || rt::truthy(&rt::method(&v_found, "group", &[V::Int(4)], &[])?)) && { let c823_0 = V::Float(1.5); let c823_1 = v_first.clone(); rt::lt(&c823_0, &c823_1)? && { let c823_2 = V::Int(3000); rt::le(&c823_1, &c823_2)? } }) {
            let p824_0 = rt::div(&v_first, &V::Int(1000))?;
            let p824_1 = rt::div(&v_second, &V::Int(1000))?;
            v_first = p824_0;
            v_second = p824_1;
        }
        if ({ let c825_0 = V::Float(0.05); let c825_1 = v_first.clone(); rt::le(&c825_0, &c825_1)? && { let c825_2 = V::Float(1.5); rt::le(&c825_1, &c825_2)? } } && { let c826_0 = V::Float(0.05); let c826_1 = v_second.clone(); rt::le(&c826_0, &c826_1)? && { let c826_2 = V::Float(1.5); rt::le(&c826_1, &c826_2)? } }) {
            return Ok(V::tuple(vec![v_first.clone(), v_second.clone()]));
        }
    }
    return Ok(V::None);
}
static SIG__a_lay_size: rt::Sig = rt::Sig { name: "_a_lay_size", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// A tile or slab size said the way it is sold: 300mm by 300mm, 4.8m by 145mm.
pub fn _a_piece(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_size = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_value = V::Undef;
    v_said = V::list(vec![]);
    'l828: for x827 in rt::iter(&v_size)? {
        v_value = x827;
        if rt::lt(&v_value, &V::Int(1))? {
            let _ = rt::method(&v_said, "append", &[{ let mut s829 = String::new(); rt::push_str(&mut s829, &rt::call(&rt::g(n::G__said), &[rt::b(B::round, &[rt::mul(&v_value, &V::Int(1000))?], &[])?], &[])?); s829.push_str("mm"); V::from(s829) }], &[])?;
        } else {
            let _ = rt::method(&v_said, "append", &[{ let mut s830 = String::new(); rt::push_format(&mut s830, &v_value, &{ let mut s831 = String::new(); s831.push_str("g"); V::from(s831) })?; s830.push_str("m"); V::from(s830) }], &[])?;
        }
    }
    return Ok(rt::method(rt::k(K + 411 /*  by  */), "join", &[v_said.clone()], &[])?);
}
static SIG__a_piece: rt::Sig = rt::Sig { name: "_a_piece", params: &["size"], positional: 1, vararg: false, kwarg: false };

/// A whole number of things to buy: you cannot buy part of a tile.
pub fn _up(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    return Ok(rt::b(B::int, &[rt::neg(&rt::floor_div(&rt::neg(&v_value)?, &V::Int(1))?)?], &[])?);
}
static SIG__up: rt::Sig = rt::Sig { name: "_up", params: &["value"], positional: 1, vararg: false, kwarg: false };

/// A whole count the way a person says it, without a needless ".0".
pub fn _said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    return Ok({ let mut s832 = String::new(); rt::push_format(&mut s832, &rt::b(B::int, &[rt::b(B::round, &[v_value.clone()], &[])?], &[])?, &{ let mut s833 = String::new(); s833.push_str(","); V::from(s833) })?; V::from(s832) });
}
static SIG__said: rt::Sig = rt::Sig { name: "_said", params: &["value"], positional: 1, vararg: false, kwarg: false };

/// The boxes of a dozen the tiles come to, said the way it is said: "around 7 boxes".
pub fn _boxes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_tiles = a[0].clone();
    let mut v_boxes = V::Undef;
    v_boxes = self::_up(&[rt::div(&v_tiles, &V::Int(12))?])?;
    return Ok(rt::strip(&{ let mut s834 = String::new(); rt::push_str(&mut s834, &if rt::gt(&v_boxes, &V::Int(1))? { rt::k(K + 412 /* around */).clone() } else { rt::k(K + 6 /*  */).clone() }); s834.push_str(" "); rt::push_str(&mut s834, &self::_counted(&[v_boxes.clone(), rt::k(K + 413 /* box */).clone(), rt::k(K + 414 /* boxes */).clone()])?); s834.push_str(" of a dozen"); V::from(s834) })?);
}
static SIG__boxes: rt::Sig = rt::Sig { name: "_boxes", params: &["tiles"], positional: 1, vararg: false, kwarg: false };

/// A count with its thing, in the number the sentence needs: "1 tile", "74 tiles".
pub fn _counted(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_count = a[0].clone();
    let mut v_thing = a[1].clone();
    let mut v_many = a[2].clone();
    if rt::eq(&rt::b(B::round, &[v_count.clone()], &[])?, &V::Int(1)) {
        return Ok({ let mut s835 = String::new(); s835.push_str("1 "); rt::push_str(&mut s835, &v_thing); V::from(s835) });
    }
    return Ok({ let mut s836 = String::new(); rt::push_str(&mut s836, &rt::call(&rt::g(n::G__said), &[v_count.clone()], &[])?); s836.push_str(" "); rt::push_str(&mut s836, &{ let o837 = v_many.clone(); if rt::truthy(&o837) { o837 } else { rt::add(&v_thing, rt::k(K + 84 /* s */))? } }); V::from(s836) });
}
static SIG__counted: rt::Sig = rt::Sig { name: "_counted", params: &["count", "thing", "many"], positional: 3, vararg: false, kwarg: false };

/// Six square metres" - the area said back, so the arithmetic is the person's own.
pub fn _about_the_area(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_area = a[0].clone();
    if rt::eq(&rt::b(B::round, &[v_area.clone(), V::Int(1)], &[])?, &V::Int(1)) {
        return Ok(rt::k(K + 415 /* One square metre */).clone());
    }
    if !rt::eq(&v_area, &rt::b(B::int, &[v_area.clone()], &[])?) {
        return Ok({ let mut s838 = String::new(); rt::push_format(&mut s838, &v_area, &{ let mut s839 = String::new(); s839.push_str("g"); V::from(s839) })?; s838.push_str(" square metres"); V::from(s838) });
    }
    return Ok({ let mut s840 = String::new(); rt::push_str(&mut s840, &rt::call(&rt::g(n::G__said), &[v_area.clone()], &[])?); s840.push_str(" square metres"); V::from(s840) });
}
static SIG__about_the_area: rt::Sig = rt::Sig { name: "_about_the_area", params: &["area"], positional: 1, vararg: false, kwarg: false };

pub fn _how_many_tiles(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_area = V::Undef;
    let mut v__ = V::Undef;
    let mut v_size = V::Undef;
    let mut v_in_boxes = V::Undef;
    let mut v_count = V::Undef;
    let mut v_buy = V::Undef;
    let mut v_per = V::Undef;
    v_clean = self::_the_line(&[v_understood.clone()])?;
    let w841 = self::_measurements(&[v_clean.clone()])?;
    let u841 = rt::unpack(&w841, 2)?;
    v_area = u841[0].clone();
    v__ = u841[1].clone();
    v_size = self::_a_lay_size(&[v_clean.clone()])?;
    v_in_boxes = V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 416 /* \\b(?:in|per|a|one) box\\b|\\bboxes\\b */).clone(), v_clean.clone()], &[])?));
    if (rt::truthy(&v_area) && rt::truthy(&v_size)) {
        v_count = rt::div(&v_area, &rt::mul(&rt::index(&v_size, &V::Int(0))?, &rt::index(&v_size, &V::Int(1))?)?)?;
        v_buy = self::_up(&[rt::mul(&v_count, &V::Float(1.1))?])?;
        return Ok({ let mut s842 = String::new(); rt::push_str(&mut s842, &rt::method(&self::_about_the_area(&[v_area.clone()])?, "capitalize", &[], &[])?); s842.push_str(" of "); rt::push_str(&mut s842, &self::_a_piece(&[v_size.clone()])?); s842.push_str(" tiles is "); rt::push_str(&mut s842, &self::_counted(&[rt::b(B::round, &[v_count.clone()], &[])?, rt::k(K + 417 /* tile */).clone(), V::None])?); s842.push_str(", so buy "); rt::push_str(&mut s842, &self::_counted(&[v_buy.clone(), rt::k(K + 417 /* tile */).clone(), V::None])?); s842.push_str(" for the cuts - "); rt::push_str(&mut s842, &self::_boxes(&[v_buy.clone()])?); s842.push_str(". Line the cuts up in the corner nobody looks at and check a spare tile is left over for a repair."); V::from(s842) });
    }
    if (rt::truthy(&v_area) && rt::truthy(&v_in_boxes)) {
        return Ok({ let mut s843 = String::new(); s843.push_str("A box says the square metres it covers on the label, and most cover about one, so "); rt::push_str(&mut s843, &self::_about_the_area(&[v_area.clone()])?); s843.push_str(" is about "); rt::push_str(&mut s843, &rt::call(&rt::g(n::G__said), &[self::_up(&[v_area.clone()])?], &[])?); s843.push_str(" boxes, or "); rt::push_str(&mut s843, &rt::call(&rt::g(n::G__said), &[self::_up(&[rt::mul(&v_area, &V::Float(1.1))?])?], &[])?); s843.push_str(" with the cuts. A 600mm tile comes three to the square metre, so a box of those covers more and the count drops: read the m2 on the box rather than the number of tiles in it."); V::from(s843) });
    }
    if !rt::truthy(&v_area) {
        if rt::truthy(&v_size) {
            v_per = self::_up(&[rt::div(&V::Int(1), &rt::mul(&rt::index(&v_size, &V::Int(0))?, &rt::index(&v_size, &V::Int(1))?)?)?])?;
            return Ok({ let mut s844 = String::new(); s844.push_str("A "); rt::push_str(&mut s844, &self::_a_piece(&[v_size.clone()])?); s844.push_str(" tile is about "); rt::push_str(&mut s844, &rt::call(&rt::g(n::G__said), &[v_per.clone()], &[])?); s844.push_str(" to the square metre, so add 10% to the area for the cuts. How big is the wall or floor - length and width in metres?"); V::from(s844) });
        }
        if rt::truthy(&v_in_boxes) {
            return Ok(rt::k(K + 418).clone());
        }
        return Ok(rt::k(K + 419).clone());
    }
    v_count = rt::mul(&v_area, &V::Float(11.1))?;
    v_buy = self::_up(&[rt::mul(&v_count, &V::Float(1.1))?])?;
    return Ok({ let mut s845 = String::new(); rt::push_str(&mut s845, &rt::method(&self::_about_the_area(&[v_area.clone()])?, "capitalize", &[], &[])?); s845.push_str(" at about 11 tiles to the square metre is "); rt::push_str(&mut s845, &self::_counted(&[rt::b(B::round, &[v_count.clone()], &[])?, rt::k(K + 417 /* tile */).clone(), V::None])?); s845.push_str(", so buy "); rt::push_str(&mut s845, &self::_counted(&[v_buy.clone(), rt::k(K + 417 /* tile */).clone(), V::None])?); s845.push_str(" to allow for cuts - "); rt::push_str(&mut s845, &self::_boxes(&[v_buy.clone()])?); s845.push_str(". A 600mm tile is just under three to the square metre, so that size needs about a quarter of the count."); V::from(s845) });
}
static SIG__how_many_tiles: rt::Sig = rt::Sig { name: "_how_many_tiles", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _how_many_decking(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_area = V::Undef;
    let mut v__ = V::Undef;
    let mut v_count = V::Undef;
    let mut v_buy = V::Undef;
    v_clean = self::_the_line(&[v_understood.clone()])?;
    let w846 = self::_measurements(&[v_clean.clone()])?;
    let u846 = rt::unpack(&w846, 2)?;
    v_area = u846[0].clone();
    v__ = u846[1].clone();
    if !rt::truthy(&v_area) {
        return Ok({ let mut s847 = String::new(); s847.push_str("A 4.8m board of 145mm decking covers about 0.7 of a square metre, so a square metre is about a board and a half. How big is the "); rt::push_str(&mut s847, &self::_the_surface(&[v_clean.clone(), rt::k(K + 420 /* deck */).clone()])?); s847.push_str(" - length and width in metres?"); V::from(s847) });
    }
    v_count = rt::div(&v_area, &V::Float(0.696))?;
    v_buy = self::_up(&[rt::mul(&v_count, &V::Float(1.1))?])?;
    return Ok({ let mut s848 = String::new(); rt::push_str(&mut s848, &rt::method(&self::_about_the_area(&[v_area.clone()])?, "capitalize", &[], &[])?); s848.push_str(" at about 0.7 of a square metre a board is "); rt::push_str(&mut s848, &rt::call(&rt::g(n::G__said), &[rt::b(B::round, &[v_count.clone()], &[])?], &[])?); s848.push_str(" boards of 4.8m, so buy "); rt::push_str(&mut s848, &rt::call(&rt::g(n::G__said), &[v_buy.clone()], &[])?); s848.push_str(" with the cuts. The joists are the other count: at 400mm centres a 4m by 3m deck needs about 9 runs, and the boards run across them with a 5mm gap."); V::from(s848) });
}
static SIG__how_many_decking: rt::Sig = rt::Sig { name: "_how_many_decking", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _how_many_fence(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v__ = V::Undef;
    let mut v_length = V::Undef;
    let mut v_said_panels = V::Undef;
    let mut v_panels = V::Undef;
    let mut v_run = V::Undef;
    v_clean = self::_the_line(&[v_understood.clone()])?;
    let w849 = self::_measurements(&[v_clean.clone()])?;
    let u849 = rt::unpack(&w849, 2)?;
    v__ = u849[0].clone();
    v_length = u849[1].clone();
    v_said_panels = rt::b(B::re_search, &[rt::k(K + 421 /* \\b(\\d+)\\s+(?:fence\\s+|6ft\\s+)?panels?\\b */).clone(), v_clean.clone()], &[])?;
    if (rt::truthy(&v_said_panels) && !rt::truthy(&v_length)) {
        v_panels = rt::b(B::int, &[rt::method(&v_said_panels, "group", &[V::Int(1)], &[])?], &[])?;
        if !rt::truthy(&v_panels) {
            v_panels = V::Int(1);
        }
        v_run = rt::mul(&v_panels, &V::Float(1.83))?;
        return Ok({ let mut s850 = String::new(); rt::push_str(&mut s850, &rt::call(&rt::g(n::G__said), &[v_panels.clone()], &[])?); s850.push_str(" panels at 1.83m is "); rt::push_str(&mut s850, &rt::call(&rt::g(n::G__said), &[rt::b(B::round, &[v_run.clone(), V::Int(1)], &[])?], &[])?); s850.push_str(" metres of run, so you want "); rt::push_str(&mut s850, &rt::call(&rt::g(n::G__said), &[rt::add(&v_panels, &V::Int(1))?], &[])?); s850.push_str(" posts if it starts and ends on one. Set each post 600mm into the ground in concrete and put a gravel board under every panel so the wood does not sit in the wet."); V::from(s850) });
    }
    if !rt::truthy(&v_length) {
        return Ok(rt::k(K + 422).clone());
    }
    v_panels = self::_up(&[rt::div(&v_length, &V::Float(1.83))?])?;
    return Ok({ let mut s851 = String::new(); rt::push_str(&mut s851, &rt::call(&rt::g(n::G__said), &[v_length.clone()], &[])?); s851.push_str(" metres at 1.83m for a standard 6ft panel is "); rt::push_str(&mut s851, &rt::call(&rt::g(n::G__said), &[rt::b(B::round, &[v_panels.clone()], &[])?], &[])?); s851.push_str(" panels, and "); rt::push_str(&mut s851, &rt::call(&rt::g(n::G__said), &[rt::add(&v_panels, &V::Int(1))?], &[])?); s851.push_str(" posts if the run starts and ends on one. Put a gravel board under each panel so the wood does not sit in the wet, and set the posts 600mm into the ground in concrete."); V::from(s851) });
}
static SIG__how_many_fence: rt::Sig = rt::Sig { name: "_how_many_fence", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _how_many_bricks(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_area = V::Undef;
    let mut v__ = V::Undef;
    let mut v_blocks = V::Undef;
    let mut v_count = V::Undef;
    v_clean = self::_the_line(&[v_understood.clone()])?;
    let w852 = self::_measurements(&[v_clean.clone()])?;
    let u852 = rt::unpack(&w852, 2)?;
    v_area = u852[0].clone();
    v__ = u852[1].clone();
    v_blocks = V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 423 /* \\bblocks?\\b */).clone(), v_clean.clone()], &[])?));
    if !rt::truthy(&v_area) {
        if rt::truthy(&v_blocks) {
            return Ok(rt::k(K + 424).clone());
        }
        return Ok(rt::k(K + 425).clone());
    }
    if rt::truthy(&v_blocks) {
        v_count = rt::mul(&v_area, &V::Int(10))?;
        return Ok({ let mut s853 = String::new(); rt::push_str(&mut s853, &rt::method(&self::_about_the_area(&[v_area.clone()])?, "capitalize", &[], &[])?); s853.push_str(" of single-skin wall at about 10 blocks to the square metre is "); rt::push_str(&mut s853, &rt::call(&rt::g(n::G__said), &[rt::b(B::round, &[v_count.clone()], &[])?], &[])?); s853.push_str(" blocks, so order "); rt::push_str(&mut s853, &rt::call(&rt::g(n::G__said), &[self::_up(&[rt::mul(&v_count, &V::Float(1.05))?])?], &[])?); s853.push_str(" with the waste. A cavity wall takes two skins, so double it and add wall ties."); V::from(s853) });
    }
    v_count = rt::mul(&v_area, &V::Int(60))?;
    return Ok({ let mut s854 = String::new(); rt::push_str(&mut s854, &rt::method(&self::_about_the_area(&[v_area.clone()])?, "capitalize", &[], &[])?); s854.push_str(" of single-skin wall at about 60 bricks to the square metre is "); rt::push_str(&mut s854, &rt::call(&rt::g(n::G__said), &[rt::b(B::round, &[v_count.clone()], &[])?], &[])?); s854.push_str(" bricks, so order "); rt::push_str(&mut s854, &rt::call(&rt::g(n::G__said), &[self::_up(&[rt::mul(&v_count, &V::Float(1.05))?])?], &[])?); s854.push_str(" with the waste - and double it for a cavity wall. A 25kg bag of mortar mix lays about 25 bricks."); V::from(s854) });
}
static SIG__how_many_bricks: rt::Sig = rt::Sig { name: "_how_many_bricks", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _how_many_floorboards(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_area = V::Undef;
    let mut v__ = V::Undef;
    let mut v_count = V::Undef;
    v_clean = self::_the_line(&[v_understood.clone()])?;
    let w855 = self::_measurements(&[v_clean.clone()])?;
    let u855 = rt::unpack(&w855, 2)?;
    v_area = u855[0].clone();
    v__ = u855[1].clone();
    if !rt::truthy(&v_area) {
        return Ok(rt::k(K + 426).clone());
    }
    v_count = rt::div(&v_area, &V::Float(0.288))?;
    return Ok({ let mut s856 = String::new(); rt::push_str(&mut s856, &rt::method(&self::_about_the_area(&[v_area.clone()])?, "capitalize", &[], &[])?); s856.push_str(" at about 0.29 of a square metre a board is "); rt::push_str(&mut s856, &rt::call(&rt::g(n::G__said), &[rt::b(B::round, &[v_count.clone()], &[])?], &[])?); s856.push_str(" boards of 2.4m by 120mm, so buy "); rt::push_str(&mut s856, &rt::call(&rt::g(n::G__said), &[self::_up(&[rt::mul(&v_count, &V::Float(1.1))?])?], &[])?); s856.push_str(" for cuts. Run them across the joists and leave an 8 to 10mm gap at each wall for movement."); V::from(s856) });
}
static SIG__how_many_floorboards: rt::Sig = rt::Sig { name: "_how_many_floorboards", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _how_many_skirting(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v__ = V::Undef;
    let mut v_length = V::Undef;
    let mut v_lengths = V::Undef;
    v_clean = self::_the_line(&[v_understood.clone()])?;
    let w857 = self::_measurements(&[v_clean.clone()])?;
    let u857 = rt::unpack(&w857, 2)?;
    v__ = u857[0].clone();
    v_length = u857[1].clone();
    if !rt::truthy(&v_length) {
        return Ok(rt::k(K + 427).clone());
    }
    v_lengths = self::_up(&[rt::div(&v_length, &V::Float(2.4))?])?;
    return Ok({ let mut s858 = String::new(); rt::push_str(&mut s858, &rt::call(&rt::g(n::G__said), &[v_length.clone()], &[])?); s858.push_str(" metres round at 2.4m a length is "); rt::push_str(&mut s858, &rt::call(&rt::g(n::G__said), &[rt::b(B::round, &[v_lengths.clone()], &[])?], &[])?); s858.push_str(" lengths, so buy "); rt::push_str(&mut s858, &rt::call(&rt::g(n::G__said), &[rt::add(&v_lengths, &V::Int(1))?], &[])?); s858.push_str(" to allow for the mitres and a mistake. Work the perimeter out as twice (length + width), and add a length for each doorway you have to cut round."); V::from(s858) });
}
static SIG__how_many_skirting: rt::Sig = rt::Sig { name: "_how_many_skirting", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _how_many_plasterboard(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_area = V::Undef;
    let mut v__ = V::Undef;
    let mut v_count = V::Undef;
    let mut v_thick = V::Undef;
    v_clean = self::_the_line(&[v_understood.clone()])?;
    let w859 = self::_measurements(&[v_clean.clone()])?;
    let u859 = rt::unpack(&w859, 2)?;
    v_area = u859[0].clone();
    v__ = u859[1].clone();
    if !rt::truthy(&v_area) {
        return Ok(rt::k(K + 428).clone());
    }
    v_count = rt::div(&v_area, &V::Float(2.88))?;
    v_thick = if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 429 /* \\bceilings?\\b|\\broof\\b */).clone(), v_clean.clone()], &[])?) { rt::k(K + 430 /* 12.5mm */).clone() } else { rt::k(K + 431 /* 9.5mm */).clone() };
    return Ok({ let mut s860 = String::new(); rt::push_str(&mut s860, &rt::method(&self::_about_the_area(&[v_area.clone()])?, "capitalize", &[], &[])?); s860.push_str(" is "); rt::push_str(&mut s860, &rt::call(&rt::g(n::G__said), &[v_count.clone()], &[])?); s860.push_str(" sheets of 2.4m by 1.2m "); rt::push_str(&mut s860, &v_thick); s860.push_str(" plasterboard once it is covered, so buy "); rt::push_str(&mut s860, &rt::call(&rt::g(n::G__said), &[self::_up(&[rt::div(&rt::mul(&v_area, &V::Float(1.1))?, &V::Float(2.88))?])?], &[])?); s860.push_str(" with the cuts at the edges and keep the offcut for a patch. Stagger the joints, leave a 3mm gap between the sheets, and screwing it into the joists or studs holds better than gluing it on its own."); V::from(s860) });
}
static SIG__how_many_plasterboard: rt::Sig = rt::Sig { name: "_how_many_plasterboard", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// False when the material word in the line is doing another word's job.
///
/// The guard is the four readings above, in one place: a material word used as a verb, a
/// partitive that is not the material ("blocks of butter"), something that came away rather than
/// something to buy, and a container that is not a shop's ("in a lego set"). It reads the whole
/// line, so it holds for every count row and needs no list of the ways people phrase a job.
pub fn _the_material_is_the_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_reading = V::Undef;
    let mut v_line = V::Undef;
    let mut v_word = V::Undef;
    let mut v_family = V::Undef;
    let mut v_found = V::Undef;
    let mut v_before = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_ours = V::Undef;
    let mut v_holder = V::Undef;
    let mut v_held = V::Undef;
    v_reading = { let o862 = v_understood.clone(); if rt::truthy(&o862) { o862 } else { V::dict(rt::Dict::default()) } };
    v_line = rt::lower(&rt::str(&{ let o864 = rt::get(&v_reading, rt::k(K + 8 /* clean */))?; if rt::truthy(&o864) { o864 } else { { let o863 = rt::get(&v_reading, rt::k(K + 7 /* text */))?; if rt::truthy(&o863) { o863 } else { rt::k(K + 6 /*  */).clone() } } } }))?;
    if !rt::truthy(&v_line) {
        return Ok(V::Bool(true));
    }
    if { let mut r865 = false;
    'g865: for x866 in rt::iter(&rt::g(n::G__A_CAME_AWAY))? {
    let v_phrase = x866;
    if rt::contains(&v_line, &v_phrase)? { r865 = true; break 'g865; }
    }
r865 } {
        return Ok(V::Bool(false));
    }
    if { let mut r867 = false;
    'g867: for x868 in rt::iter(&rt::g(n::G__A_LOOKING_BACK))? {
    let v_phrase = x868;
    if rt::contains(&v_line, &v_phrase)? { r867 = true; break 'g867; }
    }
r867 } {
        return Ok(V::Bool(false));
    }
    'l870: for x869 in rt::iter(&rt::g(n::G__DOUBLE_DUTY))? {
        v_word = x869;
        v_family = rt::b(B::re_compile, &[rt::add(&rt::add(rt::k(K + 5 /* \\b */), &v_word)?, rt::k(K + 432 /* (?:s|es|ed|ing)?\\b */))?], &[])?;
        'l872: for x871 in rt::iter(&rt::method(&v_family, "finditer", &[v_line.clone()], &[])?)? {
            v_found = x871;
            v_before = rt::split(&rt::slice(&v_line, &V::None, &rt::method(&v_found, "start", &[], &[])?, &V::None)?)?;
            if (!rt::truthy(&v_before) || !rt::contains(&rt::g(n::G__A_SUBJECT_OR_MODAL), &rt::index(&v_before, &V::Int(-1))?)?) {
                continue 'l872;
            }
            v_rest = rt::add(&rt::add(&rt::slice(&v_line, &V::None, &rt::method(&v_found, "start", &[], &[])?, &V::None)?, rt::k(K + 4 /*   */))?, &rt::slice(&v_line, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?)?;
            if !rt::truthy(&rt::method(&v_family, "search", &[v_rest.clone()], &[])?) {
                return Ok(V::Bool(false));
            }
        }
    }
    v_ours = { static SIG: rt::Sig = rt::Sig { name: "ours", params: &["word"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_stems = V::Undef;
    v_stems = rt::set(vec![v_word.clone()])?;
    if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 84 /* s */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))?) {
        let _ = rt::method(&v_stems, "add", &[rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?], &[])?;
    }
    if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 85 /* es */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(4))?) {
        let _ = rt::method(&v_stems, "add", &[rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)?], &[])?;
    }
    return Ok(V::Bool(rt::meets(&v_stems, &rt::b(B::set, &[rt::g(n::G__OURS)], &[])?)?));
}) };
    'l874: for x873 in rt::iter(&rt::b(B::re_finditer, &[rt::k(K + 433 /* \\b([a-z]+)\\s+of\\s+([a-z]+) */).clone(), v_line.clone()], &[])?)? {
        v_found = x873;
        let p875_0 = rt::method(&v_found, "group", &[V::Int(1)], &[])?;
        let p875_1 = rt::method(&v_found, "group", &[V::Int(2)], &[])?;
        v_holder = p875_0;
        v_held = p875_1;
        if ((rt::contains(&rt::g(n::G__A_UNIT_WORD), &v_holder)? || rt::truthy(&rt::call(&v_ours.clone(), &[v_holder.clone()], &[])?)) && !rt::truthy(&rt::call(&v_ours.clone(), &[v_held.clone()], &[])?)) {
            return Ok(V::Bool(false));
        }
    }
    'l877: for x876 in rt::iter(&rt::b(B::re_finditer, &[rt::k(K + 434 /* \\bin\\s+(?:a|an|the|one)\\s+([a-z]+) */).clone(), v_line.clone()], &[])?)? {
        v_found = x876;
        v_holder = rt::method(&v_found, "group", &[V::Int(1)], &[])?;
        if (rt::contains(&rt::g(n::G__A_UNIT_WORD), &v_holder)? || rt::contains(&rt::g(n::G__A_JOB_WORD), &v_holder)? || rt::contains(&rt::g(n::G__OURS), &v_holder)?) {
            continue 'l877;
        }
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__the_material_is_the_subject: rt::Sig = rt::Sig { name: "_the_material_is_the_subject", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False for a washer that is a machine or a tap, which this row cannot answer.
pub fn _a_washer_is_the_fixing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::b(B::set, &[{ let o878 = rt::get(&{ let o880 = v_understood.clone(); if rt::truthy(&o880) { o880 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* words */))?; if rt::truthy(&o878) { o878 } else { rt::k(K + 95).clone() } }], &[])?;
    if !rt::meets(&rt::g(n::G__WASHER_WORDS), &v_words)? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::meets(&rt::g(n::G__A_FIXING_TO_PUT_IT_ON), &v_words)?));
}
static SIG__a_washer_is_the_fixing: rt::Sig = rt::Sig { name: "_a_washer_is_the_fixing", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False for a line about mending a thing, which is a job rather than a wall plug.
pub fn _a_repair_job_is_not_a_fixing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o884 = rt::get(&{ let o886 = v_understood.clone(); if rt::truthy(&o886) { o886 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o884) { o884 } else { { let o881 = rt::get(&{ let o883 = v_understood.clone(); if rt::truthy(&o883) { o883 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o881) { o881 } else { rt::k(K + 6 /*  */).clone() } } } }))?;
    if (rt::truthy(&rt::method(&rt::g(n::G__A_REPAIR_VERB), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_NEEDS_MENDING), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(self::_a_washer_is_the_fixing(&[v_understood.clone()])?);
}
static SIG__a_repair_job_is_not_a_fixing: rt::Sig = rt::Sig { name: "_a_repair_job_is_not_a_fixing", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True unless the line says "washer" and never says what the washer goes into.
pub fn _a_washer_names_its_joint(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o890 = rt::get(&{ let o892 = v_understood.clone(); if rt::truthy(&o892) { o892 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o890) { o890 } else { { let o887 = rt::get(&{ let o889 = v_understood.clone(); if rt::truthy(&o889) { o889 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o887) { o887 } else { rt::k(K + 6 /*  */).clone() } } } }))?;
    v_words = rt::b(B::set, &[{ let o893 = rt::get(&{ let o895 = v_understood.clone(); if rt::truthy(&o895) { o895 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* words */))?; if rt::truthy(&o893) { o893 } else { rt::k(K + 95).clone() } }], &[])?;
    if !(rt::meets(&rt::const_set(rt::k(K + 435), false), &v_words)? || rt::contains(&v_said, rt::k(K + 298 /* washer */))?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_WASHER_AT_A_JOINT), "search", &[v_said.clone()], &[])?)));
}
static SIG__a_washer_names_its_joint: rt::Sig = rt::Sig { name: "_a_washer_names_its_joint", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _a_fixing_is_the_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok({ let o896 = self::_a_repair_job_is_not_a_fixing(&[v_understood.clone()])?; if !rt::truthy(&o896) { o896 } else { self::_a_washer_names_its_joint(&[v_understood.clone()])? } });
}
static SIG__a_fixing_is_the_question: rt::Sig = rt::Sig { name: "_a_fixing_is_the_question", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A plug and a drill bit first; a screw asked about for a shelf gets the shelf's answer.
pub fn _a_fixing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    let mut v_shelf = V::Undef;
    let mut v_plug = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o897 = rt::get(&{ let o899 = v_understood.clone(); if rt::truthy(&o899) { o899 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* clean */))?; if rt::truthy(&o897) { o897 } else { rt::k(K + 6 /*  */).clone() } }))?;
    v_words = rt::b(B::set, &[{ let o900 = rt::get(&{ let o902 = v_understood.clone(); if rt::truthy(&o902) { o902 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* words */))?; if rt::truthy(&o900) { o900 } else { rt::k(K + 95).clone() } }], &[])?;
    v_shelf = V::Bool((rt::meets(&rt::const_set(rt::k(K + 437), true), &v_words)? || rt::contains(&v_said, rt::k(K + 436 /* a shelf */))?));
    v_plug = V::Bool({ let mut r903 = false;
    'g903: for x904 in rt::iter(rt::k(K + 438))? {
    let v_phrase = x904;
    if rt::contains(&v_said, &v_phrase)? { r903 = true; break 'g903; }
    }
r903 });
    if (rt::truthy(&v_shelf) && !rt::truthy(&v_plug)) {
        return Ok(rt::g(n::G_SHELF_ANSWER));
    }
    if (rt::meets(&rt::const_set(rt::k(K + 439), true), &v_words)? && !rt::truthy(&v_plug)) {
        return Ok(rt::g(n::G_NUT_ANSWER));
    }
    return Ok(rt::g(n::G_PLUG_ANSWER));
}
static SIG__a_fixing: rt::Sig = rt::Sig { name: "_a_fixing", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _a_bed_size(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    return Ok(rt::g(n::G__BED_SIZES));
}
static SIG__a_bed_size: rt::Sig = rt::Sig { name: "_a_bed_size", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_JOB_GUARD, rt::import_from(crate::knowledge::lookup::ID, "JOB_GUARD")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_the_fault, rt::import_from(crate::knowledge::lookup::ID, "the_fault")?);
    rt::gset(n::G_the_thing_has_gone, rt::import_from(crate::knowledge::lookup::ID, "the_thing_has_gone")?);
    rt::gset(n::G_A_JOB_LEFT_UNDONE, rt::import_from(crate::knowledge::wording::ID, "A_JOB_LEFT_UNDONE")?);
    rt::gset(n::G_MACHINE_SOUNDS, rt::import_from(crate::knowledge::wording::ID, "MACHINE_SOUNDS")?);
    rt::gset(n::G_NOISE_WORDS, rt::import_from(crate::knowledge::wording::ID, "NOISE_WORDS")?);
    rt::gset(n::G_THING_PARTS, rt::import_from(crate::knowledge::body::ID, "THING_PARTS")?);
    rt::gset(n::G__a_thing_owns_the_part, rt::import_from(crate::knowledge::body::ID, "_a_thing_owns_the_part")?);
    rt::gset(n::G_the_stomach_is_what_it_is_about, rt::import_from(crate::knowledge::body::ID, "the_stomach_is_what_it_is_about")?);
    rt::gset(n::G_cook_ask, rt::import_from(crate::knowledge::dishes::ID, "cook_ask")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 440).clone());
    rt::gset(n::G_FIRST_NIGHT_BOX, rt::k(K + 441).clone());
    rt::gset(n::G_SMALL_APPLIANCES, rt::k(K + 442).clone());
    rt::gset(n::G_GARDEN_MACHINES, rt::k(K + 443).clone());
    rt::gset(n::G_WHITE_GOODS, rt::k(K + 444).clone());
    rt::gset(n::G_APPLIANCE_DOOR_WORDS, rt::add(&V::tuple({ let mut l905: Vec<V> = Vec::new();
    for x906 in rt::iter(&rt::g_checked(n::G_WHITE_GOODS, "WHITE_GOODS")?)? {
    let u907 = rt::unpack(&x906, 2)?;
    let v_name = u907[0].clone();
    let v__ = u907[1].clone();
    l905.push(rt::add(&v_name, rt::k(K + 445 /*  door */))?);
    }
l905 }), rt::k(K + 446))?);
    rt::gset(n::G_DECIDING_NOW, rt::pattern(rt::k(K + 447), &V::Int(0))?);
    rt::gset(n::G_SHOPPING_NOW, rt::pattern(rt::k(K + 448), &V::Int(0))?);
    rt::gset(n::G_KEEPING_NOW, rt::pattern(rt::k(K + 449 /* \\b(keep|keeps|keeping|kept)\\b */), &V::Int(0))?);
    rt::gset(n::G_NEED_A_NEW, rt::pattern(rt::k(K + 450), &V::Int(0))?);
    rt::gset(n::G_CHOOSING, rt::pattern(rt::k(K + 451), &V::Int(0))?);
    rt::gset(n::G_OWNED_NOW, rt::pattern(rt::k(K + 452), &V::Int(0))?);
    rt::gset(n::G_FAULT_NOW, rt::pattern(rt::k(K + 453), &V::Int(0))?);
    rt::gset(n::G_YEARS_OLD, rt::pattern(rt::k(K + 454 /* \\b(\\d{1,2})\\s*(?:year|yr)s?[ -]?old\\b */), &V::Int(0))?);
    rt::gset(n::G__SMOKING_THING, rt::k(K + 455).clone());
    rt::gset(n::G__CHEMICAL_CHILD, rt::k(K + 456).clone());
    rt::gset(n::G__CHEMICAL_EXPECTING, rt::k(K + 457).clone());
    rt::gset(n::G__CHEMICAL_PET, rt::k(K + 458).clone());
    rt::gset(n::G__CHEMICAL_BAIT, rt::k(K + 459).clone());
    rt::gset(n::G__CHEMICAL_PELLETS, rt::k(K + 460).clone());
    rt::gset(n::G__CHEMICAL_POWDER, rt::k(K + 461).clone());
    rt::gset(n::G__CHEMICAL_SPRAY, rt::k(K + 462).clone());
    rt::gset(n::G__CHEMICAL_TRAP, rt::k(K + 463).clone());
    rt::gset(n::G__CHEMICAL_CLEANER, rt::k(K + 464).clone());
    rt::gset(n::G__CHEMICAL_AIR, rt::k(K + 465).clone());
    rt::gset(n::G__CHEMICAL_AEROSOL, rt::k(K + 466).clone());
    rt::gset(n::G__CHEMICAL_FOGGER, rt::k(K + 467).clone());
    rt::gset(n::G__CHEMICAL_ANTIFREEZE, rt::k(K + 468).clone());
    rt::gset(n::G__CHEMICAL_CLASSES, V::tuple(vec![V::tuple(vec![rt::k(K + 469).clone(), rt::g_checked(n::G__CHEMICAL_BAIT, "_CHEMICAL_BAIT")?]), V::tuple(vec![rt::k(K + 470).clone(), rt::g_checked(n::G__CHEMICAL_PELLETS, "_CHEMICAL_PELLETS")?]), V::tuple(vec![rt::k(K + 471).clone(), rt::g_checked(n::G__CHEMICAL_POWDER, "_CHEMICAL_POWDER")?]), V::tuple(vec![rt::k(K + 472).clone(), rt::g_checked(n::G__CHEMICAL_SPRAY, "_CHEMICAL_SPRAY")?]), V::tuple(vec![rt::k(K + 473).clone(), rt::g_checked(n::G__CHEMICAL_TRAP, "_CHEMICAL_TRAP")?]), V::tuple(vec![rt::k(K + 474).clone(), rt::g_checked(n::G__CHEMICAL_FOGGER, "_CHEMICAL_FOGGER")?]), V::tuple(vec![rt::k(K + 475).clone(), rt::g_checked(n::G__CHEMICAL_AEROSOL, "_CHEMICAL_AEROSOL")?]), V::tuple(vec![rt::k(K + 476).clone(), rt::g_checked(n::G__CHEMICAL_AIR, "_CHEMICAL_AIR")?]), V::tuple(vec![rt::k(K + 477).clone(), rt::g_checked(n::G__CHEMICAL_ANTIFREEZE, "_CHEMICAL_ANTIFREEZE")?]), V::tuple(vec![rt::k(K + 478).clone(), rt::g_checked(n::G__CHEMICAL_CLEANER, "_CHEMICAL_CLEANER")?])]));
    rt::gset(n::G__CHEMICAL_CHILD_RING, rt::k(K + 479).clone());
    rt::gset(n::G__CHEMICAL_PET_RING, rt::k(K + 480).clone());
    rt::gset(n::G__CHEMICAL_EXPECTING_RING, rt::k(K + 481).clone());
    rt::gset(n::G__the_space_in_the_house, rt::def(&SIG__the_space_in_the_house, vec![], self::_the_space_in_the_house));
    rt::gset(n::G__chemical_safety, rt::def(&SIG__chemical_safety, vec![], self::_chemical_safety));
    rt::gset(n::G__place_smell, rt::def(&SIG__place_smell, vec![], self::_place_smell));
    rt::gset(n::G__soft_smell, rt::def(&SIG__soft_smell, vec![], self::_soft_smell));
    rt::gset(n::G__age_in, rt::def(&SIG__age_in, vec![], self::_age_in));
    rt::gset(n::G__words_of_age, rt::def(&SIG__words_of_age, vec![], self::_words_of_age));
    rt::gset(n::G__named, rt::def(&SIG__named, vec![V::Undef, V::Undef, rt::k(K + 297 /* washing machine */).clone()], self::_named));
    rt::gset(n::G__small_appliance, rt::def(&SIG__small_appliance, vec![], self::_small_appliance));
    rt::gset(n::G__garden_machine, rt::def(&SIG__garden_machine, vec![], self::_garden_machine));
    rt::gset(n::G_TROUBLE_NOW, rt::pattern(rt::k(K + 482), &V::Int(0))?);
    rt::gset(n::G_CALLING_SOMEONE, rt::pattern(rt::k(K + 483), &V::Int(0))?);
    rt::gset(n::G_WHO_TO_CALL, rt::pattern(rt::k(K + 484), &V::Int(0))?);
    rt::gset(n::G_FOLLOWING_IT, rt::pattern(rt::k(K + 485 /* \\b(?:it|its|that|this|them|they|one)\\b */), &V::Int(0))?);
    rt::gset(n::G_SELF_JOB_NOW, rt::pattern(rt::k(K + 486), &V::Int(0))?);
    rt::gset(n::G_WORTH_NOW, rt::pattern(rt::k(K + 487), &V::Int(0))?);
    rt::gset(n::G_DIY_PARTS, rt::k(K + 488).clone());
    rt::gset(n::G_MACHINE_WORD, rt::pattern(rt::k(K + 489 /* \\b(?:machine|appliance|unit|device|white goods)\\b */), &V::Int(0))?);
    rt::gset(n::G_machine_named, rt::def(&SIG_machine_named, vec![], self::machine_named));
    rt::gset(n::G_machine_before, rt::def(&SIG_machine_before, vec![], self::machine_before));
    rt::gset(n::G__machine_turn, rt::def(&SIG__machine_turn, vec![], self::_machine_turn));
    rt::gset(n::G_the_machine_decision, rt::def(&SIG_the_machine_decision, vec![], self::the_machine_decision));
    rt::gset(n::G__diy_decision, rt::def(&SIG__diy_decision, vec![V::Undef, V::None], self::_diy_decision));
    rt::gset(n::G__repair_judgement, rt::def(&SIG__repair_judgement, vec![], self::_repair_judgement));
    rt::gset(n::G_BODY_WORDS, rt::k(K + 490).clone());
    rt::gset(n::G_LIFESPAN, rt::k(K + 491).clone());
    rt::gset(n::G_LIFE_RULE, rt::k(K + 492).clone());
    rt::gset(n::G_LIFE_NAMES, rt::add(&V::tuple({ let mut l908: Vec<V> = Vec::new();
    for x909 in rt::iter(&rt::g_checked(n::G_LIFESPAN, "LIFESPAN")?)? {
    let v_row = x909;
    for x910 in rt::iter(&rt::index(&v_row, &V::Int(0))?)? {
    let v_name = x910;
    l908.push(v_name.clone());
    }
    }
l908 }), rt::k(K + 88))?);
    rt::gset(n::G_LIFE_ASK, rt::k(K + 493).clone());
    rt::gset(n::G_LIFE_GUARD, rt::k(K + 494).clone());
    rt::gset(n::G__spans_plural, rt::def(&SIG__spans_plural, vec![], self::_spans_plural));
    rt::gset(n::G__longest_row, rt::def(&SIG__longest_row, vec![], self::_longest_row));
    rt::gset(n::G__FIRST_PERSON, rt::pattern(rt::k(K + 495 /* \\b(?:i|im|i'm|my|me|we|us|our)\\b|\\bhow\\s+long\\s+to\\b */), &V::Int(2))?);
    rt::gset(n::G__HOLDS, rt::pattern(rt::k(K + 496 /* \\b(?:stay|stays|staying|hold|holds|holding)\\b */), &V::Int(2))?);
    rt::gset(n::G__HOLDS_A_THING, rt::pattern(rt::k(K + 497), &V::Int(2))?);
    rt::gset(n::G__A_LIFE, rt::pattern(rt::k(K + 498), &V::Int(2))?);
    rt::gset(n::G__WHEN_TO_REPLACE, rt::pattern(rt::k(K + 499), &V::Int(2))?);
    rt::gset(n::G__lifespan, rt::def(&SIG__lifespan, vec![], self::_lifespan));
    rt::gset(n::G_RUNNING, rt::k(K + 500).clone());
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_PRICE_OF, rt::k(K + 501).clone());
    rt::gset(n::G_RUNNING_WORDS, V::tuple({ let mut l911: Vec<V> = Vec::new();
    for x912 in rt::iter(&rt::g_checked(n::G_RUNNING, "RUNNING")?)? {
    let v_row = x912;
    for x913 in rt::iter(&rt::index(&v_row, &V::Int(0))?)? {
    let v_name = x913;
    l911.push(v_name.clone());
    }
    }
l911 }));
    rt::gset(n::G_COST_WORDS, rt::k(K + 502).clone());
    rt::gset(n::G_RUNNING_TAIL, rt::k(K + 503).clone());
    rt::gset(n::G_COOKING, rt::k(K + 504).clone());
    rt::gset(n::G__spans, rt::def(&SIG__spans, vec![], self::_spans));
    rt::gset(n::G_running_costs, rt::def(&SIG_running_costs, vec![], self::running_costs));
    rt::gset(n::G__GOING_TO_THE_LOO, rt::pattern(rt::k(K + 505), &V::Int(2))?);
    rt::gset(n::G__IN_AND_OUT_OF_THE_LOO, rt::pattern(rt::k(K + 506), &V::Int(2))?);
    rt::gset(n::G__EVERY_FEW_MINUTES, rt::pattern(rt::k(K + 507), &V::Int(2))?);
    rt::gset(n::G__going_to_the_loo, rt::def(&SIG__going_to_the_loo, vec![], self::_going_to_the_loo));
    rt::gset(n::G__WHAT_IT_IS_FOR, rt::k(K + 508).clone());
    rt::gset(n::G__A_COMPARISON, rt::k(K + 509).clone());
    rt::gset(n::G__A_COMPARISON_SAID, rt::pattern(&rt::add(&rt::add(rt::k(K + 510 /* (?<![a-z])(?: */), &rt::join(rt::k(K + 181 /* | */), { let mut l914: Vec<V> = Vec::new();
    for x915 in rt::iter(&rt::g_checked(n::G__A_COMPARISON, "_A_COMPARISON")?)? {
    let v_word = x915;
    l914.push(rt::b(B::re_escape, &[v_word.clone()], &[])?);
    }
l914 })?)?, rt::k(K + 511 /* )(?![a-z]) */))?, &V::Int(0))?);
    rt::gset(n::G__WHAT_IT_IS_FOR_SAID, rt::pattern(&rt::add(&rt::add(rt::k(K + 510 /* (?<![a-z])(?: */), &rt::join(rt::k(K + 181 /* | */), { let mut l916: Vec<V> = Vec::new();
    for x917 in rt::iter(&rt::g_checked(n::G__WHAT_IT_IS_FOR, "_WHAT_IT_IS_FOR")?)? {
    let v_word = x917;
    l916.push(rt::b(B::re_escape, &[v_word.clone()], &[])?);
    }
l916 })?)?, rt::k(K + 511 /* )(?![a-z]) */))?, &V::Int(0))?);
    rt::gset(n::G__THE_PRICE_OF, rt::pattern(rt::k(K + 512), &V::Int(2))?);
    rt::gset(n::G__names_the_thing, rt::def(&SIG__names_the_thing, vec![], self::_names_the_thing));
    rt::gset(n::G__asks_the_price, rt::def(&SIG__asks_the_price, vec![], self::_asks_the_price));
    rt::gset(n::G__running, rt::def(&SIG__running, vec![], self::_running));
    rt::gset(n::G_LETTING, rt::k(K + 513).clone());
    rt::gset(n::G_NOISE_KINDS, V::tuple(vec![rt::k(K + 514).clone(), rt::k(K + 515).clone(), rt::k(K + 516).clone(), rt::k(K + 517).clone(), rt::k(K + 518).clone(), rt::k(K + 519).clone(), V::tuple(vec![rt::k(K + 101 /* loud */).clone(), rt::g_checked(n::G_NOISE_WORDS, "NOISE_WORDS")?])]));
    rt::gset(n::G_NOISE_TABLE, rt::k(K + 520).clone());
    rt::gset(n::G__says, rt::def(&SIG__says, vec![], self::_says));
    rt::gset(n::G__noise_kind, rt::def(&SIG__noise_kind, vec![V::Undef, V::None], self::_noise_kind));
    rt::gset(n::G__WASHER_SOUND_ANSWERS, rt::k(K + 521).clone());
    rt::gset(n::G__WASHER_SOUND_STEMS, rt::k(K + 522).clone());
    rt::gset(n::G__washer_sound_fault, rt::def(&SIG__washer_sound_fault, vec![], self::_washer_sound_fault));
    rt::gset(n::G__a_dryer_is_not_a_washer, rt::def(&SIG__a_dryer_is_not_a_washer, vec![], self::_a_dryer_is_not_a_washer));
    rt::gset(n::G__A_BANG_IS_A_FAULT, rt::k(K + 523).clone());
    rt::gset(n::G__appliance_noise, rt::def(&SIG__appliance_noise, vec![], self::_appliance_noise));
    rt::gset(n::G__ELSEWHERE_KEY, rt::k(K + 524).clone());
    rt::gset(n::G__NAMES_A_LOCK, rt::k(K + 525).clone());
    rt::gset(n::G__recent_said, rt::def(&SIG__recent_said, vec![], self::_recent_said));
    rt::gset(n::G_LOCK_STIFF_REPLY, rt::k(K + 526).clone());
    rt::gset(n::G_CAR_KEY_LOST_RE, rt::pattern(rt::k(K + 527), &V::Int(2))?);
    rt::gset(n::G_LOST_HOUSE_KEYS_REPLY, rt::k(K + 528).clone());
    rt::gset(n::G_LOST_CAR_KEYS_REPLY, rt::k(K + 529).clone());
    rt::gset(n::G_KEYS_AGAIN_RE, rt::pattern(rt::k(K + 530), &V::Int(2))?);
    rt::gset(n::G_KEYS_AGAIN_REPLY, rt::k(K + 531).clone());
    rt::gset(n::G_CAR_KEYS_AGAIN_REPLY, rt::k(K + 532).clone());
    rt::gset(n::G_KEYS_KEPT_SOMEWHERE_RE, rt::pattern(rt::k(K + 533), &V::Int(2))?);
    rt::gset(n::G__lost_keys, rt::def(&SIG__lost_keys, vec![], self::_lost_keys));
    rt::gset(n::G__door_lock_stiff, rt::def(&SIG__door_lock_stiff, vec![], self::_door_lock_stiff));
    rt::gset(n::G_MOULD_IN_THE_BATHROOM, rt::k(K + 534).clone());
    rt::gset(n::G__MOULD_ROOM, rt::k(K + 535).clone());
    rt::gset(n::G_CUTTING_OUT, rt::k(K + 536).clone());
    rt::gset(n::G_NORMAL_CUTOUT, rt::k(K + 537).clone());
    rt::gset(n::G_MACHINE_BURNING, rt::k(K + 538).clone());
    rt::gset(n::G_MACHINE_DEAD, rt::k(K + 539).clone());
    rt::gset(n::G_MACHINE_LEAKING, rt::k(K + 540).clone());
    rt::gset(n::G_LEAK_CHECKS, rt::k(K + 541).clone());
    rt::gset(n::G_FALLBACK_LEAK, rt::k(K + 542).clone());
    rt::gset(n::G_MACHINE_CHECKS, rt::k(K + 543).clone());
    rt::gset(n::G_FALLBACK_BURNING, rt::k(K + 544).clone());
    rt::gset(n::G_FALLBACK_DEAD, rt::k(K + 545).clone());
    rt::gset(n::G_DEAD_ALREADY_ANSWERED, rt::k(K + 546).clone());
    rt::gset(n::G_BURNING_ALREADY_ANSWERED, rt::k(K + 547).clone());
    rt::gset(n::G__machine_fault, rt::def(&SIG__machine_fault, vec![], self::_machine_fault));
    rt::gset(n::G_FALLBACK_CUT_OUT, rt::k(K + 548).clone());
    rt::gset(n::G__appliance_cutting_out, rt::def(&SIG__appliance_cutting_out, vec![], self::_appliance_cutting_out));
    rt::gset(n::G__KETTLE_WILL_NOT_STOP, rt::k(K + 549).clone());
    rt::gset(n::G__kettle_will_not_stop, rt::def(&SIG__kettle_will_not_stop, vec![], self::_kettle_will_not_stop));
    rt::gset(n::G_MOULD_DEVICE, rt::k(K + 550).clone());
    rt::gset(n::G_MOULD_BODY, rt::k(K + 551).clone());
    rt::gset(n::G_MOULD_SURFACE, rt::k(K + 552).clone());
    rt::gset(n::G__the_black_is_not_a_body, rt::def(&SIG__the_black_is_not_a_body, vec![], self::_the_black_is_not_a_body));
    rt::gset(n::G_MOULD_SAID, rt::k(K + 553).clone());
    rt::gset(n::G__MOULD_DEVICE_REPLY, rt::k(K + 554).clone());
    rt::gset(n::G__mould, rt::def(&SIG__mould, vec![], self::_mould));
    rt::gset(n::G__pipes, rt::def(&SIG__pipes, vec![], self::_pipes));
    rt::gset(n::G_UNIT_WHERE, rt::pattern(rt::k(K + 555 /* \\b(where|find|locate)\\b */), &V::Int(2))?);
    rt::gset(n::G_UNIT_RESET, rt::pattern(rt::k(K + 556), &V::Int(2))?);
    rt::gset(n::G_UNIT_GONE, rt::pattern(rt::k(K + 557), &V::Int(2))?);
    rt::gset(n::G_UNIT_WET, rt::pattern(rt::k(K + 558), &V::Int(2))?);
    rt::gset(n::G__consumer_unit, rt::def(&SIG__consumer_unit, vec![], self::_consumer_unit));
    rt::gset(n::G_SHUTOFF_WHERE, rt::pattern(rt::k(K + 555 /* \\b(where|find|locate)\\b */), &V::Int(2))?);
    rt::gset(n::G_SHUTOFF_ON, rt::pattern(rt::k(K + 559), &V::Int(2))?);
    rt::gset(n::G_SHUTOFF_FAULT, rt::pattern(rt::k(K + 560), &V::Int(2))?);
    rt::gset(n::G__water_off, rt::def(&SIG__water_off, vec![], self::_water_off));
    rt::gset(n::G_COLOUR_PARTNERS, rt::k(K + 561).clone());
    rt::gset(n::G_COLOUR_NEUTRAL, rt::b(B::frozenset, &[rt::k(K + 562).clone()], &[])?);
    rt::gset(n::G_COLOUR_WARM, rt::b(B::frozenset, &[rt::k(K + 563).clone()], &[])?);
    rt::gset(n::G_COLOUR_COOL, rt::b(B::frozenset, &[rt::k(K + 564).clone()], &[])?);
    rt::gset(n::G__colours_in, rt::def(&SIG__colours_in, vec![], self::_colours_in));
    rt::gset(n::G__colour_advice, rt::def(&SIG__colour_advice, vec![], self::_colour_advice));
    rt::gset(n::G__OUTBUILDING, rt::k(K + 565).clone());
    rt::gset(n::G__roof_leak, rt::def(&SIG__roof_leak, vec![], self::_roof_leak));
    rt::gset(n::G_A_MARK_WORD, rt::k(K + 566).clone());
    rt::gset(n::G_THE_WATER_IS_MOVING, rt::k(K + 567).clone());
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G__a_mark_that_is_live, rt::def(&SIG__a_mark_that_is_live, vec![], self::_a_mark_that_is_live));
    rt::gset(n::G__pressure_weak, rt::def(&SIG__pressure_weak, vec![], self::_pressure_weak));
    rt::gset(n::G__SMOKE_COMPUTER, rt::pattern(rt::k(K + 568), &V::Int(2))?);
    rt::gset(n::G__SMOKE_MACHINE, rt::pattern(rt::k(K + 569), &V::Int(2))?);
    rt::gset(n::G__SMOKE_CRUMBS, rt::pattern(rt::k(K + 570), &V::Int(2))?);
    rt::gset(n::G__SMOKE_HEATER, rt::pattern(rt::k(K + 571), &V::Int(2))?);
    rt::gset(n::G__smoking_appliance, rt::def(&SIG__smoking_appliance, vec![], self::_smoking_appliance));
    rt::gset(n::G__ALARM_STEAM, rt::pattern(rt::k(K + 572), &V::Int(2))?);
    rt::gset(n::G__ALARM_NO_CAUSE, rt::pattern(rt::k(K + 573), &V::Int(2))?);
    rt::gset(n::G__alarm_nuisance, rt::def(&SIG__alarm_nuisance, vec![], self::_alarm_nuisance));
    rt::gset(n::G__HOB_INDUCTION, rt::pattern(rt::k(K + 574 /* \\b(?:induction)\\b */), &V::Int(2))?);
    rt::gset(n::G__HOB_GAS, rt::pattern(rt::k(K + 575), &V::Int(2))?);
    rt::gset(n::G__IRON_COLD, rt::pattern(rt::k(K + 576), &V::Int(2))?);
    rt::gset(n::G__IRON_SCALE, rt::pattern(rt::k(K + 577), &V::Int(2))?);
    rt::gset(n::G__HOB_PERSON, rt::pattern(rt::k(K + 578), &V::Int(2))?);
    rt::gset(n::G__HOB_THE_PHONE, rt::pattern(rt::k(K + 579), &V::Int(2))?);
    rt::gset(n::G__a_person_not_a_hob, rt::def(&SIG__a_person_not_a_hob, vec![], self::_a_person_not_a_hob));
    rt::gset(n::G__hob_heat, rt::def(&SIG__hob_heat, vec![], self::_hob_heat));
    rt::gset(n::G__iron_fault, rt::def(&SIG__iron_fault, vec![], self::_iron_fault));
    rt::gset(n::G__HEAT_CHEM, rt::pattern(rt::k(K + 580), &V::Int(0))?);
    rt::gset(n::G__small_appliance_not_heating, rt::def(&SIG__small_appliance_not_heating, vec![], self::_small_appliance_not_heating));
    rt::gset(n::G__dryer_heat, rt::def(&SIG__dryer_heat, vec![], self::_dryer_heat));
    rt::gset(n::G__DIY_ANSWER, rt::k(K + 581).clone());
    rt::gset(n::G__DIY_AVOID, rt::k(K + 582).clone());
    rt::gset(n::G__DIY_EARLIER, rt::k(K + 583).clone());
    rt::gset(n::G__diy, rt::def(&SIG__diy, vec![], self::_diy));
    rt::gset(n::G_APPLIANCE_LIFE, rt::k(K + 584).clone());
    rt::gset(n::G_LIFE_WORDS, rt::k(K + 585).clone());
    rt::gset(n::G_LIFE_THINGS, rt::add(&rt::add(&V::tuple({ let mut l918: Vec<V> = Vec::new();
    for x919 in rt::iter(&rt::g_checked(n::G_WHITE_GOODS, "WHITE_GOODS")?)? {
    let v_pair = x919;
    for x920 in rt::iter(&v_pair)? {
    let v_name = x920;
    l918.push(v_name.clone());
    }
    }
l918 }), &V::tuple({ let mut l921: Vec<V> = Vec::new();
    for x922 in rt::iter(&rt::g_checked(n::G_SMALL_APPLIANCES, "SMALL_APPLIANCES")?)? {
    let v_pair = x922;
    for x923 in rt::iter(&v_pair)? {
    let v_name = x923;
    l921.push(v_name.clone());
    }
    }
l921 }))?, rt::k(K + 586))?);
    rt::gset(n::G__longest_named, rt::def(&SIG__longest_named, vec![], self::_longest_named));
    rt::gset(n::G__named_as_a_place, rt::def(&SIG__named_as_a_place, vec![], self::_named_as_a_place));
    rt::gset(n::G_MACHINE_TAKES, rt::k(K + 587).clone());
    rt::gset(n::G__TAKE_WORDS, rt::b(B::frozenset, &[rt::k(K + 588).clone()], &[])?);
    rt::gset(n::G_TAKES_THINGS, V::tuple({ let mut l924: Vec<V> = Vec::new();
    for x925 in rt::iter(&rt::add(&rt::g_checked(n::G_WHITE_GOODS, "WHITE_GOODS")?, &rt::g_checked(n::G_SMALL_APPLIANCES, "SMALL_APPLIANCES")?)?)? {
    let v_pair = x925;
    for x926 in rt::iter(&v_pair)? {
    let v_name = x926;
    l924.push(v_name.clone());
    }
    }
l924 }));
    rt::gset(n::G__how_long_a_machine_takes, rt::def(&SIG__how_long_a_machine_takes, vec![], self::_how_long_a_machine_takes));
    rt::gset(n::G__the_job_needed_twice, rt::def(&SIG__the_job_needed_twice, vec![], self::_the_job_needed_twice));
    rt::gset(n::G__machine_takes, rt::def(&SIG__machine_takes, vec![], self::_machine_takes));
    rt::gset(n::G__appliance_life, rt::def(&SIG__appliance_life, vec![], self::_appliance_life));
    rt::gset(n::G_SCREW_HOLE, rt::k(K + 589).clone());
    rt::gset(n::G_FITTING_TEXT, rt::k(K + 590).clone());
    rt::gset(n::G__OVEN_PART, rt::k(K + 591).clone());
    rt::gset(n::G_FITTING_STANDDOWN, rt::k(K + 592).clone());
    rt::gset(n::G_FITTING_SHARED_STANDDOWN, rt::k(K + 593).clone());
    rt::gset(n::G__CUPBOARD_WORDS, rt::k(K + 594).clone());
    rt::gset(n::G__names_a_cupboard, rt::def(&SIG__names_a_cupboard, vec![], self::_names_a_cupboard));
    rt::gset(n::G__FITTING_ORDER, rt::k(K + 595).clone());
    rt::gset(n::G__FITTING_WORDS, rt::k(K + 596).clone());
    rt::gset(n::G__STAY_SHUT, rt::k(K + 597).clone());
    rt::gset(n::G__CROOKED, rt::k(K + 598).clone());
    rt::gset(n::G__fitting_repair, rt::def(&SIG__fitting_repair, vec![], self::_fitting_repair));
    rt::gset(n::G__BATH_CITY, rt::k(K + 599).clone());
    rt::gset(n::G__BATH_EVERYDAY, rt::k(K + 600).clone());
    rt::gset(n::G__bath_length, rt::def(&SIG__bath_length, vec![], self::_bath_length));
    rt::gset(n::G__WINDOW_COST, rt::k(K + 601).clone());
    rt::gset(n::G__WINDOW_SAFE, rt::k(K + 602).clone());
    rt::gset(n::G__WINDOW_COST_RE, rt::pattern(rt::k(K + 603), &V::Int(0))?);
    rt::gset(n::G__WINDOW_ASKS, rt::k(K + 604).clone());
    rt::gset(n::G__broken_window, rt::def(&SIG__broken_window, vec![], self::_broken_window));
    rt::gset(n::G_TRADE_ASKS, rt::pattern(rt::k(K + 605), &V::Int(2))?);
    rt::gset(n::G_TRADES, rt::k(K + 606).clone());
    rt::gset(n::G_NOT_A_TRADE_WORDS, rt::k(K + 607).clone());
    rt::gset(n::G_NOT_A_TRADE, rt::pattern(&rt::add(&rt::add(rt::k(K + 180 /* \\b(?: */), &rt::method(rt::k(K + 181 /* | */), "join", &[rt::g_checked(n::G_NOT_A_TRADE_WORDS, "NOT_A_TRADE_WORDS")?], &[])?)?, rt::k(K + 182 /* )\\b */))?, &V::Int(0))?);
    rt::gset(n::G_the_trade_to_call, rt::def(&SIG_the_trade_to_call, vec![], self::the_trade_to_call));
    rt::gset(n::G__trade_for, rt::def(&SIG__trade_for, vec![], self::_trade_for));
    rt::gset(n::G_NOT_A_FENCE_JOB, rt::k(K + 608).clone());
    rt::gset(n::G__A_FENCE_WORD, rt::pattern(rt::k(K + 609 /* \\b(fence|fences|fencing|closeboard|boundary|post|posts)\\b */), &V::Int(2))?);
    rt::gset(n::G_BOILER_IS_WRONG, rt::pattern(rt::k(K + 610), &V::Int(0))?);
    rt::gset(n::G_A_THING_TO_BUY, rt::pattern(rt::k(K + 611), &V::Int(2))?);
    rt::gset(n::G_A_THING_TO_BUY_NAMED_FIRST, rt::pattern(rt::k(K + 612), &V::Int(2))?);
    Ok(())
}

fn init_3() -> R<()> {
    rt::gset(n::G_THE_THING_IN_HAND, rt::pattern(rt::k(K + 613), &V::Int(2))?);
    rt::gset(n::G_A_VISITOR, rt::pattern(rt::k(K + 614), &V::Int(2))?);
    rt::gset(n::G_A_FAULT_TO_CALL_SOMEONE_ABOUT, rt::pattern(rt::k(K + 615), &V::Int(2))?);
    rt::gset(n::G_A_WORK_DONE_TO_THE_THING, rt::pattern(rt::k(K + 616), &V::Int(2))?);
    rt::gset(n::G__a_visit_not_a_purchase, rt::def(&SIG__a_visit_not_a_purchase, vec![], self::_a_visit_not_a_purchase));
    rt::gset(n::G__the_boiler_is_not_the_fault, rt::def(&SIG__the_boiler_is_not_the_fault, vec![], self::_the_boiler_is_not_the_fault));
    rt::gset(n::G_HOME_SIZE, rt::pattern(rt::k(K + 617), &V::Int(0))?);
    rt::gset(n::G_HOME_SIZE_OPENER, rt::pattern(rt::k(K + 618), &V::Int(0))?);
    rt::gset(n::G_HOME_SIZE_CARRIED, rt::pattern(rt::k(K + 619), &V::Int(0))?);
    rt::gset(n::G__HEAT_OR_WARM_A_THING, rt::pattern(rt::k(K + 620), &V::Int(0))?);
    rt::gset(n::G__A_BODY_PART_BEING_WARMED, rt::b(B::frozenset, &[rt::k(K + 621).clone()], &[])?);
    rt::gset(n::G__a_room_being_heated, rt::def(&SIG__a_room_being_heated, vec![], self::_a_room_being_heated));
    rt::gset(n::G__not_a_size_of_a_home, rt::def(&SIG__not_a_size_of_a_home, vec![], self::_not_a_size_of_a_home));
    rt::gset(n::G__a_fence_is_named, rt::def(&SIG__a_fence_is_named, vec![], self::_a_fence_is_named));
    rt::gset(n::G__TAKING_PAINT_OFF, rt::k(K + 622).clone());
    rt::gset(n::G__WASHER_NEW, rt::k(K + 623).clone());
    rt::gset(n::G__washer_price, rt::def(&SIG__washer_price, vec![], self::_washer_price));
    rt::gset(n::G_RADIATOR_WHOLE_HOUSE, rt::k(K + 624).clone());
    rt::gset(n::G_RADIATOR_ONE, rt::k(K + 625).clone());
    rt::gset(n::G_RADIATOR_ALREADY_BLED, rt::k(K + 626).clone());
    rt::gset(n::G_RADIATOR_UP, rt::k(K + 627).clone());
    rt::gset(n::G_RADIATOR_DOWN, rt::k(K + 628).clone());
    rt::gset(n::G_RADIATOR_COLD, rt::k(K + 629).clone());
    rt::gset(n::G_RADIATOR_WARM, rt::k(K + 630).clone());
    rt::gset(n::G_RADIATOR_TOO_HOT, rt::k(K + 631).clone());
    rt::gset(n::G_RADIATOR_SAYS_COLD, rt::add(&rt::g_checked(n::G_RADIATOR_COLD, "RADIATOR_COLD")?, rt::k(K + 632))?);
    rt::gset(n::G__radiator_floor, rt::def(&SIG__radiator_floor, vec![], self::_radiator_floor));
    rt::gset(n::G__radiator_not_hot, rt::def(&SIG__radiator_not_hot, vec![], self::_radiator_not_hot));
    rt::gset(n::G_UPSTAIRS_ITEMS, rt::k(K + 633).clone());
    rt::gset(n::G__furniture_upstairs, rt::def(&SIG__furniture_upstairs, vec![], self::_furniture_upstairs));
    rt::gset(n::G__not_a_cook_ask, rt::def(&SIG__not_a_cook_ask, vec![], self::_not_a_cook_ask));
    rt::gset(n::G_LANDLORD_REPAIR_LETTER, crate::knowledge::lookup::the_fault(&[rt::k(K + 634).clone(), rt::k(K + 635).clone(), rt::default(crate::knowledge::lookup::n::G_the_fault, 2)])?);
    rt::gset(n::G_LANDLORD_JOB_FITTINGS, rt::k(K + 636).clone());
    rt::gset(n::G__paint_brush_care, rt::def(&SIG__paint_brush_care, vec![], self::_paint_brush_care));
    rt::gset(n::G_WASHING_MACHINE_FILTER, rt::k(K + 637).clone());
    rt::gset(n::G_TUMBLE_DRYER_FILTER, rt::k(K + 638).clone());
    rt::gset(n::G_EXTRACTOR_GREASE_FILTER, rt::k(K + 639).clone());
    rt::gset(n::G_FILTER_TURNS, V::Int(3));
    rt::gset(n::G_the_filter_of, rt::def(&SIG_the_filter_of, vec![], self::the_filter_of));
    rt::gset(n::G__CEILING_COLOUR_WORDS, rt::k(K + 640).clone());
    rt::gset(n::G__CEILING_HOW_TO, rt::k(K + 641).clone());
    rt::gset(n::G__asks_the_ceiling_colour, rt::def(&SIG__asks_the_ceiling_colour, vec![], self::_asks_the_ceiling_colour));
    rt::gset(n::G__the_paper_is_in_the_line, rt::def(&SIG__the_paper_is_in_the_line, vec![], self::_the_paper_is_in_the_line));
    rt::gset(n::G_A_SOUND_NAMED, rt::k(K + 642).clone());
    rt::gset(n::G__A_SOUND_STEM, rt::k(K + 643).clone());
    rt::gset(n::G_a_sound_is_named, rt::def(&SIG_a_sound_is_named, vec![], self::a_sound_is_named));
    rt::gset(n::G_not_a_sound, rt::def(&SIG_not_a_sound, vec![], self::not_a_sound));
    rt::gset(n::G__boiler_noise, rt::def(&SIG__boiler_noise, vec![], self::_boiler_noise));
    rt::gset(n::G__heating_goes_cold, rt::def(&SIG__heating_goes_cold, vec![], self::_heating_goes_cold));
    rt::gset(n::G__a_safety_ask, rt::def(&SIG__a_safety_ask, vec![], self::_a_safety_ask));
    rt::gset(n::G__A_BOILER_TOO, rt::pattern(rt::k(K + 644), &V::Int(2))?);
    rt::gset(n::G__WEIGHING_THE_TWO, rt::pattern(rt::k(K + 645), &V::Int(2))?);
    rt::gset(n::G__HEAT_PUMP_OR_BOILER, rt::k(K + 646).clone());
    rt::gset(n::G__HEAT_PUMP_MECHANICS, rt::k(K + 647).clone());
    rt::gset(n::G__heat_pump_answer, rt::def(&SIG__heat_pump_answer, vec![], self::_heat_pump_answer));
    rt::gset(n::G__OWN_BOUNDARY, rt::pattern(rt::k(K + 648 /* \\b(?:garden|yard|driveway|patio|allotment|boundary)\\b */), &V::Int(0))?);
    rt::gset(n::G__PUBLIC_WAY, rt::pattern(rt::k(K + 649), &V::Int(0))?);
    rt::gset(n::G__BLOCKED_DRAIN, rt::pattern(rt::k(K + 650), &V::Int(0))?);
    rt::gset(n::G__a_blocked_drain_of_your_own, rt::def(&SIG__a_blocked_drain_of_your_own, vec![], self::_a_blocked_drain_of_your_own));
    rt::gset(n::G__CAME_DOWN, rt::pattern(rt::k(K + 651), &V::Int(2))?);
    rt::gset(n::G__CAME_DOWN_ON, rt::pattern(rt::k(K + 652), &V::Int(2))?);
    rt::gset(n::G__STORM_LANDED, rt::pattern(rt::k(K + 653 /* \\b(?:on|onto|over|down|into)\\b */), &V::Int(2))?);
    rt::gset(n::G__STORM_TAKEN_OFF, rt::pattern(rt::k(K + 654), &V::Int(2))?);
    rt::gset(n::G__STORM_FELL_IN, rt::pattern(rt::k(K + 655 /* \\bf(?:ell|allen|alling)\\s+in\\b */), &V::Int(2))?);
    rt::gset(n::G__STORM_WEATHER, rt::pattern(rt::k(K + 656), &V::Int(2))?);
    rt::gset(n::G__storm_damage, rt::def(&SIG__storm_damage, vec![], self::_storm_damage));
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 657 /* sewage-coming-up */).clone(), rt::k(K + 658).clone(), rt::k(K + 659).clone(), rt::k(K + 660).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok(V::Bool(!rt::truthy(&self::_a_blocked_drain_of_your_own(&[v_understood.clone()])?)))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    rt::gset(n::G__A_DISHWASHER, rt::pattern(rt::k(K + 661), &V::Int(2))?);
    rt::gset(n::G__A_WASHER, rt::pattern(rt::k(K + 662 /* \\b(?:washing machine|washer|washer dryer|washer-dryer)\\b */), &V::Int(2))?);
    rt::gset(n::G__ONLY_A_MACHINE, rt::k(K + 663).clone());
    rt::gset(n::G__A_RESTOCK, rt::pattern(rt::k(K + 664), &V::Int(2))?);
    rt::gset(n::G__A_WHERE_IT_GOES, rt::pattern(rt::k(K + 665), &V::Int(2))?);
    rt::gset(n::G__a_machine_consumable, rt::def(&SIG__a_machine_consumable, vec![], self::_a_machine_consumable));
    rt::gset(n::G__WASHER_DRAWER, rt::k(K + 666).clone());
    rt::gset(n::G__DISHWASHER_COMPARTMENTS, rt::k(K + 667).clone());
    rt::gset(n::G__CONSUMABLE_WORDS, rt::k(K + 668).clone());
    rt::gset(n::G__leading_sentence, rt::def(&SIG__leading_sentence, vec![], self::_leading_sentence));
    rt::gset(n::G__where_the_consumable_goes, rt::def(&SIG__where_the_consumable_goes, vec![], self::_where_the_consumable_goes));
    rt::gset(n::G_WATER_USE, rt::k(K + 669).clone());
    rt::gset(n::G__water_use, rt::def(&SIG__water_use, vec![], self::_water_use));
    rt::gset(n::G__A_LENGTH_OF_STAY_ASK, rt::pattern(rt::k(K + 670), &V::Int(2))?);
    rt::gset(n::G__not_a_length_of_stay, rt::def(&SIG__not_a_length_of_stay, vec![], self::_not_a_length_of_stay));
    Ok(())
}

fn init_4() -> R<()> {
    rt::gset(n::G_ENTRIES, rt::add(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, &V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 671 /* dishwasher-rinse-before */).clone(), rt::k(K + 672).clone(), rt::k(K + 673).clone(), rt::k(K + 674).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 675 /* water-use */).clone(), rt::k(K + 676).clone(), rt::g(n::G__water_use), rt::k(K + 677).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_length_of_stay), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 678 /* storm-damage */).clone(), rt::k(K + 679).clone(), rt::k(K + 680).clone(), rt::k(K + 681).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__storm_damage), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]))?);
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 682 /* hose-ban */).clone(), rt::k(K + 683).clone(), rt::k(K + 684).clone(), rt::k(K + 685).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 686 /* make-a-bed */).clone(), rt::k(K + 687).clone(), rt::k(K + 688).clone(), rt::k(K + 689).clone(), V::Int(0), rt::k(K + 690).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 691 /* mattress-slide */).clone(), rt::k(K + 692).clone(), rt::k(K + 693).clone(), rt::k(K + 694).clone(), V::Int(0), rt::k(K + 695).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 696 /* cushion-wont-stay */).clone(), rt::k(K + 697).clone(), rt::k(K + 698).clone(), rt::k(K + 699).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 700 /* tradesman-bad-job */).clone(), rt::k(K + 701).clone(), rt::k(K + 702).clone(), rt::k(K + 703).clone(), V::Int(0), rt::k(K + 704).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_HOME_ROOM_WORDS, rt::k(K + 705).clone());
    rt::gset(n::G_NO_ROOM_WORDS, rt::k(K + 706).clone());
    rt::gset(n::G_WEARS_OUT, rt::k(K + 707).clone());
    rt::gset(n::G__WEAR_ASK, rt::k(K + 708).clone());
    rt::gset(n::G__NOT_A_WEAR, rt::k(K + 709).clone());
    rt::gset(n::G__a_wear, rt::def(&SIG__a_wear, vec![], self::_a_wear));
    rt::gset(n::G__worn_out_avoid, rt::def(&SIG__worn_out_avoid, vec![], self::_worn_out_avoid));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 710 /* worn-out-kit */).clone(), V::tuple(vec![V::tuple({ let mut l927: Vec<V> = Vec::new();
    for x928 in rt::iter(&rt::g_checked(n::G_WEARS_OUT, "WEARS_OUT")?)? {
    let v_row = x928;
    for x929 in rt::iter(&rt::index(&v_row, rt::k(K + 271 /* names */))?)? {
    let v_name = x929;
    l927.push(v_name.clone());
    }
    }
l927 }), rt::g_checked(n::G__WEAR_ASK, "_WEAR_ASK")?]), rt::g(n::G__a_wear), self::_worn_out_avoid(&[])?, V::Int(3), rt::g_checked(n::G__WEAR_ASK, "_WEAR_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

fn init_5() -> R<()> {
    let mut y930 = rt::g_checked(n::G_ENTRIES, "ENTRIES")?;
    let z930 = V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 711 /* no-room-at-home */).clone(), V::tuple(vec![rt::g_checked(n::G_HOME_ROOM_WORDS, "HOME_ROOM_WORDS")?, rt::g_checked(n::G_NO_ROOM_WORDS, "NO_ROOM_WORDS")?]), rt::k(K + 712).clone(), rt::k(K + 713).clone(), V::Int(2), rt::k(K + 714).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_space_in_the_house), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 715 /* room-feels-bigger */).clone(), rt::k(K + 716).clone(), rt::k(K + 717).clone(), rt::k(K + 718).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 719 /* house-safe-away */).clone(), rt::k(K + 720).clone(), rt::k(K + 721).clone(), rt::k(K + 722).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 723 /* burglar-alarm-going-off */).clone(), rt::k(K + 724).clone(), rt::k(K + 725).clone(), rt::k(K + 726).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]);
    rt::iadd(&mut y930, &z930)?;
    rt::gset(n::G_ENTRIES, y930);
    rt::gset(n::G_RUN_OUT_WORDS, rt::k(K + 727).clone());
    rt::gset(n::G_RUN_OUT_ROWS, rt::k(K + 728).clone());
    rt::gset(n::G__run_out_basics, rt::def(&SIG__run_out_basics, vec![], self::_run_out_basics));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 729 /* run-out-basics */).clone(), V::tuple(vec![rt::k(K + 730).clone(), rt::g_checked(n::G_RUN_OUT_WORDS, "RUN_OUT_WORDS")?]), rt::g(n::G__run_out_basics), rt::k(K + 731).clone(), V::Int(0), rt::g_checked(n::G_RUN_OUT_WORDS, "RUN_OUT_WORDS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 732 /* air-fryer-fault */).clone(), rt::k(K + 733).clone(), rt::k(K + 734).clone(), rt::k(K + 735).clone(), V::Int(4), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__MACHINE_FAULT, rt::k(K + 736).clone());
    rt::gset(n::G__MACHINE_WORDS, rt::k(K + 737).clone());
    rt::gset(n::G__MACHINE_DECISION, rt::k(K + 738).clone());
    rt::gset(n::G__COLD_STOP, rt::pattern(rt::k(K + 739), &V::Int(0))?);
    rt::gset(n::G__NOT_A_MACHINE, rt::k(K + 740).clone());
    rt::gset(n::G__GONE_WORDS, rt::k(K + 741).clone());
    rt::gset(n::G__OTHER_FAULT, rt::pattern(&rt::join(rt::k(K + 181 /* | */), { let mut l931: Vec<V> = Vec::new();
    for x932 in rt::iter(&rt::g_checked(n::G__MACHINE_FAULT, "_MACHINE_FAULT")?)? {
    let v_word = x932;
    if !!rt::contains(&rt::g_checked(n::G__GONE_WORDS, "_GONE_WORDS")?, &v_word)? { continue; }
    l931.push(rt::add(&rt::add(rt::k(K + 5 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 5 /* \\b */))?);
    }
l931 })?, &V::Int(0))?);
    rt::gset(n::G__AN_ANIMAL_IN_THE_MACHINE, rt::pattern(rt::k(K + 742), &V::Int(0))?);
    rt::gset(n::G__A_SYMPTOM, rt::pattern(&rt::join(rt::k(K + 181 /* | */), { let mut l933: Vec<V> = Vec::new();
    for x934 in rt::iter(rt::k(K + 743))? {
    let v_word = x934;
    l933.push(rt::add(&rt::add(rt::k(K + 5 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 5 /* \\b */))?);
    }
l933 })?, &V::Int(0))?);
    rt::gset(n::G__ASKS_HOW, rt::pattern(rt::k(K + 744), &V::Int(0))?);
    rt::gset(n::G__A_PART_OF_A_PERSON, rt::pattern(rt::k(K + 745), &V::Int(0))?);
    rt::gset(n::G__not_a_machine_that_has_gone, rt::def(&SIG__not_a_machine_that_has_gone, vec![], self::_not_a_machine_that_has_gone));
    rt::gset(n::G__machine_broke, rt::def(&SIG__machine_broke, vec![], self::_machine_broke));
    rt::gset(n::G__A_DRAIN_FAULT, rt::k(K + 746).clone());
    rt::gset(n::G__MACHINE_PARTS, V::tuple(vec![rt::k(K + 747).clone(), rt::k(K + 748).clone(), rt::add(rt::k(K + 749), &rt::g_checked(n::G__A_DRAIN_FAULT, "_A_DRAIN_FAULT")?)?, rt::k(K + 750).clone()]));
    rt::gset(n::G__DRYER_KINDS, rt::k(K + 751).clone());
    rt::gset(n::G__CHOOSING_WORDS, rt::k(K + 752).clone());
    rt::gset(n::G__PUMP_FAULT, rt::k(K + 753).clone());
    rt::gset(n::G__MACHINE_PART_TEXT, rt::k(K + 754).clone());
    rt::gset(n::G__machine_part, rt::def(&SIG__machine_part, vec![], self::_machine_part));
    rt::gset(n::G__the_washers_drain_has_its_own_answer, rt::def(&SIG__the_washers_drain_has_its_own_answer, vec![], self::_the_washers_drain_has_its_own_answer));
    Ok(())
}

fn init_6() -> R<()> {
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 755 /* machine-part */).clone(), V::tuple(vec![rt::add(rt::k(K + 756), &rt::g_checked(n::G__A_DRAIN_FAULT, "_A_DRAIN_FAULT")?)?, rt::k(K + 757).clone()]), rt::g(n::G__machine_part), rt::k(K + 758).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_washers_drain_has_its_own_answer), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__GARMENT_IN_THE_LINE, rt::k(K + 759).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 760 /* machine-stopped */).clone(), V::tuple(vec![rt::g_checked(n::G__MACHINE_FAULT, "_MACHINE_FAULT")?, rt::g_checked(n::G__MACHINE_WORDS, "_MACHINE_WORDS")?]), rt::g(n::G__machine_broke), rt::add(&rt::add(&rt::g_checked(n::G__MACHINE_DECISION, "_MACHINE_DECISION")?, rt::k(K + 761))?, &rt::g_checked(n::G__GARMENT_IN_THE_LINE, "_GARMENT_IN_THE_LINE")?)?, V::Int(1), rt::k(K + 762).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(true), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__MOWER_PETROL, rt::k(K + 763).clone());
    rt::gset(n::G__MOWER_BLADE, rt::k(K + 764).clone());
    rt::gset(n::G__MOWER_SERVICE, rt::k(K + 765).clone());
    rt::gset(n::G__MOWER_CORDLESS, rt::k(K + 766).clone());
    rt::gset(n::G__MOWER_BATTERY_BUY, rt::k(K + 767).clone());
    rt::gset(n::G__MOWER_BATTERY, rt::k(K + 768).clone());
    rt::gset(n::G__mower, rt::def(&SIG__mower, vec![], self::_mower));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 769 /* mower-service */).clone(), rt::k(K + 770).clone(), rt::g(n::G__mower), rt::k(K + 771).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 772 /* tile-wall */).clone(), rt::k(K + 773).clone(), rt::k(K + 774).clone(), rt::k(K + 775).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 776 /* grout-tiles */).clone(), rt::k(K + 777).clone(), rt::k(K + 778).clone(), rt::k(K + 779).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 780 /* sand-a-wood-floor */).clone(), rt::k(K + 781).clone(), rt::k(K + 782).clone(), rt::k(K + 783).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 784 /* shed-base */).clone(), rt::k(K + 785).clone(), rt::k(K + 786).clone(), rt::k(K + 787).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 788 /* fit-a-cat-flap */).clone(), rt::k(K + 789).clone(), rt::k(K + 790).clone(), rt::k(K + 791).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 792 /* fit-a-washing-machine */).clone(), rt::k(K + 793).clone(), rt::k(K + 794).clone(), rt::k(K + 795).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 796 /* fit-skirting-boards */).clone(), rt::k(K + 797).clone(), rt::k(K + 798).clone(), rt::k(K + 799).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 800 /* fit-coving */).clone(), rt::k(K + 801).clone(), rt::k(K + 802).clone(), rt::k(K + 803).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 804 /* drill-into-a-tile */).clone(), rt::k(K + 805).clone(), rt::k(K + 806).clone(), rt::k(K + 807).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 808 /* fit-door-handle */).clone(), rt::k(K + 809).clone(), rt::k(K + 810).clone(), rt::k(K + 811).clone(), V::Int(0), rt::k(K + 812).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 813 /* plaster-wall */).clone(), rt::k(K + 814).clone(), rt::k(K + 815).clone(), rt::k(K + 816).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

fn init_7() -> R<()> {
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 817 /* fit-toilet-seat */).clone(), rt::k(K + 818).clone(), rt::k(K + 819).clone(), rt::k(K + 820).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 821 /* fit-a-toilet */).clone(), rt::k(K + 822).clone(), rt::k(K + 823).clone(), rt::k(K + 824).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 825 /* wire-plug */).clone(), rt::k(K + 826).clone(), rt::k(K + 827).clone(), rt::k(K + 828).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 829 /* fuse-rating */).clone(), rt::k(K + 830).clone(), rt::k(K + 831).clone(), rt::k(K + 832).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 833 /* ceiling-light */).clone(), rt::k(K + 834).clone(), rt::k(K + 835).clone(), rt::k(K + 836).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 837 /* choosing-a-mover */).clone(), rt::k(K + 838).clone(), rt::k(K + 839).clone(), rt::k(K + 840).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_CRAFT_KINDS, rt::k(K + 841).clone());
    rt::gset(n::G_KNITTING_MEANINGS, rt::k(K + 842).clone());
    rt::gset(n::G__read_pattern, rt::def(&SIG__read_pattern, vec![], self::_read_pattern));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 843 /* read-a-craft-pattern */).clone(), rt::k(K + 844).clone(), rt::g(n::G__read_pattern), rt::k(K + 845).clone(), V::Int(1), rt::k(K + 846).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__A_PURL, rt::pattern(rt::k(K + 847 /* \\bpurl(?:s|wise|ed|ing)?\\b */), &V::Int(2))?);
    rt::gset(n::G__A_SEWING_MACHINE, rt::pattern(rt::k(K + 848 /* \\bsewing\\s+machine\\b|\\bmachine\\s+sewing\\b */), &V::Int(2))?);
    rt::gset(n::G__A_PATCH, rt::pattern(rt::k(K + 849 /* \\bpatch(?:es|ing|ed)?\\b */), &V::Int(2))?);
    rt::gset(n::G__A_THREAD_NEEDLE, rt::pattern(rt::k(K + 850), &V::Int(2))?);
    rt::gset(n::G__A_POM_POM, rt::pattern(rt::k(K + 851 /* \\bpom\\s?-?\\s?poms?\\b */), &V::Int(2))?);
    rt::gset(n::G__A_IN_THE_ROUND, rt::pattern(rt::k(K + 852), &V::Int(2))?);
    rt::gset(n::G__A_A_SOCK, rt::pattern(rt::k(K + 853 /* \\bsocks?\\b|\\btwo\\s+at\\s+a\\s+time\\b */), &V::Int(2))?);
    rt::gset(n::G__A_JOIN_WOOL, rt::pattern(rt::k(K + 854), &V::Int(2))?);
    rt::gset(n::G__A_NEEDLE_SIZE, rt::pattern(rt::k(K + 855), &V::Int(2))?);
    rt::gset(n::G__A_DEFINITION_ASK, rt::pattern(rt::k(K + 856), &V::Int(2))?);
    rt::gset(n::G__A_GETTING_INTO, rt::pattern(rt::k(K + 857), &V::Int(2))?);
    rt::gset(n::G__start_craft_applies, rt::def(&SIG__start_craft_applies, vec![], self::_start_craft_applies));
    rt::gset(n::G__start_craft, rt::def(&SIG__start_craft, vec![], self::_start_craft));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 858 /* start-a-craft */).clone(), rt::k(K + 859).clone(), rt::g(n::G__start_craft), rt::k(K + 860).clone(), V::Int(1), rt::k(K + 861).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__start_craft_applies), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__read_tape, rt::def(&SIG__read_tape, vec![], self::_read_tape));
    rt::gset(n::G__read_level, rt::def(&SIG__read_level, vec![], self::_read_level));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 862 /* read-a-tape-measure */).clone(), rt::k(K + 863).clone(), rt::g(n::G__read_tape), rt::k(K + 864).clone(), V::Int(1), rt::k(K + 865).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 866 /* use-a-spirit-level */).clone(), rt::k(K + 867).clone(), rt::g(n::G__read_level), rt::k(K + 868).clone(), V::Int(1), rt::k(K + 869).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

fn init_8() -> R<()> {
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 870 /* shower-leak */).clone(), rt::k(K + 871).clone(), rt::k(K + 872).clone(), rt::k(K + 873).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 874 /* mattress-sag */).clone(), rt::k(K + 875).clone(), rt::k(K + 876).clone(), rt::k(K + 877).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 878 /* mattress-flip */).clone(), rt::k(K + 879).clone(), rt::k(K + 880).clone(), rt::k(K + 881).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 882 /* pillow-flat */).clone(), rt::k(K + 883).clone(), rt::k(K + 884).clone(), rt::k(K + 885).clone(), V::Int(3), rt::k(K + 886).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 887 /* bed-squeak */).clone(), rt::k(K + 888).clone(), rt::k(K + 889).clone(), rt::k(K + 890).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 891 /* sofa-sag */).clone(), rt::k(K + 892).clone(), rt::k(K + 893).clone(), rt::k(K + 894).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 895 /* stop-fading */).clone(), rt::k(K + 896).clone(), rt::k(K + 897).clone(), rt::k(K + 898).clone(), V::Int(1), rt::k(K + 899).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 900 /* curtain-blocks-light */).clone(), rt::k(K + 901).clone(), rt::k(K + 902).clone(), rt::k(K + 903).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_WHITE_ONLY, rt::k(K + 904).clone());
    rt::gset(n::G_SCRATCH_WORDS, rt::k(K + 905).clone());
    rt::gset(n::G__not_only_a_white_mark, rt::def(&SIG__not_only_a_white_mark, vec![], self::_not_only_a_white_mark));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 906 /* table-scratch */).clone(), rt::k(K + 907).clone(), rt::k(K + 908).clone(), rt::k(K + 909).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_only_a_white_mark), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 910 /* chipped-china */).clone(), rt::k(K + 911).clone(), rt::k(K + 912).clone(), rt::k(K + 913).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "extend", &[V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 914 /* move-appliance */).clone(), rt::k(K + 915).clone(), rt::k(K + 916).clone(), rt::k(K + 917).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 918 /* move-washer */).clone(), rt::k(K + 919).clone(), rt::k(K + 920).clone(), rt::k(K + 921).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?])], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 922 /* set-an-oven-clock */).clone(), rt::k(K + 923).clone(), rt::k(K + 924).clone(), rt::k(K + 925).clone(), V::Int(2), rt::k(K + 926).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 927 /* replace-a-shower-head */).clone(), rt::k(K + 928).clone(), rt::k(K + 929).clone(), rt::k(K + 930).clone(), V::Int(1), rt::k(K + 931).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 932 /* shower-curtain-clinging */).clone(), rt::k(K + 933).clone(), rt::k(K + 934).clone(), rt::k(K + 935).clone(), V::Int(1), rt::k(K + 936).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__FUEL_HOB, rt::k(K + 937 /* gas hob */).clone());
    Ok(())
}

fn init_9() -> R<()> {
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 938 /* cooking-fuel */).clone(), rt::k(K + 939).clone(), rt::k(K + 940).clone(), rt::k(K + 941).clone(), V::Int(1), rt::k(K + 942).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 943 /* heating-fuel */).clone(), rt::k(K + 944).clone(), rt::k(K + 945).clone(), rt::k(K + 946).clone(), V::Int(2), rt::k(K + 947).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G_not_a_sound), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 948 /* use-the-washer */).clone(), rt::k(K + 949).clone(), rt::k(K + 950).clone(), rt::k(K + 951).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_machine_that_has_gone), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 952 /* hang-door */).clone(), rt::k(K + 953).clone(), rt::k(K + 954).clone(), rt::k(K + 955).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_APPLIANCE_HEAT, rt::k(K + 956).clone());
    rt::gset(n::G__HEAT_ASK, rt::k(K + 957).clone());
    rt::gset(n::G__HEAT_NOT_FOOD, rt::k(K + 958).clone());
    rt::gset(n::G__heat_row, rt::def(&SIG__heat_row, vec![], self::_heat_row));
    'l936: for x935 in rt::iter(&rt::g_checked(n::G_APPLIANCE_HEAT, "APPLIANCE_HEAT")?)? {
        let w937 = x935;
        let u937 = rt::unpack(&w937, 3)?;
        rt::gset(n::G__names, u937[0].clone());
        rt::gset(n::G__slug, u937[1].clone());
        rt::gset(n::G__said, u937[2].clone());
        let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[self::_heat_row(&[rt::g_checked(n::G__names, "_names")?, rt::g_checked(n::G__slug, "_slug")?, rt::g_checked(n::G__said, "_said")?])?], &[])?;
    }
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 959 /* water-softener-salt */).clone(), rt::k(K + 960).clone(), rt::k(K + 961).clone(), rt::k(K + 962).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 963 /* soften-hard-water */).clone(), rt::k(K + 964).clone(), rt::k(K + 965).clone(), rt::k(K + 966).clone(), V::Int(0), rt::k(K + 967).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_A_SOFTENER_SALT_WORD, rt::k(K + 968).clone());
    rt::gset(n::G__not_the_buying_question, rt::def(&SIG__not_the_buying_question, vec![], self::_not_the_buying_question));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 969 /* water-softener-salt-named */).clone(), rt::k(K + 970).clone(), rt::k(K + 961).clone(), rt::k(K + 971).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_the_buying_question), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 972 /* water-softener-worth-it */).clone(), rt::k(K + 973).clone(), rt::k(K + 974).clone(), rt::k(K + 975).clone(), V::Int(4), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 976 /* water-softener-fault */).clone(), rt::k(K + 977).clone(), rt::k(K + 978).clone(), rt::k(K + 979).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__chip_says, rt::def(&SIG__chip_says, vec![], self::_chip_says));
    rt::gset(n::G__a_chip_in_it, rt::def(&SIG__a_chip_in_it, vec![], self::_a_chip_in_it));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 980 /* chip-in-a-surface */).clone(), rt::k(K + 981).clone(), rt::g(n::G__a_chip_in_it), rt::k(K + 982).clone(), V::Int(4), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

fn init_10() -> R<()> {
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 983 /* water-heater-valve */).clone(), rt::k(K + 984).clone(), rt::k(K + 985).clone(), rt::k(K + 986).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__HOT_FAULT_LEAK, rt::k(K + 987).clone());
    rt::gset(n::G__HOT_FAULT_COLD, rt::k(K + 988).clone());
    rt::gset(n::G__HOT_FAULT_LEAK_ANSWER, rt::k(K + 989).clone());
    rt::gset(n::G__HOT_FAULT_COLD_ANSWER, rt::k(K + 990).clone());
    rt::gset(n::G__HOT_FAULT_TEST, rt::k(K + 991).clone());
    rt::gset(n::G__HOT_FAULT_TEST_ANSWER, rt::k(K + 992).clone());
    rt::gset(n::G__HOT_FAULT_TRIP_ANSWER, rt::k(K + 993).clone());
    rt::gset(n::G__hot_water_fault, rt::def(&SIG__hot_water_fault, vec![], self::_hot_water_fault));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 994 /* hot-water-faults */).clone(), rt::k(K + 995).clone(), rt::g(n::G__hot_water_fault), rt::k(K + 996).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__SERVICE_WORDS, rt::k(K + 997).clone());
    rt::gset(n::G__service_machine, rt::def(&SIG__service_machine, vec![], self::_service_machine));
    rt::gset(n::G__a_service_worth, rt::def(&SIG__a_service_worth, vec![], self::_a_service_worth));
    rt::gset(n::G__PROPERTY_WORDS, rt::k(K + 998).clone());
    rt::gset(n::G_PROPERTY_DEFINITION_ASKS, rt::k(K + 999).clone());
    rt::gset(n::G_PROPERTY_SERVICE_WORDS, rt::k(K + 1000).clone());
    rt::gset(n::G_PROPERTY_SERVICE_CONTEXT, rt::k(K + 1001).clone());
    rt::gset(n::G__property_word, rt::def(&SIG__property_word, vec![], self::_property_word));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1002 /* machine-service-worth */).clone(), V::tuple(vec![rt::k(K + 1003).clone(), rt::g_checked(n::G__SERVICE_WORDS, "_SERVICE_WORDS")?]), rt::g(n::G__a_service_worth), rt::k(K + 1004).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__MACHINE_KEEPS, rt::k(K + 1005).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1006 /* machine-keeps-failing */).clone(), V::tuple(vec![rt::g_checked(n::G__MACHINE_WORDS, "_MACHINE_WORDS")?, rt::g_checked(n::G__MACHINE_KEEPS, "_MACHINE_KEEPS")?]), rt::k(K + 1007).clone(), rt::k(K + 1008).clone(), V::Int(0), rt::k(K + 1009).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__A_PAIR_OF_GLASSES, rt::pattern(rt::k(K + 1010 /* \\bglasses\\b|\\bspectacles\\b|\\bspecs\\b|\\beyeglasses\\b */), &V::Int(2))?);
    rt::gset(n::G__not_a_pair_of_glasses, rt::def(&SIG__not_a_pair_of_glasses, vec![], self::_not_a_pair_of_glasses));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1011 /* broken-glass-on-the-floor */).clone(), rt::k(K + 1012).clone(), rt::k(K + 1013).clone(), rt::k(K + 1014).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_pair_of_glasses), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__NEED_A_TRADE_ASK, rt::k(K + 1015).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1016 /* need-a-plumber */).clone(), V::tuple(vec![rt::k(K + 1017).clone(), rt::g_checked(n::G__NEED_A_TRADE_ASK, "_NEED_A_TRADE_ASK")?]), rt::k(K + 1018).clone(), rt::k(K + 1019).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1020 /* need-an-electrician */).clone(), V::tuple(vec![rt::k(K + 1021).clone(), rt::add(&rt::g_checked(n::G__NEED_A_TRADE_ASK, "_NEED_A_TRADE_ASK")?, rt::k(K + 1022))?]), rt::k(K + 1023).clone(), rt::k(K + 1024).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__PAPER_THINGS, rt::k(K + 1025).clone());
    rt::gset(n::G__PAPER_AGEING, rt::k(K + 1026).clone());
    rt::gset(n::G__PAPER_PHOTOS, rt::k(K + 1027).clone());
    rt::gset(n::G__PAPER_SMELL, rt::k(K + 1028).clone());
    rt::gset(n::G__keeping_paper, rt::def(&SIG__keeping_paper, vec![], self::_keeping_paper));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1029 /* paper-going-yellow */).clone(), V::tuple(vec![rt::g_checked(n::G__PAPER_THINGS, "_PAPER_THINGS")?, rt::g_checked(n::G__PAPER_AGEING, "_PAPER_AGEING")?]), rt::g(n::G__keeping_paper), rt::k(K + 1030).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__craft_entries, rt::import_from(crate::knowledge::home_craft::ID, "entries")?);
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1031 /* property-word */).clone(), V::tuple(vec![V::tuple({ let mut l938: Vec<V> = Vec::new();
    for x939 in rt::iter(&rt::g_checked(n::G__PROPERTY_WORDS, "_PROPERTY_WORDS")?)? {
    let u940 = rt::unpack(&x939, 2)?;
    let v_keys = u940[0].clone();
    let v__ = u940[1].clone();
    for x941 in rt::iter(&v_keys)? {
    let v_key = x941;
    l938.push(v_key.clone());
    }
    }
l938 }), rt::g_checked(n::G_PROPERTY_DEFINITION_ASKS, "PROPERTY_DEFINITION_ASKS")?]), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    Ok(self::_property_word(&[v_understood.clone()])?)
}) }, rt::k(K + 1032).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1033 /* machine-hot */).clone(), rt::k(K + 1034).clone(), rt::k(K + 1035).clone(), rt::k(K + 1036).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1037 /* keeping-on-top-of-the-house */).clone(), rt::k(K + 1038).clone(), rt::k(K + 1039).clone(), rt::k(K + 1040).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

fn init_11() -> R<()> {
    rt::gset(n::G__A_BOUNDARY_THING, rt::pattern(rt::k(K + 1041), &V::Int(2))?);
    rt::gset(n::G__not_a_boundary, rt::def(&SIG__not_a_boundary, vec![], self::_not_a_boundary));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1042 /* party-wall */).clone(), rt::k(K + 1043).clone(), rt::k(K + 1044).clone(), rt::k(K + 1045).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_boundary), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let w942 = rt::add(&crate::knowledge::home_craft::entries(&[])?, &rt::g_checked(n::G_ENTRIES, "ENTRIES")?)?;
    rt::set_slice(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, &V::None, &V::None, &w942)?;
    rt::gset(n::G__HOME_WORDS_2, rt::k(K + 1046).clone());
    rt::gset(n::G_HOME_DEFINITION_ASKS_2, rt::k(K + 1047).clone());
    rt::gset(n::G__home_word_2, rt::def(&SIG__home_word_2, vec![], self::_home_word_2));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1048 /* home-word-2 */).clone(), V::tuple(vec![V::tuple({ let mut l943: Vec<V> = Vec::new();
    for x944 in rt::iter(&rt::g_checked(n::G__HOME_WORDS_2, "_HOME_WORDS_2")?)? {
    let u945 = rt::unpack(&x944, 3)?;
    let v_keys = u945[0].clone();
    let v__ = u945[1].clone();
    let v__ = u945[2].clone();
    for x946 in rt::iter(&v_keys)? {
    let v_key = x946;
    l943.push(v_key.clone());
    }
    }
l943 }), rt::g_checked(n::G_HOME_DEFINITION_ASKS_2, "HOME_DEFINITION_ASKS_2")?]), rt::g(n::G__home_word_2), rt::k(K + 1049).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1050 /* old-carpet */).clone(), rt::k(K + 1051).clone(), rt::k(K + 1052).clone(), rt::k(K + 1053).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1054 /* dry-wet-shoes */).clone(), rt::k(K + 1055).clone(), rt::k(K + 1056).clone(), rt::k(K + 1057).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__METRE, rt::k(K + 1058).clone());
    rt::gset(n::G__SAID_NUMBER, rt::k(K + 1059).clone());
    rt::gset(n::G__A_NUMBER, rt::k(K + 1060).clone());
    rt::gset(n::G__A_UNIT, rt::k(K + 1061).clone());
    rt::gset(n::G__SIDE_BY_SIDE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G__A_NUMBER, "_A_NUMBER")?, rt::k(K + 1062 /* \\s* */))?, &rt::g_checked(n::G__A_UNIT, "_A_UNIT")?)?, rt::k(K + 1063 /* \\s*(?:by|x|×|\\*)\\s* */))?, &rt::g_checked(n::G__A_NUMBER, "_A_NUMBER")?)?, rt::k(K + 1062 /* \\s* */))?, &rt::g_checked(n::G__A_UNIT, "_A_UNIT")?)?, &V::Int(0))?);
    rt::gset(n::G__A_SQUARE, rt::pattern(&rt::add(&rt::g_checked(n::G__A_NUMBER, "_A_NUMBER")?, rt::k(K + 1064))?, &V::Int(0))?);
    rt::gset(n::G__A_LENGTH, rt::pattern(&rt::add(&rt::g_checked(n::G__A_NUMBER, "_A_NUMBER")?, rt::k(K + 1065 /* \\s*(mm|cm|metres?|meters?|m|ft|feet|foot|yards?|yd)\\b */))?, &V::Int(0))?);
    rt::gset(n::G__A_LONG_AND_HIGH, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G__A_NUMBER, "_A_NUMBER")?, rt::k(K + 1062 /* \\s* */))?, &rt::g_checked(n::G__A_UNIT, "_A_UNIT")?)?, rt::k(K + 1066 /* \\s*(?:long|wide|deep|tall)\\s*(?:and|by|x|×|\\*|,)\\s* */))?, &rt::g_checked(n::G__A_NUMBER, "_A_NUMBER")?)?, rt::k(K + 1062 /* \\s* */))?, &rt::g_checked(n::G__A_UNIT, "_A_UNIT")?)?, rt::k(K + 1067 /* \\s*(?:high|tall|deep)\\b */))?, &V::Int(0))?);
    rt::gset(n::G__A_HIGH_AND_LONG, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G__A_NUMBER, "_A_NUMBER")?, rt::k(K + 1062 /* \\s* */))?, &rt::g_checked(n::G__A_UNIT, "_A_UNIT")?)?, rt::k(K + 1068 /* \\s*(?:high|tall|deep)\\s*(?:and|by|x|×|\\*|,)\\s* */))?, &rt::g_checked(n::G__A_NUMBER, "_A_NUMBER")?)?, rt::k(K + 1062 /* \\s* */))?, &rt::g_checked(n::G__A_UNIT, "_A_UNIT")?)?, rt::k(K + 1069 /* \\s*(?:long|wide|deep|tall)\\b */))?, &V::Int(0))?);
    rt::gset(n::G__A_CEILING_BEFORE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G__A_NUMBER, "_A_NUMBER")?, rt::k(K + 1062 /* \\s* */))?, &rt::g_checked(n::G__A_UNIT, "_A_UNIT")?)?, rt::k(K + 1070 /* \\s*(?:high\\s+)?ceilings\\b */))?, &V::Int(0))?);
    rt::gset(n::G__A_CEILING_AFTER, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 1071 /* \\bceiling\\s+height\\s*(?:of\\s+)? */), &rt::g_checked(n::G__A_NUMBER, "_A_NUMBER")?)?, rt::k(K + 1062 /* \\s* */))?, &rt::g_checked(n::G__A_UNIT, "_A_UNIT")?)?, rt::k(K + 1072 /* |\\bceilings?\\s+of\\s+ */))?, &rt::g_checked(n::G__A_NUMBER, "_A_NUMBER")?)?, rt::k(K + 1062 /* \\s* */))?, &rt::g_checked(n::G__A_UNIT, "_A_UNIT")?)?, &V::Int(0))?);
    rt::gset(n::G__A_CEILING_THING, rt::pattern(rt::k(K + 1073 /* \\bceilings?\\b */), &V::Int(0))?);
    rt::gset(n::G__DEFAULT_CEILING, V::Float(2.4));
    rt::gset(n::G__said_number, rt::def(&SIG__said_number, vec![], self::_said_number));
    rt::gset(n::G__in_metres, rt::def(&SIG__in_metres, vec![], self::_in_metres));
    rt::gset(n::G__measurements, rt::def(&SIG__measurements, vec![], self::_measurements));
    rt::gset(n::G__the_ceiling, rt::def(&SIG__the_ceiling, vec![], self::_the_ceiling));
    rt::gset(n::G__ONE_SURFACE, rt::pattern(rt::k(K + 1074), &V::Int(2))?);
    rt::gset(n::G__A_ROOM, rt::pattern(rt::k(K + 1075), &V::Int(2))?);
    rt::gset(n::G__wall_area, rt::def(&SIG__wall_area, vec![V::Undef, V::None], self::_wall_area));
    rt::gset(n::G__the_line, rt::def(&SIG__the_line, vec![], self::_the_line));
    rt::gset(n::G__wall_width_and_height, rt::def(&SIG__wall_width_and_height, vec![V::Undef, V::None], self::_wall_width_and_height));
    rt::gset(n::G__the_size_said_before, rt::def(&SIG__the_size_said_before, vec![], self::_the_size_said_before));
    rt::gset(n::G__SURFACE_WORD, rt::k(K + 1076).clone());
    rt::gset(n::G__sized_by_the_chat_before, rt::def(&SIG__sized_by_the_chat_before, vec![], self::_sized_by_the_chat_before));
    rt::gset(n::G__the_surface, rt::def(&SIG__the_surface, vec![], self::_the_surface));
    rt::gset(n::G__a_lay_size, rt::def(&SIG__a_lay_size, vec![], self::_a_lay_size));
    rt::gset(n::G__a_piece, rt::def(&SIG__a_piece, vec![], self::_a_piece));
    rt::gset(n::G__up, rt::def(&SIG__up, vec![], self::_up));
    rt::gset(n::G__said, rt::def(&SIG__said, vec![], self::_said));
    rt::gset(n::G__boxes, rt::def(&SIG__boxes, vec![], self::_boxes));
    rt::gset(n::G__counted, rt::def(&SIG__counted, vec![V::Undef, V::Undef, V::None], self::_counted));
    rt::gset(n::G__about_the_area, rt::def(&SIG__about_the_area, vec![], self::_about_the_area));
    rt::gset(n::G__how_many_tiles, rt::call(&rt::g(n::G__sized_by_the_chat_before), &[rt::def(&SIG__how_many_tiles, vec![], self::_how_many_tiles)], &[])?);
    rt::gset(n::G__how_many_decking, rt::call(&rt::g(n::G__sized_by_the_chat_before), &[rt::def(&SIG__how_many_decking, vec![], self::_how_many_decking)], &[])?);
    rt::gset(n::G__how_many_fence, rt::call(&rt::g(n::G__sized_by_the_chat_before), &[rt::def(&SIG__how_many_fence, vec![], self::_how_many_fence)], &[])?);
    rt::gset(n::G__how_many_bricks, rt::call(&rt::g(n::G__sized_by_the_chat_before), &[rt::def(&SIG__how_many_bricks, vec![], self::_how_many_bricks)], &[])?);
    rt::gset(n::G__how_many_floorboards, rt::call(&rt::g(n::G__sized_by_the_chat_before), &[rt::def(&SIG__how_many_floorboards, vec![], self::_how_many_floorboards)], &[])?);
    rt::gset(n::G__how_many_skirting, rt::call(&rt::g(n::G__sized_by_the_chat_before), &[rt::def(&SIG__how_many_skirting, vec![], self::_how_many_skirting)], &[])?);
    rt::gset(n::G__how_many_plasterboard, rt::call(&rt::g(n::G__sized_by_the_chat_before), &[rt::def(&SIG__how_many_plasterboard, vec![], self::_how_many_plasterboard)], &[])?);
    rt::gset(n::G__NOT_A_TASK, rt::k(K + 1077).clone());
    rt::gset(n::G__DOUBLE_DUTY, rt::k(K + 1078).clone());
    rt::gset(n::G__A_SUBJECT_OR_MODAL, rt::k(K + 1079).clone());
    rt::gset(n::G__OURS, rt::k(K + 1080).clone());
    rt::gset(n::G__A_JOB_WORD, rt::k(K + 1081).clone());
    rt::gset(n::G__A_UNIT_WORD, rt::k(K + 1082).clone());
    rt::gset(n::G__A_CAME_AWAY, rt::k(K + 1083).clone());
    rt::gset(n::G__A_LOOKING_BACK, rt::k(K + 1084).clone());
    rt::gset(n::G__the_material_is_the_subject, rt::def(&SIG__the_material_is_the_subject, vec![], self::_the_material_is_the_subject));
    Ok(())
}

fn init_12() -> R<()> {
    let mut y947 = rt::g_checked(n::G_ENTRIES, "ENTRIES")?;
    let z947 = V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 1085 /* tile-quantity */).clone(), rt::k(K + 1086).clone(), rt::g_checked(n::G__how_many_tiles, "_how_many_tiles")?, rt::add(&rt::g_checked(n::G__NOT_A_TASK, "_NOT_A_TASK")?, rt::k(K + 1087))?, V::Int(1), rt::k(K + 1088).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_material_is_the_subject), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1089 /* decking-quantity */).clone(), rt::k(K + 1090).clone(), rt::g_checked(n::G__how_many_decking, "_how_many_decking")?, rt::add(&rt::g_checked(n::G__NOT_A_TASK, "_NOT_A_TASK")?, rt::k(K + 1091))?, V::Int(1), rt::k(K + 1088).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_material_is_the_subject), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1092 /* fence-quantity */).clone(), rt::k(K + 1093).clone(), rt::g_checked(n::G__how_many_fence, "_how_many_fence")?, rt::add(&rt::g_checked(n::G__NOT_A_TASK, "_NOT_A_TASK")?, rt::k(K + 1094))?, V::Int(1), rt::k(K + 1088).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_material_is_the_subject), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1095 /* brick-quantity */).clone(), rt::k(K + 1096).clone(), rt::g_checked(n::G__how_many_bricks, "_how_many_bricks")?, rt::add(&rt::g_checked(n::G__NOT_A_TASK, "_NOT_A_TASK")?, rt::k(K + 1097))?, V::Int(1), rt::k(K + 1088).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_material_is_the_subject), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1098 /* floorboard-quantity */).clone(), rt::k(K + 1099).clone(), rt::g_checked(n::G__how_many_floorboards, "_how_many_floorboards")?, rt::add(&rt::g_checked(n::G__NOT_A_TASK, "_NOT_A_TASK")?, rt::k(K + 1100))?, V::Int(1), rt::k(K + 1088).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_material_is_the_subject), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1101 /* skirting-quantity */).clone(), rt::k(K + 1102).clone(), rt::g_checked(n::G__how_many_skirting, "_how_many_skirting")?, rt::add(&rt::g_checked(n::G__NOT_A_TASK, "_NOT_A_TASK")?, rt::k(K + 1103))?, V::Int(2), rt::k(K + 1088).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_material_is_the_subject), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1104 /* plasterboard-quantity */).clone(), rt::k(K + 1105).clone(), rt::g_checked(n::G__how_many_plasterboard, "_how_many_plasterboard")?, rt::add(&rt::g_checked(n::G__NOT_A_TASK, "_NOT_A_TASK")?, rt::k(K + 1106))?, V::Int(1), rt::k(K + 1088).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_material_is_the_subject), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]);
    rt::iadd(&mut y947, &z947)?;
    rt::gset(n::G_ENTRIES, y947);
    rt::gset(n::G_PLUG_ANSWER, rt::k(K + 1107).clone());
    rt::gset(n::G_SHELF_ANSWER, rt::k(K + 1108).clone());
    rt::gset(n::G__FIXING_WORDS, rt::k(K + 1109).clone());
    rt::gset(n::G__FIXING_ASK, rt::k(K + 1110).clone());
    rt::gset(n::G_NUT_ANSWER, rt::k(K + 1111).clone());
    rt::gset(n::G__A_REPAIR_VERB, rt::pattern(rt::k(K + 1112), &V::Int(0))?);
    rt::gset(n::G__A_NEEDS_MENDING, rt::pattern(rt::k(K + 1113), &V::Int(0))?);
    rt::gset(n::G__WASHER_WORDS, rt::b(B::frozenset, &[rt::k(K + 435).clone()], &[])?);
    rt::gset(n::G__A_FIXING_TO_PUT_IT_ON, rt::b(B::frozenset, &[rt::k(K + 1114).clone()], &[])?);
    rt::gset(n::G__a_washer_is_the_fixing, rt::def(&SIG__a_washer_is_the_fixing, vec![], self::_a_washer_is_the_fixing));
    rt::gset(n::G__a_repair_job_is_not_a_fixing, rt::def(&SIG__a_repair_job_is_not_a_fixing, vec![], self::_a_repair_job_is_not_a_fixing));
    rt::gset(n::G__A_WASHER_AT_A_JOINT, rt::pattern(rt::k(K + 1115), &V::Int(0))?);
    rt::gset(n::G__a_washer_names_its_joint, rt::def(&SIG__a_washer_names_its_joint, vec![], self::_a_washer_names_its_joint));
    rt::gset(n::G__a_fixing_is_the_question, rt::def(&SIG__a_fixing_is_the_question, vec![], self::_a_fixing_is_the_question));
    rt::gset(n::G__a_fixing, rt::def(&SIG__a_fixing, vec![], self::_a_fixing));
    rt::gset(n::G__BED_SIZES, rt::k(K + 1116).clone());
    rt::gset(n::G__a_bed_size, rt::def(&SIG__a_bed_size, vec![], self::_a_bed_size));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1117 /* a-bed-is-a-size */).clone(), rt::k(K + 1118).clone(), rt::g(n::G__a_bed_size), rt::k(K + 1119).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1120 /* a-fixing-and-its-drill-bit */).clone(), V::tuple(vec![rt::g_checked(n::G__FIXING_WORDS, "_FIXING_WORDS")?, rt::g_checked(n::G__FIXING_ASK, "_FIXING_ASK")?]), rt::g(n::G__a_fixing), rt::k(K + 1121).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_fixing_is_the_question), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1122 /* immersion-not-heating */).clone(), rt::k(K + 1123).clone(), rt::k(K + 1124).clone(), rt::k(K + 1125).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1126 /* hot-water-runs-out */).clone(), rt::k(K + 1127).clone(), rt::k(K + 1128).clone(), rt::k(K + 1129).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1130 /* immersion-heating-time */).clone(), rt::k(K + 1131).clone(), rt::k(K + 1132).clone(), rt::k(K + 1133).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1134 /* bath-swapped-for-a-shower */).clone(), rt::k(K + 1135).clone(), rt::k(K + 1136).clone(), rt::k(K + 1137).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1138 /* where-to-site-a-dehumidifier */).clone(), rt::k(K + 1139).clone(), rt::k(K + 1140).clone(), rt::k(K + 1141).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1142 /* where-to-site-a-thermostat */).clone(), rt::k(K + 1143).clone(), rt::k(K + 1144).clone(), rt::k(K + 1145).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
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
