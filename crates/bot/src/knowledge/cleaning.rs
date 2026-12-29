//! Generated from `bot/knowledge/cleaning.py` by tools/py2rs.py.
//!
//! Cleaning and laundry: the everyday jobs and stains, kept as data.
//!
//! The answers lane owns this domain. It sits next to bot/knowledge/home.py: home is the
//! DIY and the fixtures (the boiler, the blocked sink, the radiator), this is the washing,
//! the stains and the tidying up, which is what people ask about far more often.
//!
//! Entries are keyed by the thing and the problem (the bedsheets, the grease on a shirt,
//! the trainer smell) rather than by wording, so "how do I get grease out of a shirt" and
//! "grease stain on my top" reach the same answer. Advice is the ordinary version a careful
//! neighbour gives: the cheapest thing that works first, what not to do (heat on a protein
//! stain, bleach on wool), and a number where a number helps.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 144;
const K: u32 = 12328;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 11621;
    pub const G_FOOD_NAMED: u32 = 11622;
    pub const G_FOOD_SUBJECT: u32 = 11623;
    pub const G_HOW_OFTEN_WORDS: u32 = 11624;
    pub const G_entry: u32 = 11625;
    pub const G_food_has_gone_off: u32 = 11626;
    pub const G_the_line: u32 = 11627;
    pub const G_the_thing_has_gone: u32 = 11628;
    pub const G_ANSWERS: u32 = 11629;
    pub const G__ROOM_WITH_ITS_OWN_CARD: u32 = 11630;
    pub const G__not_a_room_with_its_own_card: u32 = 11631;
    pub const G__bleach_down_the_drain: u32 = 11632;
    pub const G__DUST_NOUN: u32 = 11633;
    pub const G__DUST_ON_A_THING: u32 = 11634;
    pub const G__DUST_IS_ARRIVING: u32 = 11635;
    pub const G__A_PLACE: u32 = 11636;
    pub const G__dust_is_on_a_thing: u32 = 11637;
    pub const G__BODY_JOINT: u32 = 11638;
    pub const G__A_WEAR_WORD: u32 = 11639;
    pub const G__THE_GARMENT: u32 = 11640;
    pub const G__A_HURTING_JOINT: u32 = 11641;
    pub const G_a_worn_thing_is_a_garment: u32 = 11642;
    pub const G__STEAM_LOOK_AFTER: u32 = 11643;
    pub const G__STEAM_RISKY: u32 = 11644;
    pub const G__STEAM_A_SURFACE: u32 = 11645;
    pub const G__steam_cleaner: u32 = 11646;
    pub const G__uniform_care: u32 = 11647;
    pub const G_FOG_REASON: u32 = 11648;
    pub const G_FOG_FIX: u32 = 11649;
    pub const G__spectacles_fog: u32 = 11650;
    pub const G_CUPBOARD_CLEAN: u32 = 11651;
    pub const G_CUPBOARD_MOTHS: u32 = 11652;
    pub const G_CUPBOARD_PESTS: u32 = 11653;
    pub const G_CUPBOARD_FULL: u32 = 11654;
    pub const G_CUPBOARD_STATE: u32 = 11655;
    pub const G__cupboards: u32 = 11656;
    pub const G__bedding_life: u32 = 11657;
    pub const G_BEDSHEETS_OFTEN: u32 = 11658;
    pub const G_BATH_TOWELS: u32 = 11659;
    pub const G_FIRST_WASH: u32 = 11660;
    pub const G__first_wash: u32 = 11661;
    pub const G__bedsheets: u32 = 11662;
    pub const G__bath_towels: u32 = 11663;
    pub const G__WET_GLASS: u32 = 11664;
    pub const G__WIPE_THE_GLASS: u32 = 11665;
    pub const G__GLASSWARE: u32 = 11666;
    pub const G__A_DRINK: u32 = 11667;
    pub const G__A_VESSEL: u32 = 11668;
    pub const G__A_WINDOW_NAMED: u32 = 11669;
    pub const G__glass_in_the_line_is_a_window: u32 = 11670;
    pub const G__a_dirty_window_not_a_wet_one: u32 = 11671;
    pub const G_GARMENT_WORDS: u32 = 11672;
    pub const G__A_SCREEN: u32 = 11673;
    pub const G__BACK_OF: u32 = 11674;
    pub const G__the_back_of_a_screen: u32 = 11675;
    pub const G_PET_ACCIDENT_REPLY: u32 = 11676;
    pub const G__PET_NAMED: u32 = 11677;
    pub const G__AN_ACCIDENT: u32 = 11678;
    pub const G__A_PLACE_TO_WASH: u32 = 11679;
    pub const G__the_place_a_pet_used: u32 = 11680;
    pub const G__THE_LOAF_WENT_OFF: u32 = 11681;
    pub const G__the_loaf_went_off: u32 = 11682;
    pub const G__BIN_IS_A_VERB: u32 = 11683;
    pub const G__the_food_was_binned: u32 = 11684;
    pub const G__a_colour_can_have_run: u32 = 11685;
    pub const G__A_DRYER: u32 = 11686;
    pub const G__A_WASHING_MACHINE: u32 = 11687;
    pub const G__not_the_dryer_alone: u32 = 11688;
    pub const G__HOW_LONG: u32 = 11689;
    pub const G__KITCHEN_ORDER: u32 = 11690;
    pub const G__STEP_WORDS: u32 = 11691;
    pub const G__STEP_OBJECTOWN: u32 = 11692;
    pub const G__two_steps_in_order: u32 = 11693;
    pub const G_ENTRIES: u32 = 11694;
    pub const G_BBQ_MAIN: u32 = 11695;
    pub const G_BBQ_RUST: u32 = 11696;
    pub const G_BBQ_WINTER: u32 = 11697;
    pub const G__clean_bbq: u32 = 11698;
    pub const G_OUTSIDE: u32 = 11699;
    pub const G_OUTSIDE_STAINDOWN: u32 = 11700;
    pub const G_SOFT_SURFACE: u32 = 11701;
    pub const G_SOFT_STAINS: u32 = 11702;
    pub const G__SOFT_STAIN_WORDS: u32 = 11703;
    pub const G__a_mark_on_a_soft_surface: u32 = 11704;
    pub const G_STAIN_ON: u32 = 11705;
    pub const G_STAIN_GETTING: u32 = 11706;
    pub const G_STAIN_HAS_A_CARD: u32 = 11707;
    pub const G_COMES_OFF: u32 = 11708;
    pub const G_OFF_COMES_OFF: u32 = 11709;
    pub const G__A_MARK_NOUNS: u32 = 11710;
    pub const G__A_MARK_NAMED: u32 = 11711;
    pub const G__A_PRONOUN_BEFORE_OFF: u32 = 11712;
    pub const G__names_a_mark: u32 = 11713;
    pub const G_LANDED_ON: u32 = 11714;
    pub const G_LANDED_ON_THINGS: u32 = 11715;
    pub const G_landed_on_a_thing: u32 = 11716;
    pub const G_not_a_mark_on_a_thing: u32 = 11717;
    pub const G__says_how_it_comes_off: u32 = 11718;
    pub const G_A_STATE_OF_A_SURFACE: u32 = 11719;
    pub const G__stain_nobody_taught_it: u32 = 11720;
    pub const G_CHEMICAL_ON_PERSON: u32 = 11721;
    pub const G_A_PART_OF_A_PERSON: u32 = 11722;
    pub const G_CHEMICAL_LANDED: u32 = 11723;
    pub const G__the_chemical_landed_on_a_person: u32 = 11724;
    pub const G_MARK_ON_THE_PERSON: u32 = 11725;
    pub const G_A_MARK_WORD: u32 = 11726;
    pub const G_NOT_A_SKIN_MARK: u32 = 11727;
    pub const G__a_mark_on_the_person: u32 = 11728;
    pub const G__SEAL_WORTH: u32 = 11729;
    pub const G__SEAL_COST: u32 = 11730;
    pub const G__SEAL_WHEN: u32 = 11731;
    pub const G__SEAL_WHERE: u32 = 11732;
    pub const G__SEAL_THINGS: u32 = 11733;
    pub const G__sealing_grout: u32 = 11734;
    pub const G_HOW_OFTEN: u32 = 11735;
    pub const G__row: u32 = 11736;
    pub const G__id: u32 = 11737;
    pub const G__subject: u32 = 11738;
    pub const G__job: u32 = 11739;
    pub const G__interval: u32 = 11740;
    pub const G__not_this: u32 = 11741;
    pub const G__bias: u32 = 11742;
    pub const G_DUST_METHOD_ASK: u32 = 11743;
    pub const G_NOT_A_CLEANING_ASK: u32 = 11744;
    pub const G_QUESTION_SHAPE: u32 = 11745;
    pub const G__not_a_cleaning_ask: u32 = 11746;
}


