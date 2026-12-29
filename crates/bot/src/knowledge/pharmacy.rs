//! Generated from `bot/knowledge/pharmacy.py` by tools/py2rs.py.
//!
//! What the pharmacy can give you, asked about a symptom rather than about a product.
//!
//! A domain of its own because the question is the counter rather than the body: "can i get
//! anything for it over the counter", "what can i get from the chemist for a cough" and "is there
//! a tablet for vertigo" are all asking what is on the shelf and whether they need a prescription,
//! and the answer is different for a headache, a back and a bladder infection. Every one of them
//! reached nothing, a hand-off to a pharmacist, or the shelf-price shopping card.
//!
//! The kind of symptom is read out of the line, or out of the line this one leans on ("my back has
//! been hurting" ... "can i get anything for it over the counter"), which is the shape people
//! actually type in a chat: the second turn names the symptom as "it".

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 243;
const K: u32 = 42471;

/// Where this module keeps its names.
pub mod n {
    pub const G_last_user: u32 = 20272;
    pub const G_entry: u32 = 20273;
    pub const G_ANSWERS: u32 = 20274;
    pub const G__COUNTER: u32 = 20275;
    pub const G__ASKING_FOR_IT: u32 = 20276;
    pub const G__ITS_A_HEADACHE: u32 = 20277;
    pub const G__ITS_A_BACK: u32 = 20278;
    pub const G__ITS_PERIOD_PAIN: u32 = 20279;
    pub const G__ITS_A_SORE_THROAT: u32 = 20280;
    pub const G__ITS_A_COUGH: u32 = 20281;
    pub const G__ITS_A_COLD: u32 = 20282;
    pub const G__ITS_HAY_FEVER: u32 = 20283;
    pub const G__ITS_HEARTBURN: u32 = 20284;
    pub const G__ITS_DIARRHOEA: u32 = 20285;
    pub const G__ITS_CONSTIPATION: u32 = 20286;
    pub const G__ITS_THRUSH: u32 = 20287;
    pub const G__ITS_VERTIGO: u32 = 20288;
    pub const G__ITS_A_SLEEP_AID: u32 = 20289;
    pub const G__ITS_CYSTITIS: u32 = 20290;
    pub const G__ITS_AN_EARACHE: u32 = 20291;
    pub const G__HEADACHE_CARD: u32 = 20292;
    pub const G__BACK_CARD: u32 = 20293;
    pub const G__PERIOD_CARD: u32 = 20294;
    pub const G__THROAT_CARD: u32 = 20295;
    pub const G__COUGH_CARD: u32 = 20296;
    pub const G__COLD_CARD: u32 = 20297;
    pub const G__HAY_FEVER_CARD: u32 = 20298;
    pub const G__HEARTBURN_CARD: u32 = 20299;
    pub const G__DIARRHOEA_CARD: u32 = 20300;
    pub const G__CONSTIPATION_CARD: u32 = 20301;
    pub const G__THRUSH_CARD: u32 = 20302;
    pub const G__VERTIGO_CARD: u32 = 20303;
    pub const G__SLEEP_CARD: u32 = 20304;
    pub const G__CYSTITIS_CARD: u32 = 20305;
    pub const G__EARACHE_CARD: u32 = 20306;
    pub const G__KINDS: u32 = 20307;
    pub const G__NOT_A_SYMPTOM: u32 = 20308;
    pub const G__words_of: u32 = 20309;
    pub const G__the_earlier: u32 = 20310;
    pub const G__the_kind_in: u32 = 20311;
    pub const G__the_kind: u32 = 20312;
    pub const G__OWN_BRAND_CARD: u32 = 20313;
    pub const G__PRESCRIBED_CARD: u32 = 20314;
    pub const G__PET_CARD: u32 = 20315;
    pub const G__PRICE_WORDS: u32 = 20316;
    pub const G__MEDICINE_THINGS: u32 = 20317;
    pub const G__PETS: u32 = 20318;
    pub const G__PRESCRIBED: u32 = 20319;
    pub const G__IS_PREGNANT: u32 = 20320;
    pub const G__IS_A_CHILD: u32 = 20321;
    pub const G__PREGNANT_CARD: u32 = 20322;
    pub const G__CHILD_CARD: u32 = 20323;
    pub const G__a_person_the_shelf_treats_differently: u32 = 20324;
    pub const G__at_the_counter: u32 = 20325;
    pub const G__said: u32 = 20326;
    pub const G__names_any: u32 = 20327;
    pub const G__the_own_brand: u32 = 20328;
    pub const G__NOT_A_SHELF_PRICE: u32 = 20329;
    pub const G__a_price_was_asked: u32 = 20330;
    pub const G__NOT_A_PRESCRIPTION: u32 = 20331;
    pub const G__the_prescribed_course: u32 = 20332;
    pub const G__a_pet_at_the_counter: u32 = 20333;
    pub const G__PET_WORDS_FOR_AVOID: u32 = 20334;
    pub const G_ENTRIES: u32 = 20335;
}


