//! Generated from `bot/knowledge/clothing.py` by tools/py2rs.py.
//!
//! Clothes, laundry and looking after yourself: the everyday asks about what we wear.
//!
//! The answers lane owns this domain. Entries are keyed by the garment and the problem (a
//! jumper that shrank, a wine stain, blisters from new shoes) rather than by wording, so one
//! entry answers "how do I get X out of Y", "my Y is ruined" and "can I fix this". The advice
//! is the ordinary version a careful friend gives: what to do first, what not to do, and when
//! to take it to a professional.
//!
//! Most of these lines are read with no topic at all, so the matcher's two-word rule is what
//! keeps the domain honest: a passing mention of a colour or a wedding never gets a canned
//! answer on its own.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 145;
const K: u32 = 13082;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 11747;
    pub const G_A_JOB_LEFT_UNDONE: u32 = 11748;
    pub const G_ASK_ABOUT: u32 = 11749;
    pub const G_A_WEATHER_ASK: u32 = 11750;
    pub const G_a_food_is_being_kept: u32 = 11751;
    pub const G_entry: u32 = 11752;
    pub const G_only_a_container: u32 = 11753;
    pub const G_ANSWERS: u32 = 11754;
    pub const G__NOT_SPECTACLES: u32 = 11755;
    pub const G__LIP_BALM: u32 = 11756;
    pub const G__LIPS_NOT_DRY: u32 = 11757;
    pub const G__LENS_HELP: u32 = 11758;
    pub const G_PUT_ON_OTHER: u32 = 11759;
    pub const G__DEFINITELY_CLOTHES: u32 = 11760;
    pub const G__MEAL_FOR_THE_NIGHT: u32 = 11761;
    pub const G_A_MACHINE_RUNNING_WARM: u32 = 11762;
    pub const G__ZIP_NEEDLE: u32 = 11763;
    pub const G__ZIP_FITTING: u32 = 11764;
    pub const G__ZIP_FAULT: u32 = 11765;
    pub const G__not_fitting_a_zip: u32 = 11766;
    pub const G__the_date_night_is_a_meal: u32 = 11767;
    pub const G_AN_INTERVIEW_IN_A_DRESS_LINE: u32 = 11768;
    pub const G__the_code_is_not_an_interview: u32 = 11769;
    pub const G__put_on_is_clothes: u32 = 11770;
    pub const G__HAIR_LINE: u32 = 11771;
    pub const G__WORN_WORDS: u32 = 11772;
    pub const G__a_hair_line: u32 = 11773;
    pub const G__A_COLOUR_CHOICE: u32 = 11774;
    pub const G__A_CHOICE_FRAME: u32 = 11775;
    pub const G__not_a_colour_choice: u32 = 11776;
    pub const G__not_a_pane: u32 = 11777;
    pub const G__spectacle_glass: u32 = 11778;
    pub const G__GARMENT: u32 = 11779;
    pub const G__IRON_REPLY: u32 = 11780;
    pub const G__iron_shirt: u32 = 11781;
    pub const G__BURN_BEFORE: u32 = 11782;
    pub const G__BLISTER_FIRST: u32 = 11783;
    pub const G__BLISTER_POP: u32 = 11784;
    pub const G__BLISTER_STOP: u32 = 11785;
    pub const G__PREVENT_BLISTER: u32 = 11786;
    pub const G__RUBBING: u32 = 11787;
    pub const G__BREAKING_IN: u32 = 11788;
    pub const G__BLISTER_NAMED: u32 = 11789;
    pub const G__BLISTER_BURN: u32 = 11790;
    pub const G__BLISTER_SORE: u32 = 11791;
    pub const G__BLISTER_CARE: u32 = 11792;
    pub const G__new_shoe_blisters: u32 = 11793;
    pub const G_GLASSES_REPAIR: u32 = 11794;
    pub const G__GLUE_WORDS: u32 = 11795;
    pub const G__GLASSES_WORDS: u32 = 11796;
    pub const G_GLASSES_GLUE: u32 = 11797;
    pub const G__A_DRINKING_GLASS: u32 = 11798;
    pub const G__A_GLASS_OF: u32 = 11799;
    pub const G__the_glass_is_a_drink: u32 = 11800;
    pub const G__glasses_repair: u32 = 11801;
    pub const G__A_FAULTY_MACHINE: u32 = 11802;
    pub const G__SOCKS_FORMAL: u32 = 11803;
    pub const G__SOCKS_CASUAL: u32 = 11804;
    pub const G__SOCKS_COLOUR: u32 = 11805;
    pub const G__SOCKS_BLACK_AND_BROWN: u32 = 11806;
    pub const G__SOCKS_SPORT: u32 = 11807;
    pub const G__socks: u32 = 11808;
    pub const G_NEEDS_SIXTY: u32 = 11809;
    pub const G__MOULD_SOFT: u32 = 11810;
    pub const G__mould_wash: u32 = 11811;
    pub const G__mould_wipe: u32 = 11812;
    pub const G__mould_on_it: u32 = 11813;
    pub const G__conversation_so_far: u32 = 11814;
    pub const G__SAID: u32 = 11815;
    pub const G__the_line: u32 = 11816;
    pub const G__BUYING_WORDS: u32 = 11817;
    pub const G__any_word: u32 = 11818;
    pub const G__said_lately: u32 = 11819;
    pub const G__BOOT_CARE: u32 = 11820;
    pub const G__boots_to_buy: u32 = 11821;
    pub const G__trainers_to_buy: u32 = 11822;
    pub const G__take_up_hem: u32 = 11823;
    pub const G__jeans_to_buy: u32 = 11824;
    pub const G_A_CHILD_REFUSING_A_GARMENT: u32 = 11825;
    pub const G_not_a_fight_about_clothes: u32 = 11826;
    pub const G__child_coat: u32 = 11827;
    pub const G__COAT_FAULT: u32 = 11828;
    pub const G__COAT_BUYING: u32 = 11829;
    pub const G__a_faulty_coat: u32 = 11830;
    pub const G__wash_temperature: u32 = 11831;
    pub const G__STAIN_SAID: u32 = 11832;
    pub const G__engine_oil_stain: u32 = 11833;
    pub const G__NO_BOARD: u32 = 11834;
    pub const G__NO_IRON: u32 = 11835;
    pub const G__no_iron_reply: u32 = 11836;
    pub const G__NO_IRON_TEXT: u32 = 11837;
    pub const G__NO_BOARD_TEXT: u32 = 11838;
    pub const G__ACNE_PRODUCT_WORDS: u32 = 11839;
    pub const G__acne_product_question: u32 = 11840;
    pub const G_GARMENT: u32 = 11841;
    pub const G_NOT_A_GARMENT_SURFACE: u32 = 11842;
    pub const G_STAIN_ASKS: u32 = 11843;
    pub const G__A_SMELL_ON_THE_GARMENT: u32 = 11844;
    pub const G__A_KIT_GARMENT: u32 = 11845;
    pub const G__A_MARK_NOT_A_STAIN: u32 = 11846;
    pub const G__ANTIPERSPIRANT: u32 = 11847;
    pub const G__sweat_mark: u32 = 11848;
    pub const G__TATTOO_INFECTION_AVOID: u32 = 11849;
    pub const G_LAUNDRY_WORDS: u32 = 11850;
    pub const G_BUILDING_WORDS: u32 = 11851;
    pub const G__drying_the_washing: u32 = 11852;
    pub const G__DRY_FLAT_WORDS: u32 = 11853;
    pub const G__DRY_HANGER_WORDS: u32 = 11854;
    pub const G__DRY_FLUFFY_WORDS: u32 = 11855;
    pub const G__DRY_DOWN_WORDS: u32 = 11856;
    pub const G__A_DRYER: u32 = 11857;
    pub const G__the_dryer_at_fault: u32 = 11858;
    pub const G__drying_it: u32 = 11859;
    pub const G_SHINE_OR_SCORCH_TEXT: u32 = 11860;
    pub const G__HAIR_HOME_TAIL: u32 = 11861;
    pub const G__HAIR_HOME_LIGHTER: u32 = 11862;
    pub const G__HAIR_HOME_DARKER: u32 = 11863;
    pub const G__HAIR_HOME_LENGTH: u32 = 11864;
    pub const G__HAIR_HOME_DARK_WORDS: u32 = 11865;
    pub const G__HAIR_HOME_GREY: u32 = 11866;
    pub const G__BAD_COLOUR_WORDS: u32 = 11867;
    pub const G__THE_BAD_CUT: u32 = 11868;
    pub const G__THE_BAD_COLOUR: u32 = 11869;
    pub const G__the_bad_haircut: u32 = 11870;
    pub const G__hair_colour_home: u32 = 11871;
    pub const G_KEPT_IN: u32 = 11872;
    pub const G__the_mould_is_not_on_a_kept_food: u32 = 11873;
    pub const G__LEATHER_PEELING: u32 = 11874;
    pub const G__leather_mark: u32 = 11875;
    pub const G__A_BODY_PART: u32 = 11876;
    pub const G__ONTO_A_PERSON: u32 = 11877;
    pub const G__grease_is_not_a_burn: u32 = 11878;
    pub const G__A_HEIGHT: u32 = 11879;
    pub const G__ON_THE_FEET: u32 = 11880;
    pub const G__A_WEDDING_SHORTAGE: u32 = 11881;
    pub const G__A_NAMED_DRESS_CODE: u32 = 11882;
    pub const G__an_outfit_shortage: u32 = 11883;
    pub const G__A_FIT_OR_A_SIZE: u32 = 11884;
    pub const G__the_line_is_not_about_fit: u32 = 11885;
    pub const G__A_WEIGHT_COMING_OFF: u32 = 11886;
    pub const G__A_WARDROBE_ADVICE: u32 = 11887;
    pub const G__the_size_you_are: u32 = 11888;
    pub const G__the_feet_are_not_a_height: u32 = 11889;
    pub const G_ENTRIES: u32 = 11890;
    pub const G__OWNING_NOT_CHOOSING: u32 = 11891;
    pub const G_GARMENT_FIT: u32 = 11892;
    pub const G__A_USE_OF_A_GARMENT: u32 = 11893;
    pub const G__a_garment_to_choose: u32 = 11894;
    pub const G__garment_words: u32 = 11895;
    pub const G__garment_fit: u32 = 11896;
    pub const G__garment_own: u32 = 11897;
    pub const G_WEAR_ASKS: u32 = 11898;
    pub const G_WEAR_NOT: u32 = 11899;
    pub const G_OCCASION_WEAR: u32 = 11900;
    pub const G__WEATHER_ASKS: u32 = 11901;
    pub const G__WEATHER_WEAR: u32 = 11902;
    pub const G__BOILING_SOMETHING: u32 = 11903;
    pub const G__A_PAN_WORD: u32 = 11904;
    pub const G__A_TIME_ASKED_FOR: u32 = 11905;
    pub const G__TAKING_AND_NOT_DRESSING: u32 = 11906;
    pub const G__DRESSING_WORD: u32 = 11907;
    pub const G__A_COLD_YOU_HAVE: u32 = 11908;
    pub const G__the_weather_is_the_question: u32 = 11909;
    pub const G__OCCASION_PLACES: u32 = 11910;
    pub const G__ENOUGH_FOR_A_GARMENT: u32 = 11911;
    pub const G__WEARABLE_THINGS: u32 = 11912;
    pub const G__the_enough_is_about_a_garment: u32 = 11913;
    pub const G__A_TEMPERATURE: u32 = 11914;
    pub const G__the_temperature_said: u32 = 11915;
    pub const G__dress_for_the_temperature: u32 = 11916;
    pub const G__weather: u32 = 11917;
    pub const G__weather_words: u32 = 11918;
    pub const G__weather_reply: u32 = 11919;
    pub const G__COAT_ASKS: u32 = 11920;
    pub const G__DAY_WORDS: u32 = 11921;
    pub const G__today_is_the_question: u32 = 11922;
    pub const G__occasion: u32 = 11923;
    pub const G__places: u32 = 11924;
    pub const G__reply: u32 = 11925;
    pub const G__WOMENS_UK_TO_EU: u32 = 11926;
    pub const G__WOMENS_UK_TO_US: u32 = 11927;
    pub const G__A_SIZE_SAID: u32 = 11928;
    pub const G__A_SHOE_SIZE: u32 = 11929;
    pub const G__the_size_carried: u32 = 11930;
    pub const G__SIZES_MOVED: u32 = 11931;
    pub const G__LACE_TEACH: u32 = 11932;
    pub const G__LACE_UNDONE: u32 = 11933;
    pub const G__LACE_SKATES: u32 = 11934;
    pub const G__LACE_BOW: u32 = 11935;
    pub const G__LACE_KNOT: u32 = 11936;
    pub const G__LACE_TEACHING: u32 = 11937;
    pub const G__LACE_UNDONE_REPLY: u32 = 11938;
    pub const G__LACE_SKATES_REPLY: u32 = 11939;
    pub const G__LACE_BOW_REPLY: u32 = 11940;
    pub const G__a_lace: u32 = 11941;
}


/// True unless the line is about putting a zip in, which is the sewing card's job.
pub fn _not_fitting_a_zip(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l1: Vec<V> = Vec::new();
    for x2 in rt::iter(rt::k(K + 1))? {
    let v_k = x2;
    l1.push(rt::str(&{ let o3 = rt::get(&v_understood, &v_k)?; if rt::truthy(&o3) { o3 } else { rt::k(K + 2 /*  */).clone() } }));
    }
l1 })?)?;
    if rt::truthy(&rt::method(&rt::g(n::G__ZIP_FAULT), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!(rt::truthy(&rt::method(&rt::g(n::G__ZIP_NEEDLE), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__ZIP_FITTING), "search", &[v_said.clone()], &[])?))));
}
static SIG__not_fitting_a_zip: rt::Sig = rt::Sig { name: "_not_fitting_a_zip", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the date night is a meal: "what should i cook for a date night" is dinner.
///
/// The words that settle it are the cooking ones, said on the line or as a dish named for the
/// night ("date night dinner ideas", "dinner at home"), because "dinner" alone says when, not
/// what was asked for: "what should i wear for a dinner date" is the outfit question.
pub fn _the_date_night_is_a_meal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_flat = V::Undef;
    let mut v_shape = V::Undef;
    v_said = V::list({ let mut l4: Vec<V> = Vec::new();
    for x5 in rt::iter(&{ let o6 = rt::get(&v_understood, rt::k(K + 4 /* words */))?; if rt::truthy(&o6) { o6 } else { rt::k(K + 3).clone() } })? {
    let v_word = x5;
    l4.push(rt::lower(&rt::str(&v_word))?);
    }
l4 });
    v_flat = { let o9 = rt::method(rt::k(K + 0 /*   */), "join", &[v_said.clone()], &[])?; if rt::truthy(&o9) { o9 } else { rt::lower(&rt::str(&{ let o8 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o8) { o8 } else { { let o7 = rt::get(&v_understood, rt::k(K + 5 /* text */))?; if rt::truthy(&o7) { o7 } else { rt::k(K + 2 /*  */).clone() } } } }))? } };
    if { let mut r10 = false;
    'g10: for x11 in rt::iter(&v_said)? {
    let v_word = x11;
    if rt::contains(&rt::g(n::G__MEAL_FOR_THE_NIGHT), &v_word)? { r10 = true; break 'g10; }
    }
r10 } {
        return Ok(V::Bool(false));
    }
    'l13: for x12 in rt::iter(rt::k(K + 7))? {
        v_shape = x12;
        if rt::contains(&v_flat, &v_shape)? {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(true));
}
static SIG__the_date_night_is_a_meal: rt::Sig = rt::Sig { name: "_the_date_night_is_a_meal", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the line is about an interview, which has its own answer in work.py.
pub fn _the_code_is_not_an_interview(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&rt::str(&{ let o15 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o15) { o15 } else { { let o14 = rt::get(&v_understood, rt::k(K + 5 /* text */))?; if rt::truthy(&o14) { o14 } else { rt::k(K + 2 /*  */).clone() } } } }))?)?, rt::k(K + 0 /*   */))?;
    v_clean = rt::b(B::re_sub, &[rt::k(K + 8 /* [^a-z0-9' ]+ */).clone(), rt::k(K + 0 /*   */).clone(), v_clean.clone()], &[])?;
    return Ok(V::Bool(!{ let mut r16 = false;
    'g16: for x17 in rt::iter(&rt::g(n::G_AN_INTERVIEW_IN_A_DRESS_LINE))? {
    let v_word = x17;
    if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 9 /* (?<![a-z0-9]) */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 10 /* (?![a-z0-9]) */))?, v_clean.clone()], &[])?) { r16 = true; break 'g16; }
    }
