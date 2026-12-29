//! Generated from `bot/knowledge/travel_health.py` by tools/py2rs.py.
//!
//! The jabs, the medicines and the health paperwork of a trip.
//!
//! A domain of its own because the question is about the trip rather than about the body: "do i need
//! any jabs for thailand" wants when to book and which ones, and "can i take my medication to italy"
//! wants the hand-luggage rule and the label on the box. Both were answered by the pharmacist hedge,
//! which is honest and never says either, and "what jabs do i need for kenya" was the explainer of
//! what a vaccine is - a good answer to a different question.
//!
//! The country named is what makes it a trip: a line about a baby's jabs or about mixing two
//! medicines names no place, and it stays with the health rows. That is the whole of the guard, so
//! the rows are narrow on purpose.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 276;
const K: u32 = 52335;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 22418;
    pub const G_entry: u32 = 22419;
    pub const G_ANSWERS: u32 = 22420;
    pub const G__JABS: u32 = 22421;
    pub const G__JABS_ASK: u32 = 22422;
    pub const G__MEDICINES: u32 = 22423;
    pub const G__MEDICINES_ASK: u32 = 22424;
    pub const G__PLACES: u32 = 22425;
    pub const G__ROUTINE: u32 = 22426;
    pub const G__YELLOW_FEVER: u32 = 22427;
    pub const G__MALARIA: u32 = 22428;
    pub const G__ROUTINE_PLACE: u32 = 22429;
    pub const G__AWAY: u32 = 22430;
    pub const G__PLACE: u32 = 22431;
    pub const G__ANIMAL: u32 = 22432;
    pub const G__NOT_A_TRIP: u32 = 22433;
    pub const G__A_BARE_NEED: u32 = 22434;
    pub const G__a_trip_is_named: u32 = 22435;
    pub const G__A_TRAVEL_CLINIC: u32 = 22436;
    pub const G__THE_REST_OF_THE_LIST: u32 = 22437;
    pub const G__CHECK_IT: u32 = 22438;
    pub const G__WHEN_TO_BOOK_BARE: u32 = 22439;
    pub const G__OTHER_ONES: u32 = 22440;
    pub const G__YELLOW_SENTENCE: u32 = 22441;
    pub const G__MALARIA_SENTENCE: u32 = 22442;
    pub const G__MALARIA_ASKED: u32 = 22443;
    pub const G__YELLOW_ASKED: u32 = 22444;
    pub const G__place_named: u32 = 22445;
    pub const G__the_jabs_reply: u32 = 22446;
    pub const G__MEDICINES_REPLY: u32 = 22447;
    pub const G_ENTRIES: u32 = 22448;
}


