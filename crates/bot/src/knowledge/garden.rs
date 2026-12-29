//! Generated from `bot/knowledge/garden.py` by tools/py2rs.py.
//!
//! Gardens and plants: the everyday jobs that decide whether things grow.
//!
//! The answers lane owns this domain. One Entry per problem or job, keyed by the plant and the
//! symptom or task, so "my basil leaves are going yellow", "why are my basil leaves yellow" and
//! "is my basil overwatered" reach the same answer. Each reply says what is most likely wrong
//! and the one thing to change first, because most of these have a single cause.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 186;
const K: u32 = 26442;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 15781;
    pub const G_DISH_ASK: u32 = 15782;
    pub const G_RING_AS_A_CALL: u32 = 15783;
    pub const G_entry: u32 = 15784;
    pub const G_ANSWERS: u32 = 15785;
    pub const G__SMALL_PLACE: u32 = 15786;
    pub const G__a_small_place_ask: u32 = 15787;
    pub const G_GONE_WILD: u32 = 15788;
    pub const G_INDOORS: u32 = 15789;
    pub const G__LAWN_MOW: u32 = 15790;
    pub const G__LAWN_DEAD: u32 = 15791;
    pub const G__LAWN_COLOUR: u32 = 15792;
    pub const G__LAWN_REST: u32 = 15793;
    pub const G__LAWN_GREEN: u32 = 15794;
    pub const G__LAWN_REST_SEED: u32 = 15795;
    pub const G__LAWN_AERATE: u32 = 15796;
    pub const G__LAWN_RESEED: u32 = 15797;
    pub const G__LAWN_SCARIFY: u32 = 15798;
    pub const G__A_RAISED_BED_BOTTOM: u32 = 15799;
    pub const G__A_RAISED_BED_GRASS: u32 = 15800;
    pub const G__A_RAISED_BED_PAVING: u32 = 15801;
    pub const G__A_RAISED_BED_GROW: u32 = 15802;
    pub const G__A_RAISED_BED_SOIL: u32 = 15803;
    pub const G__A_RAISED_BED_AMOUNT: u32 = 15804;
    pub const G__A_RAISED_BED_DRY: u32 = 15805;
    pub const G__A_RAISED_BED_BUILD: u32 = 15806;
    pub const G__a_raised_bed: u32 = 15807;
    pub const G__words: u32 = 15808;
    pub const G__has: u32 = 15809;
    pub const G__WHEN_ASKS: u32 = 15810;
    pub const G__asks_when: u32 = 15811;
    pub const G__cutting_reply: u32 = 15812;
    pub const G__GARDEN_IN_THE_LINE: u32 = 15813;
    pub const G__names_the_garden: u32 = 15814;
    pub const G__KITCHEN_ROT: u32 = 15815;
    pub const G__GROUND_THING: u32 = 15816;
    pub const G__a_kitchen_thing: u32 = 15817;
    pub const G__LEAF_WORDS: u32 = 15818;
    pub const G__A_FRUIT_THAT_ROTS: u32 = 15819;
    pub const G__a_leaf_problem_not_the_fruit: u32 = 15820;
    pub const G__lawn: u32 = 15821;
    pub const G_BRASSICA_HARVEST: u32 = 15822;
    pub const G__brassica_harvest: u32 = 15823;
    pub const G_SOW_ASK: u32 = 15824;
    pub const G_SOW_NOT: u32 = 15825;
    pub const G_COURGETTE_HARVEST: u32 = 15826;
    pub const G_PUMPKIN_HARVEST: u32 = 15827;
    pub const G_BEAN_HARVEST: u32 = 15828;
    pub const G_harvest_crops: u32 = 15829;
    pub const G__courgette_harvest: u32 = 15830;
    pub const G__bean_harvest: u32 = 15831;
    pub const G_HARVEST_ASK: u32 = 15832;
    pub const G_HARVEST_KEYS: u32 = 15833;
    pub const G_HARVEST: u32 = 15834;
    pub const G_HARVEST_MORE: u32 = 15835;
    pub const G_DONE_NOT: u32 = 15836;
    pub const G_EATEN_RAW: u32 = 15837;
    pub const G__done_means_a_pan: u32 = 15838;
    pub const G__harvest_entries: u32 = 15839;
    pub const G_SOW_WINDOW: u32 = 15840;
    pub const G_MONTH_NUMBER: u32 = 15841;
    pub const G_MONTH_PHRASES: u32 = 15842;
    pub const G__month_named: u32 = 15843;
    pub const G_SOW_MONTH: u32 = 15844;
    pub const G__sowing_reply: u32 = 15845;
    pub const G_NOW_WORDS: u32 = 15846;
    pub const G_NEXT_MONTH_WORDS: u32 = 15847;
    pub const G_MONTH_NAMES: u32 = 15848;
    pub const G_SEASON_REPLY: u32 = 15849;
    pub const G_SEASON_WORDS: u32 = 15850;
    pub const G__this_month: u32 = 15851;
    pub const G__sow_month: u32 = 15852;
    pub const G_SOWING: u32 = 15853;
    pub const G_HERB_SOW_NOT: u32 = 15854;
    pub const G_PAN_VERBS: u32 = 15855;
    pub const G_PAN_KIT: u32 = 15856;
    pub const G_A_PAN_LINE: u32 = 15857;
    pub const G_KITCHEN_WORDS: u32 = 15858;
    pub const G_SOW_EXTRA_AVOID: u32 = 15859;
    pub const G__CROP_WEEKS: u32 = 15860;
    pub const G__CROP_WEEKS_REST: u32 = 15861;
    pub const G__crop_weeks_reply: u32 = 15862;
    pub const G_SOW_ENTRIES: u32 = 15863;
    pub const G_PLANT_NOT: u32 = 15864;
    pub const G_PLANTING: u32 = 15865;
    pub const G_PRUNE_NOT: u32 = 15866;
    pub const G_PRUNE_APPLE: u32 = 15867;
    pub const G_PRUNE_STONE: u32 = 15868;
    pub const G__prune_reply: u32 = 15869;
    pub const G_PRUNE_BUDDLEIA: u32 = 15870;
    pub const G_PRUNE_WISTERIA: u32 = 15871;
    pub const G_PRUNE_HYDRANGEA: u32 = 15872;
    pub const G_PRUNE_EVERGREEN: u32 = 15873;
    pub const G_PRUNE_RASPBERRY: u32 = 15874;
    pub const G_PRUNE_LATER: u32 = 15875;
    pub const G_PRUNE_EARLIER: u32 = 15876;
    pub const G_PRUNE_NAMED: u32 = 15877;
    pub const G__prune_shrub: u32 = 15878;
    pub const G_PLANT_AVOID: u32 = 15879;
    pub const G_PLANT_LATE: u32 = 15880;
    pub const G__planting_reply: u32 = 15881;
    pub const G_SOW_PLANT_CARE: u32 = 15882;
    pub const G_PLANT_CARE: u32 = 15883;
    pub const G_PLANT_CARE_WORDS: u32 = 15884;
    pub const G_LIGHT_QUESTION: u32 = 15885;
    pub const G_A_PERSON_CARED_FOR: u32 = 15886;
    pub const G_A_PERSON_CARED_FOR_BY_PRONOUN: u32 = 15887;
    pub const G_CARE_FOR_A_PERSON: u32 = 15888;
    pub const G_A_PERSON_NEEDING_CARE: u32 = 15889;
    pub const G_A_PET_CARED_FOR: u32 = 15890;
    pub const G_CARE_FOR_A_PET: u32 = 15891;
    pub const G_A_PLANT_IN_THE_LINE: u32 = 15892;
    pub const G__the_care_is_for_a_person: u32 = 15893;
    pub const G__A_GARDEN_THING: u32 = 15894;
    pub const G__a_winter_pond_line: u32 = 15895;
    pub const G__a_christmas_tree: u32 = 15896;
    pub const G__garden_tree: u32 = 15897;
    pub const G__a_garden_tree: u32 = 15898;
    pub const G__a_summer_pond_line: u32 = 15899;
    pub const G__the_person_is_sad_too: u32 = 15900;
    pub const G__plant_entries: u32 = 15901;
    pub const G_PLANT_ASK_EXTRA: u32 = 15902;
    pub const G_BOUGHT_BUSH: u32 = 15903;
    pub const G_GROW_ASK: u32 = 15904;
    pub const G_GROW_NOT: u32 = 15905;
    pub const G_OTHER_CROPS: u32 = 15906;
    pub const G_THE_DRY_WHY: u32 = 15907;
    pub const G_THE_DRY_HOW_OFTEN: u32 = 15908;
    pub const G__DRY_IS_A_VERB: u32 = 15909;
    pub const G__a_bed_that_dries_out: u32 = 15910;
    pub const G_GROW_SKIP: u32 = 15911;
    pub const G_GROW_ENTRIES: u32 = 15912;
    pub const G__blight: u32 = 15913;
    pub const G_ROT_CROPS: u32 = 15914;
    pub const G__earlier_words: u32 = 15915;
    pub const G__rot: u32 = 15916;
    pub const G_PEST_NOUNS: u32 = 15917;
    pub const G__pest_named: u32 = 15918;
    pub const G__pest_from_turns: u32 = 15919;
    pub const G__pests: u32 = 15920;
    pub const G__mildew: u32 = 15921;
    pub const G_ROOT_NAMES: u32 = 15922;
    pub const G_ROOT_ASKS: u32 = 15923;
    pub const G__root_split: u32 = 15924;
    pub const G__crop_setting_reply: u32 = 15925;
    pub const G_SHADE_LEAVES: u32 = 15926;
    pub const G_SHADE_SUN_CROPS: u32 = 15927;
    pub const G__shade_crop_reply: u32 = 15928;
    pub const G_SOFT_HERBS: u32 = 15929;
    pub const G__HERB_PINCH: u32 = 15930;
    pub const G__HERB_WOODY: u32 = 15931;
    pub const G__HERB_SPREAD: u32 = 15932;
    pub const G__HERB_LOOK: u32 = 15933;
    pub const G__SEEDLING_LEGGY: u32 = 15934;
    pub const G__CACTUS_SOFT: u32 = 15935;
    pub const G__HERB_WINTER: u32 = 15936;
    pub const G__HERB_WINTER_WORDS: u32 = 15937;
    pub const G__HERB_WHEN_WOODY: u32 = 15938;
    pub const G__HERB_WHEN_SOFT: u32 = 15939;
    pub const G__HERB_WOODY_NAMES: u32 = 15940;
    pub const G__herbs: u32 = 15941;
    pub const G__seedlings: u32 = 15942;
    pub const G__cactus_soft: u32 = 15943;
    pub const G__hydrangea: u32 = 15944;
    pub const G__AVOID_THE_STING: u32 = 15945;
    pub const G_STUNG: u32 = 15946;
    pub const G__WASP_AVOID: u32 = 15947;
    pub const G__WASP_STUNG: u32 = 15948;
    pub const G__AVOIDING_A_STING: u32 = 15949;
    pub const G__wasp_near: u32 = 15950;
    pub const G__A_ROOM_OR_WALL: u32 = 15951;
    pub const G__SOMETHING_TO_GROW_IN: u32 = 15952;
    pub const G__says_one_of: u32 = 15953;
    pub const G__has_something_to_grow_in: u32 = 15954;
    pub const G_COMPOST_MEANS: u32 = 15955;
    pub const G_COMPOST_JOB: u32 = 15956;
    pub const G_COMPOST_WHAT_IS: u32 = 15957;
    pub const G_COMPOST_AILING: u32 = 15958;
    pub const G_COMPOST_SMELLY: u32 = 15959;
    pub const G_COMPOST_FROZEN: u32 = 15960;
    pub const G_COMPOST_IN_THE_COLD: u32 = 15961;
    pub const G_COMPOST_TOO_WET: u32 = 15962;
    pub const G_COMPOST_STALLED: u32 = 15963;
    pub const G_NO_COOKED_FOOD: u32 = 15964;
    pub const G__NAMED_A_MATERIAL: u32 = 15965;
    pub const G__the_no_cooked_food: u32 = 15966;
    pub const G_compost_reply: u32 = 15967;
    pub const G__THE_GARDEN_IN_THE_COLD: u32 = 15968;
    pub const G__the_cold_is_the_garden_s: u32 = 15969;
    pub const G__BARE_STEMS: u32 = 15970;
    pub const G__BARE_LOSS: u32 = 15971;
    pub const G__A_PART_OF_THE_PLANT: u32 = 15972;
    pub const G__the_stems_are_what_is_bare: u32 = 15973;
    pub const G__DIG_OVER_METHOD: u32 = 15974;
    pub const G__DIG_OVER_WHEN: u32 = 15975;
    pub const G__DIG_OVER_TARGETS: u32 = 15976;
    pub const G__A_COLD_THAT_IS_AN_ILLNESS: u32 = 15977;
    pub const G__the_cold_is_not_an_illness: u32 = 15978;
    pub const G__dig_over_bed: u32 = 15979;
    pub const G__FROST_COVER: u32 = 15980;
    pub const G_ENTRIES: u32 = 15981;
    pub const G_ROSE_NOT: u32 = 15982;
    pub const G__rose_care: u32 = 15983;
    pub const G__JOBS_IN_WINTER: u32 = 15984;
    pub const G_JOBS_IN: u32 = 15985;
    pub const G__GARDEN_JOBS: u32 = 15986;
    pub const G__GARDEN_MONTHS: u32 = 15987;
    pub const G__GARDEN_SEASON_WORDS: u32 = 15988;
    pub const G__GARDEN_NOW: u32 = 15989;
    pub const G__GARDEN_THINGS: u32 = 15990;
    pub const G__the_season_named: u32 = 15991;
    pub const G__a_garden_line: u32 = 15992;
    pub const G__garden_jobs: u32 = 15993;
    pub const G__an_ask_about_now: u32 = 15994;
    pub const G__not_about_now: u32 = 15995;
    pub const G__WOOD_WORDS: u32 = 15996;
    pub const G__SPLITTING: u32 = 15997;
    pub const G__RING_IS_NOT_WOOD: u32 = 15998;
    pub const G__OTHER_WOOD: u32 = 15999;
    pub const G__splitting_a_log: u32 = 16000;
    pub const G__GREENHOUSE: u32 = 16001;
    pub const G__GREENHOUSE_ASK: u32 = 16002;
    pub const G__FROST_ALREADY: u32 = 16003;
    pub const G__FROST_AFTERMATH: u32 = 16004;
    pub const G__FROST_AFTER_THE_FACT: u32 = 16005;
    pub const G__the_frost_already_bit_something: u32 = 16006;
}


/// True when "small" is about the garden rather than the fruit: those are the growing rows'.
pub fn _a_small_place_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_reading = V::Undef;
    let mut v_line = V::Undef;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_line = rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l2: Vec<V> = Vec::new();
    for x3 in rt::iter(rt::k(K + 1))? {
    let v_key = x3;
    l2.push(rt::str(&{ let o4 = rt::get(&v_reading, &v_key)?; if rt::truthy(&o4) { o4 } else { rt::k(K + 2 /*  */).clone() } }));
    }
l2 })?)?;
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__SMALL_PLACE), "search", &[v_line.clone()], &[])?)));
}
static SIG__a_small_place_ask: rt::Sig = rt::Sig { name: "_a_small_place_ask", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The raised-bed question that was actually asked, with the depth and the mix in it.
pub fn _a_raised_bed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = self::_words(&[v_understood.clone()])?;
    if { let mut r5 = false;
    'g5: for x6 in rt::iter(&rt::g(n::G__A_RAISED_BED_AMOUNT))? {
    let v_word = x6;
    if rt::truthy(&self::_has(&[v_said.clone(), v_word.clone()])?) { r5 = true; break 'g5; }
    }
r5 } {
        return Ok(rt::k(K + 3).clone());
    }
    if { let mut r7 = false;
    'g7: for x8 in rt::iter(&rt::g(n::G__A_RAISED_BED_DRY))? {
    let v_word = x8;
    if rt::truthy(&self::_has(&[v_said.clone(), v_word.clone()])?) { r7 = true; break 'g7; }
    }
r7 } {
        return Ok(rt::k(K + 4).clone());
    }
    if { let mut r9 = false;
    'g9: for x10 in rt::iter(&rt::g(n::G__A_RAISED_BED_BOTTOM))? {
    let v_word = x10;
    if rt::truthy(&self::_has(&[v_said.clone(), v_word.clone()])?) { r9 = true; break 'g9; }
    }
r9 } {
        return Ok(rt::k(K + 5).clone());
    }
    if { let mut r11 = false;
    'g11: for x12 in rt::iter(&rt::g(n::G__A_RAISED_BED_GRASS))? {
    let v_word = x12;
    if rt::truthy(&self::_has(&[v_said.clone(), v_word.clone()])?) { r11 = true; break 'g11; }
    }
r11 } {
        return Ok(rt::k(K + 6).clone());
    }
    if { let mut r13 = false;
    'g13: for x14 in rt::iter(&rt::g(n::G__A_RAISED_BED_PAVING))? {
    let v_word = x14;
    if rt::truthy(&self::_has(&[v_said.clone(), v_word.clone()])?) { r13 = true; break 'g13; }
    }
r13 } {
        return Ok(rt::k(K + 7).clone());
    }
    if { let mut r15 = false;
    'g15: for x16 in rt::iter(&rt::g(n::G__A_RAISED_BED_GROW))? {
    let v_word = x16;
    if rt::truthy(&self::_has(&[v_said.clone(), v_word.clone()])?) { r15 = true; break 'g15; }
    }
r15 } {
        return Ok(rt::k(K + 8).clone());
    }
    if { let mut r17 = false;
    'g17: for x18 in rt::iter(&rt::g(n::G__A_RAISED_BED_SOIL))? {
    let v_word = x18;
    if rt::truthy(&self::_has(&[v_said.clone(), v_word.clone()])?) { r17 = true; break 'g17; }
    }
r17 } {
        return Ok(rt::k(K + 9).clone());
    }
    if { let mut r19 = false;
    'g19: for x20 in rt::iter(&rt::g(n::G__A_RAISED_BED_BUILD))? {
    let v_word = x20;
    if rt::truthy(&self::_has(&[v_said.clone(), v_word.clone()])?) { r19 = true; break 'g19; }
    }
r19 } {
        return Ok(rt::k(K + 10).clone());
    }
    return Ok(rt::k(K + 11).clone());
}
static SIG__a_raised_bed: rt::Sig = rt::Sig { name: "_a_raised_bed", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The line as one lower-case string with single spaces, for the small word tests below.
pub fn _words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::b(B::re_sub, &[rt::k(K + 12 /* [^a-z0-9' ]+ */).clone(), rt::k(K + 0 /*   */).clone(), rt::lower(&rt::str(&{ let o24 = rt::get(&{ let o26 = v_understood.clone(); if rt::truthy(&o26) { o26 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 14 /* clean */))?; if rt::truthy(&o24) { o24 } else { { let o21 = rt::get(&{ let o23 = v_understood.clone(); if rt::truthy(&o23) { o23 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 13 /* text */))?; if rt::truthy(&o21) { o21 } else { rt::k(K + 2 /*  */).clone() } } } }))?], &[])?)?, rt::k(K + 0 /*   */))?);
}
static SIG__words: rt::Sig = rt::Sig { name: "_words", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _has(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_word = a[1].clone();
    return Ok(V::Bool(!rt::is_none(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 15 /* (?<![a-z0-9]) */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 16 /* (?![a-z0-9]) */))?, v_line.clone()], &[])?)));
}
static SIG__has: rt::Sig = rt::Sig { name: "_has", params: &["line", "word"], positional: 2, vararg: false, kwarg: false };