r16 }));
}
static SIG__the_code_is_not_an_interview: rt::Sig = rt::Sig { name: "_the_code_is_not_an_interview", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when what the line puts on is not clothing (music, the telly, the kettle).
pub fn _put_on_is_clothes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_flat = V::Undef;
    v_said = V::list({ let mut l18: Vec<V> = Vec::new();
    for x19 in rt::iter(&{ let o20 = rt::get(&v_understood, rt::k(K + 4 /* words */))?; if rt::truthy(&o20) { o20 } else { rt::k(K + 3).clone() } })? {
    let v_word = x19;
    l18.push(rt::lower(&rt::str(&v_word))?);
    }
l18 });
    v_flat = rt::method(rt::k(K + 0 /*   */), "join", &[v_said.clone()], &[])?;
    if (!rt::contains(&v_flat, rt::k(K + 11 /* put on */))? && !rt::contains(&v_flat, rt::k(K + 12 /* puts on */))? && !rt::contains(&v_flat, rt::k(K + 13 /* putting on */))?) {
        return Ok(V::Bool(true));
    }
    if { let mut r21 = false;
    'g21: for x22 in rt::iter(&rt::g(n::G__DEFINITELY_CLOTHES))? {
    let v_word = x22;
    if rt::contains(&v_said, &v_word)? { r21 = true; break 'g21; }
    }
r21 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!{ let mut r23 = false;
    'g23: for x24 in rt::iter(&rt::g(n::G_PUT_ON_OTHER))? {
    let v_word = x24;
    if rt::contains(&v_said, &v_word)? { r23 = true; break 'g23; }
    }
r23 }));
}
static SIG__put_on_is_clothes: rt::Sig = rt::Sig { name: "_put_on_is_clothes", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line is about hair rather than a flat, a tyre or a battery.
pub fn _a_hair_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o27 = rt::get(&v_understood, rt::k(K + 14 /* norm_text */))?; if rt::truthy(&o27) { o27 } else { { let o26 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o26) { o26 } else { { let o25 = rt::get(&v_understood, rt::k(K + 5 /* text */))?; if rt::truthy(&o25) { o25 } else { rt::k(K + 2 /*  */).clone() } } } } } }))?;
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__HAIR_LINE), "search", &[rt::add(&rt::add(rt::k(K + 0 /*   */), &v_text)?, rt::k(K + 0 /*   */))?], &[])?)));
}
static SIG__a_hair_line: rt::Sig = rt::Sig { name: "_a_hair_line", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the line is choosing between two colours, so no wash answers it.
pub fn _not_a_colour_choice(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::k(K + 2 /*  */).clone();
    if rt::isa(&v_understood, &[B::dict]) {
        v_said = rt::str(&{ let o30 = rt::get(&v_understood, rt::k(K + 14 /* norm_text */))?; if rt::truthy(&o30) { o30 } else { { let o29 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o29) { o29 } else { { let o28 = rt::get(&v_understood, rt::k(K + 5 /* text */))?; if rt::truthy(&o28) { o28 } else { rt::k(K + 2 /*  */).clone() } } } } } });
    }
    return Ok(V::Bool(!(rt::truthy(&rt::method(&rt::g(n::G__A_COLOUR_CHOICE), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__A_CHOICE_FRAME), "search", &[v_said.clone()], &[])?))));
}
static SIG__not_a_colour_choice: rt::Sig = rt::Sig { name: "_not_a_colour_choice", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The guard form of `_spectacle_glass`, for a row whose reply is a fixed card.
///
/// `guard` is handed the reading and nothing else, so a pane named two turns back is out of
/// reach here; the line itself is what the scratch row is read on too.
pub fn _not_a_pane(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool(!rt::is_none(&self::_spectacle_glass(&[V::dict(rt::Dict::default()), v_understood.clone()])?)));
}
static SIG__not_a_pane: rt::Sig = rt::Sig { name: "_not_a_pane", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The lens answer, unless the glass in the line is a pane or a tumbler rather than glasses.
///
/// The line on its own often does not say which glass it means - "will it scratch the glass" -
/// so the turn before counts too: a chat that has just been about the oven door is not asking
/// about a pair of spectacles.
pub fn _spectacle_glass(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v__pane = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    v__pane = { static SIG: rt::Sig = rt::Sig { name: "_pane", params: &["text"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    v_text = rt::b(B::re_sub, &[rt::k(K + 8 /* [^a-z0-9' ]+ */).clone(), rt::k(K + 0 /*   */).clone(), rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&rt::str(&{ let o32 = v_text.clone(); if rt::truthy(&o32) { o32 } else { rt::k(K + 2 /*  */).clone() } }))?)?, rt::k(K + 0 /*   */))?], &[])?;
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__NOT_SPECTACLES), "search", &[v_text.clone()], &[])?)));
}) };
    if rt::truthy(&rt::call(&v__pane.clone(), &[{ let o34 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o34) { o34 } else { { let o33 = rt::get(&v_understood, rt::k(K + 5 /* text */))?; if rt::truthy(&o33) { o33 } else { rt::k(K + 2 /*  */).clone() } } } }], &[])?) {
        return Ok(V::None);
    }
    v_turns = rt::get(&v_memory, rt::k(K + 15 /* turns */))?;
    if rt::isa(&v_turns, &[B::list]) {
        'l36: for x35 in rt::iter(&rt::slice(&v_turns, &V::Int(-2), &V::None, &V::None)?)? {
            v_turn = x35;
            if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::call(&v__pane.clone(), &[rt::get(&v_turn, rt::k(K + 16 /* user */))?], &[])?)) {
                return Ok(V::None);
            }
        }
    }
    return Ok(rt::g(n::G__LENS_HELP));
}
static SIG__spectacle_glass: rt::Sig = rt::Sig { name: "_spectacle_glass", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A line that says "press" needs something made of cloth to press.
///
/// "press" is the verb for a shirt and also for a team pressing, a coffee press and a
/// newspaper - a line that says "press" with no garment and no iron is not this question.
pub fn _iron_shirt(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::str(&{ let o37 = rt::get(&{ let o39 = v_understood.clone(); if rt::truthy(&o39) { o39 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o37) { o37 } else { rt::k(K + 2 /*  */).clone() } });
    if (rt::truthy(&rt::method(&rt::g(n::G__GARMENT), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::b(B::re_search, &[rt::k(K + 17 /* \\b(?:iron|ironing|steam|crease)\\b */).clone(), v_said.clone()], &[])?)) {
        return Ok(rt::g(n::G__IRON_REPLY));
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG__iron_shirt: rt::Sig = rt::Sig { name: "_iron_shirt", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The rubbed-heel answer, unless this blister is one the burn thread is talking about.
///
/// A scald that blisters and a heel rubbed by new shoes ask the same short question next,
/// "can i pop the blister", and only the line before tells them apart. A burn also gets the
/// "don't pop it" line whenever someone asks about popping, because that is the one fact they
/// need; a new shoe gets the prevention answer unless they ask to pop it.
pub fn _new_shoe_blisters(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_burn = V::Undef;
    let mut v_sore = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said_before = V::Undef;
    v_text = rt::str(&{ let o41 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o41) { o41 } else { { let o40 = rt::get(&v_understood, rt::k(K + 5 /* text */))?; if rt::truthy(&o40) { o40 } else { rt::k(K + 2 /*  */).clone() } } } });
    v_burn = rt::method(&rt::g(n::G__BURN_BEFORE), "search", &[v_text.clone()], &[])?;
    v_sore = rt::method(&rt::g(n::G__BLISTER_SORE), "search", &[v_text.clone()], &[])?;
    v_turns = rt::get(&v_memory, rt::k(K + 15 /* turns */))?;
    if (!rt::truthy(&v_burn) && rt::isa(&v_turns, &[B::list])) {
        'l43: for x42 in rt::iter(&rt::slice(&v_turns, &V::Int(-2), &V::None, &V::None)?)? {
            v_turn = x42;
            v_said_before = if rt::isa(&v_turn, &[B::dict]) { rt::str(&{ let o44 = rt::get(&v_turn, rt::k(K + 16 /* user */))?; if rt::truthy(&o44) { o44 } else { rt::k(K + 2 /*  */).clone() } }) } else { rt::k(K + 2 /*  */).clone() };
            if rt::truthy(&rt::method(&rt::g(n::G__BURN_BEFORE), "search", &[v_said_before.clone()], &[])?) {
                v_burn = V::Bool(true);
            }
            if rt::truthy(&rt::method(&rt::g(n::G__BLISTER_SORE), "search", &[v_said_before.clone()], &[])?) {
                v_sore = V::Bool(true);
            }
        }
    }
    if rt::truthy(&v_burn) {
        return Ok(rt::g(n::G__BLISTER_BURN));
    }
    if rt::truthy(&v_sore) {
        return Ok(rt::g(n::G__BLISTER_CARE));
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 18 /* \\b(?:pop|burst|drain|bust)\\b */).clone(), v_text.clone(), V::Int(2)], &[])?) {
        return Ok(rt::g(n::G__BLISTER_POP));
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 19).clone(), v_text.clone(), V::Int(2)], &[])?) {
        return Ok(rt::g(n::G__BLISTER_POP));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__PREVENT_BLISTER), "search", &[v_text.clone()], &[])?) {
        return Ok(rt::g(n::G__BLISTER_STOP));
    }
    if ((rt::truthy(&rt::method(&rt::g(n::G__RUBBING), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__BREAKING_IN), "search", &[v_text.clone()], &[])?)) && !rt::truthy(&rt::method(&rt::g(n::G__BLISTER_NAMED), "search", &[v_text.clone()], &[])?)) {
        return Ok(rt::g(n::G__BLISTER_STOP));
    }
    return Ok(rt::g(n::G__BLISTER_FIRST));
}
static SIG__new_shoe_blisters: rt::Sig = rt::Sig { name: "_new_shoe_blisters", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// False when the line's "glass" is the one somebody was drinking from.
pub fn _the_glass_is_a_drink(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l45: Vec<V> = Vec::new();
    for x46 in rt::iter(rt::k(K + 20))? {
    let v_key = x46;
    l45.push(rt::str(&{ let o47 = rt::get(&{ let o49 = v_understood.clone(); if rt::truthy(&o49) { o49 } else { V::dict(rt::Dict::default()) } }, &v_key)?; if rt::truthy(&o47) { o47 } else { rt::k(K + 2 /*  */).clone() } }));
    }
l45 })?)?;
    if rt::truthy(&rt::method(&rt::g(n::G__A_GLASS_OF), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__A_DRINKING_GLASS), "search", &[v_said.clone()], &[])?)));
}
static SIG__the_glass_is_a_drink: rt::Sig = rt::Sig { name: "_the_glass_is_a_drink", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The optician answer, or the glue answer when the line is the second half of it.
pub fn _glasses_repair(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_men = V::Undef;
    v_said = rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l50: Vec<V> = Vec::new();
    for x51 in rt::iter(rt::k(K + 20))? {
    let v_key = x51;
    l50.push(rt::str(&{ let o52 = rt::get(&{ let o54 = v_understood.clone(); if rt::truthy(&o54) { o54 } else { V::dict(rt::Dict::default()) } }, &v_key)?; if rt::truthy(&o52) { o52 } else { rt::k(K + 2 /*  */).clone() } }));
    }
l50 })?)?;
    v_men = V::list({ let mut l55: Vec<V> = Vec::new();
    for x56 in rt::iter(&rt::g(n::G__GLUE_WORDS))? {
    let v_word = x56;
    if !rt::contains(&v_said, &v_word)? { continue; }
    l55.push(v_word.clone());
    }
l55 });
    if (rt::truthy(&v_men) && !{ let mut r57 = false;
    'g57: for x58 in rt::iter(&rt::g(n::G__GLASSES_WORDS))? {
    let v_word = x58;
    if rt::contains(&v_said, &v_word)? { r57 = true; break 'g57; }
    }
r57 }) {
        return Ok(rt::g(n::G_GLASSES_GLUE));
    }
    return Ok(rt::g(n::G_GLASSES_REPAIR));
}
static SIG__glasses_repair: rt::Sig = rt::Sig { name: "_glasses_repair", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Dark and long with anything smart, plain and matching the trousers with everything else.
pub fn _socks(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = self::_the_line(&[v_understood.clone()])?;
    if rt::truthy(&rt::method(&rt::g(n::G__SOCKS_SPORT), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 21).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__SOCKS_BLACK_AND_BROWN), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 22).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__SOCKS_FORMAL), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 23).clone());
    }
    if (rt::truthy(&rt::b(B::re_search, &[rt::k(K + 24 /* \\bwhite\\b */).clone(), v_said.clone(), V::Int(2)], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__SOCKS_CASUAL), "search", &[v_said.clone()], &[])?)) {
        return Ok(rt::k(K + 25).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__SOCKS_CASUAL), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__SOCKS_COLOUR), "search", &[v_said.clone()], &[])?)) {
        return Ok(rt::k(K + 26).clone());
    }
    return Ok(rt::k(K + 27).clone());
}
static SIG__socks: rt::Sig = rt::Sig { name: "_socks", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _mould_wash(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    return Ok(rt::k(K + 28).clone());
}
static SIG__mould_wash: rt::Sig = rt::Sig { name: "_mould_wash", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _mould_wipe(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    return Ok(rt::k(K + 29).clone());
}
static SIG__mould_wipe: rt::Sig = rt::Sig { name: "_mould_wipe", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _mould_on_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    v_line = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::b(B::re_sub, &[rt::k(K + 8 /* [^a-z0-9' ]+ */).clone(), rt::k(K + 0 /*   */).clone(), rt::lower(&rt::str(&{ let o62 = rt::get(&{ let o64 = v_understood.clone(); if rt::truthy(&o64) { o64 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o62) { o62 } else { { let o59 = rt::get(&{ let o61 = v_understood.clone(); if rt::truthy(&o61) { o61 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* text */))?; if rt::truthy(&o59) { o59 } else { rt::k(K + 2 /*  */).clone() } } } }))?], &[])?)?, rt::k(K + 0 /*   */))?;
    if { let mut r65 = false;
    'g65: for x66 in rt::iter(&rt::g(n::G__MOULD_SOFT))? {
    let v_word = x66;
    if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 9 /* (?<![a-z0-9]) */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 10 /* (?![a-z0-9]) */))?, v_line.clone()], &[])?) { r65 = true; break 'g65; }
    }
r65 } {
        return Ok(self::_mould_wipe(&[v_memory.clone(), v_understood.clone()])?);
    }
    return Ok(self::_mould_wash(&[v_memory.clone(), v_understood.clone()])?);
}
static SIG__mould_on_it: rt::Sig = rt::Sig { name: "_mould_on_it", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// What the person said in the turns before this one, lower case, as one string.
pub fn _conversation_so_far(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_parts = V::Undef;
    let mut v_one = V::Undef;
    v_parts = V::list(vec![]);
    'l71: for x67 in rt::iter(&{ let o68 = rt::get(&{ let o70 = v_memory.clone(); if rt::truthy(&o70) { o70 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 15 /* turns */))?; if rt::truthy(&o68) { o68 } else { V::list(vec![]) } })? {
        v_one = x67;
        if rt::isa(&v_one, &[B::dict]) {
            let _ = rt::method(&v_parts, "append", &[rt::str(&{ let o72 = rt::get(&v_one, rt::k(K + 16 /* user */))?; if rt::truthy(&o72) { o72 } else { rt::k(K + 2 /*  */).clone() } })], &[])?;
        }
    }
    return Ok(rt::lower(&rt::method(rt::k(K + 0 /*   */), "join", &[v_parts.clone()], &[])?)?);
}
static SIG__conversation_so_far: rt::Sig = rt::Sig { name: "_conversation_so_far", params: &["memory"], positional: 1, vararg: false, kwarg: false };

