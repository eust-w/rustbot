//! Generated from `bot/compose/habit.py` by tools/py2rs.py.
//!
//! Somebody else's habit, said out loud, with nothing else in the line.
//!
//! This is the fallback's fallback. The repository's floor is three lines that fit any message
//! ("Got it. Is there anything you'd like a hand with?"), and on main a person who has just
//! described the thing that wears them down is asked whether there is anything they would like a
//! hand with - which is the one thing the line has just told you.
//!
//!     my brother keeps asking me for money        the neutral nod
//!     my son keeps leaving his shoes in the hall  the neutral nod
//!     my mate never invites me to anything        the neutral nod
//!     my boss keeps moving the goalposts          the neutral nod
//!     my partner keeps criticising me             the neutral nod
//!
//! The composer already has a pool for this shape (`GRIEVANCE` in `bot/compose/fallback.py`), and it
//! reaches the lines whose verb is in its list - borrows, cancels, criticises, rings. What it misses
//! are the two commonest ways a person says it: *imposition* ("asks me for money", "asks me to
//! babysit", "uses my toothbrush", "leaves her dishes in the sink") and *neglect* ("never invites me",
//! "never thanks me"). Both are the same complaint - the other person keeps doing something and the
//! speaker is the one paying for it - so they are read here, and the reply is the only help a
//! fallback can honestly give for them: not a fact about the world, but the words to raise it.
//!
//! The reply says the one thing that is true of every one of these lines, because it is the thing
//! people get wrong: say it once, about the pattern rather than the last time, and ask for the one
//! change you want by name. STYLE.md's "Not knowing, honestly" is the shape - the bot cannot see the
//! brother or the hall, so it does not pretend to know what happened; it hands over the sentence.
//!
//! Two rules keep it away from everybody else's turns:
//!
//! - `bot/modules/greeting.py` only asks this when the reply it already has is one of the pools that
//!   means nothing was answered (`fallback._is_a_hedge`, or one of the three NEUTRAL lines), so a
//!   line any entry or module answered never reaches here and cannot change;
//! - reading is narrow on purpose. There has to be a person in the line ("my son", "the boss"), the
//!   line has to say it *keeps* happening, and one of the shapes below has to be in it. Everything
//!   else - a body, an illness, a harm, a child's sleep, a pet, a good thing - stands down and keeps
//!   the reply it had, because those want a different answer and other modules know them.
//!
//! Not every line this file can read is one it gets the turn on, and that is the gate doing its job:
//! `my childminder keeps cancelling` is read as an arrangement they keep breaking, but the reply it
//! already has is the composer's "Ugh, those are fiddly. How long has it been like that?", which is
//! neither a hedge nor a nod, so it keeps its turn. When a line here is measured, measure what the
//! bot says, not what `answer_for` returns.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 37;
const K: u32 = 4807;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 6538;
    pub const G_pick: u32 = 6539;
    pub const G_PEOPLE: u32 = 6540;
    pub const G_PEOPLE_SET: u32 = 6541;
    pub const G_A_PERSON: u32 = 6542;
    pub const G_SOMEONE: u32 = 6543;
    pub const G_RECURS: u32 = 6544;
    pub const G_DONE_TO_ME: u32 = 6545;
    pub const G_ASK_FOR: u32 = 6546;
    pub const G_NOT_ASKED: u32 = 6547;
    pub const G_UNSEEN: u32 = 6548;
    pub const G_NOT_HELPED: u32 = 6549;
    pub const G_MY_THING: u32 = 6550;
    pub const G_MESS: u32 = 6551;
    pub const G_STRAIN: u32 = 6552;
    pub const G_CRITICISED: u32 = 6553;
    pub const G_CRITICISED_MY: u32 = 6554;
    pub const G_BAILS: u32 = 6555;
    pub const G_KEEPS_THE_ARRANGEMENT: u32 = 6556;
    pub const G_ALWAYS_DOES_IT: u32 = 6557;
    pub const G_THANKED: u32 = 6558;
    pub const G_COURTESY: u32 = 6559;
    pub const G_COURTESY_DENIED: u32 = 6560;
    pub const G_NOT_SINCERE: u32 = 6561;
    pub const G_A_SHARED_OCCASION: u32 = 6562;
    pub const G_ARRIVES_LATE: u32 = 6563;
    pub const G_GOING_ON: u32 = 6564;
    pub const G_EMAIL_HABIT: u32 = 6565;
    pub const G_WORK_PEOPLE: u32 = 6566;
    pub const G_WORK_WORDS: u32 = 6567;
    pub const G_NOT_THIS: u32 = 6568;
    pub const G_NOT_A_GRUMBLE: u32 = 6569;
    pub const G_CHILD_PEOPLE: u32 = 6570;
    pub const G_GOOD_WORDS: u32 = 6571;
    pub const G_ASKED: u32 = 6572;
    pub const G_TAKEN: u32 = 6573;
    pub const G_MESSY: u32 = 6574;
    pub const G_LEFT_OUT: u32 = 6575;
    pub const G_TAKEN_FOR_GRANTED: u32 = 6576;
    pub const G_CRITICISED_LINES: u32 = 6577;
    pub const G_WORK_LINES: u32 = 6578;
    pub const G_CREDIT_LINES: u32 = 6579;
    pub const G_GOOD_HABIT_APPRECIATED: u32 = 6580;
    pub const G_GOOD_HABIT_INCLUDED: u32 = 6581;
    pub const G_GOOD_HABIT: u32 = 6582;
    pub const G_WORDS_NOT_MEANT: u32 = 6583;
    pub const G_RAISE: u32 = 6584;
    pub const G_BAILING: u32 = 6585;
    pub const G_LATE_LINES: u32 = 6586;
    pub const G_SUBJECT_AGAIN: u32 = 6587;
    pub const G_AFTER_A_SAYING: u32 = 6588;
    pub const G_THE_SAYING: u32 = 6589;
    pub const G_ALWAYS_COUNT: u32 = 6590;
    pub const G_SELF_DOUBT: u32 = 6591;
    pub const G_ABOUT_ME: u32 = 6592;
    pub const G_SAID_IT_POOL: u32 = 6593;
    pub const G_EVERY_TIME_POOL: u32 = 6594;
    pub const G_DOUBT_POOL: u32 = 6595;
    pub const G_HOLD_THE_LINE: u32 = 6596;
    pub const G_MY_POOLS: u32 = 6597;
    pub const G_THREAD_TURNS: u32 = 6598;
    pub const G__in_my_pools: u32 = 6599;
    pub const G__thread_open: u32 = 6600;
    pub const G_holds_the_thread: u32 = 6601;
    pub const G__follow_up: u32 = 6602;
    pub const G_SAYS_ABOUT_ME: u32 = 6603;
    pub const G_CREDIT: u32 = 6604;
    pub const G__the_one: u32 = 6605;
    pub const G__person_named: u32 = 6606;
    pub const G__shape: u32 = 6607;
    pub const G__said_at_work: u32 = 6608;
    pub const G__strained: u32 = 6609;
    pub const G_answer_for: u32 = 6610;
}