/// The line and the line it leans on, as one lower-case string.
pub fn _words_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_leans = V::Undef;
    if !rt::isa(&v_reading, &[B::dict]) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_said = V::list({ let mut l1: Vec<V> = Vec::new();
    for x2 in rt::iter(rt::k(K + 1))? {
    let v_part = x2;
    l1.push(rt::str(&{ let o3 = rt::get(&v_reading, &v_part)?; if rt::truthy(&o3) { o3 } else { rt::k(K + 0 /*  */).clone() } }));
    }
l1 });
    v_leans = rt::get(&v_reading, rt::k(K + 2 /* leans_on */))?;
    if rt::isa(&v_leans, &[B::dict]) {
        let _ = rt::method(&v_said, "extend", &[rt::generator({ let mut l4: Vec<V> = Vec::new();
        for x5 in rt::iter(rt::k(K + 3))? {
        let v_part = x5;
        l4.push(rt::str(&{ let o6 = rt::get(&v_leans, &v_part)?; if rt::truthy(&o6) { o6 } else { rt::k(K + 0 /*  */).clone() } }));
        }
l4 })], &[])?;
    }
    return Ok(rt::lower(&rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::method(rt::k(K + 4 /*   */), "join", &[v_said.clone()], &[])?)?], &[])?)?);
}
static SIG__words_of: rt::Sig = rt::Sig { name: "_words_of", params: &["reading"], positional: 1, vararg: false, kwarg: false };

