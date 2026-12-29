//! Generated from `bot/knowledge/panic_talk.py` by tools/py2rs.py.
//!
//! Panic: whose attack it is, and whether it is happening now.
//!
//! The card for a panic attack is written for the person having one this minute - it says the attack
//! cannot hurt *you* and to ride it out. Lines the card did not fit were answered with it anyway:
//! somebody else's attack ("how do i help someone having a panic attack") and one that is over
//! ("i used to have panic attacks every day"). The person in the room and the tense are the whole of
//! those two questions, so they are two rows here, beside the card rather than inside it: a row that
//! keys what it answers is easier to keep from taking the others.
//!
//! A third row is one step further out again. "my husband has panic attacks" is a habit rather than a
//! minute, so the minute-by-minute card is an instruction for something that is not happening - but
//! the ordinary answer it was left with ("Got it. Is there anything you'd like a hand with?") helps
//! nobody who has just said what the trouble is either. A habit gets the week-to-week answer instead:
//! ask what helps, do not build a life around avoiding the places, and it is treatable.
//!
//! The answers lane owns this domain.
//!
//! The domain declares one topic. `feelings` is chat's job (`test_answers_contract` says a knowledge
//! answer must not be preferred on it), and both rows here are about a body in a bad minute rather
//! than about a feeling, so `health` is the whole declaration.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 236;
const K: u32 = 40519;

/// Where this module keeps its names.
pub mod n {
    pub const G_NOT_A_NOSE: u32 = 19714;
    pub const G_entry: u32 = 19715;
    pub const G_ANSWERS: u32 = 19716;
    pub const G_SOMEONE_ELSE: u32 = 19717;
    pub const G_BEHIND_YOU: u32 = 19718;
    pub const G__ATTACK: u32 = 19719;
    pub const G__ANXIETY: u32 = 19720;
    pub const G__THEM: u32 = 19721;
    pub const G__BEHIND: u32 = 19722;
    pub const G__MINE: u32 = 19723;
    pub const G__WORRY_ABOUT: u32 = 19724;
    pub const G__THEIR_OWN_PAST: u32 = 19725;
    pub const G__BEHIND_THEM: u32 = 19726;
    pub const G__DIAGNOSIS: u32 = 19727;
    pub const G__PATTERN: u32 = 19728;
    pub const G__ATTACK_NAMES: u32 = 19729;
    pub const G__HABIT_VERBS: u32 = 19730;
    pub const G__HABIT_MARKERS: u32 = 19731;
    pub const G__HABIT_ONCE: u32 = 19732;
    pub const G__HABIT: u32 = 19733;
    pub const G__ADVICE_ASK: u32 = 19734;
    pub const G_LIVING_WITH: u32 = 19735;
    pub const G__a_flat_habit: u32 = 19736;
    pub const G__the_attack_is_the_speakers_own: u32 = 19737;
    pub const G__the_line_asks_what_to_do: u32 = 19738;
    pub const G__a_habit_is_not_a_minute: u32 = 19739;
    pub const G__text: u32 = 19740;
    pub const G_ENTRIES: u32 = 19741;
}


/// True on a habit stated flatly, which is the one line this row is written for.
pub fn _a_flat_habit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool(!rt::truthy(&self::_a_habit_is_not_a_minute(&[v_understood.clone()])?)));
}
static SIG__a_flat_habit: rt::Sig = rt::Sig { name: "_a_flat_habit", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the past card is the right card, which is the speaker's own attack.
///
/// "my husband had a panic attack yesterday" is the same evening seen from the outside. The past
/// card thanks *you* for getting through it, and it took those lines off the helping card when
/// the habit row arrived; telling the person what to do for somebody else is the helping card's
/// job, and it says "them" throughout. A past that is a long way back keeps the past card,
/// whatever the person, because there the question really is whether it is behind them.
pub fn _the_attack_is_the_speakers_own(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_low = V::Undef;
    v_low = rt::add(&rt::add(rt::k(K + 0 /*   */), &self::_text(&[v_understood.clone()])?)?, rt::k(K + 0 /*   */))?;
    if { let mut r1 = false;
    'g1: for x2 in rt::iter(&rt::g(n::G__MINE))? {
    let v_mine = x2;
    if rt::contains(&v_low, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_mine)?, rt::k(K + 0 /*   */))?)? { r1 = true; break 'g1; }
    }
r1 } {
        return Ok(V::Bool(true));
    }
    if { let mut r3 = false;
    'g3: for x4 in rt::iter(rt::k(K + 1))? {
    let v_own = x4;
    if rt::contains(&v_low, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_own)?, rt::k(K + 0 /*   */))?)? { r3 = true; break 'g3; }
    }