pub fn _the_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l73: Vec<V> = Vec::new();
    for x74 in rt::iter(&rt::g(n::G__SAID))? {
    let v_key = x74;
    l73.push(rt::str(&{ let o75 = rt::get(&{ let o77 = v_understood.clone(); if rt::truthy(&o77) { o77 } else { V::dict(rt::Dict::default()) } }, &v_key)?; if rt::truthy(&o75) { o75 } else { rt::k(K + 2 /*  */).clone() } }));
    }
l73 })?)?);
}
static SIG__the_line: rt::Sig = rt::Sig { name: "_the_line", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _any_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = a[1].clone();
    return Ok(V::Bool({ let mut r78 = false;
    'g78: for x79 in rt::iter(&v_words)? {
    let v_word = x79;
    if rt::contains(&v_text, &v_word)? { r78 = true; break 'g78; }
    }
r78 }));
}
static SIG__any_word: rt::Sig = rt::Sig { name: "_any_word", params: &["text", "words"], positional: 2, vararg: false, kwarg: false };

/// True when one of the last few lines the person typed says one of these words.
pub fn _said_lately(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_turns = a[2].clone();
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    let _ = rt::import_from(crate::memory::ID, "recent")?;
    'l81: for x80 in rt::iter(&crate::memory::recent(&[v_memory.clone(), v_turns.clone()])?)? {
        v_turn = x80;
        v_line = rt::lower(&rt::str(&{ let o82 = rt::get(&v_turn, rt::k(K + 16 /* user */))?; if rt::truthy(&o82) { o82 } else { rt::k(K + 2 /*  */).clone() } }))?;
        if rt::truthy(&self::_any_word(&[v_line.clone(), v_words.clone()])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__said_lately: rt::Sig = rt::Sig { name: "_said_lately", params: &["memory", "words", "turns"], positional: 3, vararg: false, kwarg: false };

/// The boot for the ground the line names: a wet hill, ice, or just "a boot".
pub fn _boots_to_buy(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    if rt::truthy(&self::_said_lately(&[v_memory.clone(), rt::k(K + 30).clone(), V::Int(3)])?) {
        return Ok(V::None);
    }
    v_said = self::_the_line(&[v_understood.clone()])?;
    if rt::truthy(&self::_any_word(&[v_said.clone(), rt::k(K + 31).clone()])?) {
        return Ok(rt::k(K + 32).clone());
    }
    if rt::truthy(&self::_any_word(&[v_said.clone(), rt::k(K + 33).clone()])?) {
        return Ok(rt::k(K + 34).clone());
    }
    if rt::truthy(&self::_any_word(&[v_said.clone(), rt::k(K + 35).clone()])?) {
        return Ok(rt::k(K + 36).clone());
    }
    if rt::truthy(&self::_any_word(&[v_said.clone(), rt::k(K + 37).clone()])?) {
        return Ok(rt::k(K + 38).clone());
    }
    return Ok(rt::k(K + 39).clone());
}
static SIG__boots_to_buy: rt::Sig = rt::Sig { name: "_boots_to_buy", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A pair for a suit, or the pair that replaces one that has worn through.
pub fn _trainers_to_buy(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = self::_the_line(&[v_understood.clone()])?;
    if rt::truthy(&self::_any_word(&[v_said.clone(), rt::k(K + 40).clone()])?) {
        return Ok(rt::k(K + 41).clone());
    }
    if rt::truthy(&self::_any_word(&[v_said.clone(), rt::k(K + 42).clone()])?) {
        return Ok(rt::k(K + 43).clone());
    }
    return Ok(rt::k(K + 44).clone());
}
static SIG__trainers_to_buy: rt::Sig = rt::Sig { name: "_trainers_to_buy", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The denim method for a pair of jeans, the running stitch for everything else.
pub fn _take_up_hem(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = self::_the_line(&[v_understood.clone()])?;
    if rt::truthy(&self::_any_word(&[v_said.clone(), rt::k(K + 45).clone()])?) {
        return Ok(rt::k(K + 46).clone());
    }
    if rt::truthy(&self::_any_word(&[v_said.clone(), rt::k(K + 47).clone()])?) {
        return Ok(rt::k(K + 48).clone());
    }
    return Ok(rt::k(K + 49).clone());
}
static SIG__take_up_hem: rt::Sig = rt::Sig { name: "_take_up_hem", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Where to look for a cheap pair, or how a pair should fit if no budget is named.
pub fn _jeans_to_buy(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_fit = V::Undef;
    v_said = self::_the_line(&[v_understood.clone()])?;
    v_fit = rt::k(K + 50).clone();
    if rt::truthy(&self::_any_word(&[v_said.clone(), rt::k(K + 51).clone()])?) {
        return Ok(rt::add(&rt::add(rt::k(K + 52), &v_fit)?, rt::k(K + 53))?);
    }
    return Ok(rt::add(&rt::add(rt::k(K + 54), &v_fit)?, rt::k(K + 55))?);
}
static SIG__jeans_to_buy: rt::Sig = rt::Sig { name: "_jeans_to_buy", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// False when the line is a child fighting the clothes, so a buying row stands down.
///
/// Public because bot/knowledge/family.py has the other two rows this shape reaches: the first
/// shoes ("my toddler wont wear his shoes" is the morning fight, not the size of the next pair)
/// and the sibling fight ("my son fights getting dressed" names one child and a wardrobe). The
/// verb-beside-the-garment shape is one shape, so one test serves all three.
pub fn not_a_fight_about_clothes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_A_CHILD_REFUSING_A_GARMENT), "search", &[self::_the_line(&[v_understood.clone()])?], &[])?)));
}
static SIG_not_a_fight_about_clothes: rt::Sig = rt::Sig { name: "not_a_fight_about_clothes", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A coat for a child, with the car-seat warning first when the line mentions a car.
pub fn _child_coat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = self::_the_line(&[v_understood.clone()])?;
    if rt::truthy(&self::_any_word(&[v_said.clone(), rt::k(K + 56).clone()])?) {
        return Ok(rt::k(K + 57).clone());
    }
    if rt::truthy(&self::_any_word(&[v_said.clone(), rt::k(K + 58).clone()])?) {
        return Ok(rt::k(K + 59).clone());
    }
    return Ok(rt::k(K + 60).clone());
}
static SIG__child_coat: rt::Sig = rt::Sig { name: "_child_coat", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line is about a coat that has stopped keeping water out.
pub fn _a_faulty_coat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = self::_the_line(&[v_understood.clone()])?;
    if rt::truthy(&self::_any_word(&[v_said.clone(), rt::g(n::G__COAT_FAULT)])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::truthy(&self::_any_word(&[v_said.clone(), rt::g(n::G__COAT_BUYING)])?)));
}
static SIG__a_faulty_coat: rt::Sig = rt::Sig { name: "_a_faulty_coat", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// What the number on the dial is for, with the verdict on the number asked about first.
///
/// "is 60 degrees too hot for a wash" wants the answer about 60 before the advice about 30, so
/// the card leads with the temperature the line names. With no number in it, it leads with 30,
/// which is the everyday setting and the thing most people are choosing between.
pub fn _wash_temperature(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_line = V::Undef;
    v_said = self::_conversation_so_far(&[v_memory.clone()])?;
    if { let mut r83 = false;
    'g83: for x84 in rt::iter(&rt::g(n::G__A_FAULTY_MACHINE))? {
    let v_word = x84;
    if rt::contains(&v_said, &v_word)? { r83 = true; break 'g83; }
    }
r83 } {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    v_line = self::_the_line(&[v_understood.clone()])?;
    if { let mut r85 = false;
    'g85: for x86 in rt::iter(rt::k(K + 61))? {
    let v_word = x86;
    if rt::contains(&v_line, &v_word)? { r85 = true; break 'g85; }
    }
r85 } {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    if (rt::contains(&v_line, rt::k(K + 62 /* 90 */))? || rt::contains(&v_line, rt::k(K + 63 /* 95 */))?) {
        return Ok(rt::k(K + 64).clone());
    }
    if rt::contains(&v_line, rt::k(K + 65 /* 60 */))? {
        return Ok(rt::k(K + 66).clone());
    }
    if (!{ let mut r87 = false;
    'g87: for x88 in rt::iter(rt::k(K + 67))? {
    let v_number = x88;
    if rt::contains(&v_line, &v_number)? { r87 = true; break 'g87; }
    }
r87 } && rt::truthy(&rt::method(&rt::g(n::G_NEEDS_SIXTY), "search", &[v_line.clone()], &[])?)) {
        return Ok(rt::k(K + 68).clone());
    }
    return Ok(rt::k(K + 69).clone());
}
static SIG__wash_temperature: rt::Sig = rt::Sig { name: "_wash_temperature", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The engine-oil stain answer, or nothing when the conversation is not about a stain.
pub fn _engine_oil_stain(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::join(rt::k(K + 0 /*   */), { let mut l89: Vec<V> = Vec::new();
    for x90 in rt::iter(rt::k(K + 70))? {
    let v_key = x90;
    l89.push(rt::str(&{ let o91 = rt::get(&{ let o93 = v_understood.clone(); if rt::truthy(&o93) { o93 } else { V::dict(rt::Dict::default()) } }, &v_key)?; if rt::truthy(&o91) { o91 } else { rt::k(K + 2 /*  */).clone() } }));
    }
l89 })?;
    if !{ let mut r94 = false;
    'g94: for x95 in rt::iter(&rt::g(n::G__STAIN_SAID))? {
    let v_word = x95;
    if rt::contains(&v_said, &v_word)? { r94 = true; break 'g94; }
    }
r94 } {
        let r96: Result<(), rt::Exc> = 't96: {
            let _ = rt::tr!('t96, rt::import_from(crate::memory::ID, "thread"));
            v_said = rt::tr!('t96, rt::join(rt::k(K + 0 /*   */), { let mut l97: Vec<V> = Vec::new();
            for x98 in rt::tr!('t96, rt::iter(&rt::tr!('t96, crate::memory::thread::user_lines(&[v_memory.clone()])))) {
            let u99 = rt::tr!('t96, rt::unpack(&x98, 2));
            let v_text = u99[0].clone();
            let v__reading = u99[1].clone();
            l97.push(rt::tr!('t96, rt::lower(&v_text)));
            }
l97 }));
            Ok(())
        };
        if let Err(e96) = r96 {
            {
                v_said = rt::k(K + 2 /*  */).clone();
            }
        }
    }
    if !{ let mut r100 = false;
    'g100: for x101 in rt::iter(&rt::g(n::G__STAIN_SAID))? {
    let v_word = x101;
    if rt::contains(&v_said, &v_word)? { r100 = true; break 'g100; }
    }
r100 } {
        return Ok(V::None);
    }
    return Ok(rt::k(K + 71).clone());
}
static SIG__engine_oil_stain: rt::Sig = rt::Sig { name: "_engine_oil_stain", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The crease answer for a line that says the iron is out of the picture, else nothing.
pub fn _no_iron_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::str(&{ let o102 = rt::get(&{ let o104 = v_understood.clone(); if rt::truthy(&o104) { o104 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o102) { o102 } else { rt::k(K + 2 /*  */).clone() } });
    if !rt::truthy(&v_said) {
        v_said = rt::str(&{ let o105 = rt::get(&{ let o107 = v_understood.clone(); if rt::truthy(&o107) { o107 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* text */))?; if rt::truthy(&o105) { o105 } else { rt::k(K + 2 /*  */).clone() } });
    }
    if rt::truthy(&rt::method(&rt::g(n::G__NO_IRON), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G__NO_IRON_TEXT));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__NO_BOARD), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G__NO_BOARD_TEXT));
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG__no_iron_reply: rt::Sig = rt::Sig { name: "_no_iron_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _acne_product_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_words = V::set({ let mut t108 = rt::Set::default();
    for x109 in rt::iter(&{ let o110 = rt::get(&v_understood, rt::k(K + 4 /* words */))?; if rt::truthy(&o110) { o110 } else { rt::k(K + 3).clone() } })? {
    let v_word = x109;
    let y108 = rt::lower(&rt::str(&v_word))?;
    rt::set_put(&mut t108, y108)?;
    }
t108 });
    if !rt::contains(&v_words, rt::k(K + 72 /* acne */))? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::meets(&v_words, &rt::g(n::G__ACNE_PRODUCT_WORDS))?));
}
static SIG__acne_product_question: rt::Sig = rt::Sig { name: "_acne_product_question", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The armpit stain, the whole garment that has gone sour, or the deodorant mark - three jobs.
///
/// "How do I get sweat smell out of gym clothes" wants the wash that takes the smell out of the
/// fabric; "how do i get sweat stains out of a white shirt" wants the paste on the armpits. The
/// same entry answered both with the paste, which does nothing for a top that smells after one
/// wear, so the words that name the smell or the kit get the version for the whole garment.
///
/// A white mark on a dark top is neither: it is antiperspirant sitting on the fibres and it rubs
/// off dry, so washing it is work for nothing. "how do i get deodorant marks off a black top" and
/// "white marks on my black dress from deodorant" are that line.
pub fn _sweat_mark(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_clean = V::Undef;
    v_reading = { let o112 = v_reading.clone(); if rt::truthy(&o112) { o112 } else { V::dict(rt::Dict::default()) } };
    v_said = V::set({ let mut t113 = rt::Set::default();
    for x114 in rt::iter(&{ let o115 = rt::get(&v_reading, rt::k(K + 4 /* words */))?; if rt::truthy(&o115) { o115 } else { V::list(vec![]) } })? {
    let v_word = x114;
    let y113 = rt::lower(&rt::str(&v_word))?;
    rt::set_put(&mut t113, y113)?;
    }
t113 });
    v_clean = rt::lower(&rt::str(&{ let o116 = rt::get(&v_reading, rt::k(K + 6 /* clean */))?; if rt::truthy(&o116) { o116 } else { rt::k(K + 2 /*  */).clone() } }))?;
    if (rt::meets(&v_said, &rt::g(n::G__A_MARK_NOT_A_STAIN))? && rt::meets(&v_said, &rt::g(n::G__ANTIPERSPIRANT))? && !rt::meets(&v_said, &rt::g(n::G__A_SMELL_ON_THE_GARMENT))?) {
        return Ok(rt::k(K + 73).clone());
    }
    if (rt::meets(&v_said, &rt::g(n::G__A_SMELL_ON_THE_GARMENT))? || rt::meets(&v_said, &rt::g(n::G__A_KIT_GARMENT))? || rt::contains(&v_clean, rt::k(K + 74 /* work out */))? || rt::contains(&v_clean, rt::k(K + 75 /* sports kit */))?) {
        return Ok(rt::k(K + 76).clone());
    }
    return Ok(rt::k(K + 77).clone());
}
static SIG__sweat_mark: rt::Sig = rt::Sig { name: "_sweat_mark", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// Whether a line about drying something is about the washing, not the building.
pub fn _drying_the_washing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l117: Vec<V> = Vec::new();
    for x118 in rt::iter(&{ let o119 = rt::get(&{ let o121 = v_understood.clone(); if rt::truthy(&o121) { o121 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* words */))?; if rt::truthy(&o119) { o119 } else { rt::k(K + 3).clone() } })? {
    let v_one = x118;
    l117.push(rt::str(&v_one));
    }
l117 })?)?;
    if !rt::truthy(&v_text) {
        v_text = rt::lower(&rt::str(&{ let o125 = rt::get(&{ let o127 = v_understood.clone(); if rt::truthy(&o127) { o127 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o125) { o125 } else { { let o122 = rt::get(&{ let o124 = v_understood.clone(); if rt::truthy(&o124) { o124 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* text */))?; if rt::truthy(&o122) { o122 } else { rt::k(K + 2 /*  */).clone() } } } }))?;
    }
    if { let mut r128 = false;
    'g128: for x129 in rt::iter(&rt::g(n::G_LAUNDRY_WORDS))? {
    let v_word = x129;
    if rt::contains(&v_text, &v_word)? { r128 = true; break 'g128; }
    }
r128 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!{ let mut r130 = false;
    'g130: for x131 in rt::iter(&rt::g(n::G_BUILDING_WORDS))? {
    let v_word = x131;
    if rt::contains(&v_text, &v_word)? { r130 = true; break 'g130; }
    }
r130 }));
}
static SIG__drying_the_washing: rt::Sig = rt::Sig { name: "_drying_the_washing", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whether the line is a dryer of the person's own that is not drying the load.
pub fn _the_dryer_at_fault(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading_said = a[0].clone();
    if !{ let mut r132 = false;
    'g132: for x133 in rt::iter(&rt::g(n::G__A_DRYER))? {
    let v_name = x133;
    if rt::contains(&v_reading_said, &v_name)? { r132 = true; break 'g132; }
    }
r132 } {
        return Ok(V::Bool(false));
    }
    if (rt::contains(&v_reading_said, rt::k(K + 78 /* hair dryer */))? || rt::contains(&v_reading_said, rt::k(K + 79 /* hairdryer */))?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r134 = false;
    'g134: for x135 in rt::iter(&rt::g(n::G_A_JOB_LEFT_UNDONE))? {
    let v_phrase = x135;
    if rt::contains(&v_reading_said, &v_phrase)? { r134 = true; break 'g134; }
    }
r134 }));
}
static SIG__the_dryer_at_fault: rt::Sig = rt::Sig { name: "_the_dryer_at_fault", params: &["reading_said"], positional: 1, vararg: false, kwarg: false };

