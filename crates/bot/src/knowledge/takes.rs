//! Generated from `bot/knowledge/takes.py` by tools/py2rs.py.
//!
//! How long a job takes: the duration of the thing, asked as a length of time.
//!
//! A whole family of everyday lines asks for a length of time and gets the card that explains the
//! thing instead - how to do it, what it is, why it happens:
//!
//!     how long does it take to defrost a chicken   -> what a part-thawed chicken means
//!     how long does a kitchen renovation take      -> how to get quotes
//!     how long does an mot take                    -> how often the test is due
//!     how long after a filling can i eat           -> what a filling feels like
//!
//! None of those cards says the length of time the line asked for, so the person's actual question
//! went unanswered. Where the card does hold the figure, it holds it in its third sentence, after
//! the method, and STYLE.md asks for the answer in the first sentence.
//!
//! The rows here are that one shape: the thing, and a line that asks how long it takes. Every row
//! carries the asking in `ask=`, so a line that says the same thing without asking keeps the card
//! that answers it:
//!
//!     i passed my driving test last week   -> the congratulations, not the test's 40 minutes
//!     how do i defrost a chicken           -> the method card
//!     how much is an mot                   -> the MOT price row
//!     how long does an mot last            -> the MOT is annual, not a length of time
//!     how do i get my deposit back         -> the deposit card
//!
//! What is deliberately not here: the cooking timetables (cooking.py roasts and boils every food
//! with its own minutes), keeping in the fridge (keeping.py and freshness.py), the lifespan of an
//! appliance (home.py's LIFE table) and the time a machine takes to run a cycle (home.py's
//! MACHINE_TAKES). Those four already answer "how long" for their own subject, and a second table
//! for them would drift.
//!
//! The answers lane owns this file: pass a line you do not answer rather than guessing.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 271;
const K: u32 = 49400;

/// Where this module keeps its names.
pub mod n {
    pub const G__entry: u32 = 21761;
    pub const G__ASK: u32 = 21762;
    pub const G__typed: u32 = 21763;
    pub const G__asks_a_length: u32 = 21764;
    pub const G__COAT_FINISHES: u32 = 21765;
    pub const G__A_FINISH_NAMED: u32 = 21766;
    pub const G__COAT_ASK: u32 = 21767;
    pub const G_ANSWERS: u32 = 21768;
    pub const G_ENTRIES: u32 = 21769;
    pub const G__finish: u32 = 21770;
    pub const G__words: u32 = 21771;
    pub const G__said: u32 = 21772;
}


/// A guard: the row's subject has to be in the line the person typed.
///
/// The reading carries a subject over from an earlier turn, which is right for a follow-up
/// ("how long does it take" after "i took a chicken out the freezer") and wrong here: after
/// "i'm saving for a deposit" and "what have i missed", the line "how long will that take" is
/// rebuilt as "how long will the deposit son take", and the carried-over "deposit" handed it to
/// a deposit row. A guard reads the line itself, so a row of this file answers only a line that
/// names its subject.
pub fn _typed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_flat = V::Undef;
    let mut v_word = V::Undef;
    let mut v_guard = V::Undef;
    v_flat = V::list(vec![]);
    'l2: for x1 in rt::iter(&v_words)? {
        v_word = x1;
        if rt::isa(&v_word, &[B::tuple, B::list]) {
            let _ = rt::method(&v_flat, "extend", &[v_word.clone()], &[])?;
        } else {
            let _ = rt::method(&v_flat, "append", &[v_word.clone()], &[])?;
        }
    }
    v_guard = { static SIG: rt::Sig = rt::Sig { name: "guard", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_flat = v_flat.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o4 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o4) { o4 } else { { let o3 = rt::get(&v_understood, rt::k(K + 1 /* text */))?; if rt::truthy(&o3) { o3 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    return Ok(V::Bool({ let mut r5 = false;
    'g5: for x6 in rt::iter(&v_flat)? {
    let v_word = x6;
    if rt::contains(&v_said, &v_word)? { r5 = true; break 'g5; }
    }
r5 }));
}) };
    return Ok(v_guard.clone());
}
static SIG__typed: rt::Sig = rt::Sig { name: "_typed", params: &[], positional: 0, vararg: true, kwarg: false };