/// True when the line wants a date rather than a method: "when do i prune thyme".
pub fn _asks_when(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    return Ok(V::Bool({ let mut r27 = false;
    'g27: for x28 in rt::iter(&rt::g(n::G__WHEN_ASKS))? {
    let v_word = x28;
    if rt::truthy(&self::_has(&[v_line.clone(), v_word.clone()])?) { r27 = true; break 'g27; }
    }
r27 }));
}
static SIG__asks_when: rt::Sig = rt::Sig { name: "_asks_when", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The cuttings answer, with the season in front when the line asks when to take one.
pub fn _cutting_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_body = V::Undef;
    v_body = rt::k(K + 17).clone();
    if rt::truthy(&self::_asks_when(&[self::_words(&[v_understood.clone()])?])?) {
        return Ok(rt::add(rt::k(K + 18), &v_body)?);
    }
    return Ok(v_body.clone());
}
static SIG__cutting_reply: rt::Sig = rt::Sig { name: "_cutting_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when this line says the garden, not when a topic from earlier turns does.
pub fn _names_the_garden(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::b(B::re_sub, &[rt::k(K + 12 /* [^a-z0-9' ]+ */).clone(), rt::k(K + 0 /*   */).clone(), rt::lower(&rt::str(&{ let o29 = rt::get(&{ let o31 = v_understood.clone(); if rt::truthy(&o31) { o31 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 13 /* text */))?; if rt::truthy(&o29) { o29 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?)?, rt::k(K + 0 /*   */))?;
    return Ok(V::Bool({ let mut r32 = false;
    'g32: for x33 in rt::iter(&rt::g(n::G__GARDEN_IN_THE_LINE))? {
    let v_word = x33;
    if rt::truthy(&self::_has(&[v_said.clone(), v_word.clone()])?) { r32 = true; break 'g32; }
    }
r32 }));
}
static SIG__names_the_garden: rt::Sig = rt::Sig { name: "_names_the_garden", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line is food in the kitchen, not a crop still growing or just lifted.
pub fn _a_kitchen_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    v_line = self::_words(&[v_understood.clone()])?;
    if !{ let mut r34 = false;
    'g34: for x35 in rt::iter(&rt::g(n::G__KITCHEN_ROT))? {
    let v_word = x35;
    if rt::truthy(&self::_has(&[v_line.clone(), v_word.clone()])?) { r34 = true; break 'g34; }
    }
r34 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!{ let mut r36 = false;
    'g36: for x37 in rt::iter(&rt::g(n::G__GROUND_THING))? {
    let v_word = x37;
    if rt::truthy(&self::_has(&[v_line.clone(), v_word.clone()])?) { r36 = true; break 'g36; }
    }
r36 }));
}
static SIG__a_kitchen_thing: rt::Sig = rt::Sig { name: "_a_kitchen_thing", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line names the leaves and says nothing about the fruit going black.
pub fn _a_leaf_problem_not_the_fruit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    v_line = self::_words(&[v_understood.clone()])?;
    if !{ let mut r38 = false;
    'g38: for x39 in rt::iter(&rt::g(n::G__LEAF_WORDS))? {
    let v_word = x39;
    if rt::truthy(&self::_has(&[v_line.clone(), v_word.clone()])?) { r38 = true; break 'g38; }
    }
r38 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!{ let mut r40 = false;
    'g40: for x41 in rt::iter(&rt::g(n::G__A_FRUIT_THAT_ROTS))? {
    let v_word = x41;
    if rt::truthy(&self::_has(&[v_line.clone(), v_word.clone()])?) { r40 = true; break 'g40; }
    }
r40 }));
}
static SIG__a_leaf_problem_not_the_fruit: rt::Sig = rt::Sig { name: "_a_leaf_problem_not_the_fruit", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The lawn answer, in the order the line asks for it. A question about a colour or a patch is
/// about the patches, so that sentence leads; a mowing or a watering question opens with mowing
/// and keeps the short answer it had, without the colour sentence it did not ask about.
pub fn _lawn(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_colour = V::Undef;
    let mut v_green = V::Undef;
    v_line = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::b(B::re_sub, &[rt::k(K + 12 /* [^a-z0-9' ]+ */).clone(), rt::k(K + 0 /*   */).clone(), rt::lower(&rt::str(&{ let o43 = rt::get(&v_understood, rt::k(K + 14 /* clean */))?; if rt::truthy(&o43) { o43 } else { { let o42 = rt::get(&v_understood, rt::k(K + 13 /* text */))?; if rt::truthy(&o42) { o42 } else { rt::k(K + 2 /*  */).clone() } } } }))?], &[])?)?, rt::k(K + 0 /*   */))?;
    v_colour = rt::k(K + 19).clone();
    v_green = rt::k(K + 20).clone();
    if { let mut r44 = false;
    'g44: for x45 in rt::iter(rt::k(K + 21))? {
    let v_word = x45;
    if rt::truthy(&self::_has(&[v_line.clone(), v_word.clone()])?) { r44 = true; break 'g44; }
    }
r44 } {
        return Ok(rt::g(n::G__LAWN_AERATE));
    }
    if { let mut r46 = false;
    'g46: for x47 in rt::iter(rt::k(K + 22))? {
    let v_word = x47;
    if rt::truthy(&self::_has(&[v_line.clone(), v_word.clone()])?) { r46 = true; break 'g46; }
    }
r46 } {
        return Ok(rt::g(n::G__LAWN_SCARIFY));
    }
    if { let mut r48 = false;
    'g48: for x49 in rt::iter(rt::k(K + 23))? {
    let v_word = x49;
    if rt::truthy(&self::_has(&[v_line.clone(), v_word.clone()])?) { r48 = true; break 'g48; }
    }
r48 } {
        return Ok(rt::g(n::G__LAWN_RESEED));
    }
    if ({ let mut r50 = false;
    'g50: for x51 in rt::iter(&v_green)? {
    let v_word = x51;
    if rt::truthy(&self::_has(&[v_line.clone(), v_word.clone()])?) { r50 = true; break 'g50; }
    }
r50 } && !{ let mut r52 = false;
    'g52: for x53 in rt::iter(&v_colour)? {
    let v_word = x53;
    if rt::truthy(&self::_has(&[v_line.clone(), v_word.clone()])?) { r52 = true; break 'g52; }
    }
r52 }) {
        return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[V::tuple(vec![rt::g(n::G__LAWN_GREEN), rt::g(n::G__LAWN_MOW), rt::g(n::G__LAWN_REST_SEED)])], &[])?);
    }
    if { let mut r54 = false;
    'g54: for x55 in rt::iter(rt::k(K + 24))? {
    let v_word = x55;
    if rt::truthy(&self::_has(&[v_line.clone(), v_word.clone()])?) { r54 = true; break 'g54; }
    }
r54 } {
        return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[V::tuple(vec![rt::g(n::G__LAWN_COLOUR), rt::g(n::G__LAWN_MOW), rt::g(n::G__LAWN_REST_SEED)])], &[])?);
    }
    if { let mut r56 = false;
    'g56: for x57 in rt::iter(rt::k(K + 25))? {
    let v_word = x57;
    if rt::truthy(&self::_has(&[v_line.clone(), v_word.clone()])?) { r56 = true; break 'g56; }
    }
r56 } {
        return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[V::tuple(vec![rt::g(n::G__LAWN_DEAD), rt::g(n::G__LAWN_REST_SEED)])], &[])?);
    }
    if { let mut r58 = false;
    'g58: for x59 in rt::iter(&v_colour)? {
    let v_word = x59;
    if rt::truthy(&self::_has(&[v_line.clone(), v_word.clone()])?) { r58 = true; break 'g58; }
    }
r58 } {
        return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[V::tuple(vec![rt::g(n::G__LAWN_COLOUR), rt::g(n::G__LAWN_MOW), rt::g(n::G__LAWN_REST_SEED)])], &[])?);
    }
    return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[V::tuple(vec![rt::g(n::G__LAWN_MOW), rt::g(n::G__LAWN_REST)])], &[])?);
}
static SIG__lawn: rt::Sig = rt::Sig { name: "_lawn", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The harvest sign for the brassica the line names, not for the first one in the row.
pub fn _brassica_harvest(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_crop = V::Undef;
    v_line = self::_words(&[v_understood.clone()])?;
    'l61: for x60 in rt::iter(rt::k(K + 26))? {
        v_crop = x60;
        if rt::truthy(&self::_has(&[v_line.clone(), v_crop.clone()])?) {
            return Ok(rt::index(&rt::g(n::G_BRASSICA_HARVEST), &if rt::eq_str(&v_crop, "sprout") { rt::k(K + 28 /* sprouts */).clone() } else { v_crop.clone() })?);
        }
    }
    return Ok(rt::join(rt::k(K + 0 /*   */), { let mut l62: Vec<V> = Vec::new();
    for x63 in rt::iter(rt::k(K + 29))? {
    let v_crop = x63;
    l62.push(rt::index(&rt::g(n::G_BRASSICA_HARVEST), &v_crop)?);
    }
l62 })?);
}
static SIG__brassica_harvest: rt::Sig = rt::Sig { name: "_brassica_harvest", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Every crop that has a harvest row, so a cooking method can stand down for one.
///
/// A staple with a harvest row is two questions with one name: "how do i know when my onions are
/// ready" is onions still in the ground, and "how do i cook onions" is the pan. The cooking
/// method answers the second and asks to be turned down for the first.
pub fn harvest_crops(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_names = V::Undef;
    let mut v_words = V::Undef;
    let mut v__reply = V::Undef;
    let mut v__sow = V::Undef;
    v_names = rt::b(B::set, &[], &[])?;
    'l65: for x64 in rt::iter(&rt::g(n::G_HARVEST_MORE))? {
        let w66 = x64;
        let u66 = rt::unpack(&w66, 2)?;
        v_words = u66[0].clone();
        v__reply = u66[1].clone();
        let _ = rt::method(&v_names, "update", &[v_words.clone()], &[])?;
    }
    'l68: for x67 in rt::iter(&rt::g(n::G_SOWING))? {
        let w69 = x67;
        let u69 = rt::unpack(&w69, 2)?;
        v_words = u69[0].clone();
        v__sow = u69[1].clone();
        if rt::truthy(&rt::get(&rt::g(n::G_HARVEST), &rt::index(&v_words, &V::Int(0))?)?) {
            let _ = rt::method(&v_names, "update", &[v_words.clone()], &[])?;
        }
    }
    return Ok(v_names.clone());
}
static SIG_harvest_crops: rt::Sig = rt::Sig { name: "harvest_crops", params: &[], positional: 0, vararg: false, kwarg: false };

/// A pumpkin is not a courgette that was left too long.
pub fn _courgette_harvest(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    v_line = self::_words(&[v_understood.clone()])?;
    if (rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 30 /* pumpkin */).clone()])?) || rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 31 /* pumpkins */).clone()])?) || rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 32 /* squash */).clone()])?)) {
        return Ok(rt::g(n::G_PUMPKIN_HARVEST));
    }
    return Ok(rt::g(n::G_COURGETTE_HARVEST));
}
static SIG__courgette_harvest: rt::Sig = rt::Sig { name: "_courgette_harvest", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Broad beans crop a month before the runners, so the line that names them leads.
pub fn _bean_harvest(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    v_line = self::_words(&[v_understood.clone()])?;
    if (rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 33 /* broad */).clone()])?) || rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 34 /* broad bean */).clone()])?) || rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 35 /* broad beans */).clone()])?)) {
        return Ok(rt::k(K + 36).clone());
    }
    return Ok(rt::k(K + 37).clone());
}
static SIG__bean_harvest: rt::Sig = rt::Sig { name: "_bean_harvest", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _done_means_a_pan(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_crop = a[0].clone();
    return Ok(if rt::contains(&rt::g(n::G_EATEN_RAW), &v_crop)? { rt::k(K + 38).clone() } else { rt::k(K + 39).clone() });
}
static SIG__done_means_a_pan: rt::Sig = rt::Sig { name: "_done_means_a_pan", params: &["crop"], positional: 1, vararg: false, kwarg: false };

/// One row per crop, keyed the same way as the sowing row but only for a harvest question.
pub fn _harvest_entries(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_out = V::Undef;
    let mut v_words = V::Undef;
    let mut v__sow = V::Undef;
    let mut v_reply = V::Undef;
    v_out = V::list(vec![]);
    'l71: for x70 in rt::iter(&rt::g(n::G_SOWING))? {
        let w72 = x70;
        let u72 = rt::unpack(&w72, 2)?;
        v_words = u72[0].clone();
        v__sow = u72[1].clone();
        v_reply = rt::get(&rt::g(n::G_HARVEST), &rt::index(&v_words, &V::Int(0))?)?;
        if !rt::truthy(&v_reply) {
            continue 'l71;
        }
        let _ = rt::method(&v_out, "append", &[crate::knowledge::lookup::entry(&[rt::add(rt::k(K + 40 /* harvest- */), &rt::index(&v_words, &V::Int(0))?)?, V::tuple(vec![v_words.clone(), rt::g(n::G_HARVEST_KEYS)]), v_reply.clone(), rt::add(&rt::add(&rt::g(n::G_SOW_NOT), &rt::g(n::G_DONE_NOT))?, &self::_done_means_a_pan(&[rt::index(&v_words, &V::Int(0))?])?)?, V::Int(3), rt::g(n::G_HARVEST_ASK), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    }
    'l74: for x73 in rt::iter(&rt::g(n::G_HARVEST_MORE))? {
        let w75 = x73;
        let u75 = rt::unpack(&w75, 2)?;
        v_words = u75[0].clone();
        v_reply = u75[1].clone();
        let _ = rt::method(&v_out, "append", &[crate::knowledge::lookup::entry(&[rt::add(rt::k(K + 40 /* harvest- */), &rt::index(&v_words, &V::Int(0))?)?, V::tuple(vec![v_words.clone(), rt::g(n::G_HARVEST_KEYS)]), v_reply.clone(), rt::add(&rt::add(&rt::g(n::G_SOW_NOT), &rt::g(n::G_DONE_NOT))?, &self::_done_means_a_pan(&[rt::index(&v_words, &V::Int(0))?])?)?, V::Int(3), rt::g(n::G_HARVEST_ASK), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    }
    return Ok(v_out.clone());
}
static SIG__harvest_entries: rt::Sig = rt::Sig { name: "_harvest_entries", params: &[], positional: 0, vararg: false, kwarg: false };

pub fn _month_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_word = V::Undef;
    let mut v_number = V::Undef;
    v_line = self::_words(&[v_understood.clone()])?;
    'l77: for x76 in rt::iter(&rt::method(&rt::g(n::G_MONTH_NUMBER), "items", &[], &[])?)? {
        let w78 = x76;
        let u78 = rt::unpack(&w78, 2)?;
        v_word = u78[0].clone();
        v_number = u78[1].clone();
        if rt::truthy(&self::_has(&[v_line.clone(), v_word.clone()])?) {
            return Ok(v_number.clone());
        }
    }
    if { let mut r79 = false;
    'g79: for x80 in rt::iter(&rt::g(n::G_MONTH_PHRASES))? {
    let v_phrase = x80;
    if rt::contains(&v_line, &v_phrase)? { r79 = true; break 'g79; }
    }
r79 } {
        return Ok(V::Int(5));
    }
    return Ok(V::None);
}
static SIG__month_named: rt::Sig = rt::Sig { name: "_month_named", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A sowing row's answer, standing down for a month outside its own window.
///
/// A crop is the wrong answer for a month it is not sown in. A line that says "too late" or
/// "too early" gets the reassurance first, because that is what it asked.
pub fn _sowing_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_crop = a[0].clone();
    let mut v_reply = a[1].clone();
    let mut v_early = V::Undef;
    let mut v_late = V::Undef;
    let mut v_answer = V::Undef;
    let w81 = rt::method(&rt::g(n::G_SOW_WINDOW), "get", &[v_crop.clone(), rt::k(K + 41).clone()], &[])?;
    let u81 = rt::unpack(&w81, 2)?;
    v_early = u81[0].clone();
    v_late = u81[1].clone();
    v_answer = { static SIG: rt::Sig = rt::Sig { name: "answer", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; let v_early = v_early.clone(); let v_late = v_late.clone(); let v_reply = v_reply.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_month = V::Undef;
    v_line = self::_words(&[v_understood.clone()])?;
    v_month = self::_month_named(&[v_understood.clone()])?;
    if (!rt::is_none(&v_month) && !{ let c82_0 = v_early.clone(); let c82_1 = v_month.clone(); rt::le(&c82_0, &c82_1)? && { let c82_2 = v_late.clone(); rt::le(&c82_1, &c82_2)? } }) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 42 /* \\btoo late\\b|\\btoo early\\b|\\blate for\\b */).clone(), v_line.clone()], &[])?) {
        return Ok(rt::add(rt::k(K + 43), &v_reply)?);
    }
    return Ok(v_reply.clone());
}) };
    return Ok(v_answer.clone());
}
static SIG__sowing_reply: rt::Sig = rt::Sig { name: "_sowing_reply", params: &["crop", "reply"], positional: 2, vararg: false, kwarg: false };

/// The month it is where the person is talking to us, or None if the clock says nothing.
pub fn _this_month(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let r83: Result<(), rt::Exc> = 't83: {
        return Ok(rt::tr!('t83, rt::getattr(&rt::tr!('t83, rt::b(B::datetime_today, &[], &[])), "month")));
        Ok(())
    };
    if let Err(e83) = r83 {
        {
            return Ok(V::None);
        }
    }
    unreachable!();
}
static SIG__this_month: rt::Sig = rt::Sig { name: "_this_month", params: &[], positional: 0, vararg: false, kwarg: false };

/// What goes in the ground in the month the line names, or in the month it is now.
///
/// Nothing comes back for a line that names no month and no "now": a season or a question about
/// the plot in general is somebody else's answer.
pub fn _sow_month(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_month = V::Undef;
    let mut v_season = V::Undef;
    v_line = self::_words(&[v_understood.clone()])?;
    v_month = self::_month_named(&[v_understood.clone()])?;
    if !rt::is_none(&v_month) {
        return Ok(rt::index(&rt::g(n::G_SOW_MONTH), &v_month)?);
    }
    'l85: for x84 in rt::iter(&rt::g(n::G_SEASON_WORDS))? {
        v_season = x84;
        if rt::truthy(&self::_has(&[v_line.clone(), v_season.clone()])?) {
            if (rt::eq_str(&v_season, "winter") && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 45).clone(), v_line.clone()], &[])?)) {
                return Ok(rt::index(&rt::g(n::G_SEASON_REPLY), rt::k(K + 46 /* autumn */))?);
            }
            return Ok(rt::index(&rt::g(n::G_SEASON_REPLY), &v_season)?);
        }
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G_NOW_WORDS), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NEXT_MONTH_WORDS), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_month = self::_this_month(&[])?;
    if rt::is_none(&v_month) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_NEXT_MONTH_WORDS), "search", &[v_line.clone()], &[])?) {
        v_month = rt::add(&rt::rem(&v_month, &V::Int(12))?, &V::Int(1))?;
    }
    return Ok(rt::rem(rt::k(K + 47 /* It's %s, so here's what goes in. %s */), &V::tuple(vec![rt::index(&rt::g(n::G_MONTH_NAMES), &v_month)?, rt::index(&rt::g(n::G_SOW_MONTH), &v_month)?]))?);
}
static SIG__sow_month: rt::Sig = rt::Sig { name: "_sow_month", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The weeks for the crop the line named, first, then the rest of the table.
pub fn _crop_weeks_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    let mut v_forms = V::Undef;
    let mut v_lead = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&rt::str(&{ let o88 = rt::get(&v_reading, rt::k(K + 49 /* plain */))?; if rt::truthy(&o88) { o88 } else { { let o87 = rt::get(&v_reading, rt::k(K + 48 /* norm_text */))?; if rt::truthy(&o87) { o87 } else { { let o86 = rt::get(&v_reading, rt::k(K + 13 /* text */))?; if rt::truthy(&o86) { o86 } else { rt::k(K + 2 /*  */).clone() } } } } } }))?)?, rt::k(K + 0 /*   */))?;
    v_words = rt::b(B::set, &[{ let o89 = rt::get(&v_reading, rt::k(K + 50 /* words */))?; if rt::truthy(&o89) { o89 } else { rt::k(K + 38).clone() } }], &[])?;
    'l91: for x90 in rt::iter(&rt::g(n::G__CROP_WEEKS))? {
        let w92 = x90;
        let u92 = rt::unpack(&w92, 2)?;
        v_forms = u92[0].clone();
        v_lead = u92[1].clone();
        if ({ let mut r93 = false;
        'g93: for x94 in rt::iter(&v_forms)? {
        let v_form = x94;
        if rt::contains(&v_said, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_form)?, rt::k(K + 0 /*   */))?)? { r93 = true; break 'g93; }
        }
