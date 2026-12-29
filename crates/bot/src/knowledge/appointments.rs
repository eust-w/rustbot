//! Generated from `bot/knowledge/appointments.py` by tools/py2rs.py.
//!
//! What to do before an appointment, asked either way round.
//!
//! A domain of its own because the question is about the visit rather than about the body: the same
//! "do i need to do anything before i go" wants the dentist's answer after a dentist and the fasting
//! rule after a blood test, and it reaches nothing at all if the kind of visit is not part of the
//! key. It answers health, so a follow-up in a health conversation can find it - a domain that does
//! not declare health is never searched with the line before it.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 131;
const K: u32 = 10074;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 10882;
    pub const G_entry: u32 = 10883;
    pub const G_ANSWERS: u32 = 10884;
    pub const G__APPOINTMENT_KINDS: u32 = 10885;
    pub const G__BEFORE_IT: u32 = 10886;
    pub const G__NOT_ABOUT_GETTING_READY: u32 = 10887;
    pub const G__ITS_A_BLOOD_TEST: u32 = 10888;
    pub const G__ITS_A_SCAN: u32 = 10889;
    pub const G__ITS_THE_DENTIST: u32 = 10890;
    pub const G__ITS_THE_OPTICIAN: u32 = 10891;
    pub const G__ITS_AN_OPERATION: u32 = 10892;
    pub const G__NOT_THE_FASTING: u32 = 10893;
    pub const G__MEDICINE_NAMED: u32 = 10894;
    pub const G__A_LIST_TO_CARRY: u32 = 10895;
    pub const G__a_dose_is_the_question: u32 = 10896;
    pub const G__the_line_before: u32 = 10897;
    pub const G__A_FAST_LENGTH_ASK: u32 = 10898;
    pub const G__A_TEST_THAT_TAKES: u32 = 10899;
    pub const G__the_line_wants_a_length: u32 = 10900;
    pub const G__before_an_appointment: u32 = 10901;
    pub const G__PREPARING_SUBJECT: u32 = 10902;
    pub const G__PREPARING_ASK: u32 = 10903;
    pub const G__NOT_A_MEDICAL_VISIT: u32 = 10904;
    pub const G__STILL_MEDICAL: u32 = 10905;
    pub const G__follows_an_appointment: u32 = 10906;
    pub const G_ENTRIES: u32 = 10907;
}