/// How to dry the thing the line names, from the one drying card.
pub fn _drying_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_named_down = V::Undef;
    v_words = rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l136: Vec<V> = Vec::new();
    for x137 in rt::iter(&{ let o138 = rt::get(&{ let o140 = v_understood.clone(); if rt::truthy(&o140) { o140 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* words */))?; if rt::truthy(&o138) { o138 } else { rt::k(K + 3).clone() } })? {
    let v_one = x137;
    l136.push(rt::str(&v_one));
    }
l136 })?)?;
    if rt::truthy(&self::_the_dryer_at_fault(&[v_words.clone()])?) {
        let _ = rt::import_from(crate::knowledge::home::ID, "_dryer_heat")?;
        return Ok(crate::knowledge::home::_dryer_heat(&[v_memory.clone(), v_understood.clone()])?);
    }
    v_named_down = { let o145 = V::Bool({ let mut r146 = false;
    'g146: for x147 in rt::iter(&rt::g(n::G__DRY_DOWN_WORDS))? {
    let v_word = x147;
    if rt::contains(&v_words, &v_word)? { r146 = true; break 'g146; }
    }
r146 }); if rt::truthy(&o145) { o145 } else { V::Bool((rt::contains(&rt::split(&v_words)?, rt::k(K + 81 /* down */))? && { let mut r143 = false;
    'g143: for x144 in rt::iter(rt::k(K + 80))? {
    let v_word = x144;
    if rt::contains(&v_words, &v_word)? { r143 = true; break 'g143; }
    }
r143 })) } };
    if rt::truthy(&v_named_down) {
        return Ok(rt::k(K + 82).clone());
    }
    if { let mut r148 = false;
    'g148: for x149 in rt::iter(&rt::g(n::G__DRY_HANGER_WORDS))? {
    let v_word = x149;
    if rt::contains(&v_words, &v_word)? { r148 = true; break 'g148; }
    }
r148 } {
        return Ok(rt::k(K + 83).clone());
    }
    if { let mut r150 = false;
    'g150: for x151 in rt::iter(&rt::g(n::G__DRY_FLAT_WORDS))? {
    let v_word = x151;
    if rt::contains(&v_words, &v_word)? { r150 = true; break 'g150; }
    }
r150 } {
        return Ok(rt::k(K + 84).clone());
    }
    if { let mut r152 = false;
    'g152: for x153 in rt::iter(&rt::g(n::G__DRY_FLUFFY_WORDS))? {
    let v_word = x153;
    if rt::contains(&v_words, &v_word)? { r152 = true; break 'g152; }
    }
r152 } {
        return Ok(rt::k(K + 85).clone());
    }
    return Ok(rt::k(K + 86).clone());
}
static SIG__drying_it: rt::Sig = rt::Sig { name: "_drying_it", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The cut answer or the colour answer, whichever they complained about.
pub fn _the_bad_haircut(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    if rt::truthy(&self::_any_word(&[self::_the_line(&[v_understood.clone()])?, rt::g(n::G__BAD_COLOUR_WORDS)])?) {
        return Ok(rt::g(n::G__THE_BAD_COLOUR));
    }
    return Ok(rt::g(n::G__THE_BAD_CUT));
}
static SIG__the_bad_haircut: rt::Sig = rt::Sig { name: "_the_bad_haircut", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// How to dye at home, where darker and lighter are not the same warning.
///
/// "pick a shade within two of your own" is the right first sentence for going lighter and the
/// wrong one for `how do i dye my hair black`, which is going the other way and cannot go
/// brassy. The rest of the card is the same advice, so only the opening sentence changes.
pub fn _hair_colour_home(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = self::_the_line(&[v_understood.clone()])?;
    if (rt::contains(&v_said, rt::k(K + 87 /* how long */))? || rt::contains(&v_said, rt::k(K + 88 /* how many minutes */))? || rt::contains(&v_said, rt::k(K + 89 /* leave it on */))? || rt::contains(&v_said, rt::k(K + 90 /* leave on for */))?) {
        if !rt::truthy(&self::_any_word(&[v_said.clone(), rt::k(K + 91).clone()])?) {
            return Ok(rt::g(n::G__HAIR_HOME_LENGTH));
        }
    }
    if rt::truthy(&self::_any_word(&[v_said.clone(), rt::k(K + 92).clone()])?) {
        return Ok(rt::add(&rt::g(n::G__HAIR_HOME_GREY), &rt::g(n::G__HAIR_HOME_TAIL))?);
    }
    if (rt::truthy(&self::_any_word(&[v_said.clone(), rt::g(n::G__HAIR_HOME_DARK_WORDS)])?) && !rt::truthy(&self::_any_word(&[v_said.clone(), rt::k(K + 93).clone()])?)) {
        return Ok(rt::add(&rt::g(n::G__HAIR_HOME_DARKER), &rt::g(n::G__HAIR_HOME_TAIL))?);
    }
    return Ok(rt::add(&rt::g(n::G__HAIR_HOME_LIGHTER), &rt::g(n::G__HAIR_HOME_TAIL))?);
}
static SIG__hair_colour_home: rt::Sig = rt::Sig { name: "_hair_colour_home", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Whether the mould in the line is on something a bag or a drawer holds, not on cloth.
pub fn _the_mould_is_not_on_a_kept_food(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool(!(rt::truthy(&crate::knowledge::lookup::a_food_is_being_kept(&[v_understood.clone()])?) && rt::truthy(&crate::knowledge::lookup::only_a_container(&[v_understood.clone(), rt::add(&rt::g(n::G_KEPT_IN), rt::k(K + 94))?])?))));
}
static SIG__the_mould_is_not_on_a_kept_food: rt::Sig = rt::Sig { name: "_the_mould_is_not_on_a_kept_food", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A scuff is cream and a cloth; leather that is peeling has lost the finish itself.
pub fn _leather_mark(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_line = V::Undef;
    v_line = rt::lower(&rt::str(&{ let o157 = rt::get(&{ let o159 = v_reading.clone(); if rt::truthy(&o159) { o159 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o157) { o157 } else { { let o154 = rt::get(&{ let o156 = v_reading.clone(); if rt::truthy(&o156) { o156 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* text */))?; if rt::truthy(&o154) { o154 } else { rt::k(K + 2 /*  */).clone() } } } }))?;
    if { let mut r160 = false;
    'g160: for x161 in rt::iter(&rt::g(n::G__LEATHER_PEELING))? {
    let v_word = x161;
    if rt::contains(&v_line, &v_word)? { r160 = true; break 'g160; }
    }
r160 } {
        return Ok(rt::k(K + 95).clone());
    }
    return Ok(rt::k(K + 96).clone());
}
static SIG__leather_mark: rt::Sig = rt::Sig { name: "_leather_mark", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// False when the fat landed on a person, which is a scald and not a stain.
pub fn _grease_is_not_a_burn(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_understood = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_text = rt::lower(&rt::str(&{ let o164 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o164) { o164 } else { { let o163 = rt::get(&v_understood, rt::k(K + 5 /* text */))?; if rt::truthy(&o163) { o163 } else { rt::k(K + 2 /*  */).clone() } } } }))?;
    if !rt::truthy(&rt::method(&rt::g(n::G__A_BODY_PART), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!{ let mut r165 = false;
    'g165: for x166 in rt::iter(&rt::g(n::G__ONTO_A_PERSON))? {
    let v_word = x166;
    if rt::contains(&v_text, &v_word)? { r165 = true; break 'g165; }
    }
r165 }));
}
static SIG__grease_is_not_a_burn: rt::Sig = rt::Sig { name: "_grease_is_not_a_burn", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True to keep the wedding-outfit row: the line has nothing to wear or asks for ideas.
pub fn _an_outfit_shortage(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    v_text = rt::join(rt::k(K + 0 /*   */), { let mut l167: Vec<V> = Vec::new();
    for x168 in rt::iter(rt::k(K + 97))? {
    let v_key = x168;
    l167.push(rt::str(&{ let o169 = rt::get(&{ let o171 = v_understood.clone(); if rt::truthy(&o171) { o171 } else { V::dict(rt::Dict::default()) } }, &v_key)?; if rt::truthy(&o169) { o169 } else { rt::k(K + 2 /*  */).clone() } }));
    }
l167 })?;
    v_words = { let o172 = rt::get(&{ let o174 = v_understood.clone(); if rt::truthy(&o174) { o174 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* words */))?; if rt::truthy(&o172) { o172 } else { rt::k(K + 3).clone() } };
    v_text = rt::lower(&rt::add(&rt::add(&v_text, rt::k(K + 0 /*   */))?, &rt::join(rt::k(K + 0 /*   */), { let mut l175: Vec<V> = Vec::new();
    for x176 in rt::iter(&v_words)? {
    let v_word = x176;
    l175.push(rt::str(&v_word));
    }
l175 })?)?)?;
    if rt::truthy(&rt::method(&rt::g(n::G__A_NAMED_DRESS_CODE), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_WEDDING_SHORTAGE), "search", &[v_text.clone()], &[])?)));
}
static SIG__an_outfit_shortage: rt::Sig = rt::Sig { name: "_an_outfit_shortage", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True to keep the ironing row: the line is about creases, not about a size.
pub fn _the_line_is_not_about_fit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    v_text = rt::join(rt::k(K + 0 /*   */), { let mut l177: Vec<V> = Vec::new();
    for x178 in rt::iter(rt::k(K + 97))? {
    let v_key = x178;
    l177.push(rt::str(&{ let o179 = rt::get(&{ let o181 = v_understood.clone(); if rt::truthy(&o181) { o181 } else { V::dict(rt::Dict::default()) } }, &v_key)?; if rt::truthy(&o179) { o179 } else { rt::k(K + 2 /*  */).clone() } }));
    }
l177 })?;
    v_words = { let o182 = rt::get(&{ let o184 = v_understood.clone(); if rt::truthy(&o184) { o184 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* words */))?; if rt::truthy(&o182) { o182 } else { rt::k(K + 3).clone() } };
    v_text = rt::lower(&rt::add(&rt::add(&v_text, rt::k(K + 0 /*   */))?, &rt::join(rt::k(K + 0 /*   */), { let mut l185: Vec<V> = Vec::new();
    for x186 in rt::iter(&v_words)? {
    let v_word = x186;
    l185.push(rt::str(&v_word));
    }
l185 })?)?)?;
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__A_FIT_OR_A_SIZE), "search", &[v_text.clone()], &[])?)));
}
static SIG__the_line_is_not_about_fit: rt::Sig = rt::Sig { name: "_the_line_is_not_about_fit", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The restocking advice, with the weight check in front when the weight came off alone.
pub fn _the_size_you_are(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = self::_the_line(&[v_understood.clone()])?;
    if rt::truthy(&rt::method(&rt::g(n::G__A_WEIGHT_COMING_OFF), "search", &[rt::add(&rt::add(rt::k(K + 0 /*   */), &v_said)?, rt::k(K + 0 /*   */))?], &[])?) {
        return Ok(rt::add(&rt::add(rt::k(K + 98), &rt::lower(&rt::index(&rt::g(n::G__A_WARDROBE_ADVICE), &V::Int(0))?)?)?, &rt::slice(&rt::g(n::G__A_WARDROBE_ADVICE), &V::Int(1), &V::None, &V::None)?)?);
    }
    return Ok(rt::g(n::G__A_WARDROBE_ADVICE));
}
static SIG__the_size_you_are: rt::Sig = rt::Sig { name: "_the_size_you_are", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True to keep a feet row: the line is not just measuring somebody.
pub fn _the_feet_are_not_a_height(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    v_text = rt::join(rt::k(K + 0 /*   */), { let mut l187: Vec<V> = Vec::new();
    for x188 in rt::iter(rt::k(K + 97))? {
    let v_key = x188;
    l187.push(rt::str(&{ let o189 = rt::get(&{ let o191 = v_understood.clone(); if rt::truthy(&o191) { o191 } else { V::dict(rt::Dict::default()) } }, &v_key)?; if rt::truthy(&o189) { o189 } else { rt::k(K + 2 /*  */).clone() } }));
    }
l187 })?;
    v_words = { let o192 = rt::get(&{ let o194 = v_understood.clone(); if rt::truthy(&o194) { o194 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* words */))?; if rt::truthy(&o192) { o192 } else { rt::k(K + 3).clone() } };
    v_text = rt::lower(&rt::add(&rt::add(&v_text, rt::k(K + 0 /*   */))?, &rt::join(rt::k(K + 0 /*   */), { let mut l195: Vec<V> = Vec::new();
    for x196 in rt::iter(&v_words)? {
    let v_word = x196;
    l195.push(rt::str(&v_word));
    }
l195 })?)?)?;
    if !rt::truthy(&rt::method(&rt::g(n::G__A_HEIGHT), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__ON_THE_FEET), "search", &[v_text.clone()], &[])?)));
}
static SIG__the_feet_are_not_a_height: rt::Sig = rt::Sig { name: "_the_feet_are_not_a_height", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The use's answer when the chat named one, and the garment's fit points otherwise.
pub fn _a_garment_to_choose(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_fit = a[0].clone();
    let mut v_answer = V::Undef;
    v_answer = { static SIG: rt::Sig = rt::Sig { name: "answer", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; let v_fit = v_fit.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_reply = V::Undef;
    'l198: for x197 in rt::iter(&rt::g(n::G__A_USE_OF_A_GARMENT))? {
        let w199 = x197;
        let u199 = rt::unpack(&w199, 2)?;
        v_words = u199[0].clone();
        v_reply = u199[1].clone();
        if rt::truthy(&self::_said_lately(&[v_memory.clone(), v_words.clone(), V::Int(4)])?) {
            return Ok(v_reply.clone());
        }
    }
    return Ok(v_fit.clone());
}) };
    return Ok(v_answer.clone());
}
static SIG__a_garment_to_choose: rt::Sig = rt::Sig { name: "_a_garment_to_choose", params: &["fit"], positional: 1, vararg: false, kwarg: false };