r93 } || rt::meets(&v_words, &rt::b(B::set, &[v_forms.clone()], &[])?)?) {
            return Ok(rt::add(&rt::add(&v_lead, rt::k(K + 0 /*   */))?, &rt::g(n::G__CROP_WEEKS_REST))?);
        }
    }
    return Ok(rt::g(n::G__CROP_WEEKS_REST));
}
static SIG__crop_weeks_reply: rt::Sig = rt::Sig { name: "_crop_weeks_reply", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// The winter job or the June one, whichever tree the line names, in front.
pub fn _prune_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    v_line = self::_words(&[v_understood.clone()])?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 51 /* \\bplum|\\bcherr|\\bdamson */).clone(), v_line.clone()], &[])?) {
        return Ok(rt::add(&rt::add(&rt::g(n::G_PRUNE_STONE), rt::k(K + 0 /*   */))?, &rt::g(n::G_PRUNE_APPLE))?);
    }
    return Ok(rt::add(&rt::add(&rt::g(n::G_PRUNE_APPLE), rt::k(K + 0 /*   */))?, &rt::g(n::G_PRUNE_STONE))?);
}
static SIG__prune_reply: rt::Sig = rt::Sig { name: "_prune_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The date and the cut for the shrub the line names, or the rule for any other one.
pub fn _prune_shrub(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_shape = V::Undef;
    let mut v_reply = V::Undef;
    v_line = self::_words(&[v_understood.clone()])?;
    'l96: for x95 in rt::iter(&rt::g(n::G_PRUNE_NAMED))? {
        let w97 = x95;
        let u97 = rt::unpack(&w97, 2)?;
        v_shape = u97[0].clone();
        v_reply = u97[1].clone();
        if rt::truthy(&rt::b(B::re_search, &[v_shape.clone(), v_line.clone()], &[])?) {
            return Ok(v_reply.clone());
        }
    }
    return Ok(rt::k(K + 52).clone());
}
static SIG__prune_shrub: rt::Sig = rt::Sig { name: "_prune_shrub", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A planting row's answer: the crop rows' month window, and a late sentence that fits.
pub fn _planting_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_name = a[0].clone();
    let mut v_reply = a[1].clone();
    let mut v_answer = V::Undef;
    let mut v_late = V::Undef;
    let mut v_with_late = V::Undef;
    v_answer = self::_sowing_reply(&[v_name.clone(), v_reply.clone()])?;
    v_late = rt::get(&rt::g(n::G_PLANT_LATE), &v_name)?;
    if !rt::truthy(&v_late) {
        return Ok(v_answer.clone());
    }
    v_with_late = { static SIG: rt::Sig = rt::Sig { name: "with_late", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; let v_answer = v_answer.clone(); let v_late = v_late.clone(); let v_reply = v_reply.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 42 /* \\btoo late\\b|\\btoo early\\b|\\blate for\\b */).clone(), self::_words(&[v_understood.clone()])?], &[])?) {
        return Ok(rt::add(&v_late, &v_reply)?);
    }
    return Ok(rt::call(&v_answer.clone(), &[v_memory.clone(), v_understood.clone()], &[])?);
}) };
    return Ok(v_with_late.clone());
}
static SIG__planting_reply: rt::Sig = rt::Sig { name: "_planting_reply", params: &["name", "reply"], positional: 2, vararg: false, kwarg: false };

/// False when the line is about caring for a person rather than for a plant.
pub fn _the_care_is_for_a_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o101 = rt::get(&{ let o103 = v_understood.clone(); if rt::truthy(&o103) { o103 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 14 /* clean */))?; if rt::truthy(&o101) { o101 } else { { let o98 = rt::get(&{ let o100 = v_understood.clone(); if rt::truthy(&o100) { o100 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 13 /* text */))?; if rt::truthy(&o98) { o98 } else { rt::k(K + 2 /*  */).clone() } } } }))?;
    v_said = rt::method(&v_said, "replace", &[rt::k(K + 53 /* ’ */).clone(), rt::k(K + 54 /* ' */).clone()], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G_A_PLANT_IN_THE_LINE), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_CARE_FOR_A_PERSON), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_CARE_FOR_A_PET), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_A_PERSON_NEEDING_CARE), "search", &[v_said.clone()], &[])?)));
}
static SIG__the_care_is_for_a_person: rt::Sig = rt::Sig { name: "_the_care_is_for_a_person", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the water is not frozen and the season is not named.
///
/// "pump", "filter" and "feed" are in the pond row's key so that "do i need to keep the pump
/// running in winter" lands there, and on their own they made every summer pond job the ice
/// card: "how do i clean my pond filter" and "my pond pump has stopped working" both got
/// "never smash the ice". The row answers a pond in the cold, so the cold has to be in the line.
pub fn _a_winter_pond_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    v_line = self::_words(&[v_understood.clone()])?;
    return Ok(V::Bool({ let mut r104 = false;
    'g104: for x105 in rt::iter(rt::k(K + 55))? {
    let v_word = x105;
    if rt::truthy(&self::_has(&[v_line.clone(), v_word.clone()])?) { r104 = true; break 'g104; }
    }
r104 }));
}
static SIG__a_winter_pond_line: rt::Sig = rt::Sig { name: "_a_winter_pond_line", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the tree in the line is a growing one in the garden.
///
/// The row keyed the bare word "tree" so that "how do i look after the tree" reached it, and
/// every tree in a garden came with it: "how do i choose a tree for my garden" and "how do i
/// water my tree" were answered with a cut tree in a bucket. A tree is the Christmas row's when
/// the line says Christmas, or names a conifer, or asks about the needles - nothing else.
pub fn _a_christmas_tree(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    v_line = self::_words(&[v_understood.clone()])?;
    if { let mut r106 = false;
    'g106: for x107 in rt::iter(rt::k(K + 56))? {
    let v_word = x107;
    if rt::truthy(&self::_has(&[v_line.clone(), v_word.clone()])?) { r106 = true; break 'g106; }
    }
r106 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!{ let mut r108 = false;
    'g108: for x109 in rt::iter(&rt::g(n::G__A_GARDEN_THING))? {
    let v_word = x109;
    if rt::truthy(&self::_has(&[v_line.clone(), v_word.clone()])?) { r108 = true; break 'g108; }
    }
r108 }));
}
static SIG__a_christmas_tree: rt::Sig = rt::Sig { name: "_a_christmas_tree", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A growing tree: watering, pruning, and the choosing-and-planting that most lines ask.
pub fn _garden_tree(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    v_line = self::_words(&[v_understood.clone()])?;
    if (rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 57 /* water */).clone()])?) || rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 58 /* watering */).clone()])?) || rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 59 /* how often */).clone()])?) || rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 60 /* soak */).clone()])?)) {
        return Ok(rt::k(K + 61).clone());
    }
    if (rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 62 /* prune */).clone()])?) || rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 63 /* pruning */).clone()])?) || rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 64 /* cut back */).clone()])?) || rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 65 /* shape */).clone()])?)) {
        return Ok(rt::k(K + 66).clone());
    }
    return Ok(rt::k(K + 67).clone());
}
static SIG__garden_tree: rt::Sig = rt::Sig { name: "_garden_tree", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line is about a tree that is growing, not the one that comes indoors.
pub fn _a_garden_tree(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    v_line = self::_words(&[v_understood.clone()])?;
    if { let mut r110 = false;
    'g110: for x111 in rt::iter(rt::k(K + 68))? {
    let v_word = x111;
    if rt::truthy(&self::_has(&[v_line.clone(), v_word.clone()])?) { r110 = true; break 'g110; }
    }
r110 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r112 = false;
    'g112: for x113 in rt::iter(rt::k(K + 69))? {
    let v_word = x113;
    if rt::truthy(&self::_has(&[v_line.clone(), v_word.clone()])?) { r112 = true; break 'g112; }
    }
r112 }));
}
static SIG__a_garden_tree: rt::Sig = rt::Sig { name: "_a_garden_tree", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the line is about the pond in the cold.
///
/// "filter", "pump" and "feed" are in the key of both pond rows, and the ice is the winter
/// row's question: "should i keep the pond filter running in winter" stays with it.
pub fn _a_summer_pond_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    v_line = self::_words(&[v_understood.clone()])?;
    return Ok(V::Bool(!{ let mut r114 = false;
    'g114: for x115 in rt::iter(rt::k(K + 70))? {
    let v_word = x115;
    if rt::truthy(&self::_has(&[v_line.clone(), v_word.clone()])?) { r114 = true; break 'g114; }
    }
r114 }));
}
static SIG__a_summer_pond_line: rt::Sig = rt::Sig { name: "_a_summer_pond_line", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the line gives the speaker the state as well as the plant.
///
/// "my plant is sad and so am i" names the plant's state and then the speaker's own, and what
/// that person needs is an answer for them, not the roots: the plant's triage waits for the
/// next turn. The reading engine already knows whose the state is (`state_owner`), the way
/// `_the_part_is_a_persons` reads the owner of a part, so the rows that answer a thing's state
/// stand aside for the person's own.
pub fn _the_person_is_sad_too(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool(!rt::eq_str(&rt::str(&{ let o116 = rt::get(&{ let o118 = v_understood.clone(); if rt::truthy(&o118) { o118 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 72 /* state_owner */))?; if rt::truthy(&o116) { o116 } else { rt::k(K + 2 /*  */).clone() } }), "self")));
}
static SIG__the_person_is_sad_too: rt::Sig = rt::Sig { name: "_the_person_is_sad_too", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// One entry per plant in PLANT_CARE, in the same shape as every other entry.
pub fn _plant_entries(a: &[V]) -> R {
    let _depth = rt::enter()?;
    return Ok(V::list({ let mut l119: Vec<V> = Vec::new();
    for x120 in rt::iter(&rt::g(n::G_PLANT_CARE))? {
    let u121 = rt::unpack(&x120, 3)?;
    let v_name = u121[0].clone();
    let v_aliases = u121[1].clone();
    let v_reply = u121[2].clone();
    l119.push(crate::knowledge::lookup::entry(&[{ let mut s122 = String::new(); s122.push_str("plant-"); rt::push_str(&mut s122, &v_name); V::from(s122) }, V::tuple(vec![v_aliases.clone(), rt::g(n::G_PLANT_CARE_WORDS)]), v_reply.clone(), rt::g(n::G_LIGHT_QUESTION), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_care_is_for_a_person), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    }
l119 }));
}
static SIG__plant_entries: rt::Sig = rt::Sig { name: "_plant_entries", params: &[], positional: 0, vararg: false, kwarg: false };

/// The reason first when the line asks why, the soak regime otherwise.
pub fn _a_bed_that_dries_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = self::_words(&[v_understood.clone()])?;
    if rt::truthy(&rt::method(&rt::g(n::G__DRY_IS_A_VERB), "search", &[v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 73 /* \\b(?:why|how come)\\b */).clone(), v_said.clone()], &[])?) {
        return Ok(rt::g(n::G_THE_DRY_WHY));
    }
    return Ok(rt::g(n::G_THE_DRY_HOW_OFTEN));
}
static SIG__a_bed_that_dries_out: rt::Sig = rt::Sig { name: "_a_bed_that_dries_out", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Blight, in the order that matters: the potatoes first, because cutting the tops is urgent.
pub fn _blight(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_line = V::Undef;
    v_line = self::_words(&[v_reading.clone()])?;
    if (rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 74 /* rose */).clone()])?) || rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 75 /* roses */).clone()])?) || rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 76 /* spot */).clone()])?) || rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 77 /* spots */).clone()])?)) {
        return Ok(rt::k(K + 78).clone());
    }
    if (rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 79 /* potato */).clone()])?) || rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 80 /* potatoes */).clone()])?)) {
        return Ok(rt::k(K + 81).clone());
    }
    return Ok(rt::k(K + 82).clone());
}
static SIG__blight: rt::Sig = rt::Sig { name: "_blight", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// The words of the last few turns, for a line that names no crop of its own.
pub fn _earlier_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_keep = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 83 /* turns */))? } else { V::None };
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    v_said = rt::join(rt::k(K + 0 /*   */), { let mut l123: Vec<V> = Vec::new();
    for x124 in rt::iter(&rt::slice(&v_turns, &rt::neg(&v_keep)?, &V::None, &V::None)?)? {
    let v_turn = x124;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l123.push(rt::str(&{ let o125 = rt::get(&v_turn, rt::k(K + 84 /* user */))?; if rt::truthy(&o125) { o125 } else { rt::k(K + 2 /*  */).clone() } }));
    }
l123 })?;
    return Ok(self::_words(&[{ let mut d126 = rt::Dict::default();
rt::dict_put(&mut d126, rt::k(K + 14 /* clean */).clone(), v_said.clone())?;
V::dict(d126) }])?);
}
static SIG__earlier_words: rt::Sig = rt::Sig { name: "_earlier_words", params: &["memory", "keep"], positional: 2, vararg: false, kwarg: false };

/// A fruit rotting is not the same fault as a root rotting, and the fruit is the usual question.
pub fn _rot(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_line = V::Undef;
    v_line = self::_words(&[v_reading.clone()])?;
    if { let mut r127 = false;
    'g127: for x128 in rt::iter(rt::k(K + 85))? {
    let v_w = x128;
    if rt::truthy(&self::_has(&[v_line.clone(), v_w.clone()])?) { r127 = true; break 'g127; }
    }
r127 } {
        if (rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 79 /* potato */).clone()])?) || rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 80 /* potatoes */).clone()])?) || rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 86 /* onion */).clone()])?) || rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 87 /* onions */).clone()])?) || rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 88 /* garlic */).clone()])?)) {
            return Ok(rt::k(K + 89).clone());
        }
        return Ok(rt::k(K + 90).clone());
    }
    if !{ let mut r129 = false;
    'g129: for x130 in rt::iter(&rt::g(n::G_ROT_CROPS))? {
    let v_word = x130;
    if rt::truthy(&self::_has(&[v_line.clone(), v_word.clone()])?) { r129 = true; break 'g129; }
    }
r129 } {
        v_line = rt::add(&rt::add(&v_line, rt::k(K + 0 /*   */))?, &self::_earlier_words(&[v_memory.clone(), V::Int(3)])?)?;
    }
    if (rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 91 /* seedling */).clone()])?) || rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 92 /* seedlings */).clone()])?) || rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 93 /* cutting */).clone()])?) || rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 94 /* cuttings */).clone()])?) || rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 95 /* stem */).clone()])?) || rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 96 /* stems */).clone()])?)) {
        return Ok(rt::k(K + 97).clone());
    }
    if (rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 98 /* blossom end */).clone()])?) || rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 99 /* black at the bottom */).clone()])?) || rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 100 /* black at the end */).clone()])?) || rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 101 /* bottom is black */).clone()])?) || rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 102 /* bottom of the fruit is black */).clone()])?) || rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 103 /* flower end */).clone()])?) || rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 104 /* rot at the end */).clone()])?) || rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 105 /* rotting at the end */).clone()])?) || rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 106 /* end is rotting */).clone()])?) || rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 107 /* end rot */).clone()])?) || rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 108 /* rotting at the flower */).clone()])?) || rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 109 /* rot at the flower */).clone()])?)) {
        return Ok(rt::k(K + 110).clone());
    }
    if (rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 79 /* potato */).clone()])?) || rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 80 /* potatoes */).clone()])?) || rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 111 /* bulb */).clone()])?) || rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 112 /* bulbs */).clone()])?) || rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 86 /* onion */).clone()])?) || rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 87 /* onions */).clone()])?) || rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 88 /* garlic */).clone()])?)) {
        return Ok(rt::k(K + 113).clone());
    }
    if (rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 114 /* apple */).clone()])?) || rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 115 /* apples */).clone()])?) || rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 116 /* pear */).clone()])?) || rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 117 /* pears */).clone()])?) || rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 118 /* plum */).clone()])?) || rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 119 /* plums */).clone()])?)) {
        return Ok(rt::k(K + 120).clone());
    }
    return Ok(rt::k(K + 121).clone());
}
static SIG__rot: rt::Sig = rt::Sig { name: "_rot", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// The pest a stretch of text names, or "" when it names none.
pub fn _pest_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_pest = V::Undef;
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    'l132: for x131 in rt::iter(&rt::g(n::G_PEST_NOUNS))? {
        let w133 = x131;
        let u133 = rt::unpack(&w133, 2)?;
        v_pest = u133[0].clone();
        v_words = u133[1].clone();
        'l135: for x134 in rt::iter(&v_words)? {
            v_word = x134;
            if rt::truthy(&self::_has(&[v_text.clone(), v_word.clone()])?) {
                return Ok(v_pest.clone());
            }
        }
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG__pest_named: rt::Sig = rt::Sig { name: "_pest_named", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The pest the person named in the last few turns, for "will washing up liquid kill them".
///
/// A follow-up drops the noun - it says "them", or "the ones on the cabbage" - and the row then
/// fell through to the aphid answer, so a caterpillar conversation ended up being told to squash
/// aphids. The pest already named in the conversation is the subject of the follow-up.
pub fn _pest_from_turns(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_keep = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_found = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 83 /* turns */))? } else { V::None };
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    'l137: for x136 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &rt::neg(&v_keep)?, &V::None, &V::None)?], &[])?)? {
        v_turn = x136;
        if rt::isa(&v_turn, &[B::dict]) {
            v_found = self::_pest_named(&[self::_words(&[{ let mut d138 = rt::Dict::default();
rt::dict_put(&mut d138, rt::k(K + 14 /* clean */).clone(), rt::str(&{ let o139 = rt::get(&v_turn, rt::k(K + 84 /* user */))?; if rt::truthy(&o139) { o139 } else { rt::k(K + 2 /*  */).clone() } }))?;
V::dict(d138) }])?])?;
            if rt::truthy(&v_found) {
                return Ok(v_found.clone());
            }
        }
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG__pest_from_turns: rt::Sig = rt::Sig { name: "_pest_from_turns", params: &["memory", "keep"], positional: 2, vararg: false, kwarg: false };

