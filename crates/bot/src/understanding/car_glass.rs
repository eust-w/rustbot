//! Generated from `bot/understanding/car_glass.py` by tools/py2rs.py.
//!
//! The glass of a car, which is a question about light and weather, not about damage.
//!
//! The claim row in `bot/knowledge/cars.py` keys the window itself - "car window", "my car window" -
//! and the word *car* inside that phrase also counts for the second half of the row's trigger, so one
//! phrase proved both halves of the match. Every question about a car window landed on the claim
//! card:
//!
//!     can you tan through a car window       -> "Nobody was hurt, so this is a report and a claim"
//!     why do my car windows mist up          -> the same
//!     how do i stop my car window icing over -> the same
//!
//! Three rows already answer those lines - the glass, the demister and the scraper - and none of them
//! got the line. So the row is held off by a reading rather than by a longer key list: a line that
//! names a car window and says nothing about damage is somebody else's answer.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 517;
const K: u32 = 73796;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 39434;
    pub const G_A_WINDOW_ON_A_CAR: u32 = 39435;
    pub const G__SOMEBODY_DID_IT: u32 = 39436;
    pub const G__THE_GLASS_ITSELF: u32 = 39437;
    pub const G__A_FAULT: u32 = 39438;
    pub const G__names_one_of: u32 = 39439;
    pub const G_a_window_on_a_car_is_not_a_damage: u32 = 39440;
}


pub fn _names_one_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_parts = a[1].clone();
    return Ok(V::Bool({ let mut r1 = false;
    'g1: for x2 in rt::iter(&v_parts)? {
    let v_part = x2;
    if rt::contains(&rt::rem(rt::k(K + 0 /*  %s */), &v_said)?, &rt::rem(rt::k(K + 0 /*  %s */), &v_part)?)? { r1 = true; break 'g1; }
    }
r1 }));
}
static SIG__names_one_of: rt::Sig = rt::Sig { name: "_names_one_of", params: &["said", "parts"], positional: 2, vararg: false, kwarg: false };

/// False when the line is about the car's glass rather than about damage to it.
///
/// The claim row keys the window itself, so every question about a car window landed on it. Both
/// halves of that proof are in the reading, so the reading is where it is undone: a line that
/// names a car window and asks about the glass or a fault of it, with nobody in the line doing
/// anything, is somebody else's answer. A line that says somebody smashed, keyed or broke into
/// the car keeps the claim card, because the person doing it is in the line.
pub fn a_window_on_a_car_is_not_a_damage(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_said = rt::lower(&rt::join(rt::k(K + 1 /*   */), { let mut l3: Vec<V> = Vec::new();
    for x4 in rt::iter(&V::tuple(vec![rt::get(&v_understood, rt::k(K + 2 /* text */))?, rt::get(&v_understood, rt::k(K + 3 /* clean */))?, rt::get(&v_understood, rt::k(K + 4 /* raw */))?, rt::join(rt::k(K + 1 /*   */), { let mut l5: Vec<V> = Vec::new();
    for x6 in rt::iter(&{ let o7 = rt::get(&v_understood, rt::k(K + 6 /* words */))?; if rt::truthy(&o7) { o7 } else { rt::k(K + 5).clone() } })? {
    let v_word = x6;
    l5.push(rt::str(&v_word));
    }
l5 })?]))? {
    let v_part = x4;
    if !rt::truthy(&v_part) { continue; }
    l3.push(rt::str(&v_part));
    }
l3 })?)?;
    if (!rt::truthy(&rt::strip(&v_said)?) || !rt::truthy(&rt::method(&rt::g(n::G_A_WINDOW_ON_A_CAR), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&self::_names_one_of(&[v_said.clone(), rt::g(n::G__SOMEBODY_DID_IT)])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::truthy(&self::_names_one_of(&[v_said.clone(), rt::g(n::G__A_FAULT)])?)));
}
static SIG_a_window_on_a_car_is_not_a_damage: rt::Sig = rt::Sig { name: "a_window_on_a_car_is_not_a_damage", params: &["understood"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_A_WINDOW_ON_A_CAR, rt::pattern(rt::k(K + 7), &V::Int(2))?);
    rt::gset(n::G__SOMEBODY_DID_IT, rt::k(K + 8).clone());
    rt::gset(n::G__THE_GLASS_ITSELF, rt::k(K + 9).clone());
    rt::gset(n::G__A_FAULT, rt::add(&rt::g_checked(n::G__THE_GLASS_ITSELF, "_THE_GLASS_ITSELF")?, rt::k(K + 10))?);
    rt::gset(n::G__names_one_of, rt::def(&SIG__names_one_of, vec![], self::_names_one_of));
    rt::gset(n::G_a_window_on_a_car_is_not_a_damage, rt::def(&SIG_a_window_on_a_car_is_not_a_damage, vec![], self::a_window_on_a_car_is_not_a_damage));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