/// False when the weather word in the line is the ailment or the setting of a trip.
pub fn _the_weather_is_the_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    if !rt::truthy(&self::_put_on_is_clothes(&[v_understood.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_said = rt::join(rt::k(K + 0 /*   */), { let mut l200: Vec<V> = Vec::new();
    for x201 in rt::iter(&{ let o202 = rt::get(&v_understood, rt::k(K + 4 /* words */))?; if rt::truthy(&o202) { o202 } else { rt::k(K + 3).clone() } })? {
    let v_word = x201;
    l200.push(rt::lower(&rt::str(&v_word))?);
    }
l200 })?;
    if rt::truthy(&rt::method(&rt::g(n::G__A_COLD_YOU_HAVE), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__BOILING_SOMETHING), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__A_TIME_ASKED_FOR), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__A_PAN_WORD), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if !rt::contains(&rt::g(n::G__TAKING_AND_NOT_DRESSING), &rt::str(&{ let o203 = rt::get(&v_understood, rt::k(K + 99 /* topic */))?; if rt::truthy(&o203) { o203 } else { rt::k(K + 2 /*  */).clone() } }))? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__DRESSING_WORD), "search", &[v_said.clone()], &[])?)));
}
static SIG__the_weather_is_the_question: rt::Sig = rt::Sig { name: "_the_weather_is_the_question", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks whether it is <weather> enough for something you wear.
pub fn _the_enough_is_about_a_garment(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::join(rt::k(K + 0 /*   */), { let mut l204: Vec<V> = Vec::new();
    for x205 in rt::iter(&{ let o206 = rt::get(&v_understood, rt::k(K + 4 /* words */))?; if rt::truthy(&o206) { o206 } else { rt::k(K + 3).clone() } })? {
    let v_word = x205;
    l204.push(rt::lower(&rt::str(&v_word))?);
    }
l204 })?;
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__ENOUGH_FOR_A_GARMENT), "search", &[v_said.clone()], &[])?)));
}
static SIG__the_enough_is_about_a_garment: rt::Sig = rt::Sig { name: "_the_enough_is_about_a_garment", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The number of degrees the line names, or None.
pub fn _the_temperature_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_found = V::Undef;
    v_line = rt::lower(&rt::str(&{ let o210 = rt::get(&{ let o212 = v_understood.clone(); if rt::truthy(&o212) { o212 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o210) { o210 } else { { let o207 = rt::get(&{ let o209 = v_understood.clone(); if rt::truthy(&o209) { o209 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* text */))?; if rt::truthy(&o207) { o207 } else { rt::k(K + 2 /*  */).clone() } } } }))?;
    v_found = rt::method(&rt::g(n::G__A_TEMPERATURE), "search", &[v_line.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    let r213: Result<(), rt::Exc> = 't213: {
        return Ok(rt::tr!('t213, rt::b(B::int, &[rt::tr!('t213, rt::method(&v_found, "group", &[V::Int(1)], &[]))], &[])));
        Ok(())
    };
    if let Err(e213) = r213 {
        if e213.is(&[rt::Kind::ValueError]) {
            return Ok(V::None);
        } else
        {
        return Err(e213);
        }
    }
    unreachable!();
}
static SIG__the_temperature_said: rt::Sig = rt::Sig { name: "_the_temperature_said", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// What to put on for the number of degrees the line names.
pub fn _dress_for_the_temperature(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_degrees = V::Undef;
    v_degrees = self::_the_temperature_said(&[v_understood.clone()])?;
    if (rt::is_none(&v_degrees) || rt::ge(&v_degrees, &V::Int(24))?) {
        return Ok(rt::k(K + 100).clone());
    }
    if rt::le(&v_degrees, &V::Int(6))? {
        return Ok(rt::k(K + 101).clone());
    }
    return Ok(rt::k(K + 102).clone());
}
static SIG__dress_for_the_temperature: rt::Sig = rt::Sig { name: "_dress_for_the_temperature", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// False when the day word belongs to a job, a school or a bed rather than to the weather.
pub fn _today_is_the_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    if !rt::truthy(&self::_put_on_is_clothes(&[v_understood.clone()])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__today_is_the_question: rt::Sig = rt::Sig { name: "_today_is_the_question", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The size the person said a line or two ago, converted to the country they now name.
pub fn _the_size_carried(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_said = V::Undef;
    let mut v_sizes = V::Undef;
    let mut v_number = V::Undef;
    let _ = rt::import_from(crate::memory::ID, "recent")?;
    v_line = self::_the_line(&[v_understood.clone()])?;
    v_said = rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l214: Vec<V> = Vec::new();
    for x215 in rt::iter(&crate::memory::recent(&[v_memory.clone(), V::Int(3)])?)? {
    let v_turn = x215;
    l214.push(rt::str(&{ let o216 = rt::get(&v_turn, rt::k(K + 16 /* user */))?; if rt::truthy(&o216) { o216 } else { rt::k(K + 2 /*  */).clone() } }));
    }
l214 })?)?;
    v_sizes = rt::method(&rt::g(n::G__A_SIZE_SAID), "findall", &[v_said.clone()], &[])?;
    if !rt::truthy(&v_sizes) {
        return Ok(V::None);
    }
    v_number = rt::b(B::int, &[rt::index(&v_sizes, &V::Int(-1))?], &[])?;
    if rt::truthy(&self::_any_word(&[v_said.clone(), rt::g(n::G__A_SHOE_SIZE)])?) {
        return Ok(V::None);
    }
    if !rt::contains(&rt::g(n::G__WOMENS_UK_TO_EU), &v_number)? {
        return Ok(V::None);
    }
    if rt::truthy(&self::_any_word(&[v_line.clone(), rt::k(K + 103).clone()])?) {
        return Ok({ let mut s217 = String::new(); s217.push_str("A UK "); rt::push_str(&mut s217, &v_number); s217.push_str(" is a US "); rt::push_str(&mut s217, &rt::index(&rt::g(n::G__WOMENS_UK_TO_US), &v_number)?); s217.push_str(" - that is the women's conversion, and men's clothes go by chest size instead. A size is only a starting point either way: it drifts a whole step between brands, so go by the brand's own size guide and your measurements rather than the label."); V::from(s217) });
    }
    return Ok({ let mut s218 = String::new(); s218.push_str("A UK "); rt::push_str(&mut s218, &v_number); s218.push_str(" is a European "); rt::push_str(&mut s218, &rt::index(&rt::g(n::G__WOMENS_UK_TO_EU), &v_number)?); s218.push_str(" in women's clothes, and a US "); rt::push_str(&mut s218, &rt::index(&rt::g(n::G__WOMENS_UK_TO_US), &v_number)?); s218.push_str(". Men's clothes go by chest size instead: 36 in chest is EU 46, 38 is 48, 40 is 50, 42 is 52. Sizes drift a whole step between brands, so check the brand's own size guide as well."); V::from(s218) });
}
static SIG__the_size_carried: rt::Sig = rt::Sig { name: "_the_size_carried", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The lace card: the knot, teaching it, keeping it tied, skates, or a ribbon bow.
pub fn _a_lace(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_text = V::Undef;
    let mut v_has = V::Undef;
    v_words = V::list({ let mut l219: Vec<V> = Vec::new();
    for x220 in rt::iter(&{ let o221 = rt::get(&v_understood, rt::k(K + 4 /* words */))?; if rt::truthy(&o221) { o221 } else { rt::k(K + 3).clone() } })? {
    let v_word = x220;
    l219.push(rt::lower(&rt::str(&v_word))?);
    }
l219 });
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[v_words.clone()], &[])?;
    v_has = { static SIG: rt::Sig = rt::Sig { name: "has", params: &["options"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_text = v_text.clone(); let v_words = v_words.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_options = a[0].clone();
    return Ok(V::Bool({ let mut r222 = false;
    'g222: for x223 in rt::iter(&v_options)? {
    let v_option = x223;
    if (rt::contains(&v_words, &v_option)? || rt::contains(&v_text, &v_option)?) { r222 = true; break 'g222; }
    }
r222 }));
}) };
    if (rt::truthy(&rt::call(&v_has.clone(), &[rt::g(n::G__LACE_TEACH)], &[])?) && !rt::truthy(&rt::call(&v_has.clone(), &[rt::g(n::G__LACE_SKATES)], &[])?)) {
        return Ok(rt::g(n::G__LACE_TEACHING));
    }
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::g(n::G__LACE_BOW)], &[])?) {
        return Ok(rt::g(n::G__LACE_BOW_REPLY));
    }
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::g(n::G__LACE_SKATES)], &[])?) {
        return Ok(rt::g(n::G__LACE_SKATES_REPLY));
    }
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::g(n::G__LACE_UNDONE)], &[])?) {
        return Ok(rt::g(n::G__LACE_UNDONE_REPLY));
    }
    return Ok(rt::g(n::G__LACE_KNOT));
}
static SIG__a_lace: rt::Sig = rt::Sig { name: "_a_lace", params: &["understood"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_A_JOB_LEFT_UNDONE, rt::import_from(crate::knowledge::wording::ID, "A_JOB_LEFT_UNDONE")?);
    rt::gset(n::G_ASK_ABOUT, rt::import_from(crate::knowledge::lookup::ID, "ASK_ABOUT")?);
    rt::gset(n::G_A_WEATHER_ASK, rt::import_from(crate::knowledge::lookup::ID, "A_WEATHER_ASK")?);
    rt::gset(n::G_a_food_is_being_kept, rt::import_from(crate::knowledge::lookup::ID, "a_food_is_being_kept")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_only_a_container, rt::import_from(crate::knowledge::lookup::ID, "only_a_container")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 104).clone());
    rt::gset(n::G__NOT_SPECTACLES, rt::pattern(rt::k(K + 105), &V::Int(0))?);
    rt::gset(n::G__LIP_BALM, rt::k(K + 106).clone());
    rt::gset(n::G__LIPS_NOT_DRY, rt::k(K + 107).clone());
    rt::gset(n::G__LENS_HELP, rt::k(K + 108).clone());
    rt::gset(n::G_PUT_ON_OTHER, rt::b(B::frozenset, &[rt::k(K + 109).clone()], &[])?);
    rt::gset(n::G__DEFINITELY_CLOTHES, rt::k(K + 110).clone());
    rt::gset(n::G__MEAL_FOR_THE_NIGHT, rt::b(B::frozenset, &[rt::k(K + 111).clone()], &[])?);
    rt::gset(n::G_A_MACHINE_RUNNING_WARM, rt::k(K + 112).clone());
    rt::gset(n::G__ZIP_NEEDLE, rt::pattern(rt::k(K + 113), &V::Int(0))?);
    rt::gset(n::G__ZIP_FITTING, rt::pattern(rt::k(K + 114), &V::Int(0))?);
    rt::gset(n::G__ZIP_FAULT, rt::pattern(rt::k(K + 115), &V::Int(0))?);
    rt::gset(n::G__not_fitting_a_zip, rt::def(&SIG__not_fitting_a_zip, vec![], self::_not_fitting_a_zip));
    rt::gset(n::G__the_date_night_is_a_meal, rt::def(&SIG__the_date_night_is_a_meal, vec![], self::_the_date_night_is_a_meal));
    rt::gset(n::G_AN_INTERVIEW_IN_A_DRESS_LINE, rt::k(K + 116).clone());
    rt::gset(n::G__the_code_is_not_an_interview, rt::def(&SIG__the_code_is_not_an_interview, vec![], self::_the_code_is_not_an_interview));
    rt::gset(n::G__put_on_is_clothes, rt::def(&SIG__put_on_is_clothes, vec![], self::_put_on_is_clothes));
    rt::gset(n::G__HAIR_LINE, rt::pattern(rt::k(K + 117), &V::Int(0))?);
    rt::gset(n::G__WORN_WORDS, rt::k(K + 118).clone());
    rt::gset(n::G__a_hair_line, rt::def(&SIG__a_hair_line, vec![], self::_a_hair_line));
    rt::gset(n::G__A_COLOUR_CHOICE, rt::pattern(rt::k(K + 119), &V::Int(2))?);
    rt::gset(n::G__A_CHOICE_FRAME, rt::pattern(rt::k(K + 120), &V::Int(2))?);
    rt::gset(n::G__not_a_colour_choice, rt::def(&SIG__not_a_colour_choice, vec![], self::_not_a_colour_choice));
    rt::gset(n::G__not_a_pane, rt::def(&SIG__not_a_pane, vec![], self::_not_a_pane));
    rt::gset(n::G__spectacle_glass, rt::def(&SIG__spectacle_glass, vec![], self::_spectacle_glass));
    rt::gset(n::G__GARMENT, rt::pattern(rt::k(K + 121), &V::Int(0))?);
    rt::gset(n::G__IRON_REPLY, rt::k(K + 122).clone());
    rt::gset(n::G__iron_shirt, rt::def(&SIG__iron_shirt, vec![], self::_iron_shirt));
    rt::gset(n::G__BURN_BEFORE, rt::pattern(rt::k(K + 123), &V::Int(2))?);
    rt::gset(n::G__BLISTER_FIRST, rt::k(K + 124).clone());
    rt::gset(n::G__BLISTER_POP, rt::k(K + 125).clone());
    rt::gset(n::G__BLISTER_STOP, rt::k(K + 126).clone());
    rt::gset(n::G__PREVENT_BLISTER, rt::pattern(rt::k(K + 127), &V::Int(2))?);
    rt::gset(n::G__RUBBING, rt::pattern(rt::k(K + 128 /* \\b(?:rub|rubs|rubbing|rubbed|chafe|chafes|chafed|chafing)\\b */), &V::Int(2))?);
    rt::gset(n::G__BREAKING_IN, rt::pattern(rt::k(K + 129), &V::Int(2))?);
    rt::gset(n::G__BLISTER_NAMED, rt::pattern(rt::k(K + 130), &V::Int(2))?);
    rt::gset(n::G__BLISTER_BURN, rt::k(K + 131).clone());
    rt::gset(n::G__BLISTER_SORE, rt::pattern(rt::k(K + 132), &V::Int(2))?);
    rt::gset(n::G__BLISTER_CARE, rt::k(K + 133).clone());
    rt::gset(n::G__new_shoe_blisters, rt::def(&SIG__new_shoe_blisters, vec![], self::_new_shoe_blisters));
    rt::gset(n::G_GLASSES_REPAIR, rt::k(K + 134).clone());
    rt::gset(n::G__GLUE_WORDS, rt::k(K + 135).clone());
    rt::gset(n::G__GLASSES_WORDS, rt::k(K + 136).clone());
    rt::gset(n::G_GLASSES_GLUE, rt::k(K + 137).clone());
    rt::gset(n::G__A_DRINKING_GLASS, rt::pattern(rt::k(K + 138 /* \\b(?:my|a|the|this|that|another)\\s+glass\\b(?!\\s*of\\b) */), &V::Int(2))?);
    rt::gset(n::G__A_GLASS_OF, rt::pattern(rt::k(K + 139 /* \\bglasses\\b|\\bspectacles\\b|\\bspecs\\b|\\beyeglasses\\b */), &V::Int(2))?);
    rt::gset(n::G__the_glass_is_a_drink, rt::def(&SIG__the_glass_is_a_drink, vec![], self::_the_glass_is_a_drink));
    rt::gset(n::G__glasses_repair, rt::def(&SIG__glasses_repair, vec![], self::_glasses_repair));
    rt::gset(n::G__A_FAULTY_MACHINE, rt::k(K + 140).clone());
    rt::gset(n::G__SOCKS_FORMAL, rt::pattern(rt::k(K + 141), &V::Int(2))?);
    rt::gset(n::G__SOCKS_CASUAL, rt::pattern(rt::k(K + 142), &V::Int(2))?);
    rt::gset(n::G__SOCKS_COLOUR, rt::pattern(rt::k(K + 143 /* \\b(?:brown|black|navy|grey|gray|white|tan|blue|beige)\\b */), &V::Int(2))?);
    rt::gset(n::G__SOCKS_BLACK_AND_BROWN, rt::pattern(rt::k(K + 144 /* \\bblack\\b.*\\bbrown\\b|\\bbrown\\b.*\\bblack\\b */), &V::Int(2))?);
    rt::gset(n::G__SOCKS_SPORT, rt::pattern(rt::k(K + 145), &V::Int(2))?);
    rt::gset(n::G__socks, rt::def(&SIG__socks, vec![], self::_socks));
    rt::gset(n::G_NEEDS_SIXTY, rt::pattern(rt::k(K + 146), &V::Int(2))?);
    rt::gset(n::G__MOULD_SOFT, rt::k(K + 147).clone());
    rt::gset(n::G__mould_wash, rt::def(&SIG__mould_wash, vec![], self::_mould_wash));
    rt::gset(n::G__mould_wipe, rt::def(&SIG__mould_wipe, vec![], self::_mould_wipe));
    rt::gset(n::G__mould_on_it, rt::def(&SIG__mould_on_it, vec![], self::_mould_on_it));
    rt::gset(n::G__conversation_so_far, rt::def(&SIG__conversation_so_far, vec![], self::_conversation_so_far));
    rt::gset(n::G__SAID, rt::k(K + 20).clone());
    rt::gset(n::G__the_line, rt::def(&SIG__the_line, vec![], self::_the_line));
    rt::gset(n::G__BUYING_WORDS, rt::k(K + 148).clone());
    rt::gset(n::G__any_word, rt::def(&SIG__any_word, vec![], self::_any_word));
    rt::gset(n::G__said_lately, rt::def(&SIG__said_lately, vec![V::Undef, V::Undef, V::Int(3)], self::_said_lately));
    rt::gset(n::G__BOOT_CARE, rt::k(K + 149).clone());
    rt::gset(n::G__boots_to_buy, rt::def(&SIG__boots_to_buy, vec![], self::_boots_to_buy));
    rt::gset(n::G__trainers_to_buy, rt::def(&SIG__trainers_to_buy, vec![], self::_trainers_to_buy));
    rt::gset(n::G__take_up_hem, rt::def(&SIG__take_up_hem, vec![], self::_take_up_hem));
    rt::gset(n::G__jeans_to_buy, rt::def(&SIG__jeans_to_buy, vec![], self::_jeans_to_buy));
    rt::gset(n::G_A_CHILD_REFUSING_A_GARMENT, rt::pattern(rt::k(K + 150), &V::Int(2))?);
    rt::gset(n::G_not_a_fight_about_clothes, rt::def(&SIG_not_a_fight_about_clothes, vec![], self::not_a_fight_about_clothes));
    rt::gset(n::G__child_coat, rt::def(&SIG__child_coat, vec![], self::_child_coat));
    rt::gset(n::G__COAT_FAULT, rt::k(K + 151).clone());
    rt::gset(n::G__COAT_BUYING, rt::k(K + 152).clone());
    rt::gset(n::G__a_faulty_coat, rt::def(&SIG__a_faulty_coat, vec![], self::_a_faulty_coat));
    rt::gset(n::G__wash_temperature, rt::def(&SIG__wash_temperature, vec![], self::_wash_temperature));
    rt::gset(n::G__STAIN_SAID, rt::k(K + 153).clone());
    rt::gset(n::G__engine_oil_stain, rt::def(&SIG__engine_oil_stain, vec![], self::_engine_oil_stain));
    rt::gset(n::G__NO_BOARD, rt::pattern(rt::k(K + 154), &V::Int(2))?);
    rt::gset(n::G__NO_IRON, rt::pattern(rt::k(K + 155), &V::Int(2))?);
    rt::gset(n::G__no_iron_reply, rt::def(&SIG__no_iron_reply, vec![], self::_no_iron_reply));
    rt::gset(n::G__NO_IRON_TEXT, rt::k(K + 156).clone());
    rt::gset(n::G__NO_BOARD_TEXT, rt::k(K + 157).clone());
    rt::gset(n::G__ACNE_PRODUCT_WORDS, rt::b(B::frozenset, &[rt::k(K + 158).clone()], &[])?);
    rt::gset(n::G__acne_product_question, rt::def(&SIG__acne_product_question, vec![], self::_acne_product_question));
    rt::gset(n::G_GARMENT, rt::k(K + 159).clone());
    rt::gset(n::G_NOT_A_GARMENT_SURFACE, rt::k(K + 160).clone());
    rt::gset(n::G_STAIN_ASKS, rt::k(K + 161).clone());
    rt::gset(n::G__A_SMELL_ON_THE_GARMENT, rt::b(B::frozenset, &[rt::split(rt::k(K + 162))?], &[])?);
    rt::gset(n::G__A_KIT_GARMENT, rt::b(B::frozenset, &[rt::split(rt::k(K + 163))?], &[])?);
    rt::gset(n::G__A_MARK_NOT_A_STAIN, rt::b(B::frozenset, &[rt::split(rt::k(K + 164))?], &[])?);
    rt::gset(n::G__ANTIPERSPIRANT, rt::b(B::frozenset, &[rt::split(rt::k(K + 165))?], &[])?);
    rt::gset(n::G__sweat_mark, rt::def(&SIG__sweat_mark, vec![], self::_sweat_mark));
    rt::gset(n::G__TATTOO_INFECTION_AVOID, rt::k(K + 166).clone());
    rt::gset(n::G_LAUNDRY_WORDS, rt::k(K + 167).clone());
    rt::gset(n::G_BUILDING_WORDS, rt::k(K + 168).clone());
    rt::gset(n::G__drying_the_washing, rt::def(&SIG__drying_the_washing, vec![], self::_drying_the_washing));
    rt::gset(n::G__DRY_FLAT_WORDS, rt::k(K + 169).clone());
    rt::gset(n::G__DRY_HANGER_WORDS, rt::k(K + 170).clone());
    rt::gset(n::G__DRY_FLUFFY_WORDS, rt::k(K + 171).clone());
    rt::gset(n::G__DRY_DOWN_WORDS, rt::k(K + 172).clone());
    rt::gset(n::G__A_DRYER, rt::k(K + 173).clone());
    rt::gset(n::G__the_dryer_at_fault, rt::def(&SIG__the_dryer_at_fault, vec![], self::_the_dryer_at_fault));
    rt::gset(n::G__drying_it, rt::def(&SIG__drying_it, vec![], self::_drying_it));
    rt::gset(n::G_SHINE_OR_SCORCH_TEXT, rt::k(K + 174).clone());
    rt::gset(n::G__HAIR_HOME_TAIL, rt::k(K + 175).clone());
    rt::gset(n::G__HAIR_HOME_LIGHTER, rt::k(K + 176).clone());
    rt::gset(n::G__HAIR_HOME_DARKER, rt::k(K + 177).clone());
    rt::gset(n::G__HAIR_HOME_LENGTH, rt::k(K + 178).clone());
    rt::gset(n::G__HAIR_HOME_DARK_WORDS, rt::k(K + 179).clone());
    rt::gset(n::G__HAIR_HOME_GREY, rt::k(K + 180).clone());
    rt::gset(n::G__BAD_COLOUR_WORDS, rt::k(K + 181).clone());
    rt::gset(n::G__THE_BAD_CUT, rt::k(K + 182).clone());
    rt::gset(n::G__THE_BAD_COLOUR, rt::k(K + 183).clone());
    rt::gset(n::G__the_bad_haircut, rt::def(&SIG__the_bad_haircut, vec![], self::_the_bad_haircut));
    rt::gset(n::G__hair_colour_home, rt::def(&SIG__hair_colour_home, vec![], self::_hair_colour_home));
    rt::gset(n::G_KEPT_IN, rt::k(K + 184).clone());
    rt::gset(n::G__the_mould_is_not_on_a_kept_food, rt::def(&SIG__the_mould_is_not_on_a_kept_food, vec![], self::_the_mould_is_not_on_a_kept_food));
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G__LEATHER_PEELING, rt::k(K + 185).clone());
    rt::gset(n::G__leather_mark, rt::def(&SIG__leather_mark, vec![], self::_leather_mark));
    rt::gset(n::G__A_BODY_PART, rt::pattern(rt::k(K + 186), &V::Int(0))?);
    rt::gset(n::G__ONTO_A_PERSON, rt::k(K + 187).clone());
    rt::gset(n::G__grease_is_not_a_burn, rt::def(&SIG__grease_is_not_a_burn, vec![], self::_grease_is_not_a_burn));
    rt::gset(n::G__A_HEIGHT, rt::pattern(rt::k(K + 188), &V::Int(0))?);
    rt::gset(n::G__ON_THE_FEET, rt::pattern(rt::k(K + 189), &V::Int(0))?);
    rt::gset(n::G__A_WEDDING_SHORTAGE, rt::pattern(rt::k(K + 190), &V::Int(0))?);
    rt::gset(n::G__A_NAMED_DRESS_CODE, rt::pattern(rt::k(K + 191), &V::Int(0))?);
    rt::gset(n::G__an_outfit_shortage, rt::def(&SIG__an_outfit_shortage, vec![], self::_an_outfit_shortage));
    rt::gset(n::G__A_FIT_OR_A_SIZE, rt::pattern(rt::k(K + 192), &V::Int(0))?);
    rt::gset(n::G__the_line_is_not_about_fit, rt::def(&SIG__the_line_is_not_about_fit, vec![], self::_the_line_is_not_about_fit));
    rt::gset(n::G__A_WEIGHT_COMING_OFF, rt::pattern(rt::k(K + 193), &V::Int(0))?);
    rt::gset(n::G__A_WARDROBE_ADVICE, rt::k(K + 194).clone());
    rt::gset(n::G__the_size_you_are, rt::def(&SIG__the_size_you_are, vec![], self::_the_size_you_are));
    rt::gset(n::G__the_feet_are_not_a_height, rt::def(&SIG__the_feet_are_not_a_height, vec![], self::_the_feet_are_not_a_height));
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G_ENTRIES, V::list({ let mut i224: Vec<V> = Vec::new();
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 195 /* shrink-wool */).clone(), rt::k(K + 196).clone(), rt::k(K + 197).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 198 /* shrink-jeans */).clone(), rt::k(K + 199).clone(), rt::k(K + 200).clone(), rt::k(K + 201).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 202 /* stretch-jeans */).clone(), rt::k(K + 203).clone(), rt::k(K + 204).clone(), rt::k(K + 205).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 206 /* stain-drink */).clone(), rt::k(K + 207).clone(), rt::k(K + 208).clone(), rt::k(K + 209).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 210 /* stain-red-wine */).clone(), rt::k(K + 211).clone(), rt::k(K + 212).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 213 /* faded-black */).clone(), rt::k(K + 214).clone(), rt::k(K + 215).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 216 /* white-dull */).clone(), rt::k(K + 217).clone(), rt::k(K + 218).clone(), rt::k(K + 219).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_colour_choice), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 220 /* musty-laundry */).clone(), rt::k(K + 221).clone(), rt::k(K + 222).clone(), rt::k(K + 223).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 224 /* towels-damp */).clone(), rt::k(K + 225).clone(), rt::k(K + 226).clone(), rt::k(K + 227).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 228 /* pilling */).clone(), rt::k(K + 229).clone(), rt::k(K + 230).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 231 /* towel-soft */).clone(), rt::k(K + 232).clone(), rt::k(K + 233).clone(), rt::k(K + 234).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 235 /* stiff-cloth */).clone(), rt::k(K + 236).clone(), rt::k(K + 237).clone(), rt::k(K + 238).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 239 /* leather-crease */).clone(), rt::k(K + 240).clone(), rt::k(K + 241).clone(), rt::k(K + 242).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 243 /* bra-shape */).clone(), rt::k(K + 244).clone(), rt::k(K + 245).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 246 /* bra-size */).clone(), rt::k(K + 247).clone(), rt::k(K + 248).clone(), rt::k(K + 249).clone(), V::Int(0), rt::k(K + 250).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 251 /* mould-fabric */).clone(), rt::k(K + 252).clone(), rt::g(n::G__mould_on_it), rt::k(K + 253).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_mould_is_not_on_a_kept_food), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 254 /* moth-holes */).clone(), rt::k(K + 255).clone(), rt::k(K + 256).clone(), rt::k(K + 257).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(true), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 258 /* iron-scorch */).clone(), rt::k(K + 259).clone(), rt::g_checked(n::G_SHINE_OR_SCORCH_TEXT, "SHINE_OR_SCORCH_TEXT")?, rt::k(K + 260).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 261 /* garment-shine */).clone(), rt::k(K + 262).clone(), rt::g_checked(n::G_SHINE_OR_SCORCH_TEXT, "SHINE_OR_SCORCH_TEXT")?, rt::k(K + 263).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 264 /* creases */).clone(), rt::k(K + 265).clone(), rt::k(K + 266).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 267 /* iron-without-iron */).clone(), rt::k(K + 268).clone(), rt::g(n::G__no_iron_reply), rt::k(K + 269).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 270 /* sew-button */).clone(), rt::k(K + 271).clone(), rt::k(K + 272).clone(), rt::k(K + 273).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 274 /* dry-inside */).clone(), rt::k(K + 275).clone(), rt::g(n::G__drying_it), rt::k(K + 276).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__drying_the_washing), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 277 /* stain-footwear */).clone(), rt::k(K + 278).clone(), rt::k(K + 279).clone(), rt::k(K + 280).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 281 /* mud-trainers */).clone(), rt::k(K + 282).clone(), rt::k(K + 283).clone(), rt::k(K + 284).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 285 /* salt-stains */).clone(), rt::k(K + 286).clone(), rt::k(K + 287).clone(), rt::k(K + 288).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 289 /* collar-grey */).clone(), rt::k(K + 290).clone(), rt::k(K + 291).clone(), rt::k(K + 292).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 293 /* iron-shirt */).clone(), rt::k(K + 294).clone(), rt::g(n::G__iron_shirt), rt::k(K + 295).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 296 /* iron-heat */).clone(), rt::k(K + 297).clone(), rt::k(K + 298).clone(), rt::k(K + 299).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 300 /* yellow-pillows */).clone(), rt::k(K + 301).clone(), rt::k(K + 302).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 303 /* down-jacket */).clone(), rt::k(K + 304).clone(), rt::k(K + 305).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 306 /* suede-clean */).clone(), rt::k(K + 307).clone(), rt::k(K + 308).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 309 /* wool-coat */).clone(), rt::k(K + 310).clone(), rt::k(K + 311).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 312 /* static-hair */).clone(), rt::k(K + 313).clone(), rt::k(K + 314).clone(), rt::k(K + 315).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 316 /* static-clothes */).clone(), rt::k(K + 317).clone(), rt::k(K + 318).clone(), rt::k(K + 319).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 320 /* tights-ladder */).clone(), rt::k(K + 321).clone(), rt::k(K + 322).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 323).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 324 /* store-winter-clothes */).clone(), rt::k(K + 325).clone(), rt::k(K + 326).clone(), rt::k(K + 327).clone(), V::Int(0), rt::k(K + 328).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 329 /* take-up-hem */).clone(), rt::k(K + 330).clone(), rt::g(n::G__take_up_hem), rt::k(K + 331).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 332 /* stuck-zip */).clone(), rt::k(K + 333).clone(), rt::k(K + 334).clone(), rt::k(K + 335).clone(), V::Int(4), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_fitting_a_zip), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 336 /* sewing-a-zip */).clone(), rt::k(K + 337).clone(), rt::k(K + 338).clone(), rt::k(K + 339).clone(), V::Int(2), rt::k(K + 340).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 341 /* smelly-feet */).clone(), rt::k(K + 342).clone(), rt::k(K + 343).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 344).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 345 /* wash-jeans */).clone(), rt::k(K + 346).clone(), rt::k(K + 347).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 348 /* wash-temperature */).clone(), rt::k(K + 349).clone(), rt::g(n::G__wash_temperature), rt::k(K + 350).clone(), V::Int(2), rt::k(K + 351).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok(V::Bool(!rt::truthy(&self::_the_enough_is_about_a_garment(&[v_understood.clone()])?)))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 352 /* wash-wool-temp */).clone(), rt::k(K + 353).clone(), rt::k(K + 354).clone(), rt::k(K + 355).clone(), V::Int(3), rt::k(K + 356).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::k(K + 357).clone()])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 358 /* wash-new-clothes */).clone(), rt::k(K + 359).clone(), rt::k(K + 360).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 361 /* stain-grease */).clone(), V::tuple(vec![rt::k(K + 362).clone(), rt::add(&rt::add(&rt::g_checked(n::G_GARMENT, "GARMENT")?, &rt::g_checked(n::G_STAIN_ASKS, "STAIN_ASKS")?)?, rt::k(K + 363))?]), rt::k(K + 364).clone(), rt::add(&rt::g_checked(n::G_NOT_A_GARMENT_SURFACE, "NOT_A_GARMENT_SURFACE")?, rt::k(K + 365))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__grease_is_not_a_burn), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 366 /* stain-engine-oil */).clone(), rt::k(K + 367).clone(), rt::g(n::G__engine_oil_stain), rt::k(K + 368).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 369 /* stain-paint */).clone(), V::tuple(vec![rt::k(K + 370).clone(), rt::add(&rt::add(&rt::g_checked(n::G_GARMENT, "GARMENT")?, &rt::g_checked(n::G_STAIN_ASKS, "STAIN_ASKS")?)?, rt::k(K + 371))?]), rt::k(K + 372).clone(), rt::add(&rt::g_checked(n::G_NOT_A_GARMENT_SURFACE, "NOT_A_GARMENT_SURFACE")?, rt::k(K + 373))?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 374 /* stain-paint-in-hair */).clone(), rt::k(K + 375).clone(), rt::k(K + 376).clone(), rt::k(K + 377).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 378 /* stain-grass */).clone(), V::tuple(vec![rt::k(K + 379 /* grass */).clone(), rt::add(&rt::g_checked(n::G_GARMENT, "GARMENT")?, &rt::g_checked(n::G_STAIN_ASKS, "STAIN_ASKS")?)?]), rt::k(K + 380).clone(), rt::add(&rt::g_checked(n::G_NOT_A_GARMENT_SURFACE, "NOT_A_GARMENT_SURFACE")?, rt::k(K + 381))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 382 /* stain-blood */).clone(), V::tuple(vec![rt::k(K + 383 /* blood */).clone(), rt::add(&rt::add(&rt::g_checked(n::G_GARMENT, "GARMENT")?, &rt::g_checked(n::G_STAIN_ASKS, "STAIN_ASKS")?)?, rt::k(K + 384))?]), rt::k(K + 385).clone(), rt::add(&rt::g_checked(n::G_NOT_A_GARMENT_SURFACE, "NOT_A_GARMENT_SURFACE")?, rt::k(K + 386))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 387 /* stain-ink */).clone(), rt::k(K + 388).clone(), rt::k(K + 389).clone(), rt::k(K + 390).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 391 /* stain-sweat */).clone(), V::tuple(vec![rt::k(K + 392).clone(), rt::add(&rt::add(&rt::g_checked(n::G_GARMENT, "GARMENT")?, &rt::g_checked(n::G_STAIN_ASKS, "STAIN_ASKS")?)?, rt::k(K + 393))?]), rt::g(n::G__sweat_mark), rt::add(&rt::g_checked(n::G_NOT_A_GARMENT_SURFACE, "NOT_A_GARMENT_SURFACE")?, rt::k(K + 394))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 395 /* gum-in-hair */).clone(), rt::k(K + 396).clone(), rt::k(K + 397).clone(), rt::k(K + 398).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 399 /* stain-gum */).clone(), rt::k(K + 400).clone(), rt::k(K + 401).clone(), rt::k(K + 402).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 403 /* deodorant-marks */).clone(), rt::k(K + 404).clone(), rt::k(K + 405).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 406 /* blisters-new-shoes */).clone(), rt::k(K + 407).clone(), rt::g(n::G__new_shoe_blisters), rt::k(K + 408).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 409 /* aching-feet */).clone(), rt::k(K + 410).clone(), rt::k(K + 411).clone(), rt::k(K + 412).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 413 /* standing-all-day */).clone(), rt::k(K + 414).clone(), rt::k(K + 415).clone(), rt::k(K + 416).clone(), V::Int(1), rt::k(K + 417).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_feet_are_not_a_height), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 418 /* standing-mat */).clone(), rt::k(K + 419).clone(), rt::k(K + 420).clone(), rt::k(K + 421).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 422 /* child-shoe-fit */).clone(), rt::k(K + 423).clone(), rt::k(K + 424).clone(), rt::k(K + 425).clone(), V::Int(2), rt::k(K + 426).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 427 /* shoe-too-tight */).clone(), rt::k(K + 428).clone(), rt::k(K + 429).clone(), rt::k(K + 430).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 431 /* shoe-clean-and-polish */).clone(), rt::k(K + 432).clone(), rt::k(K + 433).clone(), rt::k(K + 434).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 435 /* wet-shoes-drying */).clone(), rt::k(K + 436).clone(), rt::k(K + 437).clone(), rt::k(K + 438).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 439 /* smelly-shoes */).clone(), rt::k(K + 440).clone(), rt::k(K + 441).clone(), rt::k(K + 442).clone(), V::Int(2), rt::k(K + 443).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 444 /* leather-scuff */).clone(), rt::k(K + 445).clone(), rt::k(K + 446).clone(), rt::k(K + 447).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 448 /* leather-sofa-scuff */).clone(), rt::k(K + 449).clone(), rt::g(n::G__leather_mark), rt::k(K + 450).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 451 /* white-trainers */).clone(), rt::k(K + 452).clone(), rt::k(K + 453).clone(), rt::k(K + 454).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 455 /* frizzy-hair */).clone(), rt::k(K + 456).clone(), rt::k(K + 457).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 458 /* hair-volume */).clone(), rt::k(K + 459).clone(), rt::k(K + 460).clone(), rt::k(K + 461).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_hair_line), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 462 /* hair-flat */).clone(), rt::k(K + 463).clone(), rt::k(K + 464).clone(), rt::k(K + 465).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 466 /* greasy-hair */).clone(), rt::k(K + 467).clone(), rt::k(K + 468).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 469).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 470 /* dandruff */).clone(), V::tuple(vec![rt::k(K + 471).clone(), rt::add(rt::k(K + 472), &rt::g_checked(n::G_ASK_ABOUT, "ASK_ABOUT")?)?]), rt::k(K + 473).clone(), rt::k(K + 474).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 475 /* hair-colour-teen */).clone(), rt::k(K + 476).clone(), rt::k(K + 477).clone(), rt::k(K + 478).clone(), V::Int(0), rt::k(K + 479).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 480 /* hair-colour-home */).clone(), rt::k(K + 481).clone(), rt::g(n::G__hair_colour_home), rt::k(K + 482).clone(), V::Int(0), rt::k(K + 483).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 484 /* hair-colour-bleach */).clone(), rt::k(K + 485).clone(), rt::k(K + 486).clone(), rt::k(K + 487).clone(), V::Int(2), rt::k(K + 488).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 489 /* hair-colour-roots */).clone(), rt::k(K + 490).clone(), rt::k(K + 491).clone(), rt::k(K + 492).clone(), V::Int(0), rt::k(K + 493).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 494 /* bad-haircut */).clone(), rt::k(K + 495).clone(), rt::g(n::G__the_bad_haircut), rt::k(K + 496).clone(), V::Int(3), rt::k(K + 497).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 498 /* hair-colour-remove */).clone(), rt::k(K + 499).clone(), rt::k(K + 500).clone(), rt::k(K + 501).clone(), V::Int(0), rt::k(K + 502).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 503 /* hair-colour-damaged */).clone(), rt::k(K + 504).clone(), rt::k(K + 505).clone(), rt::k(K + 506).clone(), V::Int(1), rt::k(K + 507).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 508 /* hair-dye-stains */).clone(), rt::k(K + 509).clone(), rt::k(K + 510).clone(), rt::k(K + 511).clone(), V::Int(1), rt::k(K + 512).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 513 /* hair-colour-henna */).clone(), rt::k(K + 514).clone(), rt::k(K + 515).clone(), rt::k(K + 516).clone(), V::Int(2), rt::k(K + 517).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 518 /* hair-colour-surfaces */).clone(), rt::k(K + 519).clone(), rt::k(K + 520).clone(), rt::k(K + 521).clone(), V::Int(1), rt::k(K + 522).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 523 /* hair-colour-fade */).clone(), rt::k(K + 524).clone(), rt::k(K + 525).clone(), rt::k(K + 526).clone(), V::Int(1), rt::k(K + 527).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 528 /* hair-colour-patch-test */).clone(), rt::k(K + 529).clone(), rt::k(K + 530).clone(), rt::k(K + 531).clone(), V::Int(2), rt::k(K + 532).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 533 /* tattoo-aftercare */).clone(), rt::k(K + 534).clone(), rt::k(K + 535).clone(), rt::g_checked(n::G__TATTOO_INFECTION_AVOID, "_TATTOO_INFECTION_AVOID")?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 536 /* tattoo-peeling */).clone(), rt::k(K + 537).clone(), rt::k(K + 538).clone(), rt::g_checked(n::G__TATTOO_INFECTION_AVOID, "_TATTOO_INFECTION_AVOID")?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 539 /* chapped-lips */).clone(), rt::k(K + 540).clone(), rt::g_checked(n::G__LIP_BALM, "_LIP_BALM")?, rt::g_checked(n::G__LIPS_NOT_DRY, "_LIPS_NOT_DRY")?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 541 /* swollen-lips-cold */).clone(), rt::k(K + 542).clone(), rt::g_checked(n::G__LIP_BALM, "_LIP_BALM")?, rt::add(&rt::g_checked(n::G__LIPS_NOT_DRY, "_LIPS_NOT_DRY")?, rt::k(K + 543))?, V::Int(0), rt::k(K + 544).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 545 /* spots */).clone(), rt::k(K + 546).clone(), rt::k(K + 547).clone(), rt::k(K + 548).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__acne_product_question), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 549 /* scratched-glasses */).clone(), rt::k(K + 550).clone(), rt::g(n::G__spectacle_glass), rt::k(K + 551).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 552 /* glasses-scratch-prevent */).clone(), rt::k(K + 553).clone(), rt::k(K + 554).clone(), rt::k(K + 555).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_pane), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 556 /* glasses-repair */).clone(), rt::k(K + 557).clone(), rt::g(n::G__glasses_repair), rt::k(K + 558).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_glass_is_a_drink), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 559 /* watch-strap */).clone(), rt::k(K + 560).clone(), rt::k(K + 561).clone(), rt::k(K + 562).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 563 /* which-socks */).clone(), rt::k(K + 564).clone(), rt::g(n::G__socks), rt::k(K + 565).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 566 /* interview-outfit */).clone(), rt::k(K + 567).clone(), rt::k(K + 568).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__put_on_is_clothes), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 569 /* interview-when-nothing-fits */).clone(), rt::k(K + 570).clone(), rt::k(K + 571).clone(), rt::k(K + 572).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 573 /* wedding-white */).clone(), rt::k(K + 574).clone(), rt::k(K + 575).clone(), rt::k(K + 576).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__put_on_is_clothes), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 577 /* wedding-couple */).clone(), rt::k(K + 578).clone(), rt::k(K + 579).clone(), rt::k(K + 580).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__put_on_is_clothes), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 581 /* mother-of-the-bride */).clone(), rt::k(K + 582).clone(), rt::k(K + 583).clone(), rt::k(K + 584).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 585 /* funeral-outfit */).clone(), rt::k(K + 586).clone(), rt::k(K + 587).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__put_on_is_clothes), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 588 /* smart-casual */).clone(), rt::k(K + 589).clone(), rt::k(K + 590).clone(), rt::k(K + 591).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_code_is_not_an_interview), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 592 /* black-tie */).clone(), rt::k(K + 593).clone(), rt::k(K + 594).clone(), rt::k(K + 595).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 596 /* tie-a-tie */).clone(), rt::k(K + 597).clone(), rt::k(K + 598).clone(), rt::k(K + 599).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 600 /* bow-tie */).clone(), rt::k(K + 601).clone(), rt::k(K + 602).clone(), rt::k(K + 603).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 604 /* tie-with-a-suit */).clone(), rt::k(K + 605).clone(), rt::k(K + 606).clone(), rt::k(K + 607).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 608 /* glasses-slide */).clone(), rt::k(K + 609).clone(), rt::k(K + 610).clone(), rt::k(K + 611).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 612 /* glasses-adjust */).clone(), rt::k(K + 613).clone(), rt::k(K + 614).clone(), rt::k(K + 615).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_glass_is_a_drink), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 616 /* glasses-wash */).clone(), rt::k(K + 617).clone(), rt::k(K + 618).clone(), rt::k(K + 619).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 620 /* dishwasher-glass-film */).clone(), rt::k(K + 621).clone(), rt::k(K + 622).clone(), rt::k(K + 623).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 624 /* new-glasses-pain */).clone(), rt::k(K + 625).clone(), rt::k(K + 626).clone(), rt::k(K + 627).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 628 /* cocktail-code */).clone(), rt::k(K + 629).clone(), rt::k(K + 630).clone(), rt::k(K + 631).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 632 /* first-date-outfit */).clone(), rt::k(K + 633).clone(), rt::k(K + 634).clone(), rt::k(K + 635).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_date_night_is_a_meal), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 636 /* christening */).clone(), rt::k(K + 637).clone(), rt::k(K + 638).clone(), rt::k(K + 639).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 640 /* party-outfit */).clone(), rt::k(K + 641).clone(), rt::k(K + 642).clone(), rt::k(K + 643).clone(), V::Int(0), rt::g_checked(n::G__WORN_WORDS, "_WORN_WORDS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__put_on_is_clothes), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 644 /* first-day-work */).clone(), rt::k(K + 645).clone(), rt::k(K + 646).clone(), rt::k(K + 647).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 648 /* fold-shirt */).clone(), rt::k(K + 649).clone(), rt::k(K + 650).clone(), rt::k(K + 651).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 652 /* fold-fitted-sheet */).clone(), rt::k(K + 653).clone(), rt::k(K + 654).clone(), rt::k(K + 655).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 656 /* gig-outfit */).clone(), rt::k(K + 657).clone(), rt::k(K + 658).clone(), rt::k(K + 659).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 660 /* boots-to-buy */).clone(), V::tuple(vec![rt::k(K + 661).clone(), rt::add(rt::k(K + 662), &rt::g_checked(n::G__BUYING_WORDS, "_BUYING_WORDS")?)?]), rt::g(n::G__boots_to_buy), rt::add(rt::k(K + 663), &rt::g_checked(n::G__BOOT_CARE, "_BOOT_CARE")?)?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 664 /* knitwear-buy */).clone(), rt::k(K + 665).clone(), rt::k(K + 666).clone(), rt::k(K + 667).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 668 /* flat-feet-shoes */).clone(), rt::k(K + 669).clone(), rt::k(K + 670).clone(), rt::k(K + 671).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 672 /* trainers-to-buy */).clone(), V::tuple(vec![rt::k(K + 673).clone(), rt::add(rt::k(K + 674), &rt::g_checked(n::G__BUYING_WORDS, "_BUYING_WORDS")?)?]), rt::g(n::G__trainers_to_buy), rt::k(K + 675).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 676 /* jeans-wear-between-the-legs */).clone(), rt::k(K + 677).clone(), rt::k(K + 678).clone(), rt::k(K + 679).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 680 /* jeans-to-buy */).clone(), V::tuple(vec![rt::k(K + 45).clone(), rt::add(rt::k(K + 681), &rt::g_checked(n::G__BUYING_WORDS, "_BUYING_WORDS")?)?]), rt::g(n::G__jeans_to_buy), rt::k(K + 682).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 683 /* child-coat */).clone(), rt::k(K + 684).clone(), rt::g(n::G__child_coat), rt::k(K + 685).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G_not_a_fight_about_clothes), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 686 /* waterproof-trousers */).clone(), rt::k(K + 687).clone(), rt::k(K + 688).clone(), rt::k(K + 689).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 690 /* keep-warm-moving */).clone(), rt::k(K + 691).clone(), rt::k(K + 692).clone(), rt::add(&rt::add(rt::k(K + 693), &rt::g_checked(n::G_A_MACHINE_RUNNING_WARM, "A_MACHINE_RUNNING_WARM")?)?, &rt::g_checked(n::G_A_WEATHER_ASK, "A_WEATHER_ASK")?)?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 694 /* keep-warm-standing */).clone(), rt::k(K + 695).clone(), rt::k(K + 696).clone(), rt::add(rt::k(K + 697), &rt::g_checked(n::G_A_WEATHER_ASK, "A_WEATHER_ASK")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 698 /* padded-shorts */).clone(), rt::k(K + 699).clone(), rt::k(K + 700).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 701 /* walking-kit */).clone(), rt::k(K + 702).clone(), rt::k(K + 703).clone(), rt::k(K + 704).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i224.push(crate::knowledge::lookup::entry(&[rt::k(K + 705 /* jacket-reproof */).clone(), rt::k(K + 706).clone(), rt::k(K + 707).clone(), rt::k(K + 708).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_faulty_coat), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?); i224 }));
    Ok(())
}