/// The pest named in the line leads: a caterpillar is not an aphid, and a net is not a spray.
pub fn _pests(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_pest = V::Undef;
    v_line = self::_words(&[v_reading.clone()])?;
    v_pest = { let o140 = self::_pest_named(&[v_line.clone()])?; if rt::truthy(&o140) { o140 } else { self::_pest_from_turns(&[v_memory.clone(), V::Int(3)])? } };
    if !rt::truthy(&v_pest) {
        return Ok(V::None);
    }
    if rt::eq_str(&v_pest, "caterpillar") {
        return Ok(rt::k(K + 123).clone());
    }
    if rt::eq_str(&v_pest, "whitefly") {
        return Ok(rt::k(K + 125).clone());
    }
    if rt::eq_str(&v_pest, "aphid") {
        return Ok(rt::k(K + 127).clone());
    }
    if rt::eq_str(&v_pest, "weevil") {
        return Ok(rt::k(K + 129).clone());
    }
    if rt::eq_str(&v_pest, "scale") {
        return Ok(rt::k(K + 131).clone());
    }
    if rt::eq_str(&v_pest, "mealybug") {
        return Ok(rt::k(K + 133).clone());
    }
    return Ok(rt::k(K + 134).clone());
}
static SIG__pests: rt::Sig = rt::Sig { name: "_pests", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// Powdery mildew: dry roots and still air, whichever plant has the white powder.
pub fn _mildew(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    return Ok(rt::k(K + 135).clone());
}
static SIG__mildew: rt::Sig = rt::Sig { name: "_mildew", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// A root that split, forked or went woody: the root named decides the first sentence.
///
/// "my beetroot have split", "why are my parsnips forked" and "my radishes have gone woody" are
/// one question with three answers, because the cause differs - a drink after a dry spell, a
/// stone in the soil, a root left in the ground too long - and the advice after it is the same.
pub fn _root_split(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_name = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_said = V::Undef;
    let mut v_first = V::Undef;
    v_text = rt::lower(&{ let o144 = rt::get(&{ let o146 = v_understood.clone(); if rt::truthy(&o146) { o146 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 14 /* clean */))?; if rt::truthy(&o144) { o144 } else { { let o141 = rt::get(&{ let o143 = v_understood.clone(); if rt::truthy(&o143) { o143 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 13 /* text */))?; if rt::truthy(&o141) { o141 } else { rt::k(K + 2 /*  */).clone() } } } })?;
    v_name = rt::k(K + 136 /* A root crop */).clone();
    'l148: for x147 in rt::iter(&rt::g(n::G_ROOT_NAMES))? {
        let w149 = x147;
        let u149 = rt::unpack(&w149, 2)?;
        v_pattern = u149[0].clone();
        v_said = u149[1].clone();
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 137 /* \\b */), &v_pattern)?, rt::k(K + 137 /* \\b */))?, v_text.clone()], &[])?) {
            v_name = v_said.clone();
            break 'l148;
        }
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 138).clone(), v_text.clone()], &[])?) {
        v_first = rt::add(&v_name, rt::k(K + 139))?;
    } else {
        if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 140 /* \\bfork(?:ed|ing)?\\b|\\btwo legs\\b|\\bdouble root */).clone(), v_text.clone()], &[])?) {
            v_first = rt::add(&v_name, rt::k(K + 141))?;
        } else {
            if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 142 /* \\bwood(?:y|en)\\b|\\btough\\b|\\bpithy\\b */).clone(), v_text.clone()], &[])?) {
                v_first = rt::add(&v_name, rt::k(K + 143))?;
            } else {
                v_first = rt::add(&v_name, rt::k(K + 144))?;
            }
        }
    }
    return Ok(rt::add(&v_first, rt::k(K + 145))?);
}
static SIG__root_split: rt::Sig = rt::Sig { name: "_root_split", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A crop that flowers and sets no fruit: which crop it is decides the first thing to try.
///
/// "my courgettes are not fruiting" was answered with the "a courgette is botanically a fruit"
/// line, "my runner beans are not setting" and "my strawberries are tiny" fell through to a chat
/// shrug, and "why are my cucumbers bitter" was punted. They are four different problems wearing
/// the same question, so each gets its own sentence rather than one paragraph of generalities.
pub fn _crop_setting_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_crop = V::Undef;
    v_text = rt::lower(&{ let o153 = rt::get(&{ let o155 = v_understood.clone(); if rt::truthy(&o155) { o155 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 14 /* clean */))?; if rt::truthy(&o153) { o153 } else { { let o150 = rt::get(&{ let o152 = v_understood.clone(); if rt::truthy(&o152) { o152 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 13 /* text */))?; if rt::truthy(&o150) { o150 } else { rt::k(K + 2 /*  */).clone() } } } })?;
    if rt::contains(&v_text, rt::k(K + 146 /* bitter */))? {
        if { let mut r156 = false;
        'g156: for x157 in rt::iter(rt::k(K + 147))? {
        let v_word = x157;
        if rt::contains(&v_text, &v_word)? { r156 = true; break 'g156; }
        }
r156 } {
            return Ok(rt::k(K + 148).clone());
        }
        if { let mut r158 = false;
        'g158: for x159 in rt::iter(rt::k(K + 149))? {
        let v_word = x159;
        if rt::contains(&v_text, &v_word)? { r158 = true; break 'g158; }
        }
r158 } {
            return Ok(rt::k(K + 150).clone());
        }
        if { let mut r160 = false;
        'g160: for x161 in rt::iter(rt::k(K + 151))? {
        let v_word = x161;
        if rt::contains(&v_text, &v_word)? { r160 = true; break 'g160; }
        }
r160 } {
            return Ok(rt::k(K + 152).clone());
        }
        return Ok(rt::k(K + 153).clone());
    }
    if ((rt::contains(&v_text, rt::k(K + 154 /* small */))? || rt::contains(&v_text, rt::k(K + 155 /* tiny */))? || rt::contains(&v_text, rt::k(K + 156 /* shrivelled */))?) && !{ let mut r162 = false;
    'g162: for x163 in rt::iter(rt::k(K + 157))? {
    let v_word = x163;
    if rt::contains(&v_text, &v_word)? { r162 = true; break 'g162; }
    }
r162 }) {
        return Ok(rt::k(K + 158).clone());
    }
    if { let mut r164 = false;
    'g164: for x165 in rt::iter(rt::k(K + 159))? {
    let v_word = x165;
    if rt::contains(&v_text, &v_word)? { r164 = true; break 'g164; }
    }
r164 } {
        return Ok(rt::k(K + 160).clone());
    }
    if { let mut r166 = false;
    'g166: for x167 in rt::iter(rt::k(K + 161))? {
    let v_word = x167;
    if rt::contains(&v_text, &v_word)? { r166 = true; break 'g166; }
    }
r166 } {
        return Ok(rt::k(K + 162).clone());
    }
    if { let mut r168 = false;
    'g168: for x169 in rt::iter(rt::k(K + 163))? {
    let v_word = x169;
    if rt::contains(&v_text, &v_word)? { r168 = true; break 'g168; }
    }
r168 } {
        if (rt::contains(&v_text, rt::k(K + 164 /* aubergine */))? || rt::contains(&v_text, rt::k(K + 165 /* eggplant */))?) {
            v_crop = rt::k(K + 166 /* An aubergine */).clone();
        } else {
            if rt::contains(&v_text, rt::k(K + 167 /* pepper */))? {
                v_crop = rt::k(K + 168 /* A pepper */).clone();
            } else {
                v_crop = rt::k(K + 169 /* A chilli */).clone();
            }
        }
        return Ok(rt::add(&v_crop, rt::k(K + 170))?);
    }
    if { let mut r170 = false;
    'g170: for x171 in rt::iter(rt::k(K + 149))? {
    let v_word = x171;
    if rt::contains(&v_text, &v_word)? { r170 = true; break 'g170; }
    }
r170 } {
        return Ok(rt::k(K + 171).clone());
    }
    if { let mut r172 = false;
    'g172: for x173 in rt::iter(rt::k(K + 151))? {
    let v_word = x173;
    if rt::contains(&v_text, &v_word)? { r172 = true; break 'g172; }
    }
r172 } {
        return Ok(rt::k(K + 172).clone());
    }
    return Ok(rt::k(K + 173).clone());
}
static SIG__crop_setting_reply: rt::Sig = rt::Sig { name: "_crop_setting_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A crop in the shade: the ones that ripen want six hours of sun, and say so by name.
pub fn _shade_crop_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_named = V::Undef;
    let mut v_crop = V::Undef;
    v_text = rt::lower(&{ let o177 = rt::get(&{ let o179 = v_understood.clone(); if rt::truthy(&o179) { o179 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 14 /* clean */))?; if rt::truthy(&o177) { o177 } else { { let o174 = rt::get(&{ let o176 = v_understood.clone(); if rt::truthy(&o176) { o176 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 13 /* text */))?; if rt::truthy(&o174) { o174 } else { rt::k(K + 2 /*  */).clone() } } } })?;
    if (rt::contains(&v_text, rt::k(K + 79 /* potato */))? || rt::contains(&v_text, rt::k(K + 80 /* potatoes */))?) {
        return Ok(rt::add(&rt::add(rt::k(K + 174), &rt::g(n::G_SHADE_LEAVES))?, rt::k(K + 175 /* . */))?);
    }
    v_named = V::list({ let mut l180: Vec<V> = Vec::new();
    for x181 in rt::iter(&rt::g(n::G_SHADE_SUN_CROPS))? {
    let u182 = rt::unpack(&x181, 2)?;
    let v_word = u182[0].clone();
    let v_said = u182[1].clone();
    if !rt::contains(&v_text, &v_word)? { continue; }
    l180.push(v_word.clone());
    }
l180 });
    if rt::truthy(&v_named) {
        v_crop = rt::index(&rt::b(B::dict, &[rt::g(n::G_SHADE_SUN_CROPS)], &[])?, &rt::index(&v_named, &V::Int(0))?)?;
        return Ok(rt::add(&rt::add(&rt::add(&v_crop, rt::k(K + 176))?, &rt::g(n::G_SHADE_LEAVES))?, rt::k(K + 177))?);
    }
    return Ok(rt::add(&rt::add(rt::k(K + 178 /* For a shady bed, grow the leaf and root crops:  */), &rt::g(n::G_SHADE_LEAVES))?, rt::k(K + 179))?);
}
static SIG__shade_crop_reply: rt::Sig = rt::Sig { name: "_shade_crop_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Which herb question this is: a pinch, a woody stem, a mint that has taken over, or the care.
pub fn _herbs(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_named = V::Undef;
    let mut v_mint = V::Undef;
    let mut v__cutting = V::Undef;
    v_line = self::_words(&[v_understood.clone()])?;
    v_named = V::Bool({ let mut r183 = false;
    'g183: for x184 in rt::iter(&rt::add(&rt::g(n::G_SOFT_HERBS), rt::k(K + 180))?)? {
    let v_word = x184;
    if rt::truthy(&self::_has(&[v_line.clone(), v_word.clone()])?) { r183 = true; break 'g183; }
    }
r183 });
    v_mint = self::_has(&[v_line.clone(), rt::k(K + 181 /* mint */).clone()])?;
    if (rt::truthy(&v_named) && { let mut r185 = false;
    'g185: for x186 in rt::iter(&rt::g(n::G__HERB_WINTER_WORDS))? {
    let v_word = x186;
    if rt::truthy(&self::_has(&[v_line.clone(), v_word.clone()])?) { r185 = true; break 'g185; }
    }
r185 } && !{ let mut r187 = false;
    'g187: for x188 in rt::iter(rt::k(K + 182))? {
    let v_word = x188;
    if rt::truthy(&self::_has(&[v_line.clone(), v_word.clone()])?) { r187 = true; break 'g187; }
    }
r187 }) {
        return Ok(rt::g(n::G__HERB_WINTER));
    }
    if (rt::truthy(&v_mint) && { let mut r189 = false;
    'g189: for x190 in rt::iter(rt::k(K + 183))? {
    let v_word = x190;
    if rt::truthy(&self::_has(&[v_line.clone(), v_word.clone()])?) { r189 = true; break 'g189; }
    }
r189 }) {
        return Ok(rt::g(n::G__HERB_SPREAD));
    }
    if (rt::truthy(&v_named) && { let mut r191 = false;
    'g191: for x192 in rt::iter(rt::k(K + 184))? {
    let v_word = x192;
    if rt::truthy(&self::_has(&[v_line.clone(), v_word.clone()])?) { r191 = true; break 'g191; }
    }
r191 }) {
        return Ok(rt::g(n::G__HERB_WOODY));
    }
    v__cutting = rt::k(K + 185).clone();
    if (rt::truthy(&v_named) && rt::truthy(&self::_asks_when(&[v_line.clone()])?) && { let mut r193 = false;
    'g193: for x194 in rt::iter(&v__cutting)? {
    let v_word = x194;
    if rt::truthy(&self::_has(&[v_line.clone(), v_word.clone()])?) { r193 = true; break 'g193; }
    }
r193 }) {
        if { let mut r195 = false;
        'g195: for x196 in rt::iter(&rt::g(n::G__HERB_WOODY_NAMES))? {
        let v_word = x196;
        if rt::truthy(&self::_has(&[v_line.clone(), v_word.clone()])?) { r195 = true; break 'g195; }
        }
r195 } {
            return Ok(rt::g(n::G__HERB_WHEN_WOODY));
        }
        return Ok(rt::g(n::G__HERB_WHEN_SOFT));
    }
    if (rt::truthy(&v_named) && { let mut r197 = false;
    'g197: for x198 in rt::iter(&v__cutting)? {
    let v_word = x198;
    if rt::truthy(&self::_has(&[v_line.clone(), v_word.clone()])?) { r197 = true; break 'g197; }
    }
r197 }) {
        return Ok(rt::g(n::G__HERB_PINCH));
    }
    if rt::truthy(&v_named) {
        return Ok(rt::g(n::G__HERB_LOOK));
    }
    return Ok(V::None);
}
static SIG__herbs: rt::Sig = rt::Sig { name: "_herbs", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _seedlings(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    v_line = self::_words(&[v_understood.clone()])?;
    if { let mut r199 = false;
    'g199: for x200 in rt::iter(rt::k(K + 186))? {
    let v_word = x200;
    if rt::truthy(&self::_has(&[v_line.clone(), v_word.clone()])?) { r199 = true; break 'g199; }
    }
r199 } {
        return Ok(rt::g(n::G__SEEDLING_LEGGY));
    }
    return Ok(V::None);
}
static SIG__seedlings: rt::Sig = rt::Sig { name: "_seedlings", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _cactus_soft(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    v_line = self::_words(&[v_understood.clone()])?;
    if { let mut r201 = false;
    'g201: for x202 in rt::iter(rt::k(K + 187))? {
    let v_word = x202;
    if rt::truthy(&self::_has(&[v_line.clone(), v_word.clone()])?) { r201 = true; break 'g201; }
    }
r201 } {
        return Ok(rt::g(n::G__CACTUS_SOFT));
    }
    return Ok(V::None);
}
static SIG__cactus_soft: rt::Sig = rt::Sig { name: "_cactus_soft", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The colour answer for a colour question, the care answer for everything else.
pub fn _hydrangea(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_line = V::Undef;
    v_line = rt::lower(&rt::str(&{ let o204 = rt::get(&v_reading, rt::k(K + 14 /* clean */))?; if rt::truthy(&o204) { o204 } else { { let o203 = rt::get(&v_reading, rt::k(K + 13 /* text */))?; if rt::truthy(&o203) { o203 } else { rt::k(K + 2 /*  */).clone() } } } }))?;
    if { let mut r205 = false;
    'g205: for x206 in rt::iter(rt::k(K + 188))? {
    let v_word = x206;
    if rt::contains(&rt::split(&v_line)?, &v_word)? { r205 = true; break 'g205; }
    }
r205 } {
        return Ok(rt::k(K + 189).clone());
    }
    return Ok(rt::k(K + 190).clone());
}
static SIG__hydrangea: rt::Sig = rt::Sig { name: "_hydrangea", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// What to do about a wasp near you, or about the sting it already gave.
pub fn _wasp_near(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&{ let o208 = rt::get(&v_understood, rt::k(K + 14 /* clean */))?; if rt::truthy(&o208) { o208 } else { { let o207 = rt::get(&v_understood, rt::k(K + 48 /* norm_text */))?; if rt::truthy(&o207) { o207 } else { rt::k(K + 2 /*  */).clone() } } } })?;
    if rt::truthy(&rt::method(&rt::g(n::G__AVOIDING_A_STING), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G__WASP_AVOID));
    }
    if { let mut r209 = false;
    'g209: for x210 in rt::iter(&rt::g(n::G__AVOID_THE_STING))? {
    let v_word = x210;
    if rt::contains(&v_said, &v_word)? { r209 = true; break 'g209; }
    }
r209 } {
        return Ok(rt::g(n::G__WASP_AVOID));
    }
    if { let mut r211 = false;
    'g211: for x212 in rt::iter(&rt::g(n::G_STUNG))? {
    let v_word = x212;
    if rt::contains(&v_said, &v_word)? { r211 = true; break 'g211; }
    }
r211 } {
        return Ok(rt::g(n::G__WASP_STUNG));
    }
    return Ok(rt::g(n::G__WASP_AVOID));
}
static SIG__wasp_near: rt::Sig = rt::Sig { name: "_wasp_near", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A single word has to be a word of the line: "bed" is not in "bedroom".
///
/// A phrase is looked for in the line as it stands, because "living room" is two words that
/// only mean a room together.
pub fn _says_one_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_tokens = V::Undef;
    v_tokens = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 191 /* [a-z']+ */).clone(), v_said.clone()], &[])?], &[])?;
    return Ok(V::Bool({ let mut r213 = false;
    'g213: for x214 in rt::iter(&v_words)? {
    let v_one = x214;
    if rt::truthy(&if rt::contains(&v_one, rt::k(K + 0 /*   */))? { V::Bool(rt::contains(&v_said, &v_one)?) } else { V::Bool(rt::contains(&v_tokens, &v_one)?) }) { r213 = true; break 'g213; }
    }
r213 }));
}
static SIG__says_one_of: rt::Sig = rt::Sig { name: "_says_one_of", params: &["said", "words"], positional: 2, vararg: false, kwarg: false };

/// True unless the line names a room and nothing in that room to grow a flower in.
pub fn _has_something_to_grow_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_said = V::Undef;
    v_reading = { let o216 = v_reading.clone(); if rt::truthy(&o216) { o216 } else { V::dict(rt::Dict::default()) } };
    v_said = rt::lower(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o218 = rt::get(&v_reading, rt::k(K + 14 /* clean */))?; if rt::truthy(&o218) { o218 } else { { let o217 = rt::get(&v_reading, rt::k(K + 48 /* norm_text */))?; if rt::truthy(&o217) { o217 } else { rt::k(K + 2 /*  */).clone() } } } }))?], &[])?)?;
    if !rt::truthy(&self::_says_one_of(&[v_said.clone(), rt::g(n::G__A_ROOM_OR_WALL)])?) {
        return Ok(V::Bool(true));
    }
    return Ok(self::_says_one_of(&[v_said.clone(), rt::g(n::G__SOMETHING_TO_GROW_IN)])?);
}
static SIG__has_something_to_grow_in: rt::Sig = rt::Sig { name: "_has_something_to_grow_in", params: &["reading"], positional: 1, vararg: false, kwarg: false };

/// The "no cooked food or meat" sentence for a line that names a material, else "".
pub fn _the_no_cooked_food(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o222 = rt::get(&{ let o224 = v_understood.clone(); if rt::truthy(&o224) { o224 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 14 /* clean */))?; if rt::truthy(&o222) { o222 } else { { let o219 = rt::get(&{ let o221 = v_understood.clone(); if rt::truthy(&o221) { o221 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 13 /* text */))?; if rt::truthy(&o219) { o219 } else { rt::k(K + 2 /*  */).clone() } } } }))?)?], &[])?;
    return Ok(if rt::truthy(&rt::method(&rt::g(n::G__NAMED_A_MATERIAL), "search", &[v_said.clone()], &[])?) { rt::g(n::G_NO_COOKED_FOOD) } else { rt::k(K + 2 /*  */).clone() });
}
static SIG__the_no_cooked_food: rt::Sig = rt::Sig { name: "_the_no_cooked_food", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn compost_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_phrase = V::Undef;
    v_line = rt::lower(&rt::str(&{ let o226 = rt::get(&v_reading, rt::k(K + 13 /* text */))?; if rt::truthy(&o226) { o226 } else { { let o225 = rt::get(&v_reading, rt::k(K + 14 /* clean */))?; if rt::truthy(&o225) { o225 } else { rt::k(K + 2 /*  */).clone() } } } }))?;
    'l228: for x227 in rt::iter(&rt::g(n::G_COMPOST_WHAT_IS))? {
        v_phrase = x227;
        if rt::contains(&v_line, &v_phrase)? {
            return Ok(rt::add(&rt::g(n::G_COMPOST_MEANS), &rt::g(n::G_COMPOST_JOB))?);
        }
    }
    if rt::truthy(&self::_says_one_of(&[v_line.clone(), rt::g(n::G_COMPOST_AILING)])?) {
        if rt::truthy(&self::_says_one_of(&[v_line.clone(), rt::g(n::G_COMPOST_FROZEN)])?) {
            return Ok(rt::g(n::G_COMPOST_IN_THE_COLD));
        }
        if rt::truthy(&self::_says_one_of(&[v_line.clone(), rt::g(n::G_COMPOST_SMELLY)])?) {
            return Ok(rt::g(n::G_COMPOST_TOO_WET));
        }
        return Ok(rt::g(n::G_COMPOST_STALLED));
    }
    return Ok(rt::g(n::G_COMPOST_JOB));
}
static SIG_compost_reply: rt::Sig = rt::Sig { name: "compost_reply", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// True when the line is about what is growing, not a person who is cold.
///
/// The frost row is right about its own words and every way of asking the garden question names
/// one of them, so this costs no gain; it only stands the row down for the line that says a
/// person is cold, which has an answer elsewhere or none.
pub fn _the_cold_is_the_garden_s(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_said = V::Undef;
    v_reading = { let o230 = v_reading.clone(); if rt::truthy(&o230) { o230 } else { V::dict(rt::Dict::default()) } };
    v_said = rt::lower(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o232 = rt::get(&v_reading, rt::k(K + 14 /* clean */))?; if rt::truthy(&o232) { o232 } else { { let o231 = rt::get(&v_reading, rt::k(K + 13 /* text */))?; if rt::truthy(&o231) { o231 } else { rt::k(K + 2 /*  */).clone() } } } }))?], &[])?)?;
    return Ok(self::_says_one_of(&[v_said.clone(), rt::g(n::G__THE_GARDEN_IN_THE_COLD)])?);
}
static SIG__the_cold_is_the_garden_s: rt::Sig = rt::Sig { name: "_the_cold_is_the_garden_s", params: &["reading"], positional: 1, vararg: false, kwarg: false };