/// True unless the reading names a room or a fixture that has its own card.
///
/// `understood` may be None (a caller reading a line with no reading), and a guard that cannot
/// take that takes the whole turn down rather than one row.
pub fn _not_a_room_with_its_own_card(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    let mut v_line = V::Undef;
    let mut v_word = V::Undef;
    if !rt::truthy(&v_understood) {
        return Ok(V::Bool(true));
    }
    v_words = { let o1 = rt::get(&v_understood, rt::k(K + 1 /* words */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 0).clone() } };
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(true));
    }
    v_said = V::set({ let mut t2 = rt::Set::default();
    for x3 in rt::iter(&v_words)? {
    let v_word = x3;
    let y2 = rt::lower(&rt::str(&v_word))?;
    rt::set_put(&mut t2, y2)?;
    }
t2 });
    v_line = rt::add(&rt::add(rt::k(K + 2 /*   */), &rt::join(rt::k(K + 2 /*   */), { let mut l4: Vec<V> = Vec::new();
    for x5 in rt::iter(&v_words)? {
    let v_word = x5;
    l4.push(rt::lower(&rt::str(&v_word))?);
    }
l4 })?)?, rt::k(K + 2 /*   */))?;
    let z6 = rt::add(&rt::lower(&rt::str(&{ let o8 = rt::get(&v_understood, rt::k(K + 5 /* plain */))?; if rt::truthy(&o8) { o8 } else { { let o7 = rt::get(&v_understood, rt::k(K + 4 /* text */))?; if rt::truthy(&o7) { o7 } else { rt::k(K + 3 /*  */).clone() } } } }))?, rt::k(K + 2 /*   */))?;
    rt::iadd(&mut v_line, &z6)?;
    'l10: for x9 in rt::iter(&rt::g(n::G__ROOM_WITH_ITS_OWN_CARD))? {
        v_word = x9;
        if rt::contains(&v_word, rt::k(K + 2 /*   */))? {
            if rt::contains(&v_line, &v_word)? {
                return Ok(V::Bool(false));
            }
        } else {
            if rt::contains(&v_said, &v_word)? {
                return Ok(V::Bool(false));
            }
        }
    }
    return Ok(V::Bool(true));
}
static SIG__not_a_room_with_its_own_card: rt::Sig = rt::Sig { name: "_not_a_room_with_its_own_card", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A capful of thin bleach in a drain is fine; it will not clear a blockage.
///
/// The one thing that matters is what it does not do, because people reach for bleach when the
/// water is standing there and it only takes the smell away.
pub fn _bleach_down_the_drain(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o14 = rt::get(&{ let o16 = v_understood.clone(); if rt::truthy(&o16) { o16 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o14) { o14 } else { { let o11 = rt::get(&{ let o13 = v_understood.clone(); if rt::truthy(&o13) { o13 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* text */))?; if rt::truthy(&o11) { o11 } else { rt::k(K + 3 /*  */).clone() } } } }))?;
    if { let mut r17 = false;
    'g17: for x18 in rt::iter(rt::k(K + 7))? {
    let v_word = x18;
    if rt::contains(&v_text, &v_word)? { r17 = true; break 'g17; }
    }
r17 } {
        return Ok(rt::k(K + 8).clone());
    }
    return Ok(rt::k(K + 9).clone());
}
static SIG__bleach_down_the_drain: rt::Sig = rt::Sig { name: "_bleach_down_the_drain", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// False for dust on a named thing - a lens, a monitor, a dashboard, a keyboard.
///
/// Two readings decide it. Dust that is arriving - settling, coming back, "so fast", "always" -
/// is the room's question wherever the line says it lands, so the house-dust card keeps it. Dust
/// of which the line names a thing rather than a place is that thing's question, and the row
/// stands down. The whole tail after "on my" is read, not its first word, because "dust settling
/// on everything in the front room" names a room two words later.
pub fn _dust_is_on_a_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clean = V::Undef;
    let mut v_match = V::Undef;
    let mut v_tail = V::Undef;
    v_clean = rt::lower(&rt::str(&{ let o19 = rt::get(&{ let o21 = v_understood.clone(); if rt::truthy(&o21) { o21 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o19) { o19 } else { rt::k(K + 3 /*  */).clone() } }))?;
    if !rt::truthy(&rt::method(&rt::g(n::G__DUST_NOUN), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__DUST_IS_ARRIVING), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    'l23: for x22 in rt::iter(&rt::method(&rt::g(n::G__DUST_ON_A_THING), "finditer", &[v_clean.clone()], &[])?)? {
        v_match = x22;
        v_tail = rt::strip(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?;
        if !rt::truthy(&rt::method(&rt::g(n::G__A_PLACE), "search", &[v_tail.clone()], &[])?) {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(true));
}
static SIG__dust_is_on_a_thing: rt::Sig = rt::Sig { name: "_dust_is_on_a_thing", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the line's worn thing is a joint rather than a garment (`mend-hole`).
pub fn a_worn_thing_is_a_garment(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o27 = rt::get(&{ let o29 = v_understood.clone(); if rt::truthy(&o29) { o29 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o27) { o27 } else { { let o24 = rt::get(&{ let o26 = v_understood.clone(); if rt::truthy(&o26) { o26 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* text */))?; if rt::truthy(&o24) { o24 } else { rt::k(K + 3 /*  */).clone() } } } }))?;
    if !rt::truthy(&rt::method(&rt::g(n::G__BODY_JOINT), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__A_WEAR_WORD), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__THE_GARMENT), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_HURTING_JOINT), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG_a_worn_thing_is_a_garment: rt::Sig = rt::Sig { name: "a_worn_thing_is_a_garment", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// What a steam cleaner is good for, or how to look after one.
///
/// "how do i clean a steam cleaner" reached nothing at all on main, and it is a different
/// question from "will a steam cleaner help with the grout": the first is about the machine,
/// the second about the surface. The opening sentence is the answer to the question asked, and
/// the rest is the same because both need the same two facts - what it does well and what it
/// damages.
pub fn _steam_cleaner(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_reading = V::Undef;
    let mut v_text = V::Undef;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_text = rt::str(&{ let o33 = rt::get(&v_reading, rt::k(K + 6 /* clean */))?; if rt::truthy(&o33) { o33 } else { { let o32 = rt::get(&v_reading, rt::k(K + 4 /* text */))?; if rt::truthy(&o32) { o32 } else { rt::method(rt::k(K + 2 /*   */), "join", &[{ let o31 = rt::get(&v_reading, rt::k(K + 1 /* words */))?; if rt::truthy(&o31) { o31 } else { rt::k(K + 0).clone() } }], &[])? } } } });
    if rt::truthy(&rt::method(&rt::g(n::G__STEAM_RISKY), "search", &[v_text.clone()], &[])?) {
        return Ok(rt::k(K + 10).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__STEAM_LOOK_AFTER), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__STEAM_A_SURFACE), "search", &[v_text.clone()], &[])?)) {
        return Ok(rt::k(K + 11).clone());
    }
    return Ok(rt::k(K + 12).clone());
}
static SIG__steam_cleaner: rt::Sig = rt::Sig { name: "_steam_cleaner", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// One uniform, several questions: wash, stain, whiteness, shrinking, ironing, smell.
///
/// A blanket "wash it at 40" would answer the ink question with the wrong opening, so the
/// first sentence is the part that was asked, and the wash advice follows it. Polyester and
/// cotton are the commonest school uniform fabrics, and 40C is what both of them take.
pub fn _uniform_care(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o37 = rt::get(&{ let o39 = v_understood.clone(); if rt::truthy(&o39) { o39 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* text */))?; if rt::truthy(&o37) { o37 } else { { let o34 = rt::get(&{ let o36 = v_understood.clone(); if rt::truthy(&o36) { o36 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o34) { o34 } else { rt::k(K + 3 /*  */).clone() } } } }))?;
    if { let mut r40 = false;
    'g40: for x41 in rt::iter(rt::k(K + 13))? {
    let v_word = x41;
    if rt::contains(&v_text, &v_word)? { r40 = true; break 'g40; }
    }
r40 } {
        return Ok(rt::k(K + 14).clone());
    }
    if { let mut r42 = false;
    'g42: for x43 in rt::iter(rt::k(K + 15))? {
    let v_word = x43;
    if rt::contains(&v_text, &v_word)? { r42 = true; break 'g42; }
    }
r42 } {
        return Ok(rt::k(K + 16).clone());
    }
    if { let mut r44 = false;
    'g44: for x45 in rt::iter(rt::k(K + 17))? {
    let v_word = x45;
    if rt::contains(&v_text, &v_word)? { r44 = true; break 'g44; }
    }
r44 } {
        return Ok(rt::k(K + 18).clone());
    }
    if { let mut r46 = false;
    'g46: for x47 in rt::iter(rt::k(K + 19))? {
    let v_word = x47;
    if rt::contains(&v_text, &v_word)? { r46 = true; break 'g46; }
    }
r46 } {
        return Ok(rt::k(K + 20).clone());
    }
    if { let mut r48 = false;
    'g48: for x49 in rt::iter(rt::k(K + 21))? {
    let v_word = x49;
    if rt::contains(&v_text, &v_word)? { r48 = true; break 'g48; }
    }
r48 } {
        return Ok(rt::k(K + 22).clone());
    }
    if { let mut r50 = false;
    'g50: for x51 in rt::iter(rt::k(K + 23))? {
    let v_word = x51;
    if rt::contains(&v_text, &v_word)? { r50 = true; break 'g50; }
    }
r50 } {
        return Ok(rt::k(K + 24).clone());
    }
    if { let mut r52 = false;
    'g52: for x53 in rt::iter(rt::k(K + 25))? {
    let v_word = x53;
    if rt::contains(&v_text, &v_word)? { r52 = true; break 'g52; }
    }
r52 } {
        return Ok(rt::k(K + 26).clone());
    }
    if { let mut r54 = false;
    'g54: for x55 in rt::iter(rt::k(K + 27))? {
    let v_word = x55;
    if rt::contains(&v_text, &v_word)? { r54 = true; break 'g54; }
    }
r54 } {
        return Ok(rt::k(K + 28).clone());
    }
    if { let mut r56 = false;
    'g56: for x57 in rt::iter(rt::k(K + 29))? {
    let v_word = x57;
    if rt::contains(&v_text, &v_word)? { r56 = true; break 'g56; }
    }
r56 } {
        return Ok(rt::k(K + 30).clone());
    }
    if { let mut r58 = false;
    'g58: for x59 in rt::iter(rt::k(K + 31))? {
    let v_word = x59;
    if rt::contains(&v_text, &v_word)? { r58 = true; break 'g58; }
    }
r58 } {
        return Ok(rt::k(K + 32).clone());
    }
    return Ok(rt::k(K + 33).clone());
}
static SIG__uniform_care: rt::Sig = rt::Sig { name: "_uniform_care", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _spectacles_fog(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_asks = V::Undef;
    v_asks = if rt::isa(&v_understood, &[B::dict]) { rt::get(&v_understood, rt::k(K + 34 /* asks */))? } else { V::None };
    if (rt::isa(&v_asks, &[B::list, B::tuple, B::set]) && rt::contains(&v_asks, rt::k(K + 35 /* why */))?) {
        return Ok(rt::add(&rt::add(&rt::g(n::G_FOG_REASON), rt::k(K + 2 /*   */))?, &rt::g(n::G_FOG_FIX))?);
    }
    return Ok(rt::add(&rt::add(&rt::add(&rt::g(n::G_FOG_FIX), rt::k(K + 36 /*  That is because  */))?, &rt::lower(&rt::index(&rt::g(n::G_FOG_REASON), &V::Int(0))?)?)?, &rt::slice(&rt::g(n::G_FOG_REASON), &V::Int(1), &V::None, &V::None)?)?);
}
static SIG__spectacles_fog: rt::Sig = rt::Sig { name: "_spectacles_fog", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _cupboards(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o63 = rt::get(&{ let o65 = v_understood.clone(); if rt::truthy(&o65) { o65 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o63) { o63 } else { { let o60 = rt::get(&{ let o62 = v_understood.clone(); if rt::truthy(&o62) { o62 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* text */))?; if rt::truthy(&o60) { o60 } else { rt::k(K + 3 /*  */).clone() } } } }))?;
    if { let mut r66 = false;
    'g66: for x67 in rt::iter(&rt::g(n::G_CUPBOARD_PESTS))? {
    let v_word = x67;
    if rt::contains(&v_text, &v_word)? { r66 = true; break 'g66; }
    }
r66 } {
        return Ok(rt::g(n::G_CUPBOARD_MOTHS));
    }
    if { let mut r68 = false;
    'g68: for x69 in rt::iter(&rt::g(n::G_CUPBOARD_STATE))? {
    let v_word = x69;
    if rt::contains(&v_text, &v_word)? { r68 = true; break 'g68; }
    }
r68 } {
        return Ok(rt::g(n::G_CUPBOARD_FULL));
    }
    return Ok(rt::g(n::G_CUPBOARD_CLEAN));
}
static SIG__cupboards: rt::Sig = rt::Sig { name: "_cupboards", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// How long a pillow, duvet or mattress lasts, worded for the one the line names.
pub fn _bedding_life(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_reading = V::Undef;
    let mut v_line = V::Undef;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_line = rt::lower(&rt::str(&{ let o72 = rt::get(&v_reading, rt::k(K + 4 /* text */))?; if rt::truthy(&o72) { o72 } else { { let o71 = rt::get(&v_reading, rt::k(K + 6 /* clean */))?; if rt::truthy(&o71) { o71 } else { rt::k(K + 3 /*  */).clone() } } } }))?;
    if rt::contains(&v_line, rt::k(K + 37 /* pillow */))? {
        return Ok(rt::k(K + 38).clone());
    }
    return Ok(rt::k(K + 39).clone());
}
static SIG__bedding_life: rt::Sig = rt::Sig { name: "_bedding_life", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// "Should i wash new sheets before using them" is the first wash, not the change rota.
pub fn _first_wash(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_line = V::Undef;
    v_reading = if rt::isa(&v_reading, &[B::dict]) { v_reading.clone() } else { V::dict(rt::Dict::default()) };
    v_line = rt::lower(&rt::str(&{ let o76 = rt::get(&v_reading, rt::k(K + 4 /* text */))?; if rt::truthy(&o76) { o76 } else { { let o75 = rt::get(&v_reading, rt::k(K + 6 /* clean */))?; if rt::truthy(&o75) { o75 } else { { let o74 = rt::get(&v_reading, rt::k(K + 5 /* plain */))?; if rt::truthy(&o74) { o74 } else { rt::k(K + 3 /*  */).clone() } } } } } }))?;
    if (!rt::contains(&v_line, rt::k(K + 40 /* new */))? && !rt::contains(&v_line, rt::k(K + 41 /* brand new */))?) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    if (rt::contains(&v_line, rt::k(K + 42 /* before */))? || rt::contains(&v_line, rt::k(K + 43 /* first use */))? || rt::contains(&v_line, rt::k(K + 44 /* first wash */))?) {
        return Ok(rt::g(n::G_FIRST_WASH));
    }
    return Ok(rt::k(K + 3 /*  */).clone());
}
static SIG__first_wash: rt::Sig = rt::Sig { name: "_first_wash", params: &["reading"], positional: 1, vararg: false, kwarg: false };

pub fn _bedsheets(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = self::_first_wash(&[v_understood.clone()])?;
    if rt::truthy(&v_said) {
        return Ok(v_said.clone());
    }
    return Ok(rt::g(n::G_BEDSHEETS_OFTEN));
}
static SIG__bedsheets: rt::Sig = rt::Sig { name: "_bedsheets", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _bath_towels(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = self::_first_wash(&[v_understood.clone()])?;
    if rt::truthy(&v_said) {
        return Ok(v_said.clone());
    }
    return Ok(rt::g(n::G_BATH_TOWELS));
}
static SIG__bath_towels: rt::Sig = rt::Sig { name: "_bath_towels", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// False when the glass the line names is a pair of spectacles or a drinking glass.
pub fn _glass_in_the_line_is_a_window(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    v_said = rt::rem(rt::k(K + 45 /*  %s  */), &rt::lower(&rt::str(&{ let o77 = rt::get(&v_understood, rt::k(K + 4 /* text */))?; if rt::truthy(&o77) { o77 } else { rt::k(K + 3 /*  */).clone() } }))?)?;
    if { let mut r78 = false;
    'g78: for x79 in rt::iter(&rt::g(n::G__A_WINDOW_NAMED))? {
    let v_word = x79;
    if (rt::contains(&v_said, &rt::rem(rt::k(K + 45 /*  %s  */), &v_word)?)? || rt::contains(&v_said, &v_word)?) { r78 = true; break 'g78; }
    }
r78 } {
        return Ok(V::Bool(true));
    }
    'l81: for x80 in rt::iter(&V::tuple(vec![rt::g(n::G__GLASSWARE), rt::g(n::G__A_DRINK), rt::g(n::G__A_VESSEL)]))? {
        v_words = x80;
        if { let mut r82 = false;
        'g82: for x83 in rt::iter(&v_words)? {
        let v_word = x83;
        if (rt::contains(&v_said, &rt::rem(rt::k(K + 45 /*  %s  */), &v_word)?)? || rt::contains(&v_said, &v_word)?) { r82 = true; break 'g82; }
        }
r82 } {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(true));
}
static SIG__glass_in_the_line_is_a_window: rt::Sig = rt::Sig { name: "_glass_in_the_line_is_a_window", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the line is about water on the glass rather than dirt on it.
pub fn _a_dirty_window_not_a_wet_one(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::rem(rt::k(K + 45 /*  %s  */), &rt::lower(&rt::str(&{ let o84 = rt::get(&v_understood, rt::k(K + 4 /* text */))?; if rt::truthy(&o84) { o84 } else { rt::k(K + 3 /*  */).clone() } }))?)?;
    if !{ let mut r85 = false;
    'g85: for x86 in rt::iter(&rt::g(n::G__WET_GLASS))? {
    let v_word = x86;
    if (rt::contains(&v_said, &rt::rem(rt::k(K + 45 /*  %s  */), &v_word)?)? || rt::contains(&v_said, &v_word)?) { r85 = true; break 'g85; }
    }
r85 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r87 = false;
    'g87: for x88 in rt::iter(&rt::g(n::G__WIPE_THE_GLASS))? {
    let v_word = x88;
    if rt::contains(&v_said, &v_word)? { r87 = true; break 'g87; }
    }
r87 }));
}
static SIG__a_dirty_window_not_a_wet_one: rt::Sig = rt::Sig { name: "_a_dirty_window_not_a_wet_one", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the line names the back of a screen, which its own card answers.
pub fn _the_back_of_a_screen(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    let mut v_text = V::Undef;
    v_said = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_words = V::list({ let mut l90: Vec<V> = Vec::new();
    for x91 in rt::iter(&{ let o92 = rt::get(&v_said, rt::k(K + 1 /* words */))?; if rt::truthy(&o92) { o92 } else { rt::k(K + 0).clone() } })? {
    let v_word = x91;
    l90.push(rt::lower(&rt::str(&v_word))?);
    }
l90 });
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(true));
    }
    v_text = rt::add(&rt::add(rt::k(K + 2 /*   */), &rt::method(rt::k(K + 2 /*   */), "join", &[v_words.clone()], &[])?)?, rt::k(K + 2 /*   */))?;
    if !(rt::contains(&v_text, rt::k(K + 46 /*  back of  */))? || rt::contains(&v_text, rt::k(K + 47 /*  back of the  */))?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!{ let mut r93 = false;
    'g93: for x94 in rt::iter(&rt::g(n::G__A_SCREEN))? {
    let v_word = x94;
    if rt::contains(&v_text, &rt::rem(rt::k(K + 45 /*  %s  */), &v_word)?)? { r93 = true; break 'g93; }
    }
r93 }));
}
static SIG__the_back_of_a_screen: rt::Sig = rt::Sig { name: "_the_back_of_a_screen", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The patch answer for a line that names only where the mess was.
pub fn _the_place_a_pet_used(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o98 = rt::get(&{ let o100 = v_understood.clone(); if rt::truthy(&o100) { o100 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o98) { o98 } else { { let o95 = rt::get(&{ let o97 = v_understood.clone(); if rt::truthy(&o97) { o97 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* text */))?; if rt::truthy(&o95) { o95 } else { rt::k(K + 3 /*  */).clone() } } } }))?;
    if !rt::truthy(&rt::method(&rt::g(n::G__A_PLACE_TO_WASH), "search", &[v_text.clone()], &[])?) {
        return Ok(V::None);
    }
    'l105: for x101 in rt::iter(&rt::b(B::reversed, &[rt::slice(&{ let o102 = rt::get(&{ let o104 = v_memory.clone(); if rt::truthy(&o104) { o104 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 48 /* turns */))?; if rt::truthy(&o102) { o102 } else { V::list(vec![]) } }, &V::Int(-3), &V::None, &V::None)?], &[])?)? {
        v_turn = x101;
        v_line = if rt::isa(&v_turn, &[B::dict]) { rt::lower(&{ let o106 = rt::get(&v_turn, rt::k(K + 49 /* user */))?; if rt::truthy(&o106) { o106 } else { rt::k(K + 3 /*  */).clone() } })? } else { rt::k(K + 3 /*  */).clone() };
        if (rt::truthy(&rt::method(&rt::g(n::G__PET_NAMED), "search", &[v_line.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__AN_ACCIDENT), "search", &[v_line.clone()], &[])?)) {
            return Ok(rt::g(n::G_PET_ACCIDENT_REPLY));
        }
    }
    return Ok(V::None);
}
static SIG__the_place_a_pet_used: rt::Sig = rt::Sig { name: "_the_place_a_pet_used", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line says the bread went off, rather than the bin it was kept in.
pub fn _the_loaf_went_off(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__THE_LOAF_WENT_OFF), "search", &[crate::knowledge::lookup::the_line(&[v_understood.clone()])?], &[])?)));
}
static SIG__the_loaf_went_off: rt::Sig = rt::Sig { name: "_the_loaf_went_off", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the "bin" in the line is a food being thrown away, not the bin in the kitchen.
///
/// A mouldy wedge, a loaf, a ham: the thing in the person's hand decides the answer, and the
/// bin's washing card is not it. The bin's own line stays here - "my bin smells, should I bin it
/// and get a new one" asks the same throwing word and names no food, and washing it out is the
/// answer to that one.
pub fn _the_food_was_binned(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    v_said = crate::knowledge::lookup::the_line(&[v_understood.clone()])?;
    if !rt::truthy(&rt::method(&rt::g(n::G__BIN_IS_A_VERB), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 50 /* [a-z']+ */).clone(), rt::lower(&v_said)?], &[])?], &[])?;
    return Ok(V::Bool({ let mut r107 = false;
    'g107: for x108 in rt::iter(&v_words)? {
    let v_word = x108;
    if rt::contains(&rt::g(n::G_FOOD_NAMED), &v_word)? { r107 = true; break 'g107; }
    }
r107 }));
}
static SIG__the_food_was_binned: rt::Sig = rt::Sig { name: "_the_food_was_binned", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whether the line is about a colour that came out in the wash rather than a thing that died.
///
/// "My washing machine has gone" holds the colour-run key twice - "gone" and "washing" - and it
/// was answered "rewash the ruined whites" while the machine sat there dead; a thing that has
/// gone is the repair row's question. Where the line says which colour it went, that colour is
/// what this row is for ("my whites went pink", "the shirt came out grey").
pub fn _a_colour_can_have_run(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool(!rt::truthy(&crate::knowledge::lookup::the_thing_has_gone(&[v_understood.clone()])?)));
}
static SIG__a_colour_can_have_run: rt::Sig = rt::Sig { name: "_a_colour_can_have_run", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True unless the line names a dryer and no washing machine with it.
pub fn _not_the_dryer_alone(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = crate::knowledge::lookup::the_line(&[v_understood.clone()])?;
    return Ok(V::Bool(!(rt::truthy(&rt::method(&rt::g(n::G__A_DRYER), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__A_WASHING_MACHINE), "search", &[v_said.clone()], &[])?))));
}
static SIG__not_the_dryer_alone: rt::Sig = rt::Sig { name: "_not_the_dryer_alone", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Only a line that names two cleaning steps and asks which comes first.
pub fn _two_steps_in_order(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o112 = rt::get(&{ let o114 = v_understood.clone(); if rt::truthy(&o114) { o114 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* text */))?; if rt::truthy(&o112) { o112 } else { { let o109 = rt::get(&{ let o111 = v_understood.clone(); if rt::truthy(&o111) { o111 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o109) { o109 } else { rt::k(K + 3 /*  */).clone() } } } }))?;
    if { let mut r115 = false;
    'g115: for x116 in rt::iter(&rt::g(n::G__STEP_OBJECTOWN))? {
    let v_word = x116;
    if rt::contains(&v_text, &v_word)? { r115 = true; break 'g115; }
    }
r115 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::ge(&rt::b(B::sum, &[rt::generator({ let mut l117: Vec<V> = Vec::new();
    for x118 in rt::iter(&rt::g(n::G__STEP_WORDS))? {
    let v_word = x118;
    if !rt::contains(&v_text, &v_word)? { continue; }
    l117.push(V::Int(1));
    }
l117 })], &[])?, &V::Int(2))?));
}
static SIG__two_steps_in_order: rt::Sig = rt::Sig { name: "_two_steps_in_order", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Rust, winter, or the ordinary clean, whichever the line is about.
pub fn _clean_bbq(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o122 = rt::get(&{ let o124 = v_understood.clone(); if rt::truthy(&o124) { o124 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o122) { o122 } else { { let o119 = rt::get(&{ let o121 = v_understood.clone(); if rt::truthy(&o121) { o121 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* text */))?; if rt::truthy(&o119) { o119 } else { rt::k(K + 3 /*  */).clone() } } } }))?;
    if (rt::contains(&v_said, rt::k(K + 51 /* rust */))? || rt::contains(&v_said, rt::k(K + 52 /* rusty */))?) {
        return Ok(rt::g(n::G_BBQ_RUST));
    }
    if { let mut r125 = false;
    'g125: for x126 in rt::iter(rt::k(K + 53))? {
    let v_word = x126;
    if rt::contains(&v_said, &v_word)? { r125 = true; break 'g125; }
    }
r125 } {
        return Ok(rt::g(n::G_BBQ_WINTER));
    }
    return Ok(rt::g(n::G_BBQ_MAIN));
}
static SIG__clean_bbq: rt::Sig = rt::Sig { name: "_clean_bbq", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The method for the mark the line names, for a carpet, rug, sofa or mattress.
pub fn _a_mark_on_a_soft_surface(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_word = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 2 /*   */), &rt::lower(&rt::str(&{ let o130 = rt::get(&{ let o132 = v_understood.clone(); if rt::truthy(&o132) { o132 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* text */))?; if rt::truthy(&o130) { o130 } else { { let o127 = rt::get(&{ let o129 = v_understood.clone(); if rt::truthy(&o129) { o129 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o127) { o127 } else { rt::k(K + 3 /*  */).clone() } } } }))?)?, rt::k(K + 2 /*   */))?;
    'l134: for x133 in rt::iter(&rt::g(n::G__SOFT_STAIN_WORDS))? {
        let w135 = x133;
        let u135 = rt::unpack(&w135, 2)?;
        v_words = u135[0].clone();
        v_reply = u135[1].clone();
        'l137: for x136 in rt::iter(&v_words)? {
            v_word = x136;
            if rt::contains(&v_word, rt::k(K + 2 /*   */))? {
                if rt::contains(&v_text, &v_word)? {
                    return Ok(v_reply.clone());
                }
            } else {
                if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 54 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 54 /* \\b */))?, v_text.clone()], &[])?) {
                    return Ok(v_reply.clone());
                }
            }
        }
    }
    return Ok(rt::k(K + 55).clone());
}
static SIG__a_mark_on_a_soft_surface: rt::Sig = rt::Sig { name: "_a_mark_on_a_soft_surface", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line says what the mark is: "get tar off a car".
pub fn _names_a_mark(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_MARK_NAMED), "search", &[v_text.clone()], &[])?)));
}
static SIG__names_a_mark: rt::Sig = rt::Sig { name: "_names_a_mark", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line says what is on a garment or a surface, not what it is made of.
///
/// "i got egg on my shirt" is a mark on a shirt. "i got two eggs" and "i have eggs in the
/// fridge" name no surface, so a meal idea still reads them.
pub fn landed_on_a_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_match = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o141 = rt::get(&{ let o143 = v_understood.clone(); if rt::truthy(&o143) { o143 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* text */))?; if rt::truthy(&o141) { o141 } else { { let o138 = rt::get(&{ let o140 = v_understood.clone(); if rt::truthy(&o140) { o140 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o138) { o138 } else { rt::k(K + 3 /*  */).clone() } } } }))?;
    v_text = rt::add(&rt::add(rt::k(K + 2 /*   */), &v_text)?, rt::k(K + 2 /*   */))?;
    'l145: for x144 in rt::iter(&rt::method(&rt::g(n::G_LANDED_ON), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x144;
        if rt::contains(&rt::g(n::G_LANDED_ON_THINGS), &rt::method(&v_match, "group", &[V::Int(1)], &[])?)? {
            return Ok(V::Bool(true));
        }
    }
    if { let mut r146 = false;
    'g146: for x147 in rt::iter(rt::k(K + 56))? {
    let v_phrase = x147;
    if rt::contains(&v_text, &v_phrase)? { r146 = true; break 'g146; }
    }
r146 } {
        return Ok(V::Bool({ let mut r148 = false;
        'g148: for x149 in rt::iter(&rt::g(n::G_LANDED_ON_THINGS))? {
        let v_word = x149;
        if rt::contains(&v_text, &v_word)? { r148 = true; break 'g148; }
        }
r148 }));
    }
    return Ok(V::Bool(false));
}
static SIG_landed_on_a_thing: rt::Sig = rt::Sig { name: "landed_on_a_thing", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The stand-down for a food row: a mark on a shirt is the stain row's line, not a recipe.
pub fn not_a_mark_on_a_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool(!rt::truthy(&self::landed_on_a_thing(&[v_understood.clone()])?)));
}
static SIG_not_a_mark_on_a_thing: rt::Sig = rt::Sig { name: "not_a_mark_on_a_thing", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line is about a mark coming off, or says where the mark is.
///
/// "ive got egg on my shirt" says where it is rather than how it comes off, and that is the
/// same question: the food was named and the garment was named.
pub fn _says_how_it_comes_off(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_comes_off = V::Undef;
    v_text = rt::add(rt::k(K + 2 /*   */), &rt::lower(&rt::str(&{ let o153 = rt::get(&{ let o155 = v_understood.clone(); if rt::truthy(&o155) { o155 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* text */))?; if rt::truthy(&o153) { o153 } else { { let o150 = rt::get(&{ let o152 = v_understood.clone(); if rt::truthy(&o152) { o152 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o150) { o150 } else { rt::k(K + 3 /*  */).clone() } } } }))?)?;
    v_comes_off = V::Bool((rt::truthy(&rt::method(&rt::g(n::G_OFF_COMES_OFF), "search", &[v_text.clone()], &[])?) && (rt::truthy(&rt::method(&rt::g(n::G__A_PRONOUN_BEFORE_OFF), "search", &[v_text.clone()], &[])?) || rt::truthy(&self::_names_a_mark(&[v_text.clone()])?))));
    return Ok({ let o157 = V::Bool({ let mut r158 = false;
    'g158: for x159 in rt::iter(&rt::g(n::G_COMES_OFF))? {
    let v_phrase = x159;
    if rt::contains(&v_text, &v_phrase)? { r158 = true; break 'g158; }
    }
r158 }); if rt::truthy(&o157) { o157 } else { { let o156 = v_comes_off.clone(); if rt::truthy(&o156) { o156 } else { self::landed_on_a_thing(&[v_understood.clone()])? } } } });
}
static SIG__says_how_it_comes_off: rt::Sig = rt::Sig { name: "_says_how_it_comes_off", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The first move for a mark the base has no card for, by what made it and what it is on.
pub fn _stain_nobody_taught_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_on_skin = V::Undef;
    let mut v_on_hard = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o163 = rt::get(&{ let o165 = v_understood.clone(); if rt::truthy(&o165) { o165 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* text */))?; if rt::truthy(&o163) { o163 } else { { let o160 = rt::get(&{ let o162 = v_understood.clone(); if rt::truthy(&o162) { o162 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o160) { o160 } else { rt::k(K + 3 /*  */).clone() } } } }))?;
    v_on_skin = V::Bool({ let mut r166 = false;
    'g166: for x167 in rt::iter(rt::k(K + 57))? {
    let v_word = x167;
    if rt::contains(&v_text, &v_word)? { r166 = true; break 'g166; }
    }
r166 });
    v_on_hard = V::Bool({ let mut r168 = false;
    'g168: for x169 in rt::iter(rt::k(K + 58))? {
    let v_word = x169;
    if rt::contains(&v_text, &v_word)? { r168 = true; break 'g168; }
    }
r168 });
    if (rt::truthy(&v_on_skin) && !rt::truthy(&v_on_hard) && { let mut r170 = false;
    'g170: for x171 in rt::iter(&rt::g(n::G_A_STATE_OF_A_SURFACE))? {
    let v_w = x171;
    if rt::contains(&rt::rem(rt::k(K + 45 /*  %s  */), &v_text)?, &rt::rem(rt::k(K + 45 /*  %s  */), &v_w)?)? { r170 = true; break 'g170; }
    }
r170 }) {
        return Ok(V::None);
    }
    if { let mut r172 = false;
    'g172: for x173 in rt::iter(rt::k(K + 59))? {
    let v_word = x173;
    if rt::contains(&v_text, &v_word)? { r172 = true; break 'g172; }
    }
r172 } {
        if rt::truthy(&v_on_skin) {
            return Ok(rt::k(K + 60).clone());
        }
        return Ok(rt::k(K + 61).clone());
    }
    if { let mut r174 = false;
    'g174: for x175 in rt::iter(rt::k(K + 62))? {
    let v_word = x175;
    if rt::contains(&v_text, &v_word)? { r174 = true; break 'g174; }
    }
r174 } {
        if (rt::truthy(&v_on_skin) && { let mut r176 = false;
        'g176: for x177 in rt::iter(rt::k(K + 63))? {
        let v_word = x177;
        if rt::contains(&v_text, &v_word)? { r176 = true; break 'g176; }
        }
r176 }) {
            return Ok(rt::k(K + 64).clone());
        }
        if rt::truthy(&v_on_skin) {
            return Ok(rt::k(K + 65).clone());
        }
        return Ok(rt::k(K + 66).clone());
    }
    if { let mut r178 = false;
    'g178: for x179 in rt::iter(rt::k(K + 67))? {
    let v_word = x179;
    if rt::contains(&v_text, &v_word)? { r178 = true; break 'g178; }
    }
r178 } {
        if rt::truthy(&v_on_skin) {
            return Ok(rt::k(K + 68).clone());
        }
        if rt::truthy(&v_on_hard) {
            return Ok(rt::k(K + 69).clone());
        }
        return Ok(rt::k(K + 70).clone());
    }
    if (rt::truthy(&v_on_skin) && { let mut r180 = false;
    'g180: for x181 in rt::iter(rt::k(K + 71))? {
    let v_word = x181;
    if rt::contains(&v_text, &v_word)? { r180 = true; break 'g180; }
    }
r180 }) {
        return Ok(rt::k(K + 72).clone());
    }
    if { let mut r182 = false;
    'g182: for x183 in rt::iter(rt::k(K + 73))? {
    let v_word = x183;
    if rt::contains(&v_text, &v_word)? { r182 = true; break 'g182; }
    }
r182 } {
        if rt::truthy(&v_on_skin) {
            return Ok(rt::k(K + 74).clone());
        }
        return Ok(rt::k(K + 75).clone());
    }
    if { let mut r184 = false;
    'g184: for x185 in rt::iter(rt::k(K + 76))? {
    let v_word = x185;
    if rt::contains(&v_text, &v_word)? { r184 = true; break 'g184; }
    }
r184 } {
        if rt::truthy(&v_on_skin) {
            return Ok(rt::k(K + 77).clone());
        }
        return Ok(rt::k(K + 78).clone());
    }
    if rt::truthy(&v_on_skin) {
        return Ok(rt::k(K + 79).clone());
    }
    if { let mut r186 = false;
    'g186: for x187 in rt::iter(rt::k(K + 80))? {
    let v_word = x187;
    if rt::contains(&v_text, &v_word)? { r186 = true; break 'g186; }
    }
r186 } {
        return Ok(rt::k(K + 81).clone());
    }
    if { let mut r188 = false;
    'g188: for x189 in rt::iter(rt::k(K + 82))? {
    let v_word = x189;
    if rt::contains(&v_text, &v_word)? { r188 = true; break 'g188; }
    }
r188 } {
        return Ok(rt::k(K + 83).clone());
    }
    if rt::truthy(&v_on_hard) {
        return Ok(rt::k(K + 84).clone());
    }
    return Ok(rt::k(K + 85).clone());
}
static SIG__stain_nobody_taught_it: rt::Sig = rt::Sig { name: "_stain_nobody_taught_it", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line says the chemical landed on somebody, not that it exists.
///
/// "i got acid on my hand" lands it; "does bleach damage skin" only talks about it. A key of
/// words cannot tell those apart, because both hold the chemical and the part.
pub fn _the_chemical_landed_on_a_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::add(rt::k(K + 2 /*   */), &rt::lower(&rt::str(&{ let o193 = rt::get(&{ let o195 = v_understood.clone(); if rt::truthy(&o195) { o195 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* text */))?; if rt::truthy(&o193) { o193 } else { { let o190 = rt::get(&{ let o192 = v_understood.clone(); if rt::truthy(&o192) { o192 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o190) { o190 } else { rt::k(K + 3 /*  */).clone() } } } }))?)?;
    return Ok(V::Bool({ let mut r196 = false;
    'g196: for x197 in rt::iter(&rt::g(n::G_CHEMICAL_LANDED))? {
    let v_phrase = x197;
    if rt::contains(&v_text, &v_phrase)? { r196 = true; break 'g196; }
    }
r196 }));
}
static SIG__the_chemical_landed_on_a_person: rt::Sig = rt::Sig { name: "_the_chemical_landed_on_a_person", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line is a mark on a person rather than a condition or a way of getting.
pub fn _a_mark_on_the_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::rem(rt::k(K + 45 /*  %s  */), &rt::lower(&rt::str(&{ let o201 = rt::get(&{ let o203 = v_understood.clone(); if rt::truthy(&o203) { o203 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* text */))?; if rt::truthy(&o201) { o201 } else { { let o198 = rt::get(&{ let o200 = v_understood.clone(); if rt::truthy(&o200) { o200 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o198) { o198 } else { rt::k(K + 3 /*  */).clone() } } } }))?)?;
    if { let mut r204 = false;
    'g204: for x205 in rt::iter(&rt::g(n::G_NOT_A_SKIN_MARK))? {
    let v_part = x205;
    if rt::contains(&v_text, &rt::rem(rt::k(K + 45 /*  %s  */), &v_part)?)? { r204 = true; break 'g204; }
    }
r204 } {
        return Ok(V::Bool(false));
    }
    if !{ let mut r206 = false;
    'g206: for x207 in rt::iter(&rt::g(n::G_MARK_ON_THE_PERSON))? {
    let v_part = x207;
    if rt::contains(&v_text, &rt::rem(rt::k(K + 45 /*  %s  */), &v_part)?)? { r206 = true; break 'g206; }
    }
r206 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r208 = false;
    'g208: for x209 in rt::iter(&rt::g(n::G_A_MARK_WORD))? {
    let v_phrase = x209;
    if rt::contains(&v_text, &v_phrase)? { r208 = true; break 'g208; }
    }
r208 }));
}
static SIG__a_mark_on_the_person: rt::Sig = rt::Sig { name: "_a_mark_on_the_person", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The verdict for "is it worth sealing", the method for "how do i seal".
pub fn _sealing_grout(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_asks = V::Undef;
    let mut v_said = V::Undef;
    v_asks = rt::b(B::set, &[{ let o210 = rt::get(&v_reading, rt::k(K + 34 /* asks */))?; if rt::truthy(&o210) { o210 } else { rt::k(K + 0).clone() } }], &[])?;
    v_said = rt::str(&{ let o211 = rt::get(&v_reading, rt::k(K + 6 /* clean */))?; if rt::truthy(&o211) { o211 } else { rt::k(K + 3 /*  */).clone() } });
    if rt::truthy(&rt::method(&rt::g(n::G__SEAL_COST), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 86).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__SEAL_WHEN), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 87).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__SEAL_WHERE), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 88).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__SEAL_THINGS), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 89).clone());
    }
    if (rt::meets(&v_asks, &rt::const_set(rt::k(K + 90), true))? || rt::truthy(&rt::method(&rt::g(n::G__SEAL_WORTH), "search", &[v_said.clone()], &[])?)) {
        return Ok(rt::k(K + 91).clone());
    }
    return Ok(rt::k(K + 92).clone());
}
static SIG__sealing_grout: rt::Sig = rt::Sig { name: "_sealing_grout", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// False when the line asks whether the standby is good for a person, or what replaces it.
pub fn _not_a_cleaning_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::str(&{ let o215 = rt::get(&{ let o217 = v_understood.clone(); if rt::truthy(&o217) { o217 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o215) { o215 } else { { let o212 = rt::get(&{ let o214 = v_understood.clone(); if rt::truthy(&o214) { o214 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* text */))?; if rt::truthy(&o212) { o212 } else { rt::k(K + 3 /*  */).clone() } } } });
    if rt::truthy(&rt::method(&rt::g(n::G_NOT_A_CLEANING_ASK), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::contains(&v_text, rt::k(K + 93 /* ? */))? || rt::truthy(&rt::method(&rt::g(n::G_QUESTION_SHAPE), "match", &[v_text.clone()], &[])?))));
}
static SIG__not_a_cleaning_ask: rt::Sig = rt::Sig { name: "_not_a_cleaning_ask", params: &["understood"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_FOOD_NAMED, rt::import_from(crate::knowledge::lookup::ID, "FOOD_NAMED")?);
    rt::gset(n::G_FOOD_SUBJECT, rt::import_from(crate::knowledge::lookup::ID, "FOOD_SUBJECT")?);
    rt::gset(n::G_HOW_OFTEN_WORDS, rt::import_from(crate::knowledge::lookup::ID, "HOW_OFTEN_WORDS")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_food_has_gone_off, rt::import_from(crate::knowledge::lookup::ID, "food_has_gone_off")?);
    rt::gset(n::G_the_line, rt::import_from(crate::knowledge::lookup::ID, "the_line")?);
    rt::gset(n::G_the_thing_has_gone, rt::import_from(crate::knowledge::lookup::ID, "the_thing_has_gone")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 94).clone());
    rt::gset(n::G__ROOM_WITH_ITS_OWN_CARD, rt::k(K + 95).clone());
    rt::gset(n::G__not_a_room_with_its_own_card, rt::def(&SIG__not_a_room_with_its_own_card, vec![], self::_not_a_room_with_its_own_card));
    rt::gset(n::G__bleach_down_the_drain, rt::def(&SIG__bleach_down_the_drain, vec![], self::_bleach_down_the_drain));
    rt::gset(n::G__DUST_NOUN, rt::pattern(rt::k(K + 96 /* \\bdust(?:y)?\\b */), &V::Int(2))?);
    rt::gset(n::G__DUST_ON_A_THING, rt::pattern(rt::k(K + 97), &V::Int(2))?);
    rt::gset(n::G__DUST_IS_ARRIVING, rt::pattern(rt::k(K + 98), &V::Int(2))?);
    rt::gset(n::G__A_PLACE, rt::pattern(rt::k(K + 99), &V::Int(0))?);
    rt::gset(n::G__dust_is_on_a_thing, rt::def(&SIG__dust_is_on_a_thing, vec![], self::_dust_is_on_a_thing));
    rt::gset(n::G__BODY_JOINT, rt::pattern(rt::k(K + 100), &V::Int(2))?);
    rt::gset(n::G__A_WEAR_WORD, rt::pattern(rt::k(K + 101), &V::Int(2))?);
    rt::gset(n::G__THE_GARMENT, rt::pattern(rt::k(K + 102), &V::Int(2))?);
    rt::gset(n::G__A_HURTING_JOINT, rt::pattern(rt::k(K + 103), &V::Int(2))?);
    rt::gset(n::G_a_worn_thing_is_a_garment, rt::def(&SIG_a_worn_thing_is_a_garment, vec![], self::a_worn_thing_is_a_garment));
    rt::gset(n::G__STEAM_LOOK_AFTER, rt::pattern(rt::k(K + 104), &V::Int(2))?);
    rt::gset(n::G__STEAM_RISKY, rt::pattern(rt::k(K + 105), &V::Int(2))?);
    rt::gset(n::G__STEAM_A_SURFACE, rt::pattern(rt::k(K + 106), &V::Int(2))?);
    rt::gset(n::G__steam_cleaner, rt::def(&SIG__steam_cleaner, vec![], self::_steam_cleaner));
    rt::gset(n::G__uniform_care, rt::def(&SIG__uniform_care, vec![], self::_uniform_care));
    rt::gset(n::G_FOG_REASON, rt::k(K + 107).clone());
    rt::gset(n::G_FOG_FIX, rt::k(K + 108).clone());
    rt::gset(n::G__spectacles_fog, rt::def(&SIG__spectacles_fog, vec![], self::_spectacles_fog));
    rt::gset(n::G_CUPBOARD_CLEAN, rt::k(K + 109).clone());
    rt::gset(n::G_CUPBOARD_MOTHS, rt::k(K + 110).clone());
    rt::gset(n::G_CUPBOARD_PESTS, rt::k(K + 111).clone());
    rt::gset(n::G_CUPBOARD_FULL, rt::k(K + 112).clone());
    rt::gset(n::G_CUPBOARD_STATE, rt::k(K + 113).clone());
    rt::gset(n::G__cupboards, rt::def(&SIG__cupboards, vec![], self::_cupboards));
    rt::gset(n::G__bedding_life, rt::def(&SIG__bedding_life, vec![], self::_bedding_life));
    rt::gset(n::G_BEDSHEETS_OFTEN, rt::k(K + 114).clone());
    rt::gset(n::G_BATH_TOWELS, rt::k(K + 115).clone());
    rt::gset(n::G_FIRST_WASH, rt::k(K + 116).clone());
    rt::gset(n::G__first_wash, rt::def(&SIG__first_wash, vec![], self::_first_wash));
    rt::gset(n::G__bedsheets, rt::def(&SIG__bedsheets, vec![], self::_bedsheets));
    rt::gset(n::G__bath_towels, rt::def(&SIG__bath_towels, vec![], self::_bath_towels));
    rt::gset(n::G__WET_GLASS, rt::k(K + 117).clone());
    rt::gset(n::G__WIPE_THE_GLASS, rt::k(K + 118).clone());
    rt::gset(n::G__GLASSWARE, rt::k(K + 119).clone());
    rt::gset(n::G__A_DRINK, rt::k(K + 120).clone());
    rt::gset(n::G__A_VESSEL, rt::k(K + 121).clone());
    rt::gset(n::G__A_WINDOW_NAMED, rt::k(K + 122).clone());
    rt::gset(n::G__glass_in_the_line_is_a_window, rt::def(&SIG__glass_in_the_line_is_a_window, vec![], self::_glass_in_the_line_is_a_window));
    rt::gset(n::G__a_dirty_window_not_a_wet_one, rt::def(&SIG__a_dirty_window_not_a_wet_one, vec![], self::_a_dirty_window_not_a_wet_one));
    rt::gset(n::G_GARMENT_WORDS, rt::k(K + 123).clone());
    rt::gset(n::G__A_SCREEN, rt::k(K + 124).clone());
    rt::gset(n::G__BACK_OF, rt::k(K + 125).clone());
    rt::gset(n::G__the_back_of_a_screen, rt::def(&SIG__the_back_of_a_screen, vec![], self::_the_back_of_a_screen));
    rt::gset(n::G_PET_ACCIDENT_REPLY, rt::k(K + 126).clone());
    rt::gset(n::G__PET_NAMED, rt::pattern(rt::k(K + 127), &V::Int(2))?);
    rt::gset(n::G__AN_ACCIDENT, rt::pattern(rt::k(K + 128), &V::Int(2))?);
    rt::gset(n::G__A_PLACE_TO_WASH, rt::pattern(rt::k(K + 129), &V::Int(2))?);
    rt::gset(n::G__the_place_a_pet_used, rt::def(&SIG__the_place_a_pet_used, vec![], self::_the_place_a_pet_used));
    rt::gset(n::G__THE_LOAF_WENT_OFF, rt::pattern(rt::k(K + 130), &V::Int(0))?);
    rt::gset(n::G__the_loaf_went_off, rt::def(&SIG__the_loaf_went_off, vec![], self::_the_loaf_went_off));
    rt::gset(n::G__BIN_IS_A_VERB, rt::pattern(rt::k(K + 131), &V::Int(2))?);
    rt::gset(n::G__the_food_was_binned, rt::def(&SIG__the_food_was_binned, vec![], self::_the_food_was_binned));
    rt::gset(n::G__a_colour_can_have_run, rt::def(&SIG__a_colour_can_have_run, vec![], self::_a_colour_can_have_run));
    rt::gset(n::G__A_DRYER, rt::pattern(rt::k(K + 132 /* \\b(?:tumble dryer|tumble drier|tumbler|dryer|drier)\\b */), &V::Int(2))?);
    rt::gset(n::G__A_WASHING_MACHINE, rt::pattern(rt::k(K + 133 /* \\b(?:washing machine|washing mashine|washer)\\b */), &V::Int(2))?);
    rt::gset(n::G__not_the_dryer_alone, rt::def(&SIG__not_the_dryer_alone, vec![], self::_not_the_dryer_alone));
    rt::gset(n::G__HOW_LONG, rt::k(K + 134).clone());
    rt::gset(n::G__KITCHEN_ORDER, rt::k(K + 135).clone());
    rt::gset(n::G__STEP_WORDS, rt::k(K + 136).clone());
    rt::gset(n::G__STEP_OBJECTOWN, rt::k(K + 137).clone());
    rt::gset(n::G__two_steps_in_order, rt::def(&SIG__two_steps_in_order, vec![], self::_two_steps_in_order));
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_ENTRIES, V::list({ let mut i218: Vec<V> = Vec::new();
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 138 /* dry-before-wet */).clone(), rt::k(K + 139).clone(), rt::k(K + 140).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__two_steps_in_order), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 141 /* gum-off-a-hard-surface */).clone(), rt::k(K + 142).clone(), rt::k(K + 143).clone(), rt::k(K + 144).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 145 /* sick-stains */).clone(), rt::k(K + 146).clone(), rt::k(K + 147).clone(), rt::k(K + 148).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 149 /* bedsheets-often */).clone(), rt::k(K + 150).clone(), rt::g(n::G__bedsheets), rt::k(K + 151).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 152 /* towels-often */).clone(), rt::k(K + 153).clone(), rt::g(n::G__bath_towels), rt::k(K + 154).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 155 /* gown-often */).clone(), rt::k(K + 156).clone(), rt::k(K + 157).clone(), rt::k(K + 158).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 159 /* pyjamas-often */).clone(), rt::k(K + 160).clone(), rt::k(K + 161).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 162 /* throw-often */).clone(), rt::k(K + 163).clone(), rt::k(K + 164).clone(), rt::k(K + 165).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 166 /* dishcloth-often */).clone(), rt::k(K + 167).clone(), rt::k(K + 168).clone(), rt::k(K + 169).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 170 /* shrunk-clothes */).clone(), rt::k(K + 171).clone(), rt::k(K + 172).clone(), rt::k(K + 173).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 174 /* wool-wash */).clone(), rt::k(K + 175).clone(), rt::k(K + 176).clone(), rt::k(K + 177).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 178 /* hat-wash */).clone(), rt::k(K + 179).clone(), rt::k(K + 180).clone(), rt::k(K + 181).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 182 /* colour-run */).clone(), rt::k(K + 183).clone(), rt::k(K + 184).clone(), rt::k(K + 185).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_colour_can_have_run), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 186 /* sorting-wash */).clone(), rt::k(K + 187).clone(), rt::k(K + 188).clone(), rt::k(K + 189).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 190 /* soaking-wash */).clone(), rt::k(K + 191).clone(), rt::k(K + 192).clone(), rt::k(K + 193).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 194 /* squeaky-shoes */).clone(), rt::k(K + 195).clone(), rt::k(K + 196).clone(), rt::k(K + 197).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 198 /* softener */).clone(), rt::k(K + 199).clone(), rt::k(K + 200).clone(), rt::k(K + 201).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 202 /* laundry-symbols */).clone(), rt::k(K + 203).clone(), rt::k(K + 204).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 205).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 206 /* delicates-wash */).clone(), rt::k(K + 207).clone(), rt::k(K + 208).clone(), rt::k(K + 209).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 210 /* mend-hole */).clone(), rt::k(K + 211).clone(), rt::k(K + 212).clone(), rt::k(K + 213).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G_a_worn_thing_is_a_garment), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 214 /* swimwear */).clone(), rt::k(K + 215).clone(), rt::k(K + 216).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 217 /* wax-candle */).clone(), rt::k(K + 218).clone(), rt::k(K + 219).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 220 /* sweat-smell */).clone(), rt::k(K + 221).clone(), rt::k(K + 222).clone(), rt::k(K + 223).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 224 /* gym-bag-smell */).clone(), rt::k(K + 225).clone(), rt::k(K + 226).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 227 /* curry-stain */).clone(), rt::k(K + 228).clone(), rt::k(K + 229).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 230 /* chocolate-stain */).clone(), rt::k(K + 231).clone(), rt::k(K + 232).clone(), rt::k(K + 233).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 234 /* blood-on-a-surface */).clone(), rt::k(K + 235).clone(), rt::k(K + 236).clone(), rt::k(K + 237).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 238 /* coffee-sofa */).clone(), rt::k(K + 239).clone(), rt::k(K + 240).clone(), rt::k(K + 241).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 242 /* nail-polish-spill */).clone(), rt::k(K + 243).clone(), rt::k(K + 244).clone(), rt::k(K + 245).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 246 /* marker-off-a-surface */).clone(), rt::k(K + 247).clone(), rt::k(K + 248).clone(), rt::k(K + 249).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 250 /* paint-on-glass */).clone(), rt::k(K + 251).clone(), rt::k(K + 252).clone(), rt::k(K + 253).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 254 /* sticker-residue */).clone(), rt::k(K + 255).clone(), rt::k(K + 256).clone(), rt::k(K + 257).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 258 /* glue-on-skin */).clone(), rt::k(K + 259).clone(), rt::k(K + 260).clone(), rt::k(K + 261).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 262 /* machine-marks */).clone(), rt::k(K + 263).clone(), rt::k(K + 264).clone(), rt::k(K + 265).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 266 /* bin-smell */).clone(), rt::k(K + 267).clone(), rt::k(K + 268).clone(), rt::k(K + 269).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["read"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_read = a[0].clone();
    Ok(V::Bool(!(rt::truthy(&self::_the_loaf_went_off(&[v_read.clone()])?) || rt::truthy(&self::_the_food_was_binned(&[v_read.clone()])?))))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 270 /* container-smell */).clone(), rt::k(K + 271).clone(), rt::k(K + 272).clone(), rt::k(K + 273).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 274 /* microwave-clean */).clone(), rt::k(K + 275).clone(), rt::k(K + 276).clone(), rt::k(K + 277).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 278 /* shower-curtain-clean */).clone(), rt::k(K + 279).clone(), rt::k(K + 280).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 281 /* shower-clean */).clone(), rt::k(K + 282).clone(), rt::k(K + 283).clone(), rt::k(K + 284).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 285 /* gutters-often */).clone(), rt::k(K + 286).clone(), rt::k(K + 287).clone(), rt::k(K + 288).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 289 /* draught-door */).clone(), rt::k(K + 290).clone(), rt::k(K + 291).clone(), rt::k(K + 292).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 293 /* brush-clean */).clone(), rt::k(K + 294).clone(), rt::k(K + 295).clone(), rt::k(K + 296).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 297 /* windows-streak */).clone(), rt::k(K + 298).clone(), rt::k(K + 299).clone(), rt::k(K + 300).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok({ let o219 = self::_a_dirty_window_not_a_wet_one(&[v_understood.clone()])?; if !rt::truthy(&o219) { o219 } else { self::_glass_in_the_line_is_a_window(&[v_understood.clone()])? } })
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 301 /* dishes-by-hand */).clone(), rt::k(K + 302).clone(), rt::k(K + 303).clone(), rt::k(K + 304).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 305 /* grease-off-pans */).clone(), rt::k(K + 306).clone(), rt::k(K + 307).clone(), rt::k(K + 308).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 309 /* glasses-cloudy */).clone(), rt::k(K + 310).clone(), rt::k(K + 311).clone(), rt::k(K + 312).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 313 /* glass-table-clean */).clone(), rt::k(K + 314).clone(), rt::k(K + 315).clone(), rt::k(K + 316).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 317 /* wine-glass-clean */).clone(), rt::k(K + 318).clone(), rt::k(K + 319).clone(), rt::k(K + 320).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 321 /* marker-on-skin */).clone(), rt::k(K + 322).clone(), rt::k(K + 323).clone(), rt::k(K + 324).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 325 /* crayon-walls */).clone(), rt::k(K + 326).clone(), rt::k(K + 327).clone(), rt::k(K + 328).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 329 /* glitter-cleanup */).clone(), rt::k(K + 330).clone(), rt::k(K + 331).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 332 /* mattress-clean */).clone(), rt::k(K + 333).clone(), rt::k(K + 334).clone(), rt::k(K + 335).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 336 /* pet-hair */).clone(), rt::k(K + 337).clone(), rt::k(K + 338).clone(), rt::k(K + 339).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 340 /* hair-in-the-machine */).clone(), rt::k(K + 341).clone(), rt::k(K + 342).clone(), rt::k(K + 343).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_the_dryer_alone), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 344 /* lint-on-clothes */).clone(), rt::k(K + 345).clone(), rt::k(K + 346).clone(), rt::k(K + 347).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 348 /* wine-furniture */).clone(), rt::k(K + 349).clone(), rt::k(K + 350).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 351 /* red-wine-cloth */).clone(), rt::k(K + 352).clone(), rt::k(K + 353).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 354 /* duvet-wash */).clone(), rt::k(K + 355).clone(), rt::k(K + 356).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 357 /* soap-scum */).clone(), rt::k(K + 358).clone(), rt::k(K + 359).clone(), rt::k(K + 360).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 361 /* the-job-after-cooking */).clone(), rt::k(K + 362).clone(), rt::g_checked(n::G__KITCHEN_ORDER, "_KITCHEN_ORDER")?, rt::k(K + 363).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 364 /* a-whole-home-to-clean */).clone(), rt::k(K + 365).clone(), rt::k(K + 366).clone(), V::tuple({ let mut i220: Vec<V> = Vec::new();
i220.push(rt::k(K + 367 /* oven */).clone());
i220.push(rt::k(K + 368 /* hob */).clone());
i220.push(rt::k(K + 369 /* fridge */).clone());
i220.push(rt::k(K + 370 /* freezer */).clone());
i220.push(rt::k(K + 371 /* microwave */).clone());
i220.push(rt::k(K + 372 /* dishwasher */).clone());
i220.push(rt::k(K + 373 /* kettle */).clone());
i220.push(rt::k(K + 374 /* drain */).clone());
i220.push(rt::k(K + 375 /* drains */).clone());
i220.push(rt::k(K + 376 /* blocked */).clone());
i220.push(rt::k(K + 377 /* leak */).clone());
i220.push(rt::k(K + 378 /* leaks */).clone());
i220.push(rt::k(K + 379 /* leaking */).clone());
i220.push(rt::k(K + 380 /* damp */).clone());
i220.push(rt::k(K + 381 /* mould */).clone());
i220.push(rt::k(K + 382 /* mold */).clone());
i220.push(rt::k(K + 383 /* limescale */).clone());
i220.push(rt::k(K + 384 /* pest */).clone());
i220.push(rt::k(K + 385 /* pests */).clone());
i220.push(rt::k(K + 386 /* mice */).clone());
i220.push(rt::k(K + 387 /* mouse */).clone());
i220.push(rt::k(K + 388 /* rats */).clone());
i220.push(rt::k(K + 389 /* ants */).clone());
i220.push(rt::k(K + 390 /* smell */).clone());
i220.push(rt::k(K + 391 /* smells */).clone());
i220.push(rt::k(K + 392 /* smelly */).clone());
i220.push(rt::k(K + 393 /* stain */).clone());
i220.push(rt::k(K + 394 /* stains */).clone());
i220.push(rt::k(K + 395 /* carpet */).clone());
i220.push(rt::k(K + 396 /* rug */).clone());
i220.push(rt::k(K + 397 /* sofa */).clone());
i220.push(rt::k(K + 398 /* couch */).clone());
i220.push(rt::k(K + 399 /* curtain */).clone());
i220.push(rt::k(K + 400 /* curtains */).clone());
i220.push(rt::k(K + 401 /* mattress */).clone());
i220.push(rt::k(K + 402 /* paint */).clone());
i220.push(rt::k(K + 403 /* painting */).clone());
i220.push(rt::k(K + 404 /* decorate */).clone());
i220.push(rt::k(K + 405 /* decorating */).clone());
i220.push(rt::k(K + 406 /* wall */).clone());
i220.push(rt::k(K + 407 /* walls */).clone());
i220.push(rt::k(K + 408 /* garden */).clone());
i220.push(rt::k(K + 409 /* bin */).clone());
i220.push(rt::k(K + 410 /* bins */).clone());
i220.push(rt::k(K + 411 /* washing machine */).clone());
i220.push(rt::k(K + 412 /* hoover */).clone());
i220.push(rt::k(K + 413 /* vacuum */).clone());
i220.push(rt::k(K + 414 /* screen */).clone());
i220.push(rt::k(K + 415 /* phone */).clone());
i220.push(rt::k(K + 416 /* laptop */).clone());
i220.push(rt::k(K + 417 /* computer */).clone());
i220.push(rt::k(K + 418 /* tv */).clone());
i220.push(rt::k(K + 419 /* windows */).clone());
i220.push(rt::k(K + 420 /* window */).clone());
i220.extend(rt::collect(&rt::g_checked(n::G__HOW_LONG, "_HOW_LONG")?)?); i220 }), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 421 /* a-room-with-a-job-to-do */).clone(), rt::k(K + 422).clone(), rt::k(K + 366).clone(), V::tuple({ let mut i221: Vec<V> = Vec::new();
i221.push(rt::k(K + 367 /* oven */).clone());
i221.push(rt::k(K + 368 /* hob */).clone());
i221.push(rt::k(K + 369 /* fridge */).clone());
i221.push(rt::k(K + 370 /* freezer */).clone());
i221.push(rt::k(K + 371 /* microwave */).clone());
i221.push(rt::k(K + 372 /* dishwasher */).clone());
i221.push(rt::k(K + 373 /* kettle */).clone());
i221.push(rt::k(K + 374 /* drain */).clone());
i221.push(rt::k(K + 375 /* drains */).clone());
i221.push(rt::k(K + 376 /* blocked */).clone());
i221.push(rt::k(K + 377 /* leak */).clone());
i221.push(rt::k(K + 378 /* leaks */).clone());
i221.push(rt::k(K + 379 /* leaking */).clone());
i221.push(rt::k(K + 380 /* damp */).clone());
i221.push(rt::k(K + 381 /* mould */).clone());
i221.push(rt::k(K + 382 /* mold */).clone());
i221.push(rt::k(K + 383 /* limescale */).clone());
i221.push(rt::k(K + 384 /* pest */).clone());
i221.push(rt::k(K + 385 /* pests */).clone());
i221.push(rt::k(K + 386 /* mice */).clone());
i221.push(rt::k(K + 387 /* mouse */).clone());
i221.push(rt::k(K + 388 /* rats */).clone());
i221.push(rt::k(K + 389 /* ants */).clone());
i221.push(rt::k(K + 390 /* smell */).clone());
i221.push(rt::k(K + 391 /* smells */).clone());
i221.push(rt::k(K + 392 /* smelly */).clone());
i221.push(rt::k(K + 393 /* stain */).clone());
i221.push(rt::k(K + 394 /* stains */).clone());
i221.push(rt::k(K + 395 /* carpet */).clone());
i221.push(rt::k(K + 396 /* rug */).clone());
i221.push(rt::k(K + 397 /* sofa */).clone());
i221.push(rt::k(K + 398 /* couch */).clone());
i221.push(rt::k(K + 399 /* curtain */).clone());
i221.push(rt::k(K + 400 /* curtains */).clone());
i221.push(rt::k(K + 401 /* mattress */).clone());
i221.push(rt::k(K + 402 /* paint */).clone());
i221.push(rt::k(K + 403 /* painting */).clone());
i221.push(rt::k(K + 404 /* decorate */).clone());
i221.push(rt::k(K + 405 /* decorating */).clone());
i221.push(rt::k(K + 406 /* wall */).clone());
i221.push(rt::k(K + 407 /* walls */).clone());
i221.push(rt::k(K + 408 /* garden */).clone());
i221.push(rt::k(K + 409 /* bin */).clone());
i221.push(rt::k(K + 410 /* bins */).clone());
i221.push(rt::k(K + 411 /* washing machine */).clone());
i221.push(rt::k(K + 412 /* hoover */).clone());
i221.push(rt::k(K + 413 /* vacuum */).clone());
i221.push(rt::k(K + 414 /* screen */).clone());
i221.push(rt::k(K + 415 /* phone */).clone());
i221.push(rt::k(K + 416 /* laptop */).clone());
i221.push(rt::k(K + 417 /* computer */).clone());
i221.push(rt::k(K + 418 /* tv */).clone());
i221.extend(rt::collect(&rt::g_checked(n::G__HOW_LONG, "_HOW_LONG")?)?); i221 }), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 423 /* a-room-that-is-a-mess */).clone(), rt::k(K + 424).clone(), rt::k(K + 366).clone(), rt::k(K + 425).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 426 /* bathroom-routine */).clone(), rt::k(K + 427).clone(), rt::k(K + 428).clone(), rt::k(K + 429).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 430 /* kitchen-routine */).clone(), rt::k(K + 431).clone(), rt::g_checked(n::G__KITCHEN_ORDER, "_KITCHEN_ORDER")?, rt::k(K + 432).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 433 /* sink-clean */).clone(), rt::k(K + 434).clone(), rt::k(K + 435).clone(), rt::k(K + 436).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 437 /* whole-house-clean */).clone(), rt::k(K + 438).clone(), rt::k(K + 439).clone(), rt::k(K + 440).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 441 /* cleaning-a-room-and-a-house */).clone(), rt::k(K + 442).clone(), rt::k(K + 443).clone(), rt::k(K + 444).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_room_with_its_own_card), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 445 /* drain-clean */).clone(), rt::k(K + 446).clone(), rt::k(K + 447).clone(), rt::k(K + 448).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 449 /* silverfish */).clone(), rt::k(K + 450).clone(), rt::k(K + 451).clone(), rt::k(K + 452).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(true), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 453 /* hob-clean */).clone(), rt::k(K + 454).clone(), rt::k(K + 455).clone(), rt::k(K + 456).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 457 /* pantry-pests */).clone(), rt::k(K + 458).clone(), rt::g_checked(n::G_CUPBOARD_MOTHS, "CUPBOARD_MOTHS")?, rt::k(K + 459).clone(), V::Int(-1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 460 /* cupboards-clean */).clone(), rt::k(K + 461).clone(), rt::g(n::G__cupboards), rt::k(K + 462).clone(), V::Int(0), rt::k(K + 463).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 464 /* steam-cleaner */).clone(), rt::k(K + 465).clone(), rt::g(n::G__steam_cleaner), rt::k(K + 466).clone(), V::Int(5), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 467 /* mirror-steam */).clone(), rt::k(K + 468).clone(), rt::k(K + 469).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 470 /* toilet-clean */).clone(), rt::k(K + 471).clone(), rt::k(K + 472).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 473 /* pet-accident */).clone(), rt::k(K + 474).clone(), rt::g_checked(n::G_PET_ACCIDENT_REPLY, "PET_ACCIDENT_REPLY")?, rt::k(K + 475).clone(), V::Int(0), rt::k(K + 476).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 477 /* the-place-a-pet-used */).clone(), rt::k(K + 478).clone(), rt::g(n::G__the_place_a_pet_used), rt::k(K + 479).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 480 /* blinds-dust */).clone(), rt::k(K + 481).clone(), rt::k(K + 482).clone(), rt::k(K + 483).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 484 /* dust-where */).clone(), rt::k(K + 485).clone(), rt::k(K + 486).clone(), rt::k(K + 487).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__dust_is_on_a_thing), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 488 /* dust-mites */).clone(), rt::k(K + 489).clone(), rt::k(K + 490).clone(), rt::k(K + 491).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 492 /* clean-behind-things */).clone(), rt::k(K + 493).clone(), rt::k(K + 494).clone(), rt::k(K + 495).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_back_of_a_screen), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 496 /* wall-grease */).clone(), rt::k(K + 497).clone(), rt::k(K + 498).clone(), rt::k(K + 499).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 500 /* wall-mark */).clone(), rt::k(K + 501).clone(), rt::k(K + 502).clone(), rt::k(K + 503).clone(), V::Int(2), rt::k(K + 504).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 505 /* smoke-smell */).clone(), rt::k(K + 506).clone(), rt::k(K + 507).clone(), rt::k(K + 508).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 509 /* kitchen-smell */).clone(), rt::k(K + 510).clone(), rt::k(K + 511).clone(), rt::add(rt::k(K + 512), &rt::g_checked(n::G_GARMENT_WORDS, "GARMENT_WORDS")?)?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["read"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_read = a[0].clone();
    Ok(V::Bool(!rt::truthy(&crate::knowledge::lookup::food_has_gone_off(&[v_read.clone()])?)))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 513 /* silk-wash */).clone(), rt::k(K + 514).clone(), rt::k(K + 515).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 516 /* linen */).clone(), rt::k(K + 517).clone(), rt::k(K + 518).clone(), rt::k(K + 519).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 520 /* bleach-spot */).clone(), rt::k(K + 521).clone(), rt::k(K + 522).clone(), rt::k(K + 523).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 524 /* bleach-use */).clone(), rt::k(K + 525).clone(), rt::k(K + 526).clone(), rt::k(K + 527).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 528 /* bleach-down-the-drain */).clone(), rt::k(K + 529).clone(), rt::g(n::G__bleach_down_the_drain), rt::k(K + 530).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 531 /* leather-care */).clone(), rt::k(K + 532).clone(), rt::k(K + 533).clone(), rt::k(K + 534).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 535 /* dry-cleaning */).clone(), rt::k(K + 536).clone(), rt::k(K + 537).clone(), rt::k(K + 538).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 539 /* sleeping-bag */).clone(), rt::k(K + 540).clone(), rt::k(K + 541).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 542 /* stain-unknown */).clone(), rt::k(K + 543).clone(), rt::k(K + 544).clone(), rt::k(K + 545).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 546 /* school-uniform-care */).clone(), rt::k(K + 547).clone(), rt::g(n::G__uniform_care), rt::k(K + 548).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 549 /* clothes-shrinking */).clone(), rt::k(K + 550).clone(), rt::k(K + 551).clone(), rt::k(K + 552).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 553 /* floor-clean */).clone(), rt::k(K + 554).clone(), rt::k(K + 555).clone(), rt::k(K + 556).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 557 /* floor-mop */).clone(), rt::k(K + 558).clone(), rt::k(K + 559).clone(), rt::k(K + 560).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 561 /* oven-often */).clone(), rt::k(K + 562).clone(), rt::k(K + 563).clone(), rt::k(K + 564).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 565 /* floor-often */).clone(), rt::k(K + 566).clone(), rt::k(K + 567).clone(), rt::k(K + 568).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 569 /* mouldy-wood */).clone(), rt::k(K + 570).clone(), rt::k(K + 571).clone(), rt::k(K + 572).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 573 /* anti-fog */).clone(), rt::k(K + 574).clone(), rt::g(n::G__spectacles_fog), rt::k(K + 575).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 576 /* descale-kettle */).clone(), rt::k(K + 577).clone(), rt::k(K + 578).clone(), rt::k(K + 579).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 580 /* limescale-harmless */).clone(), rt::k(K + 581).clone(), rt::k(K + 582).clone(), rt::k(K + 583).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 584 /* jewellery-clean */).clone(), rt::k(K + 585).clone(), rt::k(K + 586).clone(), rt::k(K + 587).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 588 /* wax-table */).clone(), rt::k(K + 589).clone(), rt::k(K + 590).clone(), rt::k(K + 591).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 592 /* driveway-oil */).clone(), rt::k(K + 593).clone(), rt::k(K + 594).clone(), rt::k(K + 595).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 596 /* descale-shower */).clone(), rt::k(K + 597).clone(), rt::k(K + 598).clone(), rt::k(K + 599).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 600 /* dry-dishes */).clone(), rt::k(K + 601).clone(), rt::k(K + 602).clone(), rt::k(K + 603).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i218.push(crate::knowledge::lookup::entry(&[rt::k(K + 604 /* dishwasher-cookware */).clone(), rt::k(K + 605).clone(), rt::k(K + 606).clone(), rt::k(K + 607).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?); i218 }));
    Ok(())
}