/// True when the line names somewhere to go, or says the words for going away.
///
/// The jabs and the medicines are the trip's question only when there is a trip: "does my baby
/// need her jabs" is the baby row's and "can i take ibuprofen with my medication" is the
/// pharmacist's, and neither names a place. An animal is the same sort of fence: "do i need
/// jabs for my dog to travel abroad" names both the animal and the trip, and it is the pet card
/// that answers it.
pub fn _a_trip_is_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::str(&{ let o1 = rt::get(&v_understood, rt::k(K + 1 /* clean */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } });
    if rt::truthy(&rt::method(&rt::g(n::G__ANIMAL), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__PLACE), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__AWAY), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__A_BARE_NEED), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__NOT_A_TRIP), "search", &[v_text.clone()], &[])?))));
}
static SIG__a_trip_is_named: rt::Sig = rt::Sig { name: "_a_trip_is_named", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The first place in the line, as the person typed it and tidied for the middle of a
/// sentence, or None.
///
/// The routine list is searched first so that "islands in spain" answers for Spain rather than
/// for the Canaries, and the widest list last.
pub fn _place_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_pattern = V::Undef;
    let mut v_there = V::Undef;
    'l3: for x2 in rt::iter(&V::tuple(vec![rt::g(n::G__ROUTINE_PLACE), rt::g(n::G__PLACE)]))? {
        v_pattern = x2;
        v_there = rt::method(&v_pattern, "search", &[v_text.clone()], &[])?;
        if rt::truthy(&v_there) {
            return Ok(rt::lower(&rt::strip(&rt::method(&v_there, "group", &[V::Int(1)], &[])?)?)?);
        }
    }
    return Ok(V::None);
}
static SIG__place_named: rt::Sig = rt::Sig { name: "_place_named", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The answer for the place named, and the list only for a line with no place in it.
///
/// On the base the whole domain gave one five-sentence paragraph: the person who said Kenya was
/// told what "Thailand and most of Asia, Africa and South America" want and then told to look
/// Kenya up. The knowledge is a table keyed by place - the European holiday wants nothing, most
/// of the rest of the world wants hepatitis A and typhoid, and the yellow fever and malaria
/// places say so - and the place named picks the sentence. What the line asked for comes first:
/// "do i need malaria tablets for kenya" leads with malaria and "do i need a yellow fever
/// certificate for brazil" with the certificate.
pub fn _the_jabs_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_place = V::Undef;
    let mut v_name = V::Undef;
    let mut v_malaria = V::Undef;
    let mut v_yellow = V::Undef;
    let mut v_asks_malaria = V::Undef;
    let mut v_asks_yellow = V::Undef;
    let mut v_said = V::Undef;
    v_text = rt::str(&{ let o4 = rt::get(&v_understood, rt::k(K + 1 /* clean */))?; if rt::truthy(&o4) { o4 } else { rt::k(K + 0 /*  */).clone() } });
    v_place = self::_place_named(&[v_text.clone()])?;
    if !rt::truthy(&v_place) {
        return Ok(rt::rem(rt::k(K + 2 /* %s %s */), &V::tuple(vec![rt::g(n::G__A_TRAVEL_CLINIC), rt::g(n::G__THE_REST_OF_THE_LIST)]))?);
    }
    v_name = rt::method(&v_place, "title", &[], &[])?;
    if rt::contains(&rt::g(n::G__ROUTINE), &v_place)? {
        return Ok(rt::rem(rt::k(K + 3), &V::tuple(vec![v_name.clone(), v_name.clone()]))?);
    }
    v_malaria = V::Bool(rt::contains(&rt::g(n::G__MALARIA), &v_place)?);
    v_yellow = V::Bool(rt::contains(&rt::g(n::G__YELLOW_FEVER), &v_place)?);
    v_asks_malaria = { let o5 = v_malaria.clone(); if !rt::truthy(&o5) { o5 } else { rt::method(&rt::g(n::G__MALARIA_ASKED), "search", &[v_text.clone()], &[])? } };
    v_asks_yellow = { let o6 = v_yellow.clone(); if !rt::truthy(&o6) { o6 } else { rt::method(&rt::g(n::G__YELLOW_ASKED), "search", &[v_text.clone()], &[])? } };
    v_said = V::list(vec![]);
    if rt::truthy(&v_asks_malaria) {
        let _ = rt::method(&v_said, "append", &[rt::rem(rt::k(K + 4), &v_name)?], &[])?;
        let _ = rt::method(&v_said, "append", &[rt::g(n::G__WHEN_TO_BOOK_BARE)], &[])?;
        let _ = rt::method(&v_said, "append", &[rt::rem(&rt::g(n::G__OTHER_ONES), &v_name)?], &[])?;
        if rt::truthy(&v_yellow) {
            let _ = rt::method(&v_said, "append", &[rt::rem(&rt::g(n::G__YELLOW_SENTENCE), &v_name)?], &[])?;
        }
    } else {
        if rt::truthy(&v_asks_yellow) {
            let _ = rt::method(&v_said, "append", &[rt::rem(rt::k(K + 5), &v_name)?], &[])?;
            let _ = rt::method(&v_said, "append", &[rt::g(n::G__WHEN_TO_BOOK_BARE)], &[])?;
            let _ = rt::method(&v_said, "append", &[rt::rem(&rt::g(n::G__OTHER_ONES), &v_name)?], &[])?;
            if rt::truthy(&v_malaria) {
                let _ = rt::method(&v_said, "append", &[rt::rem(&rt::g(n::G__MALARIA_SENTENCE), &v_name)?], &[])?;
            }
        } else {
            let _ = rt::method(&v_said, "append", &[rt::rem(rt::k(K + 6), &v_name)?], &[])?;
            if rt::truthy(&v_yellow) {
                let _ = rt::method(&v_said, "append", &[rt::rem(&rt::g(n::G__YELLOW_SENTENCE), &v_name)?], &[])?;
            }
            if rt::truthy(&v_malaria) {
                let _ = rt::method(&v_said, "append", &[rt::rem(&rt::g(n::G__MALARIA_SENTENCE), &v_name)?], &[])?;
            }
        }
    }
    let _ = rt::method(&v_said, "append", &[rt::rem(&rt::g(n::G__CHECK_IT), &v_name)?], &[])?;
    return Ok(rt::method(rt::k(K + 7 /*   */), "join", &[v_said.clone()], &[])?);
}
static SIG__the_jabs_reply: rt::Sig = rt::Sig { name: "_the_jabs_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 8).clone());
    rt::gset(n::G__JABS, rt::k(K + 9).clone());
    rt::gset(n::G__JABS_ASK, rt::k(K + 10).clone());
    rt::gset(n::G__MEDICINES, rt::k(K + 11).clone());
    rt::gset(n::G__MEDICINES_ASK, rt::k(K + 12).clone());
    rt::gset(n::G__PLACES, rt::k(K + 13).clone());
    rt::gset(n::G__ROUTINE, rt::k(K + 14).clone());
    rt::gset(n::G__YELLOW_FEVER, rt::k(K + 15).clone());
    rt::gset(n::G__MALARIA, rt::k(K + 16).clone());
    rt::gset(n::G__ROUTINE_PLACE, rt::pattern(&rt::rem(rt::k(K + 17 /* (?<![a-z])(%s)(?![a-z]) */), &rt::join(rt::k(K + 18 /* | */), { let mut l7: Vec<V> = Vec::new();
    for x8 in rt::iter(&rt::b(B::sorted, &[rt::g_checked(n::G__ROUTINE, "_ROUTINE")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
    let v_place = x8;
    l7.push(rt::b(B::re_escape, &[v_place.clone()], &[])?);
    }
l7 })?)?, &V::Int(2))?);
    rt::gset(n::G__AWAY, rt::pattern(rt::k(K + 19), &V::Int(2))?);
    rt::gset(n::G__PLACE, rt::pattern(&rt::rem(rt::k(K + 17 /* (?<![a-z])(%s)(?![a-z]) */), &rt::join(rt::k(K + 18 /* | */), { let mut l9: Vec<V> = Vec::new();
    for x10 in rt::iter(&rt::b(B::sorted, &[rt::g_checked(n::G__PLACES, "_PLACES")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
    let v_place = x10;
    l9.push(rt::b(B::re_escape, &[v_place.clone()], &[])?);
    }
l9 })?)?, &V::Int(2))?);
    rt::gset(n::G__ANIMAL, rt::pattern(rt::k(K + 20), &V::Int(2))?);
    rt::gset(n::G__NOT_A_TRIP, rt::pattern(rt::k(K + 21), &V::Int(2))?);
    rt::gset(n::G__A_BARE_NEED, rt::pattern(rt::k(K + 22), &V::Int(2))?);
    rt::gset(n::G__a_trip_is_named, rt::def(&SIG__a_trip_is_named, vec![], self::_a_trip_is_named));
    rt::gset(n::G__A_TRAVEL_CLINIC, rt::k(K + 23).clone());
    rt::gset(n::G__THE_REST_OF_THE_LIST, rt::k(K + 24).clone());
    rt::gset(n::G__CHECK_IT, rt::k(K + 25).clone());
    rt::gset(n::G__WHEN_TO_BOOK_BARE, rt::k(K + 26).clone());
    rt::gset(n::G__OTHER_ONES, rt::k(K + 27 /* The other ones for %s are hepatitis A and typhoid. */).clone());
    rt::gset(n::G__YELLOW_SENTENCE, rt::k(K + 28).clone());
    rt::gset(n::G__MALARIA_SENTENCE, rt::k(K + 29).clone());
    rt::gset(n::G__MALARIA_ASKED, rt::pattern(rt::k(K + 30 /* (?<![a-z])(?:malaria|antimalarial|antimalarials)(?![a-z]) */), &V::Int(2))?);
    rt::gset(n::G__YELLOW_ASKED, rt::pattern(rt::k(K + 31 /* (?<![a-z])(?:yellow fever|certificate)(?![a-z]) */), &V::Int(2))?);
    rt::gset(n::G__place_named, rt::def(&SIG__place_named, vec![], self::_place_named));
    rt::gset(n::G__the_jabs_reply, rt::def(&SIG__the_jabs_reply, vec![], self::_the_jabs_reply));
    rt::gset(n::G__MEDICINES_REPLY, rt::k(K + 32).clone());
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 33 /* travel-jabs */).clone(), V::tuple(vec![rt::g_checked(n::G__JABS, "_JABS")?, rt::g_checked(n::G__JABS_ASK, "_JABS_ASK")?]), rt::g(n::G__the_jabs_reply), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_trip_is_named), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 34 /* medication-abroad */).clone(), V::tuple(vec![rt::g_checked(n::G__MEDICINES, "_MEDICINES")?, rt::g_checked(n::G__MEDICINES_ASK, "_MEDICINES_ASK")?]), rt::g_checked(n::G__MEDICINES_REPLY, "_MEDICINES_REPLY")?, rt::k(K + 35).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_trip_is_named), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