/// True when the line is about the plant's stems being bare, not about a lost thing.
pub fn _the_stems_are_what_is_bare(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_said = V::Undef;
    v_reading = { let o234 = v_reading.clone(); if rt::truthy(&o234) { o234 } else { V::dict(rt::Dict::default()) } };
    v_said = rt::lower(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o236 = rt::get(&v_reading, rt::k(K + 14 /* clean */))?; if rt::truthy(&o236) { o236 } else { { let o235 = rt::get(&v_reading, rt::k(K + 13 /* text */))?; if rt::truthy(&o235) { o235 } else { rt::k(K + 2 /*  */).clone() } } } }))?], &[])?)?;
    if rt::truthy(&self::_says_one_of(&[v_said.clone(), rt::g(n::G__BARE_STEMS)])?) {
        return Ok(V::Bool(true));
    }
    return Ok({ let o237 = self::_says_one_of(&[v_said.clone(), rt::g(n::G__BARE_LOSS)])?; if !rt::truthy(&o237) { o237 } else { self::_says_one_of(&[v_said.clone(), rt::g(n::G__A_PART_OF_THE_PLANT)])? } });
}
static SIG__the_stems_are_what_is_bare: rt::Sig = rt::Sig { name: "_the_stems_are_what_is_bare", params: &["reading"], positional: 1, vararg: false, kwarg: false };