fn init_2() -> R<()> {
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 608 /* air-fryer-clean */).clone(), rt::k(K + 609).clone(), rt::k(K + 610).clone(), rt::k(K + 611).clone(), V::Int(0), rt::k(K + 612).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 613 /* fold-bedding */).clone(), rt::k(K + 614).clone(), rt::k(K + 615).clone(), rt::k(K + 616).clone(), V::Int(0), rt::k(K + 617).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 618 /* fold-clothes */).clone(), rt::k(K + 619).clone(), rt::k(K + 620).clone(), rt::k(K + 621).clone(), V::Int(0), rt::k(K + 622).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 623 /* lost-socks */).clone(), rt::k(K + 624).clone(), rt::k(K + 625).clone(), rt::k(K + 626).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 627 /* clean-fan */).clone(), rt::k(K + 628).clone(), rt::k(K + 629).clone(), rt::k(K + 630).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 631 /* clean-coffee-machine */).clone(), rt::k(K + 632).clone(), rt::k(K + 633).clone(), rt::k(K + 634).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 635 /* clean-iron */).clone(), rt::k(K + 636).clone(), rt::k(K + 637).clone(), rt::k(K + 638).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 639 /* clean-headphones */).clone(), rt::k(K + 640).clone(), rt::k(K + 641).clone(), rt::k(K + 642).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_BBQ_MAIN, rt::k(K + 643).clone());
    rt::gset(n::G_BBQ_RUST, rt::k(K + 644).clone());
    rt::gset(n::G_BBQ_WINTER, rt::k(K + 645).clone());
    rt::gset(n::G__clean_bbq, rt::def(&SIG__clean_bbq, vec![], self::_clean_bbq));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 646 /* clean-bbq */).clone(), rt::k(K + 647).clone(), rt::g(n::G__clean_bbq), rt::k(K + 648).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 649 /* surface-mark */).clone(), rt::k(K + 650).clone(), rt::k(K + 651).clone(), rt::k(K + 652).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 653 /* skirting-clean */).clone(), rt::k(K + 654).clone(), rt::k(K + 655).clone(), rt::k(K + 656).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 657 /* mark-on-a-wall */).clone(), rt::k(K + 658).clone(), rt::k(K + 659).clone(), rt::k(K + 660).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 661 /* paint-smell */).clone(), rt::k(K + 662).clone(), rt::k(K + 663).clone(), rt::add(rt::k(K + 664), &rt::g_checked(n::G_FOOD_SUBJECT, "FOOD_SUBJECT")?)?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