/// A tablet question rather than a fasting one, and not a list to carry in.
///
/// The verb is what divides them: "should i take my medication before surgery" is a dose, and
/// "should i bring my medication list to the hospital" is a thing to put in a bag, which is what
/// the preparation card answers.
pub fn _a_dose_is_the_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    if !{ let mut r1 = false;
    'g1: for x2 in rt::iter(&rt::g(n::G__MEDICINE_NAMED))? {
    let v_word = x2;
    if rt::contains(&v_line, &v_word)? { r1 = true; break 'g1; }
    }
r1 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!{ let mut r3 = false;
    'g3: for x4 in rt::iter(&rt::g(n::G__A_LIST_TO_CARRY))? {
    let v_word = x4;
    if rt::contains(&v_line, &v_word)? { r3 = true; break 'g3; }
    }
r3 }));
}
static SIG__a_dose_is_the_question: rt::Sig = rt::Sig { name: "_a_dose_is_the_question", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The user's last line, or "" - read from whatever the runtime hands a card.
///
/// The understanding only hands the earlier line back as `leans_on` when the new line points at
/// nothing of its own, and "should i eat before" names food, so the lean is None exactly on the
/// follow-ups that need it most. The card reads the chat itself instead, and it reads it several
/// ways, because a card is passed a memory whose shape is the runtime's business: a helper that
/// moved, a turn that spells the user's line differently, or a copy of the memory with no turns
/// are all things a later change can do, and each one used to turn this card silently back into
/// the general one.
pub fn _the_line_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_key = V::Undef;
    let mut v_said = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    if rt::isa(&v_reading, &[B::dict]) {
        'l6: for x5 in rt::iter(rt::k(K + 0))? {
            v_key = x5;
            v_said = rt::get(&v_reading, &v_key)?;
            if (rt::isa(&v_said, &[B::str]) && rt::truthy(&rt::strip(&v_said)?)) {
                return Ok(rt::lower(&rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&v_said)?], &[])?)?);
            }
        }
    }
    let r7: Result<(), rt::Exc> = 't7: {
        let _ = rt::tr!('t7, rt::import_from(crate::memory::ID, "last_user"));
        v_said = rt::tr!('t7, crate::memory::last_user(&[v_memory.clone(), V::Int(1)]));
        Ok(())
    };
    if let Err(e7) = r7 {
        {
            v_said = rt::k(K + 2 /*  */).clone();
        }
    }
    if (rt::isa(&v_said, &[B::str]) && rt::truthy(&rt::strip(&v_said)?)) {
        return Ok(rt::lower(&rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&v_said)?], &[])?)?);
    }
    v_turns = V::list(vec![]);
    if rt::isa(&v_memory, &[B::dict]) {
        v_turns = { let o9 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o9) { o9 } else { { let o8 = rt::get(&v_memory, rt::k(K + 3 /* history */))?; if rt::truthy(&o8) { o8 } else { V::list(vec![]) } } } };
    }
    'l12: for x10 in rt::iter(&rt::b(B::reversed, &[rt::b(B::list, &[{ let o11 = v_turns.clone(); if rt::truthy(&o11) { o11 } else { rt::k(K + 5).clone() } }], &[])?], &[])?)? {
        v_turn = x10;
        if rt::isa(&v_turn, &[B::dict]) {
            'l14: for x13 in rt::iter(rt::k(K + 6))? {
                v_key = x13;
                v_said = rt::get(&v_turn, &v_key)?;
                if (rt::isa(&v_said, &[B::str]) && rt::truthy(&rt::strip(&v_said)?)) {
                    return Ok(rt::lower(&rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&v_said)?], &[])?)?);
                }
            }
        }
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG__the_line_before: rt::Sig = rt::Sig { name: "_the_line_before", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// Whether the line asks how long to go without food, which is the hours and not this advice.
///
/// `memory["understood"]["wants"]` is the shared reading of the shape of answer a line asks for,
/// written once by bot/modules/intent.py, and "time" is a length. This card has no length in it,
/// so on a fasting question it stands aside and the row in health.py that opens with "eight to
/// twelve hours without food" answers. The card keeps every line it can answer itself: "do i
/// need to fast", "what should i do before a blood test", "what should i bring", and "how long
/// does a fasting blood test take", whose five minutes in the chair are here.
pub fn _the_line_wants_a_length(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_reading = a[1].clone();
    if !rt::eq_str(&rt::lower(&rt::strip(&rt::str(&{ let o15 = rt::get(&{ let o17 = v_reading.clone(); if rt::truthy(&o17) { o17 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* wants */))?; if rt::truthy(&o15) { o15 } else { rt::k(K + 2 /*  */).clone() } }))?)?, "time") {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_TEST_THAT_TAKES), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_FAST_LENGTH_ASK), "search", &[v_line.clone()], &[])?)));
}
static SIG__the_line_wants_a_length: rt::Sig = rt::Sig { name: "_the_line_wants_a_length", params: &["line", "reading"], positional: 2, vararg: false, kwarg: false };