/// False when the "cold" in the line is a virus rather than the weather.
pub fn _the_cold_is_not_an_illness(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    v_line = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o241 = rt::get(&{ let o243 = v_understood.clone(); if rt::truthy(&o243) { o243 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 14 /* clean */))?; if rt::truthy(&o241) { o241 } else { { let o238 = rt::get(&{ let o240 = v_understood.clone(); if rt::truthy(&o240) { o240 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 13 /* text */))?; if rt::truthy(&o238) { o238 } else { rt::k(K + 2 /*  */).clone() } } } }))?)?], &[])?;
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__A_COLD_THAT_IS_AN_ILLNESS), "search", &[v_line.clone()], &[])?)));
}
static SIG__the_cold_is_not_an_illness: rt::Sig = rt::Sig { name: "_the_cold_is_not_an_illness", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The date first when the line asks when to dig, the spade first when it asks how.
pub fn _dig_over_bed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    v_line = self::_words(&[v_understood.clone()])?;
    if (rt::truthy(&self::_asks_when(&[v_line.clone()])?) && rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 192 /* dig */).clone()])?)) {
        return Ok(rt::g(n::G__DIG_OVER_WHEN));
    }
    return Ok(rt::g(n::G__DIG_OVER_METHOD));
}
static SIG__dig_over_bed: rt::Sig = rt::Sig { name: "_dig_over_bed", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The rose answer the line is asking for: how much water, what to feed it, or why it is sulking.
pub fn _rose_care(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    v_line = self::_words(&[v_understood.clone()])?;
    if (rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 57 /* water */).clone()])?) || rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 58 /* watering */).clone()])?) || rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 59 /* how often */).clone()])?) || rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 193 /* hosepipe */).clone()])?)) {
        return Ok(rt::k(K + 194).clone());
    }
    if (rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 195 /* feed */).clone()])?) || rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 196 /* feeding */).clone()])?) || rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 197 /* fertiliser */).clone()])?) || rt::truthy(&self::_has(&[v_line.clone(), rt::k(K + 198 /* fertilizer */).clone()])?)) {
        return Ok(rt::k(K + 199).clone());
    }
    if !{ let mut r244 = false;
    'g244: for x245 in rt::iter(rt::k(K + 200))? {
    let v_w = x245;
    if rt::truthy(&self::_has(&[v_line.clone(), v_w.clone()])?) { r244 = true; break 'g244; }
    }
r244 } {
        return Ok(rt::k(K + 201).clone());
    }
    return Ok(rt::k(K + 202).clone());
}
static SIG__rose_care: rt::Sig = rt::Sig { name: "_rose_care", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The season a garden line is about: the one it names, else the one it is now, else None.
pub fn _the_season_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_season = V::Undef;
    let mut v_month = V::Undef;
    v_line = self::_words(&[v_understood.clone()])?;
    'l247: for x246 in rt::iter(rt::k(K + 203))? {
        v_season = x246;
        if { let mut r248 = false;
        'g248: for x249 in rt::iter(&rt::index(&rt::g(n::G__GARDEN_SEASON_WORDS), &v_season)?)? {
        let v_word = x249;
        if rt::truthy(&self::_has(&[v_line.clone(), v_word.clone()])?) { r248 = true; break 'g248; }
        }
r248 } {
            return Ok(v_season.clone());
        }
    }
    if rt::truthy(&rt::method(&rt::g(n::G__GARDEN_NOW), "search", &[v_line.clone()], &[])?) {
        v_month = self::_this_month(&[])?;
        if !rt::is_none(&v_month) {
            return Ok(rt::index(&rt::g(n::G__GARDEN_MONTHS), &v_month)?);
        }
    }
    return Ok(V::None);
}
static SIG__the_season_named: rt::Sig = rt::Sig { name: "_the_season_named", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line, or the chat it is part of, is about the garden.
pub fn _a_garden_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_topics = V::Undef;
    let mut v_key = V::Undef;
    let mut v_held = V::Undef;
    v_line = self::_words(&[v_understood.clone()])?;
    if { let mut r250 = false;
    'g250: for x251 in rt::iter(&rt::g(n::G__GARDEN_THINGS))? {
    let v_word = x251;
    if rt::truthy(&self::_has(&[v_line.clone(), v_word.clone()])?) { r250 = true; break 'g250; }
    }
r250 } {
        return Ok(V::Bool(true));
    }
    v_topics = V::list(vec![]);
    'l253: for x252 in rt::iter(rt::k(K + 204))? {
        v_key = x252;
        v_held = rt::get(&v_understood, &v_key)?;
        if rt::isa(&v_held, &[B::str]) {
            let _ = rt::method(&v_topics, "append", &[v_held.clone()], &[])?;
        } else {
            if rt::isa(&v_held, &[B::list, B::tuple, B::set]) {
                let _ = rt::method(&v_topics, "extend", &[rt::generator({ let mut l254: Vec<V> = Vec::new();
                for x255 in rt::iter(&v_held)? {
                let v_one = x255;
                l254.push(rt::str(&v_one));
                }
l254 })], &[])?;
            }
        }
    }
    return Ok(V::Bool(rt::contains(&v_topics, rt::k(K + 205 /* garden-and-plants */))?));
}
static SIG__a_garden_line: rt::Sig = rt::Sig { name: "_a_garden_line", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// What needs doing in the garden in the season the line names, or None for another ask.
pub fn _garden_jobs(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_season = V::Undef;
    v_line = self::_words(&[v_understood.clone()])?;
    if !{ let mut r256 = false;
    'g256: for x257 in rt::iter(&rt::g(n::G__GARDEN_JOBS))? {
    let v_word = x257;
    if rt::truthy(&self::_has(&[v_line.clone(), v_word.clone()])?) { r256 = true; break 'g256; }
    }
r256 } {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_a_garden_line(&[v_understood.clone()])?) {
        return Ok(V::None);
    }
    v_season = self::_the_season_named(&[v_understood.clone()])?;
    if rt::is_none(&v_season) {
        return Ok(V::None);
    }
    return Ok(rt::index(&rt::g(n::G_JOBS_IN), &v_season)?);
}
static SIG__garden_jobs: rt::Sig = rt::Sig { name: "_garden_jobs", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True for a garden job ask that says "now" instead of naming a season.
///
/// "what jobs can i do in the garden now" was the winter card: "jobs" is the only word the winter
/// row and the line share, and its bias (there only to outrank the cold-snap row) is enough to
/// beat the season row. The season row reads the month, so in November it answers autumn, which
/// is the honest answer to "now". A line that names a season keeps the winter card.
pub fn _an_ask_about_now(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_season = V::Undef;
    v_line = self::_words(&[v_understood.clone()])?;
    if !rt::truthy(&rt::method(&rt::g(n::G__GARDEN_NOW), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if !{ let mut r258 = false;
    'g258: for x259 in rt::iter(&rt::g(n::G__GARDEN_JOBS))? {
    let v_word = x259;
    if rt::truthy(&self::_has(&[v_line.clone(), v_word.clone()])?) { r258 = true; break 'g258; }
    }
r258 } {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&self::_a_garden_line(&[v_understood.clone()])?) {
        return Ok(V::Bool(false));
    }
    'l261: for x260 in rt::iter(rt::k(K + 203))? {
        v_season = x260;
        if { let mut r262 = false;
        'g262: for x263 in rt::iter(&rt::index(&rt::g(n::G__GARDEN_SEASON_WORDS), &v_season)?)? {
        let v_word = x263;
        if rt::truthy(&self::_has(&[v_line.clone(), v_word.clone()])?) { r262 = true; break 'g262; }
        }
r262 } {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(!rt::is_none(&self::_the_season_named(&[v_understood.clone()])?)));
}
static SIG__an_ask_about_now: rt::Sig = rt::Sig { name: "_an_ask_about_now", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The winter card answers the lines that are about winter; a "now" ask is the season row's.
pub fn _not_about_now(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool(!rt::truthy(&self::_an_ask_about_now(&[v_understood.clone()])?)));
}
static SIG__not_about_now: rt::Sig = rt::Sig { name: "_not_about_now", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line is about a round of wood, not about going round something.
pub fn _splitting_a_log(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l264: Vec<V> = Vec::new();
    for x265 in rt::iter(rt::k(K + 206))? {
    let v_key = x265;
    l264.push(rt::str(&{ let o266 = rt::get(&{ let o268 = v_understood.clone(); if rt::truthy(&o268) { o268 } else { V::dict(rt::Dict::default()) } }, &v_key)?; if rt::truthy(&o266) { o266 } else { rt::k(K + 2 /*  */).clone() } }));
    }
l264 })?)?;
    if (rt::truthy(&rt::b(B::re_search, &[rt::k(K + 207 /* \\brings?\\b */).clone(), v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__OTHER_WOOD), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__RING_IS_NOT_WOOD), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__WOOD_WORDS), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__SPLITTING), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 208 /* \\brounds?\\b */).clone(), v_said.clone()], &[])?))));
}
static SIG__splitting_a_log: rt::Sig = rt::Sig { name: "_splitting_a_log", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line is about something growing that the frost has already damaged.
pub fn _the_frost_already_bit_something(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o272 = rt::get(&{ let o274 = v_understood.clone(); if rt::truthy(&o274) { o274 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 14 /* clean */))?; if rt::truthy(&o272) { o272 } else { { let o269 = rt::get(&{ let o271 = v_understood.clone(); if rt::truthy(&o271) { o271 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 13 /* text */))?; if rt::truthy(&o269) { o269 } else { rt::k(K + 2 /*  */).clone() } } } }))?;
    v_said = rt::method(&v_said, "replace", &[rt::k(K + 53 /* ’ */).clone(), rt::k(K + 54 /* ' */).clone()], &[])?;
    return Ok({ let o275 = self::_says_one_of(&[v_said.clone(), rt::g(n::G__FROST_ALREADY)])?; if !rt::truthy(&o275) { o275 } else { self::_says_one_of(&[v_said.clone(), rt::g(n::G__FROST_AFTERMATH)])? } });
}
static SIG__the_frost_already_bit_something: rt::Sig = rt::Sig { name: "_the_frost_already_bit_something", params: &["understood"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_DISH_ASK, rt::import_from(crate::knowledge::lookup::ID, "DISH_ASK")?);
    rt::gset(n::G_RING_AS_A_CALL, rt::import_from(crate::knowledge::lookup::ID, "RING_AS_A_CALL")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 209).clone());
    rt::gset(n::G__SMALL_PLACE, rt::pattern(rt::k(K + 210), &V::Int(0))?);
    rt::gset(n::G__a_small_place_ask, rt::def(&SIG__a_small_place_ask, vec![], self::_a_small_place_ask));
    rt::gset(n::G_GONE_WILD, rt::k(K + 211).clone());
    rt::gset(n::G_INDOORS, rt::k(K + 212).clone());
    rt::gset(n::G__LAWN_MOW, rt::k(K + 213).clone());
    rt::gset(n::G__LAWN_DEAD, rt::k(K + 214).clone());
    rt::gset(n::G__LAWN_COLOUR, rt::k(K + 215).clone());
    rt::gset(n::G__LAWN_REST, rt::k(K + 216).clone());
    rt::gset(n::G__LAWN_GREEN, rt::k(K + 217).clone());
    rt::gset(n::G__LAWN_REST_SEED, rt::k(K + 218 /* Scarify and aerate in autumn, and reseed the bare patches. */).clone());
    rt::gset(n::G__LAWN_AERATE, rt::k(K + 219).clone());
    rt::gset(n::G__LAWN_RESEED, rt::k(K + 220).clone());
    rt::gset(n::G__LAWN_SCARIFY, rt::k(K + 221).clone());
    rt::gset(n::G__A_RAISED_BED_BOTTOM, rt::k(K + 222).clone());
    rt::gset(n::G__A_RAISED_BED_GRASS, rt::k(K + 223).clone());
    rt::gset(n::G__A_RAISED_BED_PAVING, rt::k(K + 224).clone());
    rt::gset(n::G__A_RAISED_BED_GROW, rt::k(K + 225).clone());
    rt::gset(n::G__A_RAISED_BED_SOIL, rt::k(K + 226).clone());
    rt::gset(n::G__A_RAISED_BED_AMOUNT, rt::k(K + 227).clone());
    rt::gset(n::G__A_RAISED_BED_DRY, rt::k(K + 228).clone());
    rt::gset(n::G__A_RAISED_BED_BUILD, rt::k(K + 229).clone());
    rt::gset(n::G__a_raised_bed, rt::def(&SIG__a_raised_bed, vec![], self::_a_raised_bed));
    rt::gset(n::G__words, rt::def(&SIG__words, vec![], self::_words));
    rt::gset(n::G__has, rt::def(&SIG__has, vec![], self::_has));
    rt::gset(n::G__WHEN_ASKS, rt::k(K + 230).clone());
    rt::gset(n::G__asks_when, rt::def(&SIG__asks_when, vec![], self::_asks_when));
    rt::gset(n::G__cutting_reply, rt::def(&SIG__cutting_reply, vec![], self::_cutting_reply));
    rt::gset(n::G__GARDEN_IN_THE_LINE, rt::k(K + 231).clone());
    rt::gset(n::G__names_the_garden, rt::def(&SIG__names_the_garden, vec![], self::_names_the_garden));
    rt::gset(n::G__KITCHEN_ROT, rt::k(K + 232).clone());
    rt::gset(n::G__GROUND_THING, rt::k(K + 233).clone());
    rt::gset(n::G__a_kitchen_thing, rt::def(&SIG__a_kitchen_thing, vec![], self::_a_kitchen_thing));
    rt::gset(n::G__LEAF_WORDS, rt::k(K + 234).clone());
    rt::gset(n::G__A_FRUIT_THAT_ROTS, rt::k(K + 235).clone());
    rt::gset(n::G__a_leaf_problem_not_the_fruit, rt::def(&SIG__a_leaf_problem_not_the_fruit, vec![], self::_a_leaf_problem_not_the_fruit));
    rt::gset(n::G__lawn, rt::def(&SIG__lawn, vec![], self::_lawn));
    rt::gset(n::G_BRASSICA_HARVEST, rt::k(K + 236).clone());
    rt::gset(n::G__brassica_harvest, rt::def(&SIG__brassica_harvest, vec![], self::_brassica_harvest));
    rt::gset(n::G_SOW_ASK, rt::k(K + 237).clone());
    rt::gset(n::G_SOW_NOT, rt::k(K + 238).clone());
    rt::gset(n::G_COURGETTE_HARVEST, rt::k(K + 239).clone());
    rt::gset(n::G_PUMPKIN_HARVEST, rt::k(K + 240).clone());
    rt::gset(n::G_BEAN_HARVEST, rt::k(K + 241).clone());
    rt::gset(n::G_harvest_crops, rt::def(&SIG_harvest_crops, vec![], self::harvest_crops));
    rt::gset(n::G__courgette_harvest, rt::def(&SIG__courgette_harvest, vec![], self::_courgette_harvest));
    rt::gset(n::G__bean_harvest, rt::def(&SIG__bean_harvest, vec![], self::_bean_harvest));
    rt::gset(n::G_HARVEST_ASK, rt::k(K + 242).clone());
    rt::gset(n::G_HARVEST_KEYS, rt::k(K + 243).clone());
    rt::gset(n::G_HARVEST, { let mut d276 = rt::Dict::default();
rt::dict_put(&mut d276, rt::k(K + 79 /* potato */).clone(), rt::k(K + 244).clone())?;
rt::dict_put(&mut d276, rt::k(K + 245 /* carrot */).clone(), rt::k(K + 246).clone())?;
rt::dict_put(&mut d276, rt::k(K + 86 /* onion */).clone(), rt::k(K + 247).clone())?;
rt::dict_put(&mut d276, rt::k(K + 248 /* lettuce */).clone(), rt::k(K + 249).clone())?;
rt::dict_put(&mut d276, rt::k(K + 250 /* pea */).clone(), rt::k(K + 251).clone())?;
rt::dict_put(&mut d276, rt::k(K + 252 /* bean */).clone(), rt::g(n::G__bean_harvest))?;
rt::dict_put(&mut d276, rt::k(K + 253 /* beetroot */).clone(), rt::k(K + 254).clone())?;
rt::dict_put(&mut d276, rt::k(K + 255 /* parsnip */).clone(), rt::k(K + 256).clone())?;
rt::dict_put(&mut d276, rt::k(K + 257 /* leek */).clone(), rt::k(K + 258).clone())?;
rt::dict_put(&mut d276, rt::k(K + 259 /* cabbage */).clone(), rt::g(n::G__brassica_harvest))?;
rt::dict_put(&mut d276, rt::k(K + 260 /* courgette */).clone(), rt::g(n::G__courgette_harvest))?;
rt::dict_put(&mut d276, rt::k(K + 261 /* radish */).clone(), rt::k(K + 262).clone())?;
rt::dict_put(&mut d276, rt::k(K + 263 /* swede */).clone(), rt::k(K + 264).clone())?;
V::dict(d276) });
    rt::gset(n::G_HARVEST_MORE, rt::k(K + 265).clone());
    rt::gset(n::G_DONE_NOT, rt::k(K + 266).clone());
    rt::gset(n::G_EATEN_RAW, rt::b(B::frozenset, &[rt::split(rt::k(K + 267))?], &[])?);
    rt::gset(n::G__done_means_a_pan, rt::def(&SIG__done_means_a_pan, vec![], self::_done_means_a_pan));
    rt::gset(n::G__harvest_entries, rt::def(&SIG__harvest_entries, vec![], self::_harvest_entries));
    rt::gset(n::G_SOW_WINDOW, rt::k(K + 268).clone());
    rt::gset(n::G_MONTH_NUMBER, rt::k(K + 269).clone());
    rt::gset(n::G_MONTH_PHRASES, rt::k(K + 270).clone());
    rt::gset(n::G__month_named, rt::def(&SIG__month_named, vec![], self::_month_named));
    rt::gset(n::G_SOW_MONTH, rt::k(K + 271).clone());
    rt::gset(n::G__sowing_reply, rt::def(&SIG__sowing_reply, vec![], self::_sowing_reply));
    rt::gset(n::G_NOW_WORDS, rt::pattern(rt::k(K + 272), &V::Int(0))?);
    rt::gset(n::G_NEXT_MONTH_WORDS, rt::pattern(rt::k(K + 273 /* \\bnext month\\b|\\bthe month after\\b */), &V::Int(0))?);
    rt::gset(n::G_MONTH_NAMES, rt::k(K + 274).clone());
    rt::gset(n::G_SEASON_REPLY, rt::k(K + 275).clone());
    rt::gset(n::G_SEASON_WORDS, rt::b(B::tuple, &[rt::g_checked(n::G_SEASON_REPLY, "SEASON_REPLY")?], &[])?);
    rt::gset(n::G__this_month, rt::def(&SIG__this_month, vec![], self::_this_month));
    rt::gset(n::G__sow_month, rt::def(&SIG__sow_month, vec![], self::_sow_month));
    rt::gset(n::G_SOWING, rt::k(K + 276).clone());
    rt::gset(n::G_HERB_SOW_NOT, rt::k(K + 277).clone());
    rt::gset(n::G_PAN_VERBS, rt::k(K + 278).clone());
    rt::gset(n::G_PAN_KIT, rt::k(K + 279).clone());
    rt::gset(n::G_A_PAN_LINE, rt::add(&rt::g_checked(n::G_PAN_VERBS, "PAN_VERBS")?, &rt::g_checked(n::G_PAN_KIT, "PAN_KIT")?)?);
    rt::gset(n::G_KITCHEN_WORDS, rt::add(rt::k(K + 280), &rt::g_checked(n::G_A_PAN_LINE, "A_PAN_LINE")?)?);
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_SOW_EXTRA_AVOID, { let mut d277 = rt::Dict::default();
rt::dict_put(&mut d277, rt::k(K + 281 /* basil */).clone(), rt::g_checked(n::G_HERB_SOW_NOT, "HERB_SOW_NOT")?)?;
rt::dict_put(&mut d277, rt::k(K + 282 /* parsley */).clone(), rt::g_checked(n::G_HERB_SOW_NOT, "HERB_SOW_NOT")?)?;
rt::dict_put(&mut d277, rt::k(K + 181 /* mint */).clone(), rt::g_checked(n::G_HERB_SOW_NOT, "HERB_SOW_NOT")?)?;
rt::dict_put(&mut d277, rt::k(K + 283 /* rosemary */).clone(), rt::g_checked(n::G_HERB_SOW_NOT, "HERB_SOW_NOT")?)?;
rt::dict_put(&mut d277, rt::k(K + 167 /* pepper */).clone(), rt::k(K + 284).clone())?;
rt::dict_put(&mut d277, rt::k(K + 285 /* chilli */).clone(), rt::k(K + 286).clone())?;
V::dict(d277) });
    rt::gset(n::G__CROP_WEEKS, rt::k(K + 287).clone());
    rt::gset(n::G__CROP_WEEKS_REST, rt::k(K + 288).clone());
    rt::gset(n::G__crop_weeks_reply, rt::def(&SIG__crop_weeks_reply, vec![], self::_crop_weeks_reply));
    rt::gset(n::G_SOW_ENTRIES, rt::add(&rt::add(&V::list({ let mut l278: Vec<V> = Vec::new();
    for x279 in rt::iter(&rt::g_checked(n::G_SOWING, "SOWING")?)? {
    let u280 = rt::unpack(&x279, 2)?;
    let v_words = u280[0].clone();
    let v_reply = u280[1].clone();
    l278.push(crate::knowledge::lookup::entry(&[rt::add(rt::k(K + 289 /* sow- */), &rt::index(&v_words, &V::Int(0))?)?, V::tuple(vec![v_words.clone(), rt::g_checked(n::G_SOW_ASK, "SOW_ASK")?]), self::_sowing_reply(&[rt::index(&v_words, &V::Int(0))?, v_reply.clone()])?, rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_SOW_NOT, "SOW_NOT")?, &rt::g_checked(n::G_HARVEST_ASK, "HARVEST_ASK")?)?, &rt::g_checked(n::G_KITCHEN_WORDS, "KITCHEN_WORDS")?)?, &rt::method(&rt::g_checked(n::G_SOW_EXTRA_AVOID, "SOW_EXTRA_AVOID")?, "get", &[rt::index(&v_words, &V::Int(0))?, rt::k(K + 38).clone()], &[])?)?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    }
l278 }), &self::_harvest_entries(&[])?)?, &V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 290 /* sow-month */).clone(), V::tuple(vec![rt::k(K + 291).clone(), rt::add(&rt::b(B::tuple, &[rt::g_checked(n::G_MONTH_NUMBER, "MONTH_NUMBER")?], &[])?, rt::k(K + 292))?]), rt::g(n::G__sow_month), rt::k(K + 293).clone(), V::Int(2), rt::k(K + 294).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]))?);
    let _ = rt::method(&rt::g_checked(n::G_SOW_WINDOW, "SOW_WINDOW")?, "update", &[rt::k(K + 295).clone()], &[])?;
    rt::gset(n::G_PLANT_NOT, rt::add(&rt::add(&rt::g_checked(n::G_SOW_NOT, "SOW_NOT")?, &rt::g_checked(n::G_HARVEST_ASK, "HARVEST_ASK")?)?, rt::k(K + 296))?);
    rt::gset(n::G_PLANTING, rt::k(K + 297).clone());
    rt::gset(n::G_PRUNE_NOT, rt::add(&rt::add(&rt::g_checked(n::G_SOW_NOT, "SOW_NOT")?, &rt::g_checked(n::G_HARVEST_ASK, "HARVEST_ASK")?)?, rt::k(K + 298))?);
    rt::gset(n::G_PRUNE_APPLE, rt::k(K + 299).clone());
    rt::gset(n::G_PRUNE_STONE, rt::k(K + 300).clone());
    rt::gset(n::G__prune_reply, rt::def(&SIG__prune_reply, vec![], self::_prune_reply));
    rt::gset(n::G_PRUNE_BUDDLEIA, rt::k(K + 301).clone());
    rt::gset(n::G_PRUNE_WISTERIA, rt::k(K + 302).clone());
    rt::gset(n::G_PRUNE_HYDRANGEA, rt::k(K + 303).clone());
    rt::gset(n::G_PRUNE_EVERGREEN, rt::k(K + 304).clone());
    rt::gset(n::G_PRUNE_RASPBERRY, rt::k(K + 305).clone());
    rt::gset(n::G_PRUNE_LATER, rt::k(K + 306).clone());
    rt::gset(n::G_PRUNE_EARLIER, rt::k(K + 307).clone());
    rt::gset(n::G_PRUNE_NAMED, V::tuple(vec![V::tuple(vec![rt::k(K + 308 /* buddleia|buddleja */).clone(), rt::g_checked(n::G_PRUNE_BUDDLEIA, "PRUNE_BUDDLEIA")?]), V::tuple(vec![rt::k(K + 309 /* wisteria */).clone(), rt::g_checked(n::G_PRUNE_WISTERIA, "PRUNE_WISTERIA")?]), V::tuple(vec![rt::k(K + 310 /* hydrangea */).clone(), rt::g_checked(n::G_PRUNE_HYDRANGEA, "PRUNE_HYDRANGEA")?]), V::tuple(vec![rt::k(K + 311 /* raspberr */).clone(), rt::g_checked(n::G_PRUNE_RASPBERRY, "PRUNE_RASPBERRY")?]), V::tuple(vec![rt::k(K + 312 /* \\bbay\\b|laurel|holly|box\\b|evergreen|photinia|pieris */).clone(), rt::g_checked(n::G_PRUNE_EVERGREEN, "PRUNE_EVERGREEN")?]), V::tuple(vec![rt::k(K + 313).clone(), rt::g_checked(n::G_PRUNE_EARLIER, "PRUNE_EARLIER")?]), V::tuple(vec![rt::k(K + 314 /* cotoneaster|spirea|ceanothus|hebe|buddleia */).clone(), rt::g_checked(n::G_PRUNE_LATER, "PRUNE_LATER")?])]));
    rt::gset(n::G__prune_shrub, rt::def(&SIG__prune_shrub, vec![], self::_prune_shrub));
    rt::gset(n::G_PLANT_AVOID, { let mut d281 = rt::Dict::default();
rt::dict_put(&mut d281, rt::k(K + 315 /* sow-tomato */).clone(), rt::add(&rt::g_checked(n::G_PLANT_NOT, "PLANT_NOT")?, rt::k(K + 316))?)?;
rt::dict_put(&mut d281, rt::k(K + 317 /* sow-tree */).clone(), V::tuple({ let mut l282: Vec<V> = Vec::new();
    for x283 in rt::iter(&rt::g_checked(n::G_PLANT_NOT, "PLANT_NOT")?)? {
    let v_word = x283;
    if !!rt::eq_str(&v_word, "small") { continue; }
    l282.push(v_word.clone());
    }
l282 }))?;
V::dict(d281) });
    rt::gset(n::G_PLANT_LATE, rt::k(K + 318).clone());
    rt::gset(n::G__planting_reply, rt::def(&SIG__planting_reply, vec![], self::_planting_reply));
    rt::gset(n::G_SOW_PLANT_CARE, rt::k(K + 319).clone());
    rt::gset(n::G_PLANT_CARE, rt::k(K + 319).clone());
    rt::gset(n::G_PLANT_CARE_WORDS, rt::k(K + 320).clone());
    rt::gset(n::G_LIGHT_QUESTION, rt::k(K + 321).clone());
    rt::gset(n::G_A_PERSON_CARED_FOR, rt::k(K + 322).clone());
    rt::gset(n::G_A_PERSON_CARED_FOR_BY_PRONOUN, rt::pattern(rt::k(K + 323), &V::Int(0))?);
    rt::gset(n::G_CARE_FOR_A_PERSON, rt::pattern(&rt::add(&rt::add(&rt::add(rt::k(K + 324), &rt::g_checked(n::G_A_PERSON_CARED_FOR, "A_PERSON_CARED_FOR")?)?, rt::k(K + 325 /* \\b| */))?, &rt::getattr(&rt::g_checked(n::G_A_PERSON_CARED_FOR_BY_PRONOUN, "A_PERSON_CARED_FOR_BY_PRONOUN")?, "pattern")?)?, &V::Int(0))?);
    rt::gset(n::G_A_PERSON_NEEDING_CARE, rt::pattern(&rt::add(&rt::add(rt::k(K + 326 /* \\b(?:my|our|his|her|their)\\s+ */), &rt::g_checked(n::G_A_PERSON_CARED_FOR, "A_PERSON_CARED_FOR")?)?, rt::k(K + 327))?, &V::Int(0))?);
    rt::gset(n::G_A_PET_CARED_FOR, rt::k(K + 328).clone());
    rt::gset(n::G_CARE_FOR_A_PET, rt::pattern(&rt::add(&rt::add(rt::k(K + 324), &rt::g_checked(n::G_A_PET_CARED_FOR, "A_PET_CARED_FOR")?)?, rt::k(K + 137 /* \\b */))?, &V::Int(0))?);
    rt::gset(n::G_A_PLANT_IN_THE_LINE, rt::pattern(rt::k(K + 329), &V::Int(0))?);
    rt::gset(n::G__the_care_is_for_a_person, rt::def(&SIG__the_care_is_for_a_person, vec![], self::_the_care_is_for_a_person));
    rt::gset(n::G__A_GARDEN_THING, rt::k(K + 330).clone());
    rt::gset(n::G__a_winter_pond_line, rt::def(&SIG__a_winter_pond_line, vec![], self::_a_winter_pond_line));
    rt::gset(n::G__a_christmas_tree, rt::def(&SIG__a_christmas_tree, vec![], self::_a_christmas_tree));
    rt::gset(n::G__garden_tree, rt::def(&SIG__garden_tree, vec![], self::_garden_tree));
    rt::gset(n::G__a_garden_tree, rt::def(&SIG__a_garden_tree, vec![], self::_a_garden_tree));
    rt::gset(n::G__a_summer_pond_line, rt::def(&SIG__a_summer_pond_line, vec![], self::_a_summer_pond_line));
    rt::gset(n::G__the_person_is_sad_too, rt::def(&SIG__the_person_is_sad_too, vec![], self::_the_person_is_sad_too));
    rt::gset(n::G__plant_entries, rt::def(&SIG__plant_entries, vec![], self::_plant_entries));
    rt::gset(n::G_PLANT_ASK_EXTRA, rt::k(K + 331).clone());
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G_SOW_ENTRIES, rt::add(&rt::g_checked(n::G_SOW_ENTRIES, "SOW_ENTRIES")?, &V::list({ let mut l284: Vec<V> = Vec::new();
    for x285 in rt::iter(&rt::g_checked(n::G_PLANTING, "PLANTING")?)? {
    let u286 = rt::unpack(&x285, 2)?;
    let v_words = u286[0].clone();
    let v_reply = u286[1].clone();
    l284.push(crate::knowledge::lookup::entry(&[rt::add(rt::k(K + 289 /* sow- */), &rt::index(&v_words, &V::Int(0))?)?, V::tuple(vec![v_words.clone(), rt::add(&rt::g_checked(n::G_SOW_ASK, "SOW_ASK")?, &rt::method(&rt::g_checked(n::G_PLANT_ASK_EXTRA, "PLANT_ASK_EXTRA")?, "get", &[rt::add(rt::k(K + 289 /* sow- */), &rt::index(&v_words, &V::Int(0))?)?, rt::k(K + 38).clone()], &[])?)?]), self::_planting_reply(&[rt::index(&v_words, &V::Int(0))?, v_reply.clone()])?, rt::method(&rt::g_checked(n::G_PLANT_AVOID, "PLANT_AVOID")?, "get", &[rt::add(rt::k(K + 289 /* sow- */), &rt::index(&v_words, &V::Int(0))?)?, rt::g_checked(n::G_PLANT_NOT, "PLANT_NOT")?], &[])?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    }
l284 }))?);
    let _ = rt::method(&rt::g_checked(n::G_SOW_ENTRIES, "SOW_ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 332 /* sow-fruit-prune */).clone(), V::tuple(vec![rt::k(K + 333).clone(), rt::g_checked(n::G_SOW_ASK, "SOW_ASK")?]), rt::g(n::G__prune_reply), rt::g_checked(n::G_PRUNE_NOT, "PRUNE_NOT")?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_SOW_ENTRIES, "SOW_ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 334 /* roses-flower */).clone(), rt::k(K + 335).clone(), rt::k(K + 336).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_BOUGHT_BUSH, rt::k(K + 337).clone());
    let _ = rt::method(&rt::g_checked(n::G_SOW_ENTRIES, "SOW_ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 338 /* bought-fruit-bush */).clone(), V::tuple(vec![rt::g_checked(n::G_BOUGHT_BUSH, "BOUGHT_BUSH")?, rt::k(K + 339).clone()]), rt::k(K + 340).clone(), rt::k(K + 341).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_GROW_ASK, rt::k(K + 342).clone());
    rt::gset(n::G_GROW_NOT, rt::add(&rt::g_checked(n::G_PLANT_NOT, "PLANT_NOT")?, rt::k(K + 343))?);
    rt::gset(n::G_OTHER_CROPS, rt::k(K + 344).clone());
    rt::gset(n::G_THE_DRY_WHY, rt::k(K + 345).clone());
    rt::gset(n::G_THE_DRY_HOW_OFTEN, rt::k(K + 346).clone());
    rt::gset(n::G__DRY_IS_A_VERB, rt::pattern(rt::k(K + 347), &V::Int(0))?);
    rt::gset(n::G__a_bed_that_dries_out, rt::def(&SIG__a_bed_that_dries_out, vec![], self::_a_bed_that_dries_out));
    rt::gset(n::G_GROW_SKIP, rt::k(K + 348).clone());
    rt::gset(n::G_GROW_ENTRIES, V::list({ let mut l287: Vec<V> = Vec::new();
    for x288 in rt::iter(&rt::add(&rt::g_checked(n::G_SOWING, "SOWING")?, &rt::g_checked(n::G_PLANTING, "PLANTING")?)?)? {
    let u289 = rt::unpack(&x288, 2)?;
    let v_words = u289[0].clone();
    let v_reply = u289[1].clone();
    if !!rt::contains(&rt::g_checked(n::G_GROW_SKIP, "GROW_SKIP")?, &rt::index(&v_words, &V::Int(0))?)? { continue; }
    l287.push(crate::knowledge::lookup::entry(&[rt::add(rt::k(K + 349 /* grow- */), &rt::index(&v_words, &V::Int(0))?)?, V::tuple(vec![v_words.clone(), rt::g_checked(n::G_GROW_ASK, "GROW_ASK")?]), v_reply.clone(), rt::g_checked(n::G_GROW_NOT, "GROW_NOT")?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    }
l287 }));
    rt::gset(n::G__blight, rt::def(&SIG__blight, vec![], self::_blight));
    rt::gset(n::G_ROT_CROPS, rt::k(K + 350).clone());
    rt::gset(n::G__earlier_words, rt::def(&SIG__earlier_words, vec![V::Undef, V::Int(3)], self::_earlier_words));
    rt::gset(n::G__rot, rt::def(&SIG__rot, vec![], self::_rot));
    rt::gset(n::G_PEST_NOUNS, rt::k(K + 351).clone());
    rt::gset(n::G__pest_named, rt::def(&SIG__pest_named, vec![], self::_pest_named));
    rt::gset(n::G__pest_from_turns, rt::def(&SIG__pest_from_turns, vec![V::Undef, V::Int(3)], self::_pest_from_turns));
    rt::gset(n::G__pests, rt::def(&SIG__pests, vec![], self::_pests));
    rt::gset(n::G__mildew, rt::def(&SIG__mildew, vec![], self::_mildew));
    rt::gset(n::G_ROOT_NAMES, rt::k(K + 352).clone());
    rt::gset(n::G_ROOT_ASKS, rt::k(K + 353).clone());
    rt::gset(n::G__root_split, rt::def(&SIG__root_split, vec![], self::_root_split));
    rt::gset(n::G__crop_setting_reply, rt::def(&SIG__crop_setting_reply, vec![], self::_crop_setting_reply));
    rt::gset(n::G_SHADE_LEAVES, rt::k(K + 354).clone());
    rt::gset(n::G_SHADE_SUN_CROPS, rt::k(K + 355).clone());
    rt::gset(n::G__shade_crop_reply, rt::def(&SIG__shade_crop_reply, vec![], self::_shade_crop_reply));
    rt::gset(n::G_SOFT_HERBS, rt::k(K + 356).clone());
    rt::gset(n::G__HERB_PINCH, rt::k(K + 357).clone());
    rt::gset(n::G__HERB_WOODY, rt::k(K + 358).clone());
    rt::gset(n::G__HERB_SPREAD, rt::k(K + 359).clone());
    rt::gset(n::G__HERB_LOOK, rt::k(K + 360).clone());
    rt::gset(n::G__SEEDLING_LEGGY, rt::k(K + 361).clone());
    rt::gset(n::G__CACTUS_SOFT, rt::k(K + 362).clone());
    rt::gset(n::G__HERB_WINTER, rt::k(K + 363).clone());
    rt::gset(n::G__HERB_WINTER_WORDS, rt::k(K + 364).clone());
    rt::gset(n::G__HERB_WHEN_WOODY, rt::k(K + 365).clone());
    rt::gset(n::G__HERB_WHEN_SOFT, rt::k(K + 366).clone());
    rt::gset(n::G__HERB_WOODY_NAMES, rt::k(K + 367).clone());
    rt::gset(n::G__herbs, rt::def(&SIG__herbs, vec![], self::_herbs));
    rt::gset(n::G__seedlings, rt::def(&SIG__seedlings, vec![], self::_seedlings));
    rt::gset(n::G__cactus_soft, rt::def(&SIG__cactus_soft, vec![], self::_cactus_soft));
    rt::gset(n::G__hydrangea, rt::def(&SIG__hydrangea, vec![], self::_hydrangea));
    rt::gset(n::G__AVOID_THE_STING, rt::k(K + 368).clone());
    rt::gset(n::G_STUNG, rt::k(K + 369).clone());
    rt::gset(n::G__WASP_AVOID, rt::k(K + 370).clone());
    rt::gset(n::G__WASP_STUNG, rt::k(K + 371).clone());
    rt::gset(n::G__AVOIDING_A_STING, rt::pattern(rt::k(K + 372), &V::Int(0))?);
    rt::gset(n::G__wasp_near, rt::def(&SIG__wasp_near, vec![], self::_wasp_near));
    rt::gset(n::G__A_ROOM_OR_WALL, rt::k(K + 373).clone());
    rt::gset(n::G__SOMETHING_TO_GROW_IN, rt::k(K + 374).clone());
    rt::gset(n::G__says_one_of, rt::def(&SIG__says_one_of, vec![], self::_says_one_of));
    rt::gset(n::G__has_something_to_grow_in, rt::def(&SIG__has_something_to_grow_in, vec![], self::_has_something_to_grow_in));
    rt::gset(n::G_COMPOST_MEANS, rt::k(K + 375).clone());
    rt::gset(n::G_COMPOST_JOB, rt::k(K + 376).clone());
    rt::gset(n::G_COMPOST_WHAT_IS, rt::k(K + 377).clone());
    rt::gset(n::G_COMPOST_AILING, rt::k(K + 378).clone());
    rt::gset(n::G_COMPOST_SMELLY, rt::k(K + 379).clone());
    rt::gset(n::G_COMPOST_FROZEN, rt::k(K + 380).clone());
    rt::gset(n::G_COMPOST_IN_THE_COLD, rt::k(K + 381).clone());
    rt::gset(n::G_COMPOST_TOO_WET, rt::k(K + 382).clone());
    rt::gset(n::G_COMPOST_STALLED, rt::k(K + 383).clone());
    rt::gset(n::G_NO_COOKED_FOOD, rt::k(K + 384 /* No cooked food or meat, which attracts rats */).clone());
    rt::gset(n::G__NAMED_A_MATERIAL, rt::pattern(rt::k(K + 385), &V::Int(2))?);
    rt::gset(n::G__the_no_cooked_food, rt::def(&SIG__the_no_cooked_food, vec![], self::_the_no_cooked_food));
    rt::gset(n::G_compost_reply, rt::def(&SIG_compost_reply, vec![], self::compost_reply));
    rt::gset(n::G__THE_GARDEN_IN_THE_COLD, rt::k(K + 386).clone());
    rt::gset(n::G__the_cold_is_the_garden_s, rt::def(&SIG__the_cold_is_the_garden_s, vec![], self::_the_cold_is_the_garden_s));
    rt::gset(n::G__BARE_STEMS, rt::k(K + 387).clone());
    rt::gset(n::G__BARE_LOSS, rt::k(K + 388).clone());
    rt::gset(n::G__A_PART_OF_THE_PLANT, rt::k(K + 389).clone());
    rt::gset(n::G__the_stems_are_what_is_bare, rt::def(&SIG__the_stems_are_what_is_bare, vec![], self::_the_stems_are_what_is_bare));
    rt::gset(n::G__DIG_OVER_METHOD, rt::k(K + 390).clone());
    rt::gset(n::G__DIG_OVER_WHEN, rt::k(K + 391).clone());
    rt::gset(n::G__DIG_OVER_TARGETS, rt::k(K + 392).clone());
    rt::gset(n::G__A_COLD_THAT_IS_AN_ILLNESS, rt::pattern(rt::k(K + 393), &V::Int(0))?);
    rt::gset(n::G__the_cold_is_not_an_illness, rt::def(&SIG__the_cold_is_not_an_illness, vec![], self::_the_cold_is_not_an_illness));
    rt::gset(n::G__dig_over_bed, rt::def(&SIG__dig_over_bed, vec![], self::_dig_over_bed));
    rt::gset(n::G__FROST_COVER, crate::knowledge::lookup::entry(&[rt::k(K + 394 /* frost-cover */).clone(), rt::k(K + 395).clone(), rt::k(K + 396).clone(), rt::k(K + 397).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_cold_is_not_an_illness), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    Ok(())
}

fn init_3() -> R<()> {
    rt::gset(n::G_ENTRIES, rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_SOW_ENTRIES, "SOW_ENTRIES")?, &rt::g_checked(n::G_GROW_ENTRIES, "GROW_ENTRIES")?)?, &self::_plant_entries(&[])?)?, &V::list({ let mut i290: Vec<V> = Vec::new();
i290.push(rt::g_checked(n::G__FROST_COVER, "_FROST_COVER")?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 398 /* outdoor-flowers-dropping */).clone(), rt::k(K + 399).clone(), rt::k(K + 400).clone(), rt::k(K + 401).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 402 /* herb-pruning */).clone(), rt::k(K + 403).clone(), rt::g(n::G__herbs), rt::k(K + 404).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 405 /* mint-spreading */).clone(), rt::k(K + 406).clone(), rt::g_checked(n::G__HERB_SPREAD, "_HERB_SPREAD")?, rt::k(K + 407).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 408 /* seedlings-leggy */).clone(), rt::k(K + 409).clone(), rt::g(n::G__seedlings), rt::k(K + 410).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 411 /* cactus-soft */).clone(), rt::k(K + 412).clone(), rt::g(n::G__cactus_soft), rt::k(K + 413).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 414 /* basil-yellow-leaves */).clone(), rt::k(K + 415).clone(), rt::k(K + 416).clone(), rt::k(K + 417).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 418 /* houseplant-yellow-leaves */).clone(), rt::k(K + 419).clone(), rt::k(K + 420).clone(), rt::k(K + 421).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 422 /* houseplant-light */).clone(), rt::k(K + 423).clone(), rt::k(K + 424).clone(), rt::k(K + 425).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 426 /* houseplant-brown-tips */).clone(), rt::k(K + 427).clone(), rt::k(K + 428).clone(), rt::k(K + 429).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 430 /* balcony-vegetables */).clone(), rt::k(K + 431).clone(), rt::k(K + 432).clone(), rt::k(K + 433).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 434 /* crop-weeks-named */).clone(), rt::k(K + 435).clone(), rt::g(n::G__crop_weeks_reply), rt::add(&rt::add(rt::k(K + 436), &rt::g_checked(n::G_A_PAN_LINE, "A_PAN_LINE")?)?, rt::k(K + 437))?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 438 /* crop-weeks */).clone(), rt::k(K + 439).clone(), rt::k(K + 440).clone(), rt::k(K + 441).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 442 /* tulip-bulbs */).clone(), rt::k(K + 443).clone(), rt::k(K + 444).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 445 /* allotment-overgrown */).clone(), rt::k(K + 446).clone(), rt::k(K + 447).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 448 /* houseplants-watering */).clone(), rt::k(K + 449).clone(), rt::k(K + 450).clone(), rt::k(K + 451).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_care_is_for_a_person), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 452 /* watering-plants */).clone(), rt::k(K + 453).clone(), rt::k(K + 454).clone(), rt::k(K + 455).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 456 /* watering-garden */).clone(), rt::k(K + 457).clone(), rt::g(n::G__a_bed_that_dries_out), rt::k(K + 458).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 459 /* repot-a-plant */).clone(), rt::k(K + 460).clone(), rt::k(K + 461).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 462 /* take-cuttings */).clone(), rt::k(K + 463).clone(), rt::g(n::G__cutting_reply), rt::k(K + 464).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 465 /* divide-perennials */).clone(), rt::k(K + 466).clone(), rt::k(K + 467).clone(), rt::k(K + 468).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 469 /* houseplant-compost */).clone(), rt::k(K + 470).clone(), rt::k(K + 471).clone(), rt::k(K + 472).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 473 /* tomato-feed */).clone(), rt::k(K + 474).clone(), rt::k(K + 475).clone(), rt::k(K + 476).clone(), V::Int(0), rt::k(K + 149).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 477 /* grow-in-a-pot */).clone(), V::tuple(vec![rt::add(&rt::g_checked(n::G_OTHER_CROPS, "OTHER_CROPS")?, rt::k(K + 149))?, rt::k(K + 478).clone()]), rt::k(K + 479).clone(), rt::add(rt::k(K + 480), &rt::g_checked(n::G_DISH_ASK, "DISH_ASK")?)?, V::Int(1), rt::k(K + 481).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 482 /* grow-tomatoes */).clone(), rt::k(K + 483).clone(), rt::k(K + 484).clone(), V::tuple({ let mut i291: Vec<V> = Vec::new();
i291.push(rt::k(K + 485 /* pot plant */).clone());
i291.push(rt::k(K + 486 /* pot plants */).clone());
i291.push(rt::k(K + 487 /* houseplant */).clone());
i291.push(rt::k(K + 488 /* houseplants */).clone());
i291.push(rt::k(K + 489 /* indoor */).clone());
i291.push(rt::k(K + 490 /* monstera */).clone());
i291.push(rt::k(K + 491 /* orchid */).clone());
i291.push(rt::k(K + 492 /* fern */).clone());
i291.push(rt::k(K + 493 /* cactus */).clone());
i291.push(rt::k(K + 494 /* succulent */).clone());
i291.push(rt::k(K + 495 /* peace lily */).clone());
i291.push(rt::g_checked(n::G_OTHER_CROPS, "OTHER_CROPS")?);
i291.push(rt::k(K + 496 /* herb */).clone());
i291.push(rt::k(K + 497 /* herbs */).clone());
i291.push(rt::k(K + 281 /* basil */).clone());
i291.push(rt::k(K + 283 /* rosemary */).clone());
i291.push(rt::k(K + 498 /* thyme */).clone());
i291.push(rt::k(K + 181 /* mint */).clone());
i291.push(rt::k(K + 282 /* parsley */).clone());
i291.push(rt::k(K + 499 /* chives */).clone());
i291.push(rt::k(K + 500 /* coriander */).clone());
i291.push(rt::k(K + 501 /* cilantro */).clone());
i291.push(rt::k(K + 502 /* oregano */).clone());
i291.push(rt::k(K + 503 /* dill */).clone());
i291.push(rt::k(K + 504 /* sage */).clone());
i291.push(rt::k(K + 505 /* tarragon */).clone());
i291.push(rt::k(K + 506 /* not growing */).clone());
i291.push(rt::k(K + 507 /* isnt growing */).clone());
i291.push(rt::k(K + 508 /* isn't growing */).clone());
i291.push(rt::k(K + 509 /* stopped growing */).clone());
i291.push(rt::k(K + 510 /* no growth */).clone());
i291.push(rt::k(K + 511 /* wont grow */).clone());
i291.push(rt::k(K + 512 /* won't grow */).clone());
i291.push(rt::k(K + 513 /* not grown */).clone());
i291.push(rt::k(K + 514 /* stunted */).clone());
i291.push(rt::k(K + 515 /* wilting */).clone());
i291.push(rt::k(K + 516 /* wilted */).clone());
i291.push(rt::k(K + 517 /* wilt */).clone());
i291.push(rt::k(K + 518 /* drooping */).clone());
i291.push(rt::k(K + 519 /* droopy */).clone());
i291.push(rt::k(K + 520 /* limp */).clone());
i291.push(rt::k(K + 521 /* flopping */).clone());
i291.push(rt::k(K + 522 /* blight */).clone());
i291.push(rt::k(K + 523 /* blighted */).clone());
i291.push(rt::k(K + 524 /* mildew */).clone());
i291.push(rt::k(K + 525 /* mould */).clone());
i291.push(rt::k(K + 526 /* mold */).clone());
i291.push(rt::k(K + 527 /* rot */).clone());
i291.push(rt::k(K + 528 /* rotting */).clone());
i291.push(rt::k(K + 529 /* disease */).clone());
i291.push(rt::k(K + 530 /* diseased */).clone());
i291.push(rt::k(K + 531 /* infected */).clone());
i291.push(rt::k(K + 532 /* aphids */).clone());
i291.push(rt::k(K + 533 /* blackfly */).clone());
i291.push(rt::k(K + 124 /* whitefly */).clone());
i291.push(rt::k(K + 77 /* spots */).clone());
i291.push(rt::k(K + 534 /* spotting */).clone()); i291 }), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 535 /* lawn-care */).clone(), V::tuple(vec![rt::k(K + 536).clone(), rt::add(&rt::g_checked(n::G_GONE_WILD, "GONE_WILD")?, rt::k(K + 537))?]), rt::g(n::G__lawn), rt::k(K + 538).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 539 /* new-lawn-watering */).clone(), rt::k(K + 540).clone(), rt::k(K + 541).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 542 /* tomato-watering */).clone(), rt::k(K + 543).clone(), rt::k(K + 544).clone(), rt::k(K + 545).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 546 /* lawn-watering */).clone(), rt::k(K + 547).clone(), rt::k(K + 548).clone(), rt::k(K + 549).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 550 /* lawn-moss */).clone(), rt::k(K + 551).clone(), rt::k(K + 552).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 553 /* moles */).clone(), rt::k(K + 554).clone(), rt::k(K + 555).clone(), rt::k(K + 556).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 557 /* weeds */).clone(), rt::k(K + 558).clone(), rt::k(K + 559).clone(), rt::k(K + 560).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 561 /* dig-a-hole */).clone(), rt::k(K + 562).clone(), rt::k(K + 563).clone(), rt::k(K + 564).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 565 /* dig-over-bed */).clone(), rt::k(K + 566).clone(), rt::g(n::G__dig_over_bed), rt::k(K + 567).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 568 /* dig-out-shrub */).clone(), rt::k(K + 569).clone(), rt::k(K + 570).clone(), rt::k(K + 571).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 572 /* dig-a-pond */).clone(), rt::k(K + 573).clone(), rt::k(K + 574).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 575 /* prune-roses */).clone(), V::tuple(vec![rt::k(K + 576).clone(), rt::add(&rt::g_checked(n::G_GONE_WILD, "GONE_WILD")?, rt::k(K + 577))?]), rt::k(K + 578).clone(), rt::k(K + 579).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 580 /* foxes */).clone(), rt::k(K + 581).clone(), rt::k(K + 582).clone(), rt::k(K + 583).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 584 /* garden-privacy */).clone(), rt::k(K + 585).clone(), rt::k(K + 586).clone(), rt::k(K + 587).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 588 /* patio-sun */).clone(), rt::k(K + 589).clone(), rt::k(K + 590).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 591 /* lay-turf */).clone(), rt::k(K + 592).clone(), rt::k(K + 593).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 594 /* garden-start */).clone(), V::tuple(vec![rt::k(K + 595).clone(), rt::add(&rt::g_checked(n::G_GONE_WILD, "GONE_WILD")?, rt::k(K + 596))?]), rt::k(K + 597).clone(), rt::k(K + 598).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 599 /* gardening-start */).clone(), rt::k(K + 600).clone(), rt::k(K + 601).clone(), rt::k(K + 602).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 603 /* size-of-a-plot */).clone(), rt::k(K + 604).clone(), rt::k(K + 605).clone(), rt::k(K + 606).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 607 /* easy-flowers */).clone(), rt::k(K + 608).clone(), rt::k(K + 609).clone(), rt::k(K + 610).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__has_something_to_grow_in), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 611 /* slug-control */).clone(), rt::k(K + 612).clone(), rt::k(K + 613).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 614 /* pests-aphids */).clone(), rt::k(K + 615).clone(), rt::k(K + 616).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 617 /* pests-caterpillars */).clone(), rt::k(K + 618).clone(), rt::k(K + 619).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 620 /* tap-water-cloudy */).clone(), rt::k(K + 621).clone(), rt::k(K + 622).clone(), rt::k(K + 623).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 624 /* tap-water-safe */).clone(), rt::k(K + 625).clone(), rt::k(K + 626).clone(), rt::k(K + 627).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 628 /* compost */).clone(), rt::k(K + 629).clone(), rt::g(n::G_compost_reply), rt::k(K + 630).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), V::tuple(vec![rt::k(K + 631 /* yesno */).clone(), rt::g(n::G__the_no_cooked_food)]), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 632 /* ants-in-the-kitchen */).clone(), rt::k(K + 633).clone(), rt::k(K + 634).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(true), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 635 /* hydrangea-brown */).clone(), rt::k(K + 636).clone(), rt::k(K + 637).clone(), rt::k(K + 638).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 639 /* tomato-blight */).clone(), rt::k(K + 640).clone(), rt::g(n::G__blight), rt::k(K + 641).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 642 /* plant-mildew */).clone(), rt::k(K + 643).clone(), rt::g(n::G__mildew), rt::k(K + 644).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 645 /* plant-rot */).clone(), rt::k(K + 646).clone(), rt::g(n::G__rot), rt::k(K + 647).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok(V::Bool(!rt::truthy(&self::_a_kitchen_thing(&[v_understood.clone()])?)))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 648 /* plant-pests */).clone(), rt::k(K + 649).clone(), rt::g(n::G__pests), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 650 /* plant-leaves-yellow */).clone(), rt::k(K + 651).clone(), rt::k(K + 652).clone(), rt::k(K + 653).clone(), V::Int(0), rt::k(K + 654).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_person_is_sad_too), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 655 /* prune-lavender */).clone(), rt::k(K + 656).clone(), rt::k(K + 657).clone(), rt::k(K + 658).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 659 /* potatoes-in-a-bag */).clone(), rt::k(K + 660).clone(), rt::k(K + 661).clone(), V::tuple({ let mut i292: Vec<V> = Vec::new();
i292.push(rt::k(K + 662 /* sweet potato */).clone());
i292.push(rt::k(K + 663 /* sweet potatoes */).clone());
i292.push(rt::k(K + 664 /* couch */).clone());
i292.push(rt::k(K + 665 /* crisps */).clone());
i292.push(rt::k(K + 666 /* chips */).clone());
i292.push(rt::k(K + 667 /* mash */).clone());
i292.push(rt::k(K + 668 /* recipe */).clone());
i292.push(rt::k(K + 669 /* cook */).clone());
i292.push(rt::k(K + 670 /* cooking */).clone());
i292.push(rt::k(K + 671 /* roast */).clone());
i292.push(rt::k(K + 672 /* bake */).clone());
i292.push(rt::k(K + 673 /* salad */).clone());
i292.push(rt::k(K + 674 /* eat */).clone());
i292.push(rt::k(K + 675 /* eat them */).clone());
i292.push(rt::k(K + 676 /* green bin */).clone());
i292.extend(rt::collect(&rt::g_checked(n::G_DISH_ASK, "DISH_ASK")?)?);
i292.push(rt::k(K + 677 /* peel */).clone());
i292.push(rt::k(K + 678 /* store */).clone());
i292.push(rt::k(K + 679 /* keeping */).clone());
i292.push(rt::k(K + 680 /* chitting */).clone());
i292.push(rt::k(K + 522 /* blight */).clone());
i292.push(rt::k(K + 529 /* disease */).clone());
i292.push(rt::k(K + 681 /* pest */).clone());
i292.push(rt::k(K + 682 /* harvest */).clone());
i292.push(rt::k(K + 683 /* harvesting */).clone());
i292.push(rt::k(K + 684 /* lift */).clone());
i292.push(rt::k(K + 685 /* lifting */).clone());
i292.push(rt::k(K + 686 /* dig up */).clone());
i292.push(rt::k(K + 687 /* digging up */).clone());
i292.push(rt::k(K + 688 /* ready */).clone());
i292.push(rt::k(K + 689 /* when are they ready */).clone()); i292 }), V::Int(2), rt::k(K + 690).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 691 /* deadhead-flowers */).clone(), rt::k(K + 692).clone(), rt::k(K + 693).clone(), rt::k(K + 694).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 695 /* wasp-nest */).clone(), rt::k(K + 696).clone(), rt::k(K + 697).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(true), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 698 /* wasp-near-you */).clone(), rt::k(K + 699).clone(), rt::g(n::G__wasp_near), rt::k(K + 700).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 701 /* plant-garlic */).clone(), rt::k(K + 702).clone(), rt::k(K + 703).clone(), rt::k(K + 704).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 705 /* cut-flowers */).clone(), rt::k(K + 706).clone(), rt::k(K + 707).clone(), rt::k(K + 708).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 709 /* cut-flowers-vase-life */).clone(), rt::k(K + 710).clone(), rt::k(K + 711).clone(), rt::k(K + 712).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 713 /* flowers-cost */).clone(), rt::k(K + 714).clone(), rt::k(K + 715).clone(), rt::k(K + 716).clone(), V::Int(2), rt::k(K + 717).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 718 /* plant-brown-tips */).clone(), rt::k(K + 719).clone(), rt::k(K + 720).clone(), rt::k(K + 721).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 722 /* cactus-care */).clone(), rt::k(K + 723).clone(), rt::k(K + 724).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 725 /* nettle-sting */).clone(), rt::k(K + 726).clone(), rt::k(K + 727).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 728 /* dock-leaf */).clone(), rt::k(K + 729).clone(), rt::k(K + 730).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 731 /* tomato-end-rot */).clone(), rt::k(K + 732).clone(), rt::k(K + 733).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok(V::Bool(!rt::truthy(&self::_a_leaf_problem_not_the_fruit(&[v_understood.clone()])?)))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 734 /* tomato-ripening */).clone(), rt::k(K + 735).clone(), rt::k(K + 736).clone(), rt::k(K + 737).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 738 /* soft-fruit-rot */).clone(), rt::k(K + 739).clone(), rt::k(K + 740).clone(), rt::k(K + 741).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 742 /* courgette-end-rot */).clone(), rt::k(K + 743).clone(), rt::k(K + 744).clone(), rt::k(K + 745).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 746 /* tomato-yellow */).clone(), rt::k(K + 747).clone(), rt::k(K + 748).clone(), rt::k(K + 749).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 750 /* pot-herb-yellow */).clone(), rt::k(K + 751).clone(), rt::k(K + 752).clone(), rt::k(K + 753).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 754 /* windowsill-herbs */).clone(), rt::k(K + 755).clone(), rt::k(K + 756).clone(), rt::k(K + 757).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 758 /* prune-shrub */).clone(), V::tuple(vec![rt::k(K + 759).clone(), rt::add(&rt::g_checked(n::G_GONE_WILD, "GONE_WILD")?, rt::k(K + 760))?]), rt::g(n::G__prune_shrub), rt::k(K + 761).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 762 /* prune-a-hedge */).clone(), V::tuple(vec![rt::k(K + 763).clone(), rt::add(&rt::g_checked(n::G_GONE_WILD, "GONE_WILD")?, rt::k(K + 764))?]), rt::k(K + 765).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 766 /* plants-for-shade */).clone(), rt::k(K + 767).clone(), rt::k(K + 768).clone(), rt::k(K + 769).clone(), V::Int(4), rt::k(K + 770).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 771 /* lawn-in-shade */).clone(), rt::k(K + 772).clone(), rt::k(K + 773).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 774 /* veg-in-shade */).clone(), rt::k(K + 775).clone(), rt::g(n::G__shade_crop_reply), rt::k(K + 776).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 777 /* sowing-seeds */).clone(), rt::k(K + 778).clone(), rt::k(K + 779).clone(), rt::k(K + 780).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 781 /* veg-watering */).clone(), rt::k(K + 782).clone(), rt::k(K + 783).clone(), rt::k(K + 784).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 785 /* plants-for-sun */).clone(), rt::k(K + 786).clone(), rt::k(K + 787).clone(), rt::k(K + 788).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 789 /* cats-in-the-garden */).clone(), rt::k(K + 790).clone(), rt::k(K + 791).clone(), rt::k(K + 792).clone(), V::Int(0), rt::k(K + 793).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 794 /* tomato-split */).clone(), rt::k(K + 795).clone(), rt::k(K + 796).clone(), rt::k(K + 797).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 798 /* root-split */).clone(), rt::k(K + 799).clone(), rt::g(n::G__root_split), rt::k(K + 800).clone(), V::Int(2), rt::k(K + 801).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 802 /* gone-to-seed */).clone(), rt::k(K + 803).clone(), rt::k(K + 804).clone(), rt::k(K + 805).clone(), V::Int(1), rt::k(K + 806).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 807 /* fruit-drop */).clone(), rt::k(K + 808).clone(), rt::k(K + 809).clone(), rt::k(K + 810).clone(), V::Int(2), rt::k(K + 811).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 812 /* what-is-compost */).clone(), rt::k(K + 813).clone(), rt::k(K + 814).clone(), rt::k(K + 815).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 816 /* easy-houseplants */).clone(), rt::k(K + 817).clone(), rt::k(K + 818).clone(), rt::k(K + 819).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 820 /* plant-dying */).clone(), rt::k(K + 821).clone(), rt::k(K + 822).clone(), rt::k(K + 823).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 824 /* leaf-drop */).clone(), rt::k(K + 825).clone(), rt::k(K + 826).clone(), rt::k(K + 827).clone(), V::Int(0), rt::g_checked(n::G_INDOORS, "INDOORS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 828 /* fungus-gnats */).clone(), rt::k(K + 829).clone(), rt::k(K + 830).clone(), rt::k(K + 831).clone(), V::Int(0), rt::g_checked(n::G_INDOORS, "INDOORS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 832 /* soil-mould */).clone(), rt::k(K + 833).clone(), rt::k(K + 834).clone(), rt::k(K + 835).clone(), V::Int(0), rt::g_checked(n::G_INDOORS, "INDOORS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 836 /* spider-mites */).clone(), rt::k(K + 837).clone(), rt::k(K + 838).clone(), rt::k(K + 839).clone(), V::Int(0), rt::g_checked(n::G_INDOORS, "INDOORS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 840 /* leggy-growth */).clone(), rt::k(K + 841).clone(), rt::k(K + 842).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::g_checked(n::G_INDOORS, "INDOORS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 843 /* orchid-water */).clone(), rt::k(K + 844).clone(), rt::k(K + 845).clone(), rt::k(K + 846).clone(), V::Int(2), rt::k(K + 847).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 848 /* plant-bonsai */).clone(), rt::k(K + 849).clone(), rt::k(K + 850).clone(), rt::k(K + 851).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 852 /* orchid-reflower */).clone(), rt::k(K + 853).clone(), rt::k(K + 854).clone(), rt::k(K + 855).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 856 /* plant-pot-dropped */).clone(), rt::k(K + 857).clone(), rt::k(K + 858).clone(), rt::k(K + 859).clone(), V::Int(2), rt::k(K + 860).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 861 /* plant-dropping-its-flowers */).clone(), rt::k(K + 862).clone(), rt::k(K + 863).clone(), rt::k(K + 864).clone(), V::Int(2), rt::k(K + 865).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 866 /* houseplant-bare-at-the-bottom */).clone(), rt::k(K + 867).clone(), rt::k(K + 868).clone(), rt::k(K + 869).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_stems_are_what_is_bare), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 870 /* houseplant-feed */).clone(), rt::k(K + 871).clone(), rt::k(K + 872).clone(), rt::k(K + 873).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 874 /* misting */).clone(), rt::k(K + 875).clone(), rt::k(K + 876).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::g_checked(n::G_INDOORS, "INDOORS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 877 /* leaf-spots */).clone(), rt::k(K + 878).clone(), rt::k(K + 879).clone(), rt::k(K + 880).clone(), V::Int(1), rt::g_checked(n::G_INDOORS, "INDOORS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 881 /* not-flowering */).clone(), rt::k(K + 882).clone(), rt::k(K + 883).clone(), rt::k(K + 884).clone(), V::Int(0), rt::g_checked(n::G_INDOORS, "INDOORS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 885 /* sour-compost */).clone(), rt::k(K + 886).clone(), rt::k(K + 887).clone(), rt::k(K + 888).clone(), V::Int(0), rt::g_checked(n::G_INDOORS, "INDOORS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 889 /* small-garden */).clone(), rt::k(K + 890).clone(), rt::k(K + 891).clone(), rt::k(K + 892).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 893 /* hanging-basket */).clone(), rt::k(K + 894).clone(), rt::k(K + 895).clone(), rt::k(K + 896).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 897 /* hanging-basket-winter */).clone(), rt::k(K + 898).clone(), rt::k(K + 899).clone(), rt::k(K + 900).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 901 /* raised-bed */).clone(), rt::k(K + 902).clone(), rt::g(n::G__a_raised_bed), rt::k(K + 903).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 904 /* crop-not-fruiting */).clone(), rt::k(K + 905).clone(), rt::g(n::G__crop_setting_reply), rt::k(K + 906).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_small_place_ask), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 907 /* watering-holiday */).clone(), rt::k(K + 908).clone(), rt::k(K + 909).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 910 /* sow-seed */).clone(), rt::k(K + 911).clone(), rt::k(K + 912).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 913 /* rose-black-spot */).clone(), rt::k(K + 914).clone(), rt::k(K + 915).clone(), rt::k(K + 916).clone(), V::Int(3), rt::k(K + 917).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 918 /* chit-potatoes */).clone(), rt::k(K + 919).clone(), rt::k(K + 920).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 921 /* improve-soil */).clone(), rt::k(K + 922).clone(), rt::k(K + 923).clone(), rt::k(K + 924).clone(), V::Int(0), rt::k(K + 925).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 926 /* courgette-no-fruit */).clone(), rt::k(K + 927).clone(), rt::k(K + 928).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::k(K + 929).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 930 /* prune-fruit-tree */).clone(), V::tuple(vec![rt::k(K + 931).clone(), rt::add(&rt::g_checked(n::G_GONE_WILD, "GONE_WILD")?, rt::k(K + 932))?]), rt::k(K + 933).clone(), rt::k(K + 934).clone(), V::Int(0), rt::k(K + 935).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 936 /* rhubarb-green */).clone(), rt::k(K + 937).clone(), rt::k(K + 938).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 939).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 940 /* fungus-gnats-rid */).clone(), rt::k(K + 941).clone(), rt::k(K + 942).clone(), rt::k(K + 943).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 944 /* move-a-shrub */).clone(), rt::k(K + 945).clone(), rt::k(K + 946).clone(), rt::k(K + 947).clone(), V::Int(1), rt::k(K + 948).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 949 /* lavender-cuttings */).clone(), rt::k(K + 950).clone(), rt::k(K + 951).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 952).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 953 /* seedlings-disappear */).clone(), rt::k(K + 954).clone(), rt::k(K + 955).clone(), rt::k(K + 956).clone(), V::Int(0), rt::k(K + 957).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 958 /* garden-not-flowering */).clone(), rt::k(K + 959).clone(), rt::k(K + 960).clone(), rt::k(K + 961).clone(), V::Int(0), rt::k(K + 962).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 963 /* garden-birds */).clone(), rt::k(K + 964).clone(), rt::k(K + 965).clone(), rt::k(K + 966).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 967 /* hydrangea-care */).clone(), rt::k(K + 968).clone(), rt::g(n::G__hydrangea), rt::k(K + 969).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 970 /* aspidistra-care */).clone(), rt::k(K + 971).clone(), rt::k(K + 972).clone(), rt::k(K + 973).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 974 /* paving-moss */).clone(), rt::k(K + 975).clone(), rt::k(K + 976).clone(), rt::k(K + 977).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 978 /* paving-slab */).clone(), rt::k(K + 979).clone(), rt::k(K + 980).clone(), rt::k(K + 981).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 982 /* roof-moss */).clone(), rt::k(K + 983).clone(), rt::k(K + 984).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 985 /* bamboo-spread */).clone(), rt::k(K + 986).clone(), rt::k(K + 987).clone(), rt::k(K + 988).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 989 /* bay-yellow */).clone(), rt::k(K + 990).clone(), rt::k(K + 991).clone(), rt::k(K + 992).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i290.push(crate::knowledge::lookup::entry(&[rt::k(K + 993 /* pots-drying */).clone(), rt::k(K + 994).clone(), rt::k(K + 995).clone(), rt::k(K + 996).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?); i290 }))?);
    Ok(())
}