fn init_3() -> R<()> {
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "extend", &[V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 665 /* bin-maggots */).clone(), rt::k(K + 666).clone(), rt::k(K + 667).clone(), rt::k(K + 668).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 669 /* bath-mat-grip */).clone(), rt::k(K + 670).clone(), rt::k(K + 671).clone(), rt::k(K + 672).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 673 /* bedding-life */).clone(), rt::k(K + 674).clone(), rt::g(n::G__bedding_life), rt::k(K + 675).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 676 /* wood-care */).clone(), rt::k(K + 677).clone(), rt::k(K + 678).clone(), rt::k(K + 679).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?])], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 680 /* bird-mess */).clone(), rt::k(K + 681).clone(), rt::k(K + 682).clone(), rt::k(K + 683).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_OUTSIDE, rt::k(K + 684).clone());
    rt::gset(n::G_OUTSIDE_STAINDOWN, rt::k(K + 685).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 686 /* outside-clean */).clone(), V::tuple(vec![rt::g_checked(n::G_OUTSIDE, "OUTSIDE")?, rt::k(K + 687).clone()]), rt::k(K + 688).clone(), rt::add(&rt::g_checked(n::G_OUTSIDE_STAINDOWN, "OUTSIDE_STAINDOWN")?, rt::k(K + 689))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_SOFT_SURFACE, rt::k(K + 690).clone());
    rt::gset(n::G_SOFT_STAINS, rt::k(K + 691).clone());
    rt::gset(n::G__SOFT_STAIN_WORDS, V::list({ let mut l222: Vec<V> = Vec::new();
    for x223 in rt::iter(&rt::g_checked(n::G_SOFT_STAINS, "SOFT_STAINS")?)? {
    let u224 = rt::unpack(&x223, 2)?;
    let v_words = u224[0].clone();
    let v_reply = u224[1].clone();
    l222.push(V::tuple(vec![v_words.clone(), v_reply.clone()]));
    }
l222 }));
    rt::gset(n::G__a_mark_on_a_soft_surface, rt::def(&SIG__a_mark_on_a_soft_surface, vec![], self::_a_mark_on_a_soft_surface));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 692 /* soft-surface-stain */).clone(), V::tuple(vec![V::tuple({ let mut l225: Vec<V> = Vec::new();
    for x226 in rt::iter(&rt::g_checked(n::G_SOFT_STAINS, "SOFT_STAINS")?)? {
    let u227 = rt::unpack(&x226, 2)?;
    let v_words = u227[0].clone();
    let v__reply = u227[1].clone();
    for x228 in rt::iter(&v_words)? {
    let v_word = x228;
    l225.push(v_word.clone());
    }
    }
l225 }), rt::g_checked(n::G_SOFT_SURFACE, "SOFT_SURFACE")?]), rt::g(n::G__a_mark_on_a_soft_surface), rt::k(K + 693).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_STAIN_ON, rt::k(K + 694).clone());
    rt::gset(n::G_STAIN_GETTING, rt::k(K + 695).clone());
    rt::gset(n::G_STAIN_HAS_A_CARD, rt::k(K + 696).clone());
    rt::gset(n::G_COMES_OFF, rt::k(K + 697).clone());
    rt::gset(n::G_OFF_COMES_OFF, rt::pattern(rt::k(K + 698), &V::Int(0))?);
    rt::gset(n::G__A_MARK_NOUNS, rt::b(B::frozenset, &[rt::add(&rt::add(&V::list({ let mut l229: Vec<V> = Vec::new();
    for x230 in rt::iter(&rt::g_checked(n::G_SOFT_STAINS, "SOFT_STAINS")?)? {
    let u231 = rt::unpack(&x230, 2)?;
    let v_words = u231[0].clone();
    let v__ = u231[1].clone();
    for x232 in rt::iter(&v_words)? {
    let v_word = x232;
    l229.push(v_word.clone());
    }
    }
l229 }), &rt::b(B::list, &[rt::g_checked(n::G_STAIN_HAS_A_CARD, "STAIN_HAS_A_CARD")?], &[])?)?, &rt::k(K + 699).clone())?], &[])?);
    rt::gset(n::G__A_MARK_NAMED, rt::pattern(&rt::add(&rt::add(rt::k(K + 700 /* \\b(?: */), &rt::method(rt::k(K + 701 /* | */), "join", &[rt::b(B::sorted, &[rt::generator({ let mut l233: Vec<V> = Vec::new();
    for x234 in rt::iter(&rt::g_checked(n::G__A_MARK_NOUNS, "_A_MARK_NOUNS")?)? {
    let v_word = x234;
    l233.push(rt::b(B::re_escape, &[v_word.clone()], &[])?);
    }
l233 })], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?)?, rt::k(K + 702 /* )\\b */))?, &V::Int(0))?);
    rt::gset(n::G__A_PRONOUN_BEFORE_OFF, rt::pattern(rt::k(K + 703 /* \\b(?:it|that|this|them|those|these|one)\\s+(?:all\\s+)?off\\b */), &V::Int(0))?);
    rt::gset(n::G__names_a_mark, rt::def(&SIG__names_a_mark, vec![], self::_names_a_mark));
    rt::gset(n::G_LANDED_ON, rt::pattern(rt::k(K + 704), &V::Int(0))?);
    rt::gset(n::G_LANDED_ON_THINGS, rt::bit_or(&rt::b(B::frozenset, &[rt::g_checked(n::G_STAIN_ON, "STAIN_ON")?], &[])?, &rt::b(B::frozenset, &[rt::k(K + 705).clone()], &[])?)?);
    rt::gset(n::G_landed_on_a_thing, rt::def(&SIG_landed_on_a_thing, vec![], self::landed_on_a_thing));
    rt::gset(n::G_not_a_mark_on_a_thing, rt::def(&SIG_not_a_mark_on_a_thing, vec![], self::not_a_mark_on_a_thing));
    rt::gset(n::G__says_how_it_comes_off, rt::def(&SIG__says_how_it_comes_off, vec![], self::_says_how_it_comes_off));
    rt::gset(n::G_A_STATE_OF_A_SURFACE, rt::k(K + 706).clone());
    rt::gset(n::G__stain_nobody_taught_it, rt::def(&SIG__stain_nobody_taught_it, vec![], self::_stain_nobody_taught_it));
    rt::gset(n::G_CHEMICAL_ON_PERSON, rt::k(K + 707).clone());
    rt::gset(n::G_A_PART_OF_A_PERSON, rt::k(K + 708).clone());
    rt::gset(n::G_CHEMICAL_LANDED, rt::k(K + 709).clone());
    rt::gset(n::G__the_chemical_landed_on_a_person, rt::def(&SIG__the_chemical_landed_on_a_person, vec![], self::_the_chemical_landed_on_a_person));
    Ok(())
}

fn init_4() -> R<()> {
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 710 /* chemical-on-skin */).clone(), V::tuple(vec![rt::g_checked(n::G_CHEMICAL_ON_PERSON, "CHEMICAL_ON_PERSON")?, rt::g_checked(n::G_A_PART_OF_A_PERSON, "A_PART_OF_A_PERSON")?]), rt::k(K + 711).clone(), rt::k(K + 712).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_chemical_landed_on_a_person), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 713 /* stain-with-no-card */).clone(), V::tuple(vec![rt::g_checked(n::G_STAIN_ON, "STAIN_ON")?, rt::g_checked(n::G_STAIN_GETTING, "STAIN_GETTING")?]), rt::g(n::G__stain_nobody_taught_it), rt::add(&rt::g_checked(n::G_STAIN_HAS_A_CARD, "STAIN_HAS_A_CARD")?, rt::k(K + 714))?, V::Int(-2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__says_how_it_comes_off), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_MARK_ON_THE_PERSON, rt::add(&rt::g_checked(n::G_A_PART_OF_A_PERSON, "A_PART_OF_A_PERSON")?, rt::k(K + 715))?);
    rt::gset(n::G_A_MARK_WORD, rt::k(K + 716).clone());
    rt::gset(n::G_NOT_A_SKIN_MARK, rt::k(K + 717).clone());
    rt::gset(n::G__a_mark_on_the_person, rt::def(&SIG__a_mark_on_the_person, vec![], self::_a_mark_on_the_person));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 718 /* mark-on-skin */).clone(), V::tuple(vec![rt::g_checked(n::G_MARK_ON_THE_PERSON, "MARK_ON_THE_PERSON")?, rt::g_checked(n::G_STAIN_GETTING, "STAIN_GETTING")?]), rt::g(n::G__stain_nobody_taught_it), rt::add(&rt::add(rt::k(K + 719), &rt::g_checked(n::G_CHEMICAL_ON_PERSON, "CHEMICAL_ON_PERSON")?)?, rt::k(K + 720))?, V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_mark_on_the_person), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 721 /* rust-on-enamel */).clone(), rt::k(K + 722).clone(), rt::k(K + 723).clone(), rt::k(K + 724).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__SEAL_WORTH, rt::pattern(rt::k(K + 725), &V::Int(2))?);
    rt::gset(n::G__SEAL_COST, rt::pattern(rt::k(K + 726 /* \\b(?:cost|costs|price|prices|expensive|cheap)\\b|\\bhow much\\b */), &V::Int(2))?);
    rt::gset(n::G__SEAL_WHEN, rt::pattern(rt::k(K + 727 /* \\b(?:when|how often|how long)\\b */), &V::Int(2))?);
    rt::gset(n::G__SEAL_WHERE, rt::pattern(rt::k(K + 728 /* \\bwhere\\b.*\\b(?:buy|get|shop|stock|stockist)\\b */), &V::Int(2))?);
    rt::gset(n::G__SEAL_THINGS, rt::pattern(rt::k(K + 729), &V::Int(2))?);
    rt::gset(n::G__sealing_grout, rt::def(&SIG__sealing_grout, vec![], self::_sealing_grout));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 730 /* grout-sealing */).clone(), rt::k(K + 731).clone(), rt::g(n::G__sealing_grout), rt::k(K + 732).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