/// True when a bot line is one of this file's own, so the thread is still open.
pub fn _in_my_pools(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o1 = v_line.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r2 = false;
    'g2: for x3 in rt::iter(&rt::g(n::G_MY_POOLS))? {
    let v_pool = x3;
    for x4 in rt::iter(&v_pool)? {
    let v_reply = x4;
    if rt::truthy(&rt::method(&v_said, "startswith", &[rt::slice(&v_reply, &V::None, &V::Int(30), &V::None)?], &[])?) { r2 = true; break 'g2; }
    }
    }
r2 }));
}
static SIG__in_my_pools: rt::Sig = rt::Sig { name: "_in_my_pools", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the bot's last line in this conversation came out of one of these pools.
pub fn _thread_open(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 2 /* turns */))? } else { V::None };
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(V::Bool(false));
    }
    'l6: for x5 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &rt::neg(&rt::g(n::G_THREAD_TURNS))?, &V::None, &V::None)?], &[])?)? {
        v_turn = x5;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l6;
        }
        v_line = rt::str(&{ let o7 = rt::get(&v_turn, rt::k(K + 3 /* bot */))?; if rt::truthy(&o7) { o7 } else { rt::k(K + 1 /*  */).clone() } });
        if !rt::truthy(&v_line) {
            continue 'l6;
        }
        return Ok(self::_in_my_pools(&[v_line.clone()])?);
    }
    return Ok(V::Bool(false));
}
static SIG__thread_open: rt::Sig = rt::Sig { name: "_thread_open", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the bot's last line was one of this file's, so a short reply is still this line.
///
/// The receipt the composer gives a second turn ("Got it - it's every single time") is the
/// person's own sentence handed back, which is the same class of placeholder as the nod: it puts
/// nothing on the table. `bot/modules/greeting.py` asks this before replacing one, so a receipt
/// in any other kind of thread keeps the turn.
pub fn holds_the_thread(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    return Ok(self::_thread_open(&[v_memory.clone()])?);
}
static SIG_holds_the_thread: rt::Sig = rt::Sig { name: "holds_the_thread", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The second turn of the same complaint, or None when it is not one.
pub fn _follow_up(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_asking_about_itself = V::Undef;
    let mut v_tried = V::Undef;
    let mut v_outcome = V::Undef;
    if !rt::truthy(&self::_thread_open(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    v_words = rt::split(&v_clean)?;
    v_asking_about_itself = rt::b(B::re_search, &[rt::k(K + 4 /* \\b(?:you|your|the bot|this bot)\\b */).clone(), v_clean.clone()], &[])?;
    if rt::truthy(&v_asking_about_itself) {
        return Ok(V::None);
    }
    if { let mut r8 = false;
    'g8: for x9 in rt::iter(&rt::g(n::G_SELF_DOUBT))? {
    let v_phrase = x9;
    if rt::contains(&v_clean, &v_phrase)? { r8 = true; break 'g8; }
    }
r8 } {
        return Ok(rt::g(n::G_DOUBT_POOL));
    }
    if ({ let mut r10 = false;
    'g10: for x11 in rt::iter(&rt::g(n::G_ALWAYS_COUNT))? {
    let v_phrase = x11;
    if rt::contains(&v_clean, &v_phrase)? { r10 = true; break 'g10; }
    }
r10 } && rt::le(&V::int(rt::len(&v_words)?), &V::Int(12))?) {
        return Ok(rt::g(n::G_EVERY_TIME_POOL));
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 5).clone(), v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    v_tried = V::Bool({ let mut r12 = false;
    'g12: for x13 in rt::iter(&rt::g(n::G_THE_SAYING))? {
    let v_phrase = x13;
    if rt::contains(&v_clean, &v_phrase)? { r12 = true; break 'g12; }
    }
r12 });
    v_outcome = V::Bool({ let mut r14 = false;
    'g14: for x15 in rt::iter(&rt::g(n::G_AFTER_A_SAYING))? {
    let v_phrase = x15;
    if rt::contains(&v_clean, &v_phrase)? { r14 = true; break 'g14; }
    }
r14 });
    if ((rt::truthy(&v_tried) || rt::truthy(&v_outcome)) && rt::le(&V::int(rt::len(&v_words)?), &V::Int(20))?) {
        return Ok(rt::g(n::G_SAID_IT_POOL));
    }
    if (rt::truthy(&rt::b(B::re_search, &[rt::k(K + 6).clone(), v_clean.clone()], &[])?) && rt::le(&V::int(rt::len(&v_words)?), &V::Int(20))?) {
        return Ok(rt::g(n::G_SAID_IT_POOL));
    }
    if (rt::truthy(&rt::b(B::re_search, &[rt::k(K + 7 /* \\b(?:he|she|they|him|her|them)\\b */).clone(), v_clean.clone()], &[])?) && rt::le(&V::int(rt::len(&v_words)?), &V::Int(12))? && !rt::contains(&v_clean, rt::k(K + 8 /* ? */))?) {
        return Ok(rt::g(n::G_HOLD_THE_LINE));
    }
    return Ok(V::None);
}
static SIG__follow_up: rt::Sig = rt::Sig { name: "_follow_up", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// The person with a plural taken off, so "my kids" is read as a kid and a boss as a boss.
///
/// The child and work readings are keyed on the noun, and a line that says "the kids keep going
/// on about minecraft" is the same child as "my kid keeps going on about it".
pub fn _the_one(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_cut = V::Undef;
    if (rt::contains(&rt::g(n::G_CHILD_PEOPLE), &v_word)? || rt::contains(&rt::g(n::G_WORK_PEOPLE), &v_word)? || rt::contains(&rt::g(n::G_PEOPLE_SET), &v_word)?) {
        return Ok(v_word.clone());
    }
    'l17: for x16 in rt::iter(&V::tuple(vec![rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?, rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)?]))? {
        v_cut = x16;
        if (rt::contains(&rt::g(n::G_CHILD_PEOPLE), &v_cut)? || rt::contains(&rt::g(n::G_WORK_PEOPLE), &v_cut)? || rt::contains(&rt::g(n::G_PEOPLE_SET), &v_cut)?) {
            return Ok(v_cut.clone());
        }
    }
    return Ok(v_word.clone());
}
static SIG__the_one: rt::Sig = rt::Sig { name: "_the_one", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The person the line is about, as they were named, or "".
///
/// Kept so the work reading can tell a boss from a brother without matching the line twice.
pub fn _person_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_match = V::Undef;
    v_match = rt::method(&rt::g(n::G_A_PERSON), "search", &[v_clean.clone()], &[])?;
    if rt::truthy(&v_match) {
        return Ok(rt::method(&v_match, "group", &[V::Int(0)], &[])?);
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__person_named: rt::Sig = rt::Sig { name: "_person_named", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// Which pool answers this line, or None when it is not this file's turn.
///
/// The order matters: work first (a boss is not a brother), then being criticised, then the
/// three ways of not being asked, then the thing in the line itself, and the general raising-it
/// pool last, so a line that names nothing beyond the pattern still gets the words.
pub fn _shape(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_person = a[1].clone();
    let mut v_last = V::Undef;
    v_last = if rt::truthy(&v_person) { self::_the_one(&[rt::index(&rt::split(&v_person)?, &V::Int(-1))?])? } else { rt::k(K + 1 /*  */).clone() };
    if rt::truthy(&rt::method(&rt::g(n::G_NOT_SINCERE), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::g(n::G_WORDS_NOT_MEANT));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_ALWAYS_DOES_IT), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_BAILS), "search", &[v_clean.clone()], &[])?) && (rt::truthy(&rt::method(&rt::g(n::G_A_SHARED_OCCASION), "search", &[v_clean.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G_ASK_FOR), "search", &[v_clean.clone()], &[])?))) {
        return Ok(if rt::truthy(&rt::method(&rt::g(n::G_THANKED), "search", &[v_clean.clone()], &[])?) { rt::g(n::G_GOOD_HABIT_APPRECIATED) } else { rt::g(n::G_GOOD_HABIT_INCLUDED) });
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_COURTESY), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_COURTESY_DENIED), "search", &[v_clean.clone()], &[])?) && !(rt::truthy(&rt::method(&rt::g(n::G_BAILS), "search", &[v_clean.clone()], &[])?) || rt::truthy(&self::_strained(&[v_clean.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_CRITICISED), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NOT_ASKED), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_UNSEEN), "search", &[v_clean.clone()], &[])?))) {
        return Ok(if rt::truthy(&rt::method(&rt::g(n::G_THANKED), "search", &[v_clean.clone()], &[])?) { rt::g(n::G_GOOD_HABIT_APPRECIATED) } else { rt::g(n::G_GOOD_HABIT_INCLUDED) });
    }
    if (rt::contains(&rt::g(n::G_WORK_PEOPLE), &v_last)? && ({ let mut r18 = false;
    'g18: for x19 in rt::iter(&rt::g(n::G_WORK_WORDS))? {
    let v_word = x19;
    if rt::contains(&v_clean, &v_word)? { r18 = true; break 'g18; }
    }
r18 } || rt::truthy(&rt::method(&rt::g(n::G_DONE_TO_ME), "search", &[v_clean.clone()], &[])?))) {
        return Ok(rt::g(n::G_WORK_LINES));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_SAYS_ABOUT_ME), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::g(n::G_ABOUT_ME));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_CRITICISED), "search", &[v_clean.clone()], &[])?) && (rt::truthy(&rt::method(&rt::g(n::G_DONE_TO_ME), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_CRITICISED_MY), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_SAYS_ABOUT_ME), "search", &[v_clean.clone()], &[])?) || rt::truthy(&self::_strained(&[v_clean.clone()])?))) {
        return Ok(rt::g(n::G_CRITICISED_LINES));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_CREDIT), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::g(n::G_CREDIT_LINES));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_NOT_ASKED), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::g(n::G_LEFT_OUT));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_UNSEEN), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::g(n::G_TAKEN_FOR_GRANTED));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ASK_FOR), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::g(n::G_ASKED));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_MESS), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 9).clone(), v_clean.clone()], &[])?)) {
        return Ok(rt::g(n::G_MESSY));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_MY_THING), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::g(n::G_TAKEN));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_NOT_HELPED), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::g(n::G_RAISE));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_BAILS), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_KEEPS_THE_ARRANGEMENT), "search", &[v_clean.clone()], &[])?)) {
        return Ok(rt::g(n::G_BAILING));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_ARRIVES_LATE), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_KEEPS_THE_ARRANGEMENT), "search", &[v_clean.clone()], &[])?)) {
        return Ok(rt::g(n::G_LATE_LINES));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_GOING_ON), "search", &[v_clean.clone()], &[])?) && !rt::contains(&rt::g(n::G_CHILD_PEOPLE), &v_last)? && !rt::truthy(&rt::method(&rt::g(n::G_KEEPS_THE_ARRANGEMENT), "search", &[v_clean.clone()], &[])?)) {
        return Ok(rt::g(n::G_SUBJECT_AGAIN));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_EMAIL_HABIT), "search", &[v_clean.clone()], &[])?) && rt::contains(&rt::g(n::G_WORK_PEOPLE), &v_last)?) {
        return Ok(rt::g(n::G_RAISE));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_DONE_TO_ME), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::g(n::G_CRITICISED_LINES));
    }
    if rt::truthy(&self::_strained(&[v_clean.clone()])?) {
        return Ok(rt::g(n::G_RAISE));
    }
    return Ok(V::None);
}
static SIG__shape: rt::Sig = rt::Sig { name: "_shape", params: &["clean", "person"], positional: 2, vararg: false, kwarg: false };