fn init_4() -> R<()> {
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 997 /* hedge-gone-brown-at-the-base */).clone(), rt::k(K + 998).clone(), rt::k(K + 999).clone(), rt::k(K + 1000).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1001 /* sunflowers */).clone(), rt::k(K + 1002).clone(), rt::k(K + 1003).clone(), rt::k(K + 1004).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1005 /* tree-looks-dead */).clone(), rt::k(K + 1006).clone(), rt::k(K + 1007).clone(), rt::k(K + 1008).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_ROSE_NOT, rt::k(K + 1009).clone());
    rt::gset(n::G__rose_care, rt::def(&SIG__rose_care, vec![], self::_rose_care));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1010 /* rose-care */).clone(), rt::k(K + 1011).clone(), rt::g(n::G__rose_care), rt::g_checked(n::G_ROSE_NOT, "ROSE_NOT")?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1012 /* frost-protection */).clone(), rt::k(K + 1013).clone(), rt::k(K + 1014).clone(), rt::k(K + 1015).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_cold_is_the_garden_s), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1016 /* pond-in-winter */).clone(), rt::k(K + 1017).clone(), rt::k(K + 1018).clone(), rt::k(K + 1019).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_winter_pond_line), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1020 /* pond-in-summer */).clone(), rt::k(K + 1021).clone(), rt::k(K + 1022).clone(), rt::k(K + 1023).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_summer_pond_line), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__JOBS_IN_WINTER, rt::k(K + 1024).clone());
    rt::gset(n::G_JOBS_IN, { let mut d293 = rt::Dict::default();
rt::dict_put(&mut d293, rt::k(K + 1025 /* spring */).clone(), rt::k(K + 1026).clone())?;
rt::dict_put(&mut d293, rt::k(K + 1027 /* summer */).clone(), rt::k(K + 1028).clone())?;
rt::dict_put(&mut d293, rt::k(K + 46 /* autumn */).clone(), rt::k(K + 1029).clone())?;
rt::dict_put(&mut d293, rt::k(K + 44 /* winter */).clone(), rt::g_checked(n::G__JOBS_IN_WINTER, "_JOBS_IN_WINTER")?)?;
V::dict(d293) });
    rt::gset(n::G__GARDEN_JOBS, rt::k(K + 1030).clone());
    rt::gset(n::G__GARDEN_MONTHS, rt::k(K + 1031).clone());
    rt::gset(n::G__GARDEN_SEASON_WORDS, rt::k(K + 1032).clone());
    rt::gset(n::G__GARDEN_NOW, rt::pattern(rt::k(K + 1033), &V::Int(0))?);
    rt::gset(n::G__GARDEN_THINGS, rt::k(K + 1034).clone());
    rt::gset(n::G__the_season_named, rt::def(&SIG__the_season_named, vec![], self::_the_season_named));
    rt::gset(n::G__a_garden_line, rt::def(&SIG__a_garden_line, vec![], self::_a_garden_line));
    rt::gset(n::G__garden_jobs, rt::def(&SIG__garden_jobs, vec![], self::_garden_jobs));
    rt::gset(n::G__an_ask_about_now, rt::def(&SIG__an_ask_about_now, vec![], self::_an_ask_about_now));
    rt::gset(n::G__not_about_now, rt::def(&SIG__not_about_now, vec![], self::_not_about_now));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1035 /* garden-jobs-in-a-season */).clone(), V::tuple(vec![rt::g_checked(n::G__GARDEN_JOBS, "_GARDEN_JOBS")?, rt::k(K + 1036).clone()]), rt::g(n::G__garden_jobs), rt::k(K + 1037).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1038 /* garden-in-winter */).clone(), rt::k(K + 1039).clone(), rt::index(&rt::g_checked(n::G_JOBS_IN, "JOBS_IN")?, rt::k(K + 44 /* winter */))?, rt::k(K + 1040).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_about_now), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1041 /* christmas-tree */).clone(), rt::k(K + 1042).clone(), rt::k(K + 1043).clone(), rt::k(K + 1044).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_christmas_tree), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1045 /* garden-tree */).clone(), rt::k(K + 1046).clone(), rt::g(n::G__garden_tree), rt::k(K + 1047).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_garden_tree), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1048 /* citrus-in-a-pot */).clone(), rt::k(K + 1049).clone(), rt::k(K + 1050).clone(), rt::k(K + 1051).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1052 /* season-firewood */).clone(), rt::k(K + 1053).clone(), rt::k(K + 1054).clone(), rt::k(K + 1055).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