fn init_5() -> R<()> {
    rt::gset(n::G_HOW_OFTEN, rt::k(K + 733).clone());
    'l236: for x235 in rt::iter(&rt::g_checked(n::G_HOW_OFTEN, "HOW_OFTEN")?)? {
        rt::gset(n::G__row, x235);
        let w237 = rt::slice(&rt::g_checked(n::G__row, "_row")?, &V::None, &V::Int(5), &V::None)?;
        let u237 = rt::unpack(&w237, 5)?;
        rt::gset(n::G__id, u237[0].clone());
        rt::gset(n::G__subject, u237[1].clone());
        rt::gset(n::G__job, u237[2].clone());
        rt::gset(n::G__interval, u237[3].clone());
        rt::gset(n::G__not_this, u237[4].clone());
        rt::gset(n::G__bias, if rt::gt(&V::int(rt::len(&rt::g_checked(n::G__row, "_row")?)?), &V::Int(5))? { rt::index(&rt::g_checked(n::G__row, "_row")?, &V::Int(5))? } else { V::Int(1) });
        let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::g_checked(n::G__id, "_id")?, V::tuple(vec![rt::g_checked(n::G__subject, "_subject")?, rt::g_checked(n::G__job, "_job")?, rt::g_checked(n::G_HOW_OFTEN_WORDS, "HOW_OFTEN_WORDS")?]), rt::g_checked(n::G__interval, "_interval")?, rt::g_checked(n::G__not_this, "_not_this")?, rt::g_checked(n::G__bias, "_bias")?, rt::g_checked(n::G_HOW_OFTEN_WORDS, "HOW_OFTEN_WORDS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    }
    rt::gset(n::G_DUST_METHOD_ASK, rt::k(K + 734).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 735 /* dust-method */).clone(), rt::k(K + 736).clone(), rt::k(K + 737).clone(), rt::add(&rt::g_checked(n::G_HOW_OFTEN_WORDS, "HOW_OFTEN_WORDS")?, rt::k(K + 738))?, V::Int(2), rt::g_checked(n::G_DUST_METHOD_ASK, "DUST_METHOD_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok(V::Bool({ let mut r238 = false;
    'g238: for x239 in rt::iter(&rt::g(n::G_DUST_METHOD_ASK))? {
    let v_word = x239;
    if rt::contains(&crate::knowledge::lookup::the_line(&[v_understood.clone()])?, &v_word)? { r238 = true; break 'g238; }
    }
r238 }))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_NOT_A_CLEANING_ASK, rt::pattern(rt::k(K + 739), &V::Int(2))?);
    rt::gset(n::G_QUESTION_SHAPE, rt::pattern(rt::k(K + 740), &V::Int(2))?);
    rt::gset(n::G__not_a_cleaning_ask, rt::def(&SIG__not_a_cleaning_ask, vec![], self::_not_a_cleaning_ask));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 741 /* what-the-standbys-clean */).clone(), rt::k(K + 742).clone(), rt::k(K + 743).clone(), rt::k(K + 744).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_cleaning_ask), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

fn init_6() -> R<()> {
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 745 /* a-cleaning-routine */).clone(), rt::k(K + 746).clone(), rt::k(K + 747).clone(), rt::k(K + 748).clone(), V::Int(3), rt::k(K + 749).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 750 /* whiten-linen */).clone(), rt::k(K + 751).clone(), rt::k(K + 752).clone(), rt::k(K + 753).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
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