r3 } {
        return Ok(V::Bool(true));
    }
    if { let mut r5 = false;
    'g5: for x6 in rt::iter(&rt::g(n::G__BEHIND_THEM))? {
    let v_back = x6;
    if rt::contains(&v_low, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_back)?, rt::k(K + 0 /*   */))?)? { r5 = true; break 'g5; }
    }
r5 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!{ let mut r7 = false;
    'g7: for x8 in rt::iter(&rt::add(&rt::g(n::G__THEM), &rt::g(n::G__THEIR_OWN_PAST))?)? {
    let v_them = x8;
    if rt::contains(&v_low, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_them)?, rt::k(K + 0 /*   */))?)? { r7 = true; break 'g7; }
    }
r7 }));
}
static SIG__the_attack_is_the_speakers_own: rt::Sig = rt::Sig { name: "_the_attack_is_the_speakers_own", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when a habit line is asking for the advice, which is the one time this card fits.
pub fn _the_line_asks_what_to_do(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_low = V::Undef;
    v_low = rt::add(&rt::add(rt::k(K + 0 /*   */), &self::_text(&[v_understood.clone()])?)?, rt::k(K + 0 /*   */))?;
    return Ok(V::Bool({ let mut r9 = false;
    'g9: for x10 in rt::iter(&rt::g(n::G__ADVICE_ASK))? {
    let v_phrase = x10;
    if (rt::contains(&v_low, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_phrase)?, rt::k(K + 0 /*   */))?)? || rt::truthy(&rt::method(&rt::strip(&v_low)?, "startswith", &[v_phrase.clone()], &[])?)) { r9 = true; break 'g9; }
    }
r9 }));
}
static SIG__the_line_asks_what_to_do: rt::Sig = rt::Sig { name: "_the_line_asks_what_to_do", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False on a habit stated flatly, true when the line asks what to do about it.
pub fn _a_habit_is_not_a_minute(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_habit = V::Undef;
    let mut v_once = V::Undef;
    v_low = rt::add(&rt::add(rt::k(K + 0 /*   */), &self::_text(&[v_understood.clone()])?)?, rt::k(K + 0 /*   */))?;
    v_habit = V::Bool({ let mut r11 = false;
    'g11: for x12 in rt::iter(&rt::g(n::G__HABIT_VERBS))? {
    let v_phrase = x12;
    if rt::contains(&v_low, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_phrase)?, rt::k(K + 0 /*   */))?)? { r11 = true; break 'g11; }
    }
r11 });
    if !rt::truthy(&v_habit) {
        v_once = V::Bool({ let mut r13 = false;
        'g13: for x14 in rt::iter(&rt::g(n::G__HABIT_ONCE))? {
        let v_phrase = x14;
        if rt::contains(&v_low, &v_phrase)? { r13 = true; break 'g13; }
        }
r13 });
        v_habit = V::Bool((!rt::truthy(&v_once) && { let mut r17 = false;
        'g17: for x18 in rt::iter(&rt::g(n::G__HABIT_MARKERS))? {
        let v_phrase = x18;
        if rt::contains(&v_low, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_phrase)?, rt::k(K + 0 /*   */))?)? { r17 = true; break 'g17; }
        }
r17 }));
    }
    return Ok({ let o19 = V::Bool(!rt::truthy(&v_habit)); if rt::truthy(&o19) { o19 } else { self::_the_line_asks_what_to_do(&[v_understood.clone()])? } });
}
static SIG__a_habit_is_not_a_minute: rt::Sig = rt::Sig { name: "_a_habit_is_not_a_minute", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The line as lower-case words, the way the other tables read one.
pub fn _text(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    v_words = if rt::isa(&v_understood, &[B::dict]) { rt::get(&v_understood, rt::k(K + 2 /* words */))? } else { V::None };
    if (rt::isa(&v_words, &[B::list, B::tuple]) && rt::truthy(&v_words)) {
        return Ok(rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l20: Vec<V> = Vec::new();
        for x21 in rt::iter(&v_words)? {
        let v_word = x21;
        l20.push(rt::str(&v_word));
        }
l20 })?)?);
    }
    return Ok(rt::lower(&rt::str(&{ let o22 = rt::get(&{ let o24 = v_understood.clone(); if rt::truthy(&o24) { o24 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* clean */))?; if rt::truthy(&o22) { o22 } else { rt::k(K + 3 /*  */).clone() } }))?);
}
static SIG__text: rt::Sig = rt::Sig { name: "_text", params: &["understood"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_NOT_A_NOSE, rt::import_from(crate::knowledge::lookup::ID, "NOT_A_NOSE")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 5).clone());
    rt::gset(n::G_SOMEONE_ELSE, rt::k(K + 6).clone());
    rt::gset(n::G_BEHIND_YOU, rt::k(K + 7).clone());
    rt::gset(n::G__ATTACK, rt::k(K + 8).clone());
    rt::gset(n::G__ANXIETY, rt::k(K + 9).clone());
    rt::gset(n::G__THEM, rt::k(K + 10).clone());
    rt::gset(n::G__BEHIND, rt::k(K + 11).clone());
    rt::gset(n::G__MINE, rt::k(K + 12).clone());
    rt::gset(n::G__WORRY_ABOUT, rt::k(K + 13).clone());
    rt::gset(n::G__THEIR_OWN_PAST, rt::k(K + 14).clone());
    rt::gset(n::G__BEHIND_THEM, rt::k(K + 15).clone());
    rt::gset(n::G__DIAGNOSIS, rt::k(K + 16).clone());
    rt::gset(n::G__PATTERN, rt::k(K + 17).clone());
    rt::gset(n::G__ATTACK_NAMES, rt::k(K + 18).clone());
    rt::gset(n::G__HABIT_VERBS, V::tuple({ let mut l25: Vec<V> = Vec::new();
    for x26 in rt::iter(&rt::g_checked(n::G__ATTACK_NAMES, "_ATTACK_NAMES")?)? {
    let v_name = x26;
    for x27 in rt::iter(rt::k(K + 19))? {
    let v_verb = x27;
    l25.push({ let mut s28 = String::new(); rt::push_str(&mut s28, &v_verb); s28.push_str(" "); rt::push_str(&mut s28, &v_name); V::from(s28) });
    }
    }
l25 }));
    rt::gset(n::G__HABIT_MARKERS, rt::k(K + 20).clone());
    rt::gset(n::G__HABIT_ONCE, rt::k(K + 21).clone());
    rt::gset(n::G__HABIT, rt::add(&rt::g_checked(n::G__HABIT_VERBS, "_HABIT_VERBS")?, &rt::g_checked(n::G__HABIT_MARKERS, "_HABIT_MARKERS")?)?);
    rt::gset(n::G__ADVICE_ASK, rt::k(K + 22).clone());
    rt::gset(n::G_LIVING_WITH, rt::k(K + 23).clone());
    rt::gset(n::G__a_flat_habit, rt::def(&SIG__a_flat_habit, vec![], self::_a_flat_habit));
    rt::gset(n::G__the_attack_is_the_speakers_own, rt::def(&SIG__the_attack_is_the_speakers_own, vec![], self::_the_attack_is_the_speakers_own));
    rt::gset(n::G__the_line_asks_what_to_do, rt::def(&SIG__the_line_asks_what_to_do, vec![], self::_the_line_asks_what_to_do));
    rt::gset(n::G__a_habit_is_not_a_minute, rt::def(&SIG__a_habit_is_not_a_minute, vec![], self::_a_habit_is_not_a_minute));
    rt::gset(n::G__text, rt::def(&SIG__text, vec![], self::_text));
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 24 /* panic-someone-else */).clone(), V::tuple(vec![rt::g_checked(n::G__ATTACK, "_ATTACK")?, rt::g_checked(n::G__THEM, "_THEM")?]), rt::g_checked(n::G_SOMEONE_ELSE, "SOMEONE_ELSE")?, rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G__MINE, "_MINE")?, &rt::g_checked(n::G__DIAGNOSIS, "_DIAGNOSIS")?)?, &rt::g_checked(n::G__PATTERN, "_PATTERN")?)?, &rt::g_checked(n::G__WORRY_ABOUT, "_WORRY_ABOUT")?)?, &rt::g_checked(n::G__BEHIND_THEM, "_BEHIND_THEM")?)?, &rt::g_checked(n::G_NOT_A_NOSE, "NOT_A_NOSE")?)?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_habit_is_not_a_minute), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 25 /* panic-attack-in-the-past */).clone(), V::tuple(vec![rt::g_checked(n::G__ATTACK, "_ATTACK")?, rt::g_checked(n::G__BEHIND, "_BEHIND")?]), rt::g_checked(n::G_BEHIND_YOU, "BEHIND_YOU")?, rt::k(K + 26).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_attack_is_the_speakers_own), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 27 /* panic-someone-else-habit */).clone(), V::tuple(vec![rt::add(&rt::g_checked(n::G__ATTACK, "_ATTACK")?, &rt::g_checked(n::G__ANXIETY, "_ANXIETY")?)?, rt::g_checked(n::G__THEM, "_THEM")?]), rt::g_checked(n::G_LIVING_WITH, "LIVING_WITH")?, rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G__MINE, "_MINE")?, &rt::g_checked(n::G__DIAGNOSIS, "_DIAGNOSIS")?)?, &rt::g_checked(n::G__PATTERN, "_PATTERN")?)?, &rt::g_checked(n::G__WORRY_ABOUT, "_WORRY_ABOUT")?)?, &rt::g_checked(n::G__BEHIND_THEM, "_BEHIND_THEM")?)?, &rt::g_checked(n::G_NOT_A_NOSE, "NOT_A_NOSE")?)?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_flat_habit), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