fn init_3() -> R<()> {
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 709 /* wardrobe-organise */).clone(), rt::k(K + 710).clone(), rt::k(K + 711).clone(), rt::k(K + 712).clone(), V::Int(0), rt::k(K + 713).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 714 /* clothes-borrowed */).clone(), rt::k(K + 715).clone(), rt::k(K + 716).clone(), rt::k(K + 717).clone(), V::Int(1), rt::k(K + 718).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__OWNING_NOT_CHOOSING, rt::k(K + 719).clone());
    rt::gset(n::G_GARMENT_FIT, rt::k(K + 720).clone());
    rt::gset(n::G__A_USE_OF_A_GARMENT, rt::k(K + 721).clone());
    rt::gset(n::G__a_garment_to_choose, rt::def(&SIG__a_garment_to_choose, vec![], self::_a_garment_to_choose));
    'l226: for x225 in rt::iter(&rt::g_checked(n::G_GARMENT_FIT, "GARMENT_FIT")?)? {
        let w227 = x225;
        let u227 = rt::unpack(&w227, 3)?;
        rt::gset(n::G__garment_words, u227[0].clone());
        rt::gset(n::G__garment_fit, u227[1].clone());
        rt::gset(n::G__garment_own, u227[2].clone());
        let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::add(rt::k(K + 722 /* choosing- */), &rt::method(&rt::index(&rt::g_checked(n::G__garment_words, "_garment_words")?, &V::Int(0))?, "replace", &[rt::k(K + 0 /*   */).clone(), rt::k(K + 723 /* - */).clone()], &[])?)?, V::tuple(vec![rt::g_checked(n::G__garment_words, "_garment_words")?, rt::k(K + 724).clone()]), self::_a_garment_to_choose(&[rt::g_checked(n::G__garment_fit, "_garment_fit")?])?, rt::add(&rt::g_checked(n::G__OWNING_NOT_CHOOSING, "_OWNING_NOT_CHOOSING")?, &rt::g_checked(n::G__garment_own, "_garment_own")?)?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    }
    rt::gset(n::G_WEAR_ASKS, rt::k(K + 725).clone());
    rt::gset(n::G_WEAR_NOT, rt::k(K + 726).clone());
    rt::gset(n::G_OCCASION_WEAR, rt::k(K + 727).clone());
    rt::gset(n::G__WEATHER_ASKS, rt::add(&rt::g_checked(n::G_WEAR_ASKS, "WEAR_ASKS")?, rt::k(K + 728))?);
    rt::gset(n::G__WEATHER_WEAR, rt::k(K + 729).clone());
    rt::gset(n::G__BOILING_SOMETHING, rt::pattern(rt::k(K + 730), &V::Int(0))?);
    rt::gset(n::G__A_PAN_WORD, rt::pattern(rt::k(K + 731), &V::Int(0))?);
    rt::gset(n::G__A_TIME_ASKED_FOR, rt::pattern(rt::k(K + 732), &V::Int(0))?);
    rt::gset(n::G__TAKING_AND_NOT_DRESSING, rt::k(K + 733).clone());
    rt::gset(n::G__DRESSING_WORD, rt::pattern(rt::k(K + 734), &V::Int(0))?);
    rt::gset(n::G__A_COLD_YOU_HAVE, rt::pattern(rt::k(K + 735), &V::Int(0))?);
    rt::gset(n::G__the_weather_is_the_question, rt::def(&SIG__the_weather_is_the_question, vec![], self::_the_weather_is_the_question));
    rt::gset(n::G__OCCASION_PLACES, rt::b(B::tuple, &[rt::b(B::sorted, &[rt::bit_or(&V::set({ let mut t228 = rt::Set::default();
    for x229 in rt::iter(&rt::method(&rt::g_checked(n::G_OCCASION_WEAR, "OCCASION_WEAR")?, "values", &[], &[])?)? {
    let u230 = rt::unpack(&x229, 2)?;
    let v__places = u230[0].clone();
    let v__reply = u230[1].clone();
    for x231 in rt::iter(&v__places)? {
    let v_word = x231;
    let y228 = v_word.clone();
    rt::set_put(&mut t228, y228)?;
    }
    }
t228 }), &rt::const_set(rt::k(K + 736), true))?], &[])?], &[])?);
    rt::gset(n::G__ENOUGH_FOR_A_GARMENT, rt::pattern(rt::k(K + 737), &V::Int(0))?);
    rt::gset(n::G__WEARABLE_THINGS, rt::k(K + 738).clone());
    rt::gset(n::G__the_enough_is_about_a_garment, rt::def(&SIG__the_enough_is_about_a_garment, vec![], self::_the_enough_is_about_a_garment));
    rt::gset(n::G__A_TEMPERATURE, rt::pattern(rt::k(K + 739 /* (?:^|\\s)(-?\\d{1,3})\\s*(?:degrees?|deg\\b|°|c\\b|degrees c\\b) */), &V::Int(0))?);
    rt::gset(n::G__the_temperature_said, rt::def(&SIG__the_temperature_said, vec![], self::_the_temperature_said));
    rt::gset(n::G__dress_for_the_temperature, rt::def(&SIG__dress_for_the_temperature, vec![], self::_dress_for_the_temperature));
    'l233: for x232 in rt::iter(&rt::method(&rt::g_checked(n::G__WEATHER_WEAR, "_WEATHER_WEAR")?, "items", &[], &[])?)? {
        let w234 = x232;
        let u234 = rt::unpack(&w234, 2)?;
        rt::gset(n::G__weather, u234[0].clone());
        let w235 = u234[1].clone();
        let u235 = rt::unpack(&w235, 2)?;
        rt::gset(n::G__weather_words, u235[0].clone());
        rt::gset(n::G__weather_reply, u235[1].clone());
        let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::add(rt::k(K + 740 /* clothes- */), &rt::g_checked(n::G__weather, "_weather")?)?, V::tuple(vec![rt::g_checked(n::G__weather_words, "_weather_words")?, rt::g_checked(n::G__WEATHER_ASKS, "_WEATHER_ASKS")?]), rt::g_checked(n::G__weather_reply, "_weather_reply")?, rt::add(&rt::add(&rt::g_checked(n::G_WEAR_NOT, "WEAR_NOT")?, rt::k(K + 741))?, &rt::g_checked(n::G__OCCASION_PLACES, "_OCCASION_PLACES")?)?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_weather_is_the_question), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    }
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 742 /* clothes-degrees */).clone(), V::tuple(vec![rt::k(K + 743).clone(), rt::g_checked(n::G__WEATHER_ASKS, "_WEATHER_ASKS")?]), rt::g(n::G__dress_for_the_temperature), rt::add(&rt::g_checked(n::G_WEAR_NOT, "WEAR_NOT")?, &rt::g_checked(n::G__OCCASION_PLACES, "_OCCASION_PLACES")?)?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok({ let o236 = V::Bool(!rt::is_none(&self::_the_temperature_said(&[v_understood.clone()])?)); if !rt::truthy(&o236) { o236 } else { self::_the_weather_is_the_question(&[v_understood.clone()])? } })
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__COAT_ASKS, rt::k(K + 744).clone());
    rt::gset(n::G__DAY_WORDS, rt::k(K + 745).clone());
    rt::gset(n::G__today_is_the_question, rt::def(&SIG__today_is_the_question, vec![], self::_today_is_the_question));
    Ok(())
}