/// The last thing the person said, for the facts a chat carries from turn to turn.
pub fn _the_earlier(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_earlier = V::Undef;
    v_earlier = if !rt::is_none(&v_memory) { crate::memory::last_user(&[v_memory.clone(), V::Int(1)])? } else { rt::k(K + 0 /*  */).clone() };
    return Ok(rt::lower(&rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::str(&{ let o7 = v_earlier.clone(); if rt::truthy(&o7) { o7 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)?);
}
static SIG__the_earlier: rt::Sig = rt::Sig { name: "_the_earlier", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The card for the symptom named in this text, or None when it names none of them.
pub fn _the_kind_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_card = V::Undef;
    if (!rt::truthy(&v_said) || { let mut r8 = false;
    'g8: for x9 in rt::iter(&rt::g(n::G__NOT_A_SYMPTOM))? {
    let v_word = x9;
    if rt::contains(&v_said, &v_word)? { r8 = true; break 'g8; }
    }
r8 }) {
        return Ok(V::None);
    }
    'l11: for x10 in rt::iter(&rt::g(n::G__KINDS))? {
        let w12 = x10;
        let u12 = rt::unpack(&w12, 2)?;
        v_words = u12[0].clone();
        v_card = u12[1].clone();
        if { let mut r13 = false;
        'g13: for x14 in rt::iter(&v_words)? {
        let v_word = x14;
        if rt::contains(&v_said, &v_word)? { r13 = true; break 'g13; }
        }
r13 } {
            return Ok(v_card.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_kind_in: rt::Sig = rt::Sig { name: "_the_kind_in", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The symptom in the line, or - when the line names none - in the turn before it.
///
/// "i might buy one from the chemist" after a chat about a cough is about the cough, and the
/// reading would not lean on it: the counter words are a shopping topic to the understanding
/// engine. The line's own words win, so a new symptom is never answered with the old one.
pub fn _the_kind(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_memory = a[1].clone();
    return Ok({ let o15 = self::_the_kind_in(&[self::_words_of(&[v_reading.clone()])?])?; if rt::truthy(&o15) { o15 } else { self::_the_kind_in(&[self::_the_earlier(&[v_memory.clone()])?])? } });
}
static SIG__the_kind: rt::Sig = rt::Sig { name: "_the_kind", params: &["reading", "memory"], positional: 2, vararg: false, kwarg: false };

/// The card for a pregnancy or a child, or None when neither is named.
pub fn _a_person_the_shelf_treats_differently(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    if { let mut r16 = false;
    'g16: for x17 in rt::iter(&rt::g(n::G__IS_PREGNANT))? {
    let v_word = x17;
    if rt::contains(&v_said, &v_word)? { r16 = true; break 'g16; }
    }
r16 } {
        return Ok(rt::g(n::G__PREGNANT_CARD));
    }
    if { let mut r18 = false;
    'g18: for x19 in rt::iter(&rt::g(n::G__IS_A_CHILD))? {
    let v_word = x19;
    if rt::contains(&v_said, &v_word)? { r18 = true; break 'g18; }
    }
r18 } {
        return Ok(rt::g(n::G__CHILD_CARD));
    }
    return Ok(V::None);
}
static SIG__a_person_the_shelf_treats_differently: rt::Sig = rt::Sig { name: "_a_person_the_shelf_treats_differently", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// What the pharmacy has for this symptom, in the card for that symptom.
///
/// A pregnancy or a child is read first, because the adult card is not the safe answer for
/// either: it opens on ibuprofen, which is not a pregnancy painkiller, and on a cough medicine
/// that is not licensed for a six-year-old. The symptom comes from the line, or from the turn
/// before it when the line names none, and a line about neither declines so the next entry can
/// have it.
pub fn _at_the_counter(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_earlier = V::Undef;
    let mut v_different = V::Undef;
    v_said = self::_words_of(&[v_reading.clone()])?;
    v_earlier = self::_the_earlier(&[v_memory.clone()])?;
    if (!rt::truthy(&v_said) || rt::truthy(&self::_names_any(&[rt::add(&rt::add(&v_said, rt::k(K + 4 /*   */))?, &v_earlier)?, rt::g(n::G__NOT_A_SYMPTOM)])?)) {
        return Ok(V::None);
    }
    v_different = self::_a_person_the_shelf_treats_differently(&[rt::add(&rt::add(&v_said, rt::k(K + 4 /*   */))?, &v_earlier)?])?;
    if rt::truthy(&v_different) {
        return Ok(v_different.clone());
    }
    return Ok({ let o20 = self::_the_kind_in(&[v_said.clone()])?; if rt::truthy(&o20) { o20 } else { self::_the_kind_in(&[v_earlier.clone()])? } });
}
static SIG__at_the_counter: rt::Sig = rt::Sig { name: "_at_the_counter", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// The line and the one it leans on, lower case, as one string.
pub fn _said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    return Ok(self::_words_of(&[v_reading.clone()])?);
}
static SIG__said: rt::Sig = rt::Sig { name: "_said", params: &["reading"], positional: 1, vararg: false, kwarg: false };

pub fn _names_any(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_words = a[1].clone();
    return Ok(V::Bool({ let mut r21 = false;
    'g21: for x22 in rt::iter(&v_words)? {
    let v_word = x22;
    if rt::contains(&v_said, &v_word)? { r21 = true; break 'g21; }
    }
r21 }));
}
static SIG__names_any: rt::Sig = rt::Sig { name: "_names_any", params: &["said", "words"], positional: 2, vararg: false, kwarg: false };

pub fn _the_own_brand(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    return Ok(rt::g(n::G__OWN_BRAND_CARD));
}
static SIG__the_own_brand: rt::Sig = rt::Sig { name: "_the_own_brand", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// A price for a medicine on the shelf, not for a course that was prescribed.
pub fn _a_price_was_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = self::_said(&[v_understood.clone()])?;
    return Ok({ let o26 = V::Bool(rt::truthy(&v_said)); if !rt::truthy(&o26) { o26 } else { { let o25 = self::_names_any(&[v_said.clone(), rt::g(n::G__MEDICINE_THINGS)])?; if !rt::truthy(&o25) { o25 } else { { let o24 = V::Bool(!rt::truthy(&self::_names_any(&[v_said.clone(), rt::g(n::G__PRESCRIBED)])?)); if !rt::truthy(&o24) { o24 } else { { let o23 = V::Bool(!rt::truthy(&self::_names_any(&[v_said.clone(), rt::g(n::G__NOT_A_SHELF_PRICE)])?)); if !rt::truthy(&o23) { o23 } else { V::Bool(!rt::truthy(&self::_names_any(&[v_said.clone(), rt::g(n::G__PET_WORDS_FOR_AVOID)])?)) } } } } } } } });
}
static SIG__a_price_was_asked: rt::Sig = rt::Sig { name: "_a_price_was_asked", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The repeat card, for a line that is about something already on a prescription.
pub fn _the_prescribed_course(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::add(&rt::add(&self::_words_of(&[v_reading.clone()])?, rt::k(K + 4 /*   */))?, &self::_the_earlier(&[v_memory.clone()])?)?;
    if (!rt::truthy(&v_said) || !rt::truthy(&self::_names_any(&[v_said.clone(), rt::g(n::G__PRESCRIBED)])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_names_any(&[v_said.clone(), rt::g(n::G__NOT_A_PRESCRIPTION)])?) {
        return Ok(V::None);
    }
    return Ok(rt::g(n::G__PRESCRIBED_CARD));
}
static SIG__the_prescribed_course: rt::Sig = rt::Sig { name: "_the_prescribed_course", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// The pet card when an animal is in the line or in the turn before it, else None.
///
/// The animal is read here rather than in a guard because a guard is handed only the reading:
/// "my cat has a runny eye" then "is there anything from the chemist" is a question about the
/// cat, and the understanding engine does not always say the second line leans on the first -
/// when it does not, a guard sees a line with no animal in it and the row never fires.
pub fn _a_pet_at_the_counter(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::add(&rt::add(&self::_words_of(&[v_reading.clone()])?, rt::k(K + 4 /*   */))?, &self::_the_earlier(&[v_memory.clone()])?)?;
    if (!rt::truthy(&rt::strip(&v_said)?) || !rt::truthy(&self::_names_any(&[v_said.clone(), rt::g(n::G__PETS)])?)) {
        return Ok(V::None);
    }
    return Ok(rt::g(n::G__PET_CARD));
}
static SIG__a_pet_at_the_counter: rt::Sig = rt::Sig { name: "_a_pet_at_the_counter", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_last_user, rt::import_from(crate::memory::ID, "last_user")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 5).clone());
    rt::gset(n::G__COUNTER, rt::k(K + 6).clone());
    rt::gset(n::G__ASKING_FOR_IT, rt::k(K + 7).clone());
    rt::gset(n::G__ITS_A_HEADACHE, rt::k(K + 8).clone());
    rt::gset(n::G__ITS_A_BACK, rt::k(K + 9).clone());
    rt::gset(n::G__ITS_PERIOD_PAIN, rt::k(K + 10).clone());
    rt::gset(n::G__ITS_A_SORE_THROAT, rt::k(K + 11).clone());
    rt::gset(n::G__ITS_A_COUGH, rt::k(K + 12).clone());
    rt::gset(n::G__ITS_A_COLD, rt::k(K + 13).clone());
    rt::gset(n::G__ITS_HAY_FEVER, rt::k(K + 14).clone());
    rt::gset(n::G__ITS_HEARTBURN, rt::k(K + 15).clone());
    rt::gset(n::G__ITS_DIARRHOEA, rt::k(K + 16).clone());
    rt::gset(n::G__ITS_CONSTIPATION, rt::k(K + 17).clone());
    rt::gset(n::G__ITS_THRUSH, rt::k(K + 18).clone());
    rt::gset(n::G__ITS_VERTIGO, rt::k(K + 19).clone());
    rt::gset(n::G__ITS_A_SLEEP_AID, rt::k(K + 20).clone());
    rt::gset(n::G__ITS_CYSTITIS, rt::k(K + 21).clone());
    rt::gset(n::G__ITS_AN_EARACHE, rt::k(K + 22).clone());
    rt::gset(n::G__HEADACHE_CARD, rt::k(K + 23).clone());
    rt::gset(n::G__BACK_CARD, rt::k(K + 24).clone());
    rt::gset(n::G__PERIOD_CARD, rt::k(K + 25).clone());
    rt::gset(n::G__THROAT_CARD, rt::k(K + 26).clone());
    rt::gset(n::G__COUGH_CARD, rt::k(K + 27).clone());
    rt::gset(n::G__COLD_CARD, rt::k(K + 28).clone());
    rt::gset(n::G__HAY_FEVER_CARD, rt::k(K + 29).clone());
    rt::gset(n::G__HEARTBURN_CARD, rt::k(K + 30).clone());
    rt::gset(n::G__DIARRHOEA_CARD, rt::k(K + 31).clone());
    rt::gset(n::G__CONSTIPATION_CARD, rt::k(K + 32).clone());
    rt::gset(n::G__THRUSH_CARD, rt::k(K + 33).clone());
    rt::gset(n::G__VERTIGO_CARD, rt::k(K + 34).clone());
    rt::gset(n::G__SLEEP_CARD, rt::k(K + 35).clone());
    rt::gset(n::G__CYSTITIS_CARD, rt::k(K + 36).clone());
    rt::gset(n::G__EARACHE_CARD, rt::k(K + 37).clone());
    rt::gset(n::G__KINDS, V::tuple(vec![V::tuple(vec![rt::g_checked(n::G__ITS_A_HEADACHE, "_ITS_A_HEADACHE")?, rt::g_checked(n::G__HEADACHE_CARD, "_HEADACHE_CARD")?]), V::tuple(vec![rt::g_checked(n::G__ITS_A_BACK, "_ITS_A_BACK")?, rt::g_checked(n::G__BACK_CARD, "_BACK_CARD")?]), V::tuple(vec![rt::g_checked(n::G__ITS_PERIOD_PAIN, "_ITS_PERIOD_PAIN")?, rt::g_checked(n::G__PERIOD_CARD, "_PERIOD_CARD")?]), V::tuple(vec![rt::g_checked(n::G__ITS_A_SORE_THROAT, "_ITS_A_SORE_THROAT")?, rt::g_checked(n::G__THROAT_CARD, "_THROAT_CARD")?]), V::tuple(vec![rt::g_checked(n::G__ITS_A_COUGH, "_ITS_A_COUGH")?, rt::g_checked(n::G__COUGH_CARD, "_COUGH_CARD")?]), V::tuple(vec![rt::g_checked(n::G__ITS_A_COLD, "_ITS_A_COLD")?, rt::g_checked(n::G__COLD_CARD, "_COLD_CARD")?]), V::tuple(vec![rt::g_checked(n::G__ITS_HAY_FEVER, "_ITS_HAY_FEVER")?, rt::g_checked(n::G__HAY_FEVER_CARD, "_HAY_FEVER_CARD")?]), V::tuple(vec![rt::g_checked(n::G__ITS_HEARTBURN, "_ITS_HEARTBURN")?, rt::g_checked(n::G__HEARTBURN_CARD, "_HEARTBURN_CARD")?]), V::tuple(vec![rt::g_checked(n::G__ITS_DIARRHOEA, "_ITS_DIARRHOEA")?, rt::g_checked(n::G__DIARRHOEA_CARD, "_DIARRHOEA_CARD")?]), V::tuple(vec![rt::g_checked(n::G__ITS_CONSTIPATION, "_ITS_CONSTIPATION")?, rt::g_checked(n::G__CONSTIPATION_CARD, "_CONSTIPATION_CARD")?]), V::tuple(vec![rt::g_checked(n::G__ITS_THRUSH, "_ITS_THRUSH")?, rt::g_checked(n::G__THRUSH_CARD, "_THRUSH_CARD")?]), V::tuple(vec![rt::g_checked(n::G__ITS_VERTIGO, "_ITS_VERTIGO")?, rt::g_checked(n::G__VERTIGO_CARD, "_VERTIGO_CARD")?]), V::tuple(vec![rt::g_checked(n::G__ITS_A_SLEEP_AID, "_ITS_A_SLEEP_AID")?, rt::g_checked(n::G__SLEEP_CARD, "_SLEEP_CARD")?]), V::tuple(vec![rt::g_checked(n::G__ITS_CYSTITIS, "_ITS_CYSTITIS")?, rt::g_checked(n::G__CYSTITIS_CARD, "_CYSTITIS_CARD")?]), V::tuple(vec![rt::g_checked(n::G__ITS_AN_EARACHE, "_ITS_AN_EARACHE")?, rt::g_checked(n::G__EARACHE_CARD, "_EARACHE_CARD")?])]));
    rt::gset(n::G__NOT_A_SYMPTOM, rt::k(K + 38).clone());
    rt::gset(n::G__words_of, rt::def(&SIG__words_of, vec![], self::_words_of));
    rt::gset(n::G__the_earlier, rt::def(&SIG__the_earlier, vec![], self::_the_earlier));
    rt::gset(n::G__the_kind_in, rt::def(&SIG__the_kind_in, vec![], self::_the_kind_in));
    rt::gset(n::G__the_kind, rt::def(&SIG__the_kind, vec![V::Undef, V::None], self::_the_kind));
    rt::gset(n::G__OWN_BRAND_CARD, rt::k(K + 39).clone());
    rt::gset(n::G__PRESCRIBED_CARD, rt::k(K + 40).clone());
    rt::gset(n::G__PET_CARD, rt::k(K + 41).clone());
    rt::gset(n::G__PRICE_WORDS, rt::k(K + 42).clone());
    rt::gset(n::G__MEDICINE_THINGS, rt::k(K + 43).clone());
    rt::gset(n::G__PETS, rt::k(K + 44).clone());
    rt::gset(n::G__PRESCRIBED, rt::k(K + 45).clone());
    rt::gset(n::G__IS_PREGNANT, rt::k(K + 46).clone());
    rt::gset(n::G__IS_A_CHILD, rt::k(K + 47).clone());
    rt::gset(n::G__PREGNANT_CARD, rt::k(K + 48).clone());
    rt::gset(n::G__CHILD_CARD, rt::k(K + 49).clone());
    rt::gset(n::G__a_person_the_shelf_treats_differently, rt::def(&SIG__a_person_the_shelf_treats_differently, vec![], self::_a_person_the_shelf_treats_differently));
    rt::gset(n::G__at_the_counter, rt::def(&SIG__at_the_counter, vec![], self::_at_the_counter));
    rt::gset(n::G__said, rt::def(&SIG__said, vec![], self::_said));
    rt::gset(n::G__names_any, rt::def(&SIG__names_any, vec![], self::_names_any));
    rt::gset(n::G__the_own_brand, rt::def(&SIG__the_own_brand, vec![], self::_the_own_brand));
    rt::gset(n::G__NOT_A_SHELF_PRICE, rt::k(K + 50).clone());
    rt::gset(n::G__a_price_was_asked, rt::def(&SIG__a_price_was_asked, vec![], self::_a_price_was_asked));
    rt::gset(n::G__NOT_A_PRESCRIPTION, rt::k(K + 51).clone());
    rt::gset(n::G__the_prescribed_course, rt::def(&SIG__the_prescribed_course, vec![], self::_the_prescribed_course));
    rt::gset(n::G__a_pet_at_the_counter, rt::def(&SIG__a_pet_at_the_counter, vec![], self::_a_pet_at_the_counter));
    rt::gset(n::G__PET_WORDS_FOR_AVOID, rt::g_checked(n::G__PETS, "_PETS")?);
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 52 /* at-the-counter */).clone(), V::tuple(vec![rt::g_checked(n::G__COUNTER, "_COUNTER")?, rt::g_checked(n::G__ASKING_FOR_IT, "_ASKING_FOR_IT")?]), rt::g(n::G__at_the_counter), rt::g_checked(n::G__NOT_A_SYMPTOM, "_NOT_A_SYMPTOM")?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 53 /* a-pet-at-the-counter */).clone(), V::tuple(vec![rt::g_checked(n::G__COUNTER, "_COUNTER")?, rt::g_checked(n::G__ASKING_FOR_IT, "_ASKING_FOR_IT")?]), rt::g(n::G__a_pet_at_the_counter), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(4), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 54 /* the-own-brand */).clone(), V::tuple(vec![rt::g_checked(n::G__PRICE_WORDS, "_PRICE_WORDS")?, rt::g_checked(n::G__MEDICINE_THINGS, "_MEDICINE_THINGS")?]), rt::g(n::G__the_own_brand), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(7), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_price_was_asked), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 55 /* a-prescribed-course */).clone(), V::tuple(vec![rt::g_checked(n::G__COUNTER, "_COUNTER")?, rt::k(K + 56).clone()]), rt::g(n::G__the_prescribed_course), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(5), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