fn init_5() -> R<()> {
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1056 /* wood-dry-enough */).clone(), rt::k(K + 1057).clone(), rt::k(K + 1058).clone(), rt::k(K + 1059).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1060 /* store-firewood */).clone(), rt::k(K + 1061).clone(), rt::k(K + 1062).clone(), rt::k(K + 1063).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1064 /* wood-for-a-burner */).clone(), rt::k(K + 1065).clone(), rt::k(K + 1066).clone(), rt::k(K + 1067).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1068 /* sweep-the-chimney */).clone(), rt::k(K + 1069).clone(), rt::k(K + 1070).clone(), rt::k(K + 1071).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1072 /* light-the-fire */).clone(), rt::k(K + 1073).clone(), rt::k(K + 1074).clone(), rt::k(K + 1075).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1076 /* sharpen-an-axe */).clone(), rt::k(K + 1077).clone(), rt::k(K + 1078).clone(), rt::k(K + 1079).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__WOOD_WORDS, rt::pattern(rt::k(K + 1080), &V::Int(0))?);
    rt::gset(n::G__SPLITTING, rt::pattern(rt::k(K + 1081), &V::Int(0))?);
    rt::gset(n::G__RING_IS_NOT_WOOD, rt::pattern(rt::k(K + 1082), &V::Int(0))?);
    rt::gset(n::G__OTHER_WOOD, rt::pattern(rt::k(K + 1083), &V::Int(0))?);
    rt::gset(n::G__splitting_a_log, rt::def(&SIG__splitting_a_log, vec![], self::_splitting_a_log));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1084 /* split-a-log */).clone(), rt::k(K + 1085).clone(), rt::k(K + 1086).clone(), rt::add(rt::k(K + 1087), &rt::g_checked(n::G_RING_AS_A_CALL, "RING_AS_A_CALL")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__splitting_a_log), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1088 /* chimney-smokes */).clone(), rt::k(K + 1089).clone(), rt::k(K + 1090).clone(), rt::k(K + 1091).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__GREENHOUSE, rt::k(K + 1092).clone());
    rt::gset(n::G__GREENHOUSE_ASK, rt::k(K + 1093).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1094 /* greenhouse-temperature */).clone(), V::tuple(vec![rt::g_checked(n::G__GREENHOUSE, "_GREENHOUSE")?, rt::g_checked(n::G__GREENHOUSE_ASK, "_GREENHOUSE_ASK")?]), rt::k(K + 1095).clone(), rt::k(K + 1096).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1097 /* ivy-taking-over */).clone(), V::tuple(vec![rt::k(K + 1098).clone(), rt::add(&rt::g_checked(n::G_GONE_WILD, "GONE_WILD")?, rt::k(K + 1099))?]), rt::k(K + 1100).clone(), rt::k(K + 1101).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1102 /* brambles-taking-over */).clone(), V::tuple(vec![rt::k(K + 1103).clone(), rt::add(&rt::g_checked(n::G_GONE_WILD, "GONE_WILD")?, rt::k(K + 1104))?]), rt::k(K + 1105).clone(), rt::k(K + 1106).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__FROST_ALREADY, rt::k(K + 1107).clone());
    rt::gset(n::G__FROST_AFTERMATH, rt::k(K + 1108).clone());
    rt::gset(n::G__FROST_AFTER_THE_FACT, rt::k(K + 1109).clone());
    rt::gset(n::G__the_frost_already_bit_something, rt::def(&SIG__the_frost_already_bit_something, vec![], self::_the_frost_already_bit_something));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1110 /* frost-damage-already */).clone(), V::tuple(vec![rt::g_checked(n::G__FROST_ALREADY, "_FROST_ALREADY")?, rt::g_checked(n::G__FROST_AFTERMATH, "_FROST_AFTERMATH")?]), rt::g_checked(n::G__FROST_AFTER_THE_FACT, "_FROST_AFTER_THE_FACT")?, rt::k(K + 1111).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_frost_already_bit_something), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1112 /* garden-looks-tired */).clone(), rt::k(K + 1113).clone(), rt::k(K + 1114).clone(), rt::k(K + 1115).clone(), V::Int(0), rt::k(K + 1116).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__names_the_garden), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1117 /* plant-for-a-windowless-room */).clone(), rt::k(K + 1118).clone(), rt::k(K + 1119).clone(), rt::k(K + 1120).clone(), V::Int(2), rt::k(K + 1121).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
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
    Ok(())
}