fn init_4() -> R<()> {
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 746 /* clothes-today */).clone(), V::tuple(vec![rt::add(&rt::g_checked(n::G__COAT_ASKS, "_COAT_ASKS")?, &rt::g_checked(n::G_WEAR_ASKS, "WEAR_ASKS")?)?, rt::g_checked(n::G__DAY_WORDS, "_DAY_WORDS")?]), rt::k(K + 747).clone(), rt::add(&rt::add(&rt::g_checked(n::G_WEAR_NOT, "WEAR_NOT")?, &rt::g_checked(n::G__OCCASION_PLACES, "_OCCASION_PLACES")?)?, rt::k(K + 748))?, V::Int(1), rt::add(&rt::g_checked(n::G__COAT_ASKS, "_COAT_ASKS")?, rt::k(K + 749))?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__today_is_the_question), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 750 /* clothes-enough */).clone(), V::tuple(vec![rt::g_checked(n::G__WEARABLE_THINGS, "_WEARABLE_THINGS")?, rt::k(K + 751).clone()]), rt::k(K + 752).clone(), rt::add(&rt::add(&rt::g_checked(n::G_WEAR_NOT, "WEAR_NOT")?, &rt::g_checked(n::G__OCCASION_PLACES, "_OCCASION_PLACES")?)?, rt::k(K + 753))?, V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_enough_is_about_a_garment), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    'l238: for x237 in rt::iter(&rt::method(&rt::g_checked(n::G_OCCASION_WEAR, "OCCASION_WEAR")?, "items", &[], &[])?)? {
        let w239 = x237;
        let u239 = rt::unpack(&w239, 2)?;
        rt::gset(n::G__occasion, u239[0].clone());
        let w240 = u239[1].clone();
        let u240 = rt::unpack(&w240, 2)?;
        rt::gset(n::G__places, u240[0].clone());
        rt::gset(n::G__reply, u240[1].clone());
        let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::add(rt::k(K + 754 /* wear- */), &rt::g_checked(n::G__occasion, "_occasion")?)?, V::tuple(vec![rt::g_checked(n::G__places, "_places")?, rt::g_checked(n::G_WEAR_ASKS, "WEAR_ASKS")?]), rt::g_checked(n::G__reply, "_reply")?, rt::g_checked(n::G_WEAR_NOT, "WEAR_NOT")?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__put_on_is_clothes), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    }
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 755 /* shoe-size-conversion */).clone(), rt::k(K + 756).clone(), rt::k(K + 757).clone(), rt::k(K + 758).clone(), V::Int(0), rt::k(K + 759).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 760 /* clothes-size-conversion */).clone(), rt::k(K + 761).clone(), rt::k(K + 762).clone(), rt::k(K + 763).clone(), V::Int(0), rt::k(K + 764).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__WOMENS_UK_TO_EU, rt::k(K + 765).clone());
    rt::gset(n::G__WOMENS_UK_TO_US, rt::k(K + 766).clone());
    rt::gset(n::G__A_SIZE_SAID, rt::pattern(rt::k(K + 767 /* \\b(?:size|uk)\\s*(\\d{1,2})\\b */), &V::Int(0))?);
    rt::gset(n::G__A_SHOE_SIZE, rt::k(K + 768).clone());
    rt::gset(n::G__the_size_carried, rt::def(&SIG__the_size_carried, vec![], self::_the_size_carried));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 769 /* clothes-size-carried-on */).clone(), rt::k(K + 770).clone(), rt::g(n::G__the_size_carried), rt::k(K + 771).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__SIZES_MOVED, rt::k(K + 772).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 773 /* sizes-are-cut-small */).clone(), V::tuple(vec![rt::k(K + 774).clone(), rt::g_checked(n::G__SIZES_MOVED, "_SIZES_MOVED")?]), rt::k(K + 775).clone(), rt::k(K + 776).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 777 /* measure-for-clothes */).clone(), rt::k(K + 778).clone(), rt::k(K + 779).clone(), rt::k(K + 780).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__LACE_TEACH, rt::k(K + 781).clone());
    rt::gset(n::G__LACE_UNDONE, rt::k(K + 782).clone());
    rt::gset(n::G__LACE_SKATES, rt::k(K + 783).clone());
    rt::gset(n::G__LACE_BOW, rt::k(K + 784).clone());
    rt::gset(n::G__LACE_KNOT, rt::k(K + 785).clone());
    rt::gset(n::G__LACE_TEACHING, rt::k(K + 786).clone());
    rt::gset(n::G__LACE_UNDONE_REPLY, rt::k(K + 787).clone());
    rt::gset(n::G__LACE_SKATES_REPLY, rt::k(K + 788).clone());
    rt::gset(n::G__LACE_BOW_REPLY, rt::k(K + 789).clone());
    rt::gset(n::G__a_lace, rt::def(&SIG__a_lace, vec![], self::_a_lace));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 790 /* tie-a-lace */).clone(), rt::k(K + 791).clone(), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    Ok(self::_a_lace(&[v_understood.clone()])?)
}) }, rt::k(K + 792).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 793 /* tie-a-scarf */).clone(), rt::k(K + 794).clone(), rt::k(K + 795).clone(), rt::k(K + 796).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 797 /* wrap-a-present */).clone(), rt::k(K + 798).clone(), rt::k(K + 799).clone(), rt::k(K + 800).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 801 /* jeans-smell */).clone(), rt::k(K + 802).clone(), rt::k(K + 803).clone(), rt::k(K + 804).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 805 /* tangled-hair */).clone(), rt::k(K + 806).clone(), rt::k(K + 807).clone(), rt::k(K + 808).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