/// True when a line about the boss or a colleague names a thing that changes at work.
pub fn _said_at_work(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_person = a[1].clone();
    let mut v_last = V::Undef;
    v_last = if rt::truthy(&v_person) { self::_the_one(&[rt::index(&rt::split(&v_person)?, &V::Int(-1))?])? } else { rt::k(K + 1 /*  */).clone() };
    return Ok(V::Bool((rt::contains(&rt::g(n::G_WORK_PEOPLE), &v_last)? && { let mut r22 = false;
    'g22: for x23 in rt::iter(&rt::g(n::G_WORK_WORDS))? {
    let v_word = x23;
    if rt::contains(&v_clean, &v_word)? { r22 = true; break 'g22; }
    }
r22 })));
}
static SIG__said_at_work: rt::Sig = rt::Sig { name: "_said_at_work", params: &["clean", "person"], positional: 2, vararg: false, kwarg: false };

pub fn _strained(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    return Ok(V::Bool({ let mut r24 = false;
    'g24: for x25 in rt::iter(&rt::g(n::G_STRAIN))? {
    let v_phrase = x25;
    if rt::contains(&v_clean, &v_phrase)? { r24 = true; break 'g24; }
    }
r24 }));
}
static SIG__strained: rt::Sig = rt::Sig { name: "_strained", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The words to raise it with somebody, or None when this is not that shape.
///
/// Asked by `bot/modules/greeting.py` only where the composer's reply is a placeholder, so a
/// None here keeps the reply the person would have had.
pub fn answer_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_words = V::Undef;
    let mut v_follow = V::Undef;
    let mut v_someone = V::Undef;
    let mut v_person = V::Undef;
    let mut v_pool = V::Undef;
    v_clean = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o26 = v_text.clone(); if rt::truthy(&o26) { o26 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_clean) || rt::gt(&V::int(rt::len(&rt::split(&v_clean)?)?), &V::Int(30))?) {
        return Ok(V::None);
    }
    v_memory = if rt::isa(&v_memory, &[B::dict]) { v_memory.clone() } else { V::dict(rt::Dict::default()) };
    v_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 10 /* [a-z']+ */).clone(), v_clean.clone()], &[])?], &[])?;
    if rt::meets(&v_words, &rt::g(n::G_NOT_THIS))? {
        return Ok(V::None);
    }
    v_follow = self::_follow_up(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_follow) {
        return Ok(crate::compose::pick(&[rt::b(B::list, &[v_follow.clone()], &[])?, v_memory.clone(), v_clean.clone()])?);
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G_RECURS), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_NOT_SINCERE), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_someone = rt::method(&rt::g(n::G_SOMEONE), "search", &[v_clean.clone()], &[])?;
    v_person = { let o28 = self::_person_named(&[v_clean.clone()])?; if rt::truthy(&o28) { o28 } else { if rt::truthy(&v_someone) { rt::method(&v_someone, "group", &[V::Int(0)], &[])? } else { rt::k(K + 1 /*  */).clone() } } };
    if !rt::truthy(&v_person) {
        return Ok(V::None);
    }
    if (rt::meets(&v_words, &rt::g(n::G_NOT_A_GRUMBLE))? || rt::meets(&v_words, &rt::g(n::G_GOOD_WORDS))?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&v_clean, "endswith", &[rt::k(K + 8 /* ? */).clone()], &[])?) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 11).clone(), v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G_DONE_TO_ME), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_MY_THING), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_MESS), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NOT_ASKED), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_UNSEEN), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NOT_HELPED), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_CRITICISED_MY), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_SAYS_ABOUT_ME), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_CREDIT), "search", &[v_clean.clone()], &[])?) || rt::truthy(&self::_strained(&[v_clean.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_NOT_SINCERE), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_BAILS), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ARRIVES_LATE), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_GOING_ON), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_EMAIL_HABIT), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_COURTESY), "search", &[v_clean.clone()], &[])?) || rt::truthy(&self::_said_at_work(&[v_clean.clone(), v_person.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_ALWAYS_DOES_IT), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_pool = self::_shape(&[v_clean.clone(), v_person.clone()])?;
    if !rt::truthy(&v_pool) {
        return Ok(V::None);
    }
    return Ok(crate::compose::pick(&[rt::b(B::list, &[v_pool.clone()], &[])?, { let o30 = v_memory.clone(); if rt::truthy(&o30) { o30 } else { V::dict(rt::Dict::default()) } }, v_clean.clone()])?);
}
static SIG_answer_for: rt::Sig = rt::Sig { name: "answer_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_PEOPLE, rt::k(K + 12).clone());
    rt::gset(n::G_PEOPLE_SET, rt::b(B::frozenset, &[rt::g_checked(n::G_PEOPLE, "PEOPLE")?], &[])?);
    rt::gset(n::G_A_PERSON, rt::pattern(&rt::add(&rt::add(rt::k(K + 13 /* \\b(?:my|our|the)\\s+(?:[a-z-]+\\s+){0,2}?(?: */), &rt::method(rt::k(K + 14 /* | */), "join", &[rt::g_checked(n::G_PEOPLE, "PEOPLE")?], &[])?)?, rt::k(K + 15 /* )(?:s|es)?\\b */))?, &V::Int(0))?);
    rt::gset(n::G_SOMEONE, rt::pattern(rt::k(K + 16 /* \\b(?:someone|somebody|people|everyone|everybody)\\b */), &V::Int(0))?);
    rt::gset(n::G_RECURS, rt::pattern(rt::k(K + 17), &V::Int(0))?);
    rt::gset(n::G_DONE_TO_ME, rt::pattern(rt::k(K + 18), &V::Int(0))?);
    rt::gset(n::G_ASK_FOR, rt::pattern(rt::k(K + 19 /* \\b(?:ask|asks|asked|asking)\\s+(?:me|us)\\s+(?:for|to)\\b */), &V::Int(0))?);
    rt::gset(n::G_NOT_ASKED, rt::pattern(rt::k(K + 20), &V::Int(0))?);
    rt::gset(n::G_UNSEEN, rt::pattern(rt::k(K + 21), &V::Int(0))?);
    rt::gset(n::G_NOT_HELPED, rt::pattern(rt::k(K + 22), &V::Int(0))?);
    rt::gset(n::G_MY_THING, rt::pattern(rt::k(K + 23), &V::Int(0))?);
    rt::gset(n::G_MESS, rt::pattern(rt::k(K + 24), &V::Int(0))?);
    rt::gset(n::G_STRAIN, rt::k(K + 25).clone());
    rt::gset(n::G_CRITICISED, rt::pattern(rt::k(K + 26), &V::Int(0))?);
    rt::gset(n::G_CRITICISED_MY, rt::pattern(rt::k(K + 27), &V::Int(0))?);
    rt::gset(n::G_BAILS, rt::pattern(rt::k(K + 28), &V::Int(0))?);
    rt::gset(n::G_KEEPS_THE_ARRANGEMENT, rt::pattern(rt::k(K + 29), &V::Int(0))?);
    rt::gset(n::G_ALWAYS_DOES_IT, rt::pattern(rt::k(K + 30), &V::Int(0))?);
    rt::gset(n::G_THANKED, rt::pattern(rt::k(K + 31 /* \\bthank\\w*|\\bthank you\\b|\\bsays?\\s+(?:a\\s+)?thank */), &V::Int(0))?);
    rt::gset(n::G_COURTESY, rt::pattern(rt::k(K + 32), &V::Int(0))?);
    rt::gset(n::G_COURTESY_DENIED, rt::pattern(rt::k(K + 33), &V::Int(0))?);
    rt::gset(n::G_NOT_SINCERE, rt::pattern(rt::k(K + 34), &V::Int(0))?);
    rt::gset(n::G_A_SHARED_OCCASION, rt::pattern(rt::k(K + 35), &V::Int(0))?);
    rt::gset(n::G_ARRIVES_LATE, rt::pattern(rt::k(K + 36), &V::Int(0))?);
    rt::gset(n::G_GOING_ON, rt::pattern(rt::k(K + 37), &V::Int(0))?);
    rt::gset(n::G_EMAIL_HABIT, rt::pattern(rt::k(K + 38), &V::Int(0))?);
    rt::gset(n::G_WORK_PEOPLE, rt::b(B::frozenset, &[rt::k(K + 39).clone()], &[])?);
    rt::gset(n::G_WORK_WORDS, rt::k(K + 40).clone());
    rt::gset(n::G_NOT_THIS, rt::b(B::frozenset, &[rt::k(K + 41).clone()], &[])?);
    rt::gset(n::G_NOT_A_GRUMBLE, rt::b(B::frozenset, &[rt::k(K + 42).clone()], &[])?);
    rt::gset(n::G_CHILD_PEOPLE, rt::b(B::frozenset, &[rt::k(K + 43).clone()], &[])?);
    rt::gset(n::G_GOOD_WORDS, rt::b(B::frozenset, &[rt::k(K + 44).clone()], &[])?);
    rt::gset(n::G_ASKED, rt::k(K + 45).clone());
    rt::gset(n::G_TAKEN, rt::k(K + 46).clone());
    rt::gset(n::G_MESSY, rt::k(K + 47).clone());
    rt::gset(n::G_LEFT_OUT, rt::k(K + 48).clone());
    rt::gset(n::G_TAKEN_FOR_GRANTED, rt::k(K + 49).clone());
    rt::gset(n::G_CRITICISED_LINES, rt::k(K + 50).clone());
    rt::gset(n::G_WORK_LINES, rt::k(K + 51).clone());
    rt::gset(n::G_CREDIT_LINES, rt::k(K + 52).clone());
    rt::gset(n::G_GOOD_HABIT_APPRECIATED, rt::k(K + 53).clone());
    rt::gset(n::G_GOOD_HABIT_INCLUDED, rt::k(K + 54).clone());
    rt::gset(n::G_GOOD_HABIT, rt::add(&rt::g_checked(n::G_GOOD_HABIT_APPRECIATED, "GOOD_HABIT_APPRECIATED")?, &rt::g_checked(n::G_GOOD_HABIT_INCLUDED, "GOOD_HABIT_INCLUDED")?)?);
    rt::gset(n::G_WORDS_NOT_MEANT, rt::k(K + 55).clone());
    rt::gset(n::G_RAISE, rt::k(K + 56).clone());
    rt::gset(n::G_BAILING, rt::k(K + 57).clone());
    rt::gset(n::G_LATE_LINES, rt::k(K + 58).clone());
    rt::gset(n::G_SUBJECT_AGAIN, rt::k(K + 59).clone());
    rt::gset(n::G_AFTER_A_SAYING, rt::k(K + 60).clone());
    rt::gset(n::G_THE_SAYING, rt::k(K + 61).clone());
    rt::gset(n::G_ALWAYS_COUNT, rt::k(K + 62).clone());
    rt::gset(n::G_SELF_DOUBT, rt::k(K + 63).clone());
    rt::gset(n::G_ABOUT_ME, rt::k(K + 64).clone());
    rt::gset(n::G_SAID_IT_POOL, rt::k(K + 65).clone());
    rt::gset(n::G_EVERY_TIME_POOL, rt::k(K + 66).clone());
    rt::gset(n::G_DOUBT_POOL, rt::k(K + 67).clone());
    rt::gset(n::G_HOLD_THE_LINE, rt::k(K + 68).clone());
    rt::gset(n::G_MY_POOLS, V::tuple(vec![rt::g_checked(n::G_ASKED, "ASKED")?, rt::g_checked(n::G_TAKEN, "TAKEN")?, rt::g_checked(n::G_MESSY, "MESSY")?, rt::g_checked(n::G_LEFT_OUT, "LEFT_OUT")?, rt::g_checked(n::G_TAKEN_FOR_GRANTED, "TAKEN_FOR_GRANTED")?, rt::g_checked(n::G_CRITICISED_LINES, "CRITICISED_LINES")?, rt::g_checked(n::G_WORK_LINES, "WORK_LINES")?, rt::g_checked(n::G_BAILING, "BAILING")?, rt::g_checked(n::G_LATE_LINES, "LATE_LINES")?, rt::g_checked(n::G_SUBJECT_AGAIN, "SUBJECT_AGAIN")?, rt::g_checked(n::G_RAISE, "RAISE")?, rt::g_checked(n::G_ABOUT_ME, "ABOUT_ME")?, rt::g_checked(n::G_GOOD_HABIT, "GOOD_HABIT")?, rt::g_checked(n::G_WORDS_NOT_MEANT, "WORDS_NOT_MEANT")?]));
    rt::gset(n::G_THREAD_TURNS, V::Int(3));
    rt::gset(n::G__in_my_pools, rt::def(&SIG__in_my_pools, vec![], self::_in_my_pools));
    rt::gset(n::G__thread_open, rt::def(&SIG__thread_open, vec![], self::_thread_open));
    rt::gset(n::G_holds_the_thread, rt::def(&SIG_holds_the_thread, vec![], self::holds_the_thread));
    rt::gset(n::G__follow_up, rt::def(&SIG__follow_up, vec![], self::_follow_up));
    rt::gset(n::G_SAYS_ABOUT_ME, rt::pattern(rt::k(K + 69), &V::Int(0))?);
    rt::gset(n::G_CREDIT, rt::pattern(rt::k(K + 70), &V::Int(0))?);
    rt::gset(n::G__the_one, rt::def(&SIG__the_one, vec![], self::_the_one));
    rt::gset(n::G__person_named, rt::def(&SIG__person_named, vec![], self::_person_named));
    rt::gset(n::G__shape, rt::def(&SIG__shape, vec![], self::_shape));
    rt::gset(n::G__said_at_work, rt::def(&SIG__said_at_work, vec![], self::_said_at_work));
    rt::gset(n::G__strained, rt::def(&SIG__strained, vec![], self::_strained));
    rt::gset(n::G_answer_for, rt::def(&SIG_answer_for, vec![], self::answer_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