/// Whether the line asks a length of time, as one signal for the score as well as the gate.
///
/// The ask is a hard gate on its own, but a row whose subject is one word ("mot") holds a
/// single position of the line and the matcher drops that before the gate is read. A shape is
/// a second signal in its own right, so the row is read, judged, and put against the card it
/// was losing to.
pub fn _asks_a_length(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_low = V::Undef;
    v_low = rt::lower(&rt::str(&v_text))?;
    return Ok(V::Bool({ let mut r7 = false;
    'g7: for x8 in rt::iter(&rt::g(n::G__ASK))? {
    let v_part = x8;
    if rt::contains(&v_low, &v_part)? { r7 = true; break 'g7; }
    }
r7 }));
}
static SIG__asks_a_length: rt::Sig = rt::Sig { name: "_asks_a_length", params: &["text"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G__entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G__ASK, rt::k(K + 3).clone());
    rt::gset(n::G__typed, rt::def(&SIG__typed, vec![], self::_typed));
    rt::gset(n::G__asks_a_length, rt::def(&SIG__asks_a_length, vec![], self::_asks_a_length));
    rt::gset(n::G__COAT_FINISHES, rt::k(K + 4).clone());
    rt::gset(n::G__A_FINISH_NAMED, V::tuple({ let mut l9: Vec<V> = Vec::new();
    for x10 in rt::iter(&rt::g_checked(n::G__COAT_FINISHES, "_COAT_FINISHES")?)? {
    let u11 = rt::unpack(&x10, 3)?;
    let v__finish = u11[0].clone();
    let v_words = u11[1].clone();
    let v__said = u11[2].clone();
    for x12 in rt::iter(&v_words)? {
    let v_word = x12;
    l9.push(v_word.clone());
    }
    }
l9 }));
    rt::gset(n::G__COAT_ASK, rt::add(&rt::g_checked(n::G__ASK, "_ASK")?, rt::k(K + 5))?);
    rt::gset(n::G_ANSWERS, rt::k(K + 6).clone());
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 7 /* mot-takes */).clone(), rt::k(K + 8).clone(), rt::k(K + 9).clone(), rt::k(K + 10).clone(), V::Int(2), rt::g_checked(n::G__ASK, "_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), self::_typed(&[V::tuple(vec![rt::k(K + 11).clone()])])?, V::tuple(vec![rt::g(n::G__asks_a_length)]), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 12 /* driving-test-takes */).clone(), rt::k(K + 13).clone(), rt::k(K + 14).clone(), rt::k(K + 15).clone(), V::Int(2), rt::g_checked(n::G__ASK, "_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), self::_typed(&[V::tuple(vec![rt::k(K + 16).clone()])])?, V::tuple(vec![rt::g(n::G__asks_a_length)]), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 17 /* kitchen-renovation-takes */).clone(), rt::k(K + 18).clone(), rt::k(K + 19).clone(), rt::k(K + 20).clone(), V::Int(2), rt::g_checked(n::G__ASK, "_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), self::_typed(&[V::tuple(vec![rt::k(K + 21).clone()])])?, V::tuple(vec![rt::g(n::G__asks_a_length)]), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 22 /* paint-between-coats */).clone(), rt::k(K + 23).clone(), rt::k(K + 24).clone(), rt::g_checked(n::G__A_FINISH_NAMED, "_A_FINISH_NAMED")?, V::Int(2), rt::g_checked(n::G__ASK, "_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), self::_typed(&[V::tuple(vec![rt::k(K + 25).clone()])])?, V::tuple(vec![rt::g(n::G__asks_a_length)]), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 26 /* charge-a-phone-takes */).clone(), rt::k(K + 27).clone(), rt::k(K + 28).clone(), rt::k(K + 29).clone(), V::Int(2), rt::g_checked(n::G__ASK, "_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), self::_typed(&[V::tuple(vec![rt::k(K + 30).clone()])])?, V::tuple(vec![rt::g(n::G__asks_a_length)]), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 31 /* defrost-a-chicken-takes */).clone(), rt::k(K + 32).clone(), rt::k(K + 33).clone(), rt::k(K + 34).clone(), V::Int(2), rt::g_checked(n::G__ASK, "_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), self::_typed(&[V::tuple(vec![rt::k(K + 35).clone()])])?, V::tuple(vec![rt::g(n::G__asks_a_length)]), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 36 /* after-a-filling-takes */).clone(), rt::k(K + 37).clone(), rt::k(K + 38).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::g_checked(n::G__ASK, "_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), self::_typed(&[V::tuple(vec![rt::k(K + 39).clone()])])?, V::tuple(vec![rt::g(n::G__asks_a_length)]), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 40 /* a-bruise-takes */).clone(), rt::k(K + 41).clone(), rt::k(K + 42).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::g_checked(n::G__ASK, "_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), self::_typed(&[V::tuple(vec![rt::k(K + 43).clone()])])?, V::tuple(vec![rt::g(n::G__asks_a_length)]), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 44 /* swimming-after-eating-takes */).clone(), rt::k(K + 45).clone(), rt::k(K + 46).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::g_checked(n::G__ASK, "_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), self::_typed(&[V::tuple(vec![rt::k(K + 47).clone()])])?, V::tuple(vec![rt::g(n::G__asks_a_length)]), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 48 /* learn-to-swim-takes */).clone(), rt::k(K + 49).clone(), rt::k(K + 50).clone(), rt::k(K + 51).clone(), V::Int(2), rt::g_checked(n::G__ASK, "_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), self::_typed(&[V::tuple(vec![rt::k(K + 47).clone()])])?, V::tuple(vec![rt::g(n::G__asks_a_length)]), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 52 /* swim-a-mile-takes */).clone(), rt::k(K + 53).clone(), rt::k(K + 54).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::g_checked(n::G__ASK, "_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), self::_typed(&[V::tuple(vec![rt::k(K + 55).clone()])])?, V::tuple(vec![rt::g(n::G__asks_a_length)]), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 56 /* get-over-a-breakup-takes */).clone(), rt::k(K + 57).clone(), rt::k(K + 58).clone(), rt::k(K + 59).clone(), V::Int(2), rt::g_checked(n::G__ASK, "_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), self::_typed(&[V::tuple(vec![rt::k(K + 60).clone()])])?, V::tuple(vec![rt::g(n::G__asks_a_length)]), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 61 /* a-hair-mask-takes */).clone(), rt::k(K + 62).clone(), rt::k(K + 63).clone(), rt::k(K + 64).clone(), V::Int(2), rt::g_checked(n::G__ASK, "_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), self::_typed(&[V::tuple(vec![rt::k(K + 65).clone()])])?, V::tuple(vec![rt::g(n::G__asks_a_length)]), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    'l14: for x13 in rt::iter(&rt::g_checked(n::G__COAT_FINISHES, "_COAT_FINISHES")?)? {
        let w15 = x13;
        let u15 = rt::unpack(&w15, 3)?;
        rt::gset(n::G__finish, u15[0].clone());
        rt::gset(n::G__words, u15[1].clone());
        rt::gset(n::G__said, u15[2].clone());
        let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::add(rt::k(K + 66 /* between-coats-of- */), &rt::g_checked(n::G__finish, "_finish")?)?, V::tuple(vec![rt::g_checked(n::G__words, "_words")?, rt::k(K + 67).clone()]), rt::g_checked(n::G__said, "_said")?, rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(3), rt::g_checked(n::G__COAT_ASK, "_COAT_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), self::_typed(&[V::tuple(vec![rt::g_checked(n::G__words, "_words")?])])?, V::tuple(vec![rt::g(n::G__asks_a_length)]), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    }
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