fn init_5() -> R<()> {
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "extend", &[V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 809 /* work-trousers */).clone(), rt::k(K + 810).clone(), rt::k(K + 811).clone(), rt::k(K + 812).clone(), V::Int(0), rt::k(K + 813).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 814 /* school-uniform */).clone(), rt::k(K + 815).clone(), rt::k(K + 816).clone(), rt::k(K + 817).clone(), V::Int(3), rt::k(K + 818).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 819 /* gym-kit */).clone(), rt::k(K + 820).clone(), rt::k(K + 821).clone(), rt::k(K + 822).clone(), V::Int(2), rt::k(K + 823).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 824 /* a-show-costume */).clone(), rt::k(K + 825).clone(), rt::k(K + 826).clone(), rt::k(K + 827).clone(), V::Int(0), rt::k(K + 828).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 829 /* wedding-guest-wear */).clone(), rt::k(K + 830).clone(), rt::k(K + 831).clone(), rt::k(K + 832).clone(), V::Int(2), rt::k(K + 833).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__an_outfit_shortage), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 834 /* clothes-that-no-longer-fit */).clone(), rt::k(K + 835).clone(), rt::g(n::G__the_size_you_are), rt::k(K + 836).clone(), V::Int(2), rt::k(K + 837).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 838 /* clothes-that-are-too-long */).clone(), rt::k(K + 839).clone(), rt::k(K + 840).clone(), rt::k(K + 841).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 842 /* a-garment-that-can-be-altered */).clone(), rt::k(K + 843).clone(), rt::k(K + 844).clone(), rt::k(K + 845).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 846 /* a-shirt-size */).clone(), rt::k(K + 847).clone(), rt::k(K + 848).clone(), rt::k(K + 849).clone(), V::Int(2), rt::k(K + 850).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?])], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 851 /* a-garment-that-no-longer-fits */).clone(), rt::k(K + 852).clone(), rt::k(K + 853).clone(), rt::k(K + 854).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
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