/// The card for the kind of appointment the line is about, or the general one.
pub fn _before_an_appointment(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_leans = V::Undef;
    let mut v_before = V::Undef;
    let mut v_earlier = V::Undef;
    v_line = rt::lower(&rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::str(&{ let o18 = rt::get(&{ let o20 = v_reading.clone(); if rt::truthy(&o20) { o20 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* text */))?; if rt::truthy(&o18) { o18 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?)?;
    v_leans = rt::get(&{ let o22 = v_reading.clone(); if rt::truthy(&o22) { o22 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 10 /* leans_on */))?;
    v_before = rt::k(K + 2 /*  */).clone();
    if (rt::isa(&v_leans, &[B::dict]) && rt::truthy(&rt::get(&v_leans, rt::k(K + 9 /* text */))?)) {
        v_before = rt::lower(&rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::str(&{ let o23 = rt::get(&v_leans, rt::k(K + 9 /* text */))?; if rt::truthy(&o23) { o23 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?)?;
    }
    if (!rt::truthy(&v_before) || !{ let mut r24 = false;
    'g24: for x25 in rt::iter(&rt::g(n::G__APPOINTMENT_KINDS))? {
    let v_word = x25;
    if rt::contains(&v_line, &v_word)? { r24 = true; break 'g24; }
    }
r24 }) {
        v_earlier = self::_the_line_before(&[v_memory.clone(), v_reading.clone()])?;
        if (rt::truthy(&v_earlier) && !rt::contains(&v_line, &v_earlier)?) {
            v_before = rt::strip(&rt::add(&rt::add(&v_before, rt::k(K + 1 /*   */))?, &v_earlier)?)?;
        }
    }
    if rt::truthy(&v_before) {
        let z26 = rt::add(rt::k(K + 1 /*   */), &v_before)?;
        rt::iadd(&mut v_line, &z26)?;
    }
    if ({ let mut r27 = false;
    'g27: for x28 in rt::iter(&rt::g(n::G__NOT_A_MEDICAL_VISIT))? {
    let v_word = x28;
    if rt::contains(&v_line, &v_word)? { r27 = true; break 'g27; }
    }
r27 } && !{ let mut r29 = false;
    'g29: for x30 in rt::iter(&rt::g(n::G__STILL_MEDICAL))? {
    let v_word = x30;
    if rt::contains(&v_line, &v_word)? { r29 = true; break 'g29; }
    }
r29 }) {
        return Ok(V::None);
    }
    if ({ let mut r31 = false;
    'g31: for x32 in rt::iter(&rt::g(n::G__ITS_AN_OPERATION))? {
    let v_word = x32;
    if rt::contains(&v_line, &v_word)? { r31 = true; break 'g31; }
    }
r31 } && rt::truthy(&self::_a_dose_is_the_question(&[v_line.clone()])?)) {
        return Ok(V::None);
    }
    if ({ let mut r33 = false;
    'g33: for x34 in rt::iter(&rt::g(n::G__ITS_AN_OPERATION))? {
    let v_word = x34;
    if rt::contains(&v_line, &v_word)? { r33 = true; break 'g33; }
    }
r33 } && !{ let mut r35 = false;
    'g35: for x36 in rt::iter(&rt::g(n::G__NOT_THE_FASTING))? {
    let v_word = x36;
    if rt::contains(&v_line, &v_word)? { r35 = true; break 'g35; }
    }
r35 } && !{ let mut r37 = false;
    'g37: for x38 in rt::iter(rt::k(K + 11))? {
    let v_word = x38;
    if rt::contains(&v_line, &v_word)? { r37 = true; break 'g37; }
    }
r37 }) {
        return Ok(rt::k(K + 12).clone());
    }
    if { let mut r39 = false;
    'g39: for x40 in rt::iter(&rt::g(n::G__ITS_A_BLOOD_TEST))? {
    let v_word = x40;
    if rt::contains(&v_line, &v_word)? { r39 = true; break 'g39; }
    }
r39 } {
        if rt::truthy(&self::_the_line_wants_a_length(&[v_line.clone(), v_reading.clone()])?) {
            return Ok(V::None);
        }
        return Ok(rt::k(K + 13).clone());
    }
    if { let mut r41 = false;
    'g41: for x42 in rt::iter(&rt::g(n::G__ITS_A_SCAN))? {
    let v_word = x42;
    if rt::contains(&v_line, &v_word)? { r41 = true; break 'g41; }
    }
r41 } {
        return Ok(rt::k(K + 14).clone());
    }
    if { let mut r43 = false;
    'g43: for x44 in rt::iter(&rt::g(n::G__ITS_THE_DENTIST))? {
    let v_word = x44;
    if rt::contains(&v_line, &v_word)? { r43 = true; break 'g43; }
    }
r43 } {
        return Ok(rt::k(K + 15).clone());
    }
    if { let mut r45 = false;
    'g45: for x46 in rt::iter(&rt::g(n::G__ITS_THE_OPTICIAN))? {
    let v_word = x46;
    if rt::contains(&v_line, &v_word)? { r45 = true; break 'g45; }
    }
r45 } {
        return Ok(rt::k(K + 16).clone());
    }
    return Ok(rt::k(K + 17).clone());
}
static SIG__before_an_appointment: rt::Sig = rt::Sig { name: "_before_an_appointment", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// Whether this line is a question about an appointment the line before it named.
pub fn _follows_an_appointment(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_leans = V::Undef;
    let mut v_before = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_leans = rt::get(&v_understood, rt::k(K + 10 /* leans_on */))?;
    if !rt::isa(&v_leans, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_before = rt::join(rt::k(K + 1 /*   */), { let mut l47: Vec<V> = Vec::new();
    for x48 in rt::iter(rt::k(K + 18))? {
    let v_part = x48;
    l47.push(rt::str(&{ let o49 = rt::get(&v_leans, &v_part)?; if rt::truthy(&o49) { o49 } else { rt::k(K + 2 /*  */).clone() } }));
    }
l47 })?;
    v_before = rt::lower(&rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&v_before)?], &[])?)?;
    if !rt::truthy(&v_before) {
        return Ok(V::Bool(false));
    }
    if ({ let mut r50 = false;
    'g50: for x51 in rt::iter(&rt::g(n::G__NOT_A_MEDICAL_VISIT))? {
    let v_word = x51;
    if rt::contains(&v_before, &v_word)? { r50 = true; break 'g50; }
    }
r50 } && !{ let mut r52 = false;
    'g52: for x53 in rt::iter(&rt::g(n::G__STILL_MEDICAL))? {
    let v_word = x53;
    if rt::contains(&v_before, &v_word)? { r52 = true; break 'g52; }
    }
r52 }) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r54 = false;
    'g54: for x55 in rt::iter(&rt::g(n::G__APPOINTMENT_KINDS))? {
    let v_word = x55;
    if rt::contains(&v_before, &v_word)? { r54 = true; break 'g54; }
    }
r54 }));
}
static SIG__follows_an_appointment: rt::Sig = rt::Sig { name: "_follows_an_appointment", params: &["understood"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 19).clone());
    rt::gset(n::G__APPOINTMENT_KINDS, rt::k(K + 20).clone());
    rt::gset(n::G__BEFORE_IT, rt::k(K + 21).clone());
    rt::gset(n::G__NOT_ABOUT_GETTING_READY, rt::k(K + 22).clone());
    rt::gset(n::G__ITS_A_BLOOD_TEST, rt::k(K + 23).clone());
    rt::gset(n::G__ITS_A_SCAN, rt::k(K + 24).clone());
    rt::gset(n::G__ITS_THE_DENTIST, rt::k(K + 25).clone());
    rt::gset(n::G__ITS_THE_OPTICIAN, rt::k(K + 26).clone());
    rt::gset(n::G__ITS_AN_OPERATION, rt::k(K + 27).clone());
    rt::gset(n::G__NOT_THE_FASTING, rt::k(K + 28).clone());
    rt::gset(n::G__MEDICINE_NAMED, rt::k(K + 29).clone());
    rt::gset(n::G__A_LIST_TO_CARRY, rt::k(K + 30).clone());
    rt::gset(n::G__a_dose_is_the_question, rt::def(&SIG__a_dose_is_the_question, vec![], self::_a_dose_is_the_question));
    rt::gset(n::G__the_line_before, rt::def(&SIG__the_line_before, vec![], self::_the_line_before));
    rt::gset(n::G__A_FAST_LENGTH_ASK, rt::pattern(rt::k(K + 31), &V::Int(2))?);
    rt::gset(n::G__A_TEST_THAT_TAKES, rt::pattern(rt::k(K + 32), &V::Int(2))?);
    rt::gset(n::G__the_line_wants_a_length, rt::def(&SIG__the_line_wants_a_length, vec![], self::_the_line_wants_a_length));
    rt::gset(n::G__before_an_appointment, rt::def(&SIG__before_an_appointment, vec![], self::_before_an_appointment));
    rt::gset(n::G__PREPARING_SUBJECT, rt::k(K + 33).clone());
    rt::gset(n::G__PREPARING_ASK, rt::k(K + 34).clone());
    rt::gset(n::G__NOT_A_MEDICAL_VISIT, rt::k(K + 35).clone());
    rt::gset(n::G__STILL_MEDICAL, rt::k(K + 36).clone());
    rt::gset(n::G__follows_an_appointment, rt::def(&SIG__follows_an_appointment, vec![], self::_follows_an_appointment));
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 37 /* before-an-appointment */).clone(), V::tuple(vec![rt::g_checked(n::G__APPOINTMENT_KINDS, "_APPOINTMENT_KINDS")?, rt::g_checked(n::G__BEFORE_IT, "_BEFORE_IT")?]), rt::g(n::G__before_an_appointment), rt::g_checked(n::G__NOT_ABOUT_GETTING_READY, "_NOT_ABOUT_GETTING_READY")?, V::Int(0), rt::g_checked(n::G__APPOINTMENT_KINDS, "_APPOINTMENT_KINDS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 38 /* before-an-appointment-follow-up */).clone(), V::tuple(vec![rt::g_checked(n::G__PREPARING_SUBJECT, "_PREPARING_SUBJECT")?, rt::g_checked(n::G__PREPARING_ASK, "_PREPARING_ASK")?]), rt::g(n::G__before_an_appointment), rt::g_checked(n::G__NOT_ABOUT_GETTING_READY, "_NOT_ABOUT_GETTING_READY")?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__follows_an_appointment), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
