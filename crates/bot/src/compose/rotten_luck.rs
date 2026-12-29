//! Generated from `bot/compose/rotten_luck.py` by tools/py2rs.py.
//!
//! A thing of theirs that has been damaged, taken or refused is not a day that went well.
//!
//! "We had a flood", "someone keyed my car", "my son got suspended", "i came off my bike" and "my
//! visa was refused" all reach the composer's small-day pool on main, which is written for an
//! ordinary account of an ordinary afternoon ("a takeaway, a haircut, work being alright"):
//!
//!     we had a flood                -> "Nice one. How did the rest of it go?"
//!     someone keyed my car          -> "Good to hear. What was the best bit?"
//!     my son got suspended          -> "Nice one. How did the rest of it go?"
//!     i came off my bike            -> "Nice one. How did the rest of it go?"
//!
//! That is the worst thing the bot can say to somebody, and it is not a knowledge gap: nothing needs
//! looking up to answer it. `bot/compose/badnews.py` reads the hard news - a diagnosis, a death, the
//! money running out - but a flooded kitchen, a keyed car and a child sent home are a smaller kind
//! of bad day, and no reader has them, so they fall through to the pleasantry.
//!
//! What a friend does with one of these is say it is rotten and ask one thing about it, which is
//! what this file does. Three pools, because the three shapes want different questions: a thing of
//! theirs that was damaged or taken wants "what needs sorting", a refusal or a punishment that
//! landed on them wants "what did they say", and coming off a bike wants "are you alright".
//!
//! This is a last resort and it is written to be one. `bot/modules/greeting.py` asks it at the very
//! end, and it only takes the turn when the reply the composer chose is one of its glad lines - so
//! an answer of any kind, from any module, keeps the turn it has. Nothing here invents a fact: the
//! reply says the day is bad and asks about it.
//!
//! The words that are ordinary in another line are left out: "a flood of orders", "flooded with
//! applications", a "fire drill", a code "keyed in", the show somebody "stole". A line that says
//! one of those is not this.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 86;
const K: u32 = 7681;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 8954;
    pub const G_pick: u32 = 8955;
    pub const G_THEIR_PLACE: u32 = 8956;
    pub const G_THEIR_THING: u32 = 8957;
    pub const G_NOT_GOOD: u32 = 8958;
    pub const G_NOT_GOOD_DESPITE: u32 = 8959;
    pub const G_GLAD_OPENER: u32 = 8960;
    pub const G_BLANK_OR_THIN: u32 = 8961;
    pub const G_GLAD_ANYWHERE: u32 = 8962;
    pub const G__A_SAID_NO: u32 = 8963;
    pub const G__A_REFUSED: u32 = 8964;
    pub const G_A_NO_ALREADY: u32 = 8965;
    pub const G_A_NO_FROM: u32 = 8966;
    pub const G__MINE: u32 = 8967;
    pub const G__A_NO_STILL_BEING_WEIGHED: u32 = 8968;
    pub const G__A_REFUSAL_IN_THE_PASSIVE: u32 = 8969;
    pub const G_RESOLVED: u32 = 8970;
    pub const G_DAMAGED_OR_TAKEN: u32 = 8971;
    pub const G_A_BLOW_FROM_SOMEONE: u32 = 8972;
    pub const G_A_FALL: u32 = 8973;
    pub const G_A_FALL_ELSE: u32 = 8974;
    pub const G__SOMEONE_ELSE: u32 = 8975;
    pub const G__FALL: u32 = 8976;
    pub const G_MISHAP: u32 = 8977;
    pub const G_NEAR_MISS: u32 = 8978;
    pub const G_FRIGHT: u32 = 8979;
    pub const G_NOT_A_FRIGHT: u32 = 8980;
    pub const G__A_PLAN_THAT_FELL_THROUGH: u32 = 8981;
    pub const G__A_BARE_NEAR_MISS: u32 = 8982;
    pub const G__A_BODY_CAN_BE_HURT: u32 = 8983;
    pub const G__A_THING_WITH_NO_BODY: u32 = 8984;
    pub const G_A_FRIGHT: u32 = 8985;
    pub const G_A_NEAR_MISS: u32 = 8986;
    pub const G_A_FRIGHT_ELSE: u32 = 8987;
    pub const G_A_NEAR_MISS_ELSE: u32 = 8988;
    pub const G__FROM_SOMEONE: u32 = 8989;
    pub const G_A_THING_THAT_DID_NOT_WORK: u32 = 8990;
    pub const G_A_WAIT_THAT_WENT_ON: u32 = 8991;
    pub const G_A_REMARK_THAT_STUNG: u32 = 8992;
    pub const G_A_BILL_THAT_SAYS_OTHERWISE: u32 = 8993;
    pub const G_A_MEAL_THEY_WENT_WITHOUT: u32 = 8994;
    pub const G__A_JOB_NEEDED: u32 = 8995;
    pub const G__NOT_A_TRADE: u32 = 8996;
    pub const G__A_PERSON_NEEDING: u32 = 8997;
    pub const G__A_JOB_THAT_IS_SORTED: u32 = 8998;
    pub const G_A_CHORE_WAITING: u32 = 8999;
    pub const G_A_CHORE_PILE: u32 = 9000;
    pub const G__PILE_WORDS: u32 = 9001;
    pub const G__CHORE_THINGS: u32 = 9002;
    pub const G__a_pile_of_chores: u32 = 9003;
    pub const G_A_JOB_SOMEBODY_ELSE_DOES: u32 = 9004;
    pub const G__TRIED_AND_IT_DID_NOT: u32 = 9005;
    pub const G__STILL_NO: u32 = 9006;
    pub const G_A_LACK_THAT_IS_STILL_GOING: u32 = 9007;
    pub const G__A_WAIT: u32 = 9008;
    pub const G__A_LONG_WAIT: u32 = 9009;
    pub const G__A_REMARK: u32 = 9010;
    pub const G__A_DISPUTED_CHARGE: u32 = 9011;
    pub const G__A_MEAL_MISSED: u32 = 9012;
    pub const G__A_MEAL_ON_PURPOSE: u32 = 9013;
    pub const G__SOMEBODY_ELSES_MEAL: u32 = 9014;
    pub const G__MINE_OR_OURS: u32 = 9015;
    pub const G__AN_ASK_OPENING: u32 = 9016;
    pub const G_reads_as_stuck_with_it: u32 = 9017;
    pub const G_reads_as_not_good: u32 = 9018;
    pub const G_reads_the_shake: u32 = 9019;
    pub const G__SHAKE_IS_THEIRS: u32 = 9020;
    pub const G_reads_the_shake_of_someone_else: u32 = 9021;
    pub const G_reads_as_glad: u32 = 9022;
    pub const G_reads_as_a_meal_missed: u32 = 9023;
    pub const G_reads_as_a_no_they_had: u32 = 9024;
    pub const G__who_said_no: u32 = 9025;
    pub const G_answer_for: u32 = 9026;
}


/// Whether the line named more than one job, or said the whole of it is a state.
pub fn _a_pile_of_chores(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    if rt::truthy(&rt::method(&rt::g(n::G__PILE_WORDS), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::gt(&V::int(rt::len(&rt::b(B::set, &[rt::method(&rt::g(n::G__CHORE_THINGS), "findall", &[v_clean.clone()], &[])?], &[])?)?), &V::Int(1))?));
}
static SIG__a_pile_of_chores: rt::Sig = rt::Sig { name: "_a_pile_of_chores", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the line reports an attempt that failed, a wait, a remark that stung or a bill.
///
/// Whole shapes only, and never an ask: "what if i tried again" and "how long should i wait"
/// are questions with an answer of their own, and they are answered where they are read.
pub fn reads_as_stuck_with_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    if (!rt::truthy(&v_clean) || rt::contains(&v_clean, rt::k(K + 0 /* ? */))? || rt::truthy(&rt::method(&rt::g(n::G_NOT_GOOD_DESPITE), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__AN_ASK_OPENING), "match", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_DISPUTED_CHARGE), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_REMARK), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__TRIED_AND_IT_DID_NOT), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__A_WAIT), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__A_LONG_WAIT), "search", &[v_clean.clone()], &[])?))));
}
static SIG_reads_as_stuck_with_it: rt::Sig = rt::Sig { name: "reads_as_stuck_with_it", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the line is a thing of theirs that has been damaged, taken, refused or fallen.
pub fn reads_as_not_good(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    if (!rt::truthy(&v_clean) || rt::truthy(&rt::method(&rt::g(n::G_NOT_GOOD_DESPITE), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::reads_the_shake(&[v_clean.clone()])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r1 = false;
    'g1: for x2 in rt::iter(&rt::g(n::G_NOT_GOOD))? {
    let v_pattern = x2;
    if rt::truthy(&rt::method(&v_pattern, "search", &[v_clean.clone()], &[])?) { r1 = true; break 'g1; }
    }
r1 }));
}
static SIG_reads_as_not_good: rt::Sig = rt::Sig { name: "reads_as_not_good", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the line is a near miss or a fright - nothing landed, they are still shaken.
pub fn reads_the_shake(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    if (!rt::truthy(&v_clean) || rt::truthy(&rt::method(&rt::g(n::G_NOT_A_FRIGHT), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_PLAN_THAT_FELL_THROUGH), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__A_BARE_NEAR_MISS), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__A_THING_WITH_NO_BODY), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__A_BODY_CAN_BE_HURT), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_NEAR_MISS), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_FRIGHT), "search", &[v_clean.clone()], &[])?))));
}
static SIG_reads_the_shake: rt::Sig = rt::Sig { name: "reads_the_shake", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the near miss or the fright happened to somebody the person is telling us about.
pub fn reads_the_shake_of_someone_else(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    if !rt::truthy(&self::reads_the_shake(&[v_clean.clone()])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__SOMEONE_ELSE), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__SHAKE_IS_THEIRS), "match", &[v_clean.clone()], &[])?))));
}
static SIG_reads_the_shake_of_someone_else: rt::Sig = rt::Sig { name: "reads_the_shake_of_someone_else", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the reply congratulates the news, or is a receipt of it with nothing after.
pub fn reads_as_glad(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_line = V::Undef;
    if !rt::truthy(&v_reply) {
        return Ok(V::Bool(false));
    }
    v_line = rt::lower(&rt::strip(&v_reply)?)?;
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_GLAD_OPENER), "match", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_GLAD_ANYWHERE), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_BLANK_OR_THIN), "match", &[v_line.clone()], &[])?))));
}
static SIG_reads_as_glad: rt::Sig = rt::Sig { name: "reads_as_glad", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// True when the line says they went without a meal of their own.
///
/// A meal has to be named ("i missed the bus", "i skipped the gym" are the same verb about
/// something else) and it has to be the person in front of the bot who went without it: "my son
/// missed lunch at school" happened to somebody else, and "i skip lunch on purpose" is a plan
/// rather than a bad day.
pub fn reads_as_a_meal_missed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    if (!rt::truthy(&v_clean) || rt::contains(&v_clean, rt::k(K + 0 /* ? */))?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_MEAL_ON_PURPOSE), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G__A_MEAL_MISSED), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__MINE_OR_OURS), "search", &[v_clean.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G__SOMEBODY_ELSES_MEAL), "search", &[v_clean.clone()], &[])?))));
}
static SIG_reads_as_a_meal_missed: rt::Sig = rt::Sig { name: "reads_as_a_meal_missed", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the line reports somebody refusing the person something.
///
/// A question is not a report ("should i say no to her"), a line the person said no in is their
/// own limit ("i said no", "we said no to the quote"), and a machine that will not start is not a
/// person: "my car won't start" is the car's answer.
pub fn reads_as_a_no_they_had(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    if (!rt::truthy(&v_clean) || rt::contains(&v_clean, rt::k(K + 0 /* ? */))?) {
        return Ok(V::Bool(false));
    }
    if rt::gt(&V::int(rt::len(&rt::split(&rt::str(&v_clean))?)?), &V::Int(14))? {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_NO_STILL_BEING_WEIGHED), "search", &[rt::str(&v_clean)], &[])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::b(B::re_match, &[rt::k(K + 1 /* ^(?:i|we)\\b */).clone(), rt::str(&v_clean)], &[])?) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 2 /* \\b(?:she|he|they|my|our|the)\\b */).clone(), rt::str(&v_clean)], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__A_SAID_NO), "search", &[rt::str(&v_clean)], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_REFUSED), "search", &[rt::str(&v_clean)], &[])?))));
}
static SIG_reads_as_a_no_they_had: rt::Sig = rt::Sig { name: "reads_as_a_no_they_had", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// Who refused, said the way the person would hear it back: "your boss", "the council".
pub fn _who_said_no(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_who = V::Undef;
    let mut v_match = V::Undef;
    let mut v_lean = V::Undef;
    let mut v_subject = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G__A_REFUSAL_IN_THE_PASSIVE), "search", &[rt::str(&{ let o3 = v_clean.clone(); if rt::truthy(&o3) { o3 } else { rt::k(K + 3 /*  */).clone() } })], &[])?) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_who = rt::k(K + 3 /*  */).clone();
    v_match = rt::b(B::re_search, &[rt::k(K + 4 /* \\b((?:my|our|the)\\s+[a-z]+|mum|dad)\\b */).clone(), rt::str(&{ let o4 = v_clean.clone(); if rt::truthy(&o4) { o4 } else { rt::k(K + 3 /*  */).clone() } })], &[])?;
    if rt::truthy(&v_match) {
        v_who = rt::method(&v_match, "group", &[V::Int(1)], &[])?;
    }
    if !rt::truthy(&v_who) {
        v_lean = { let o6 = rt::get(&{ let o8 = rt::get(&{ let o10 = v_memory.clone(); if rt::truthy(&o10) { o10 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* understood */))?; if rt::truthy(&o8) { o8 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* leans_on */))?; if rt::truthy(&o6) { o6 } else { V::dict(rt::Dict::default()) } };
        v_subject = rt::lower(&rt::strip(&rt::str(&{ let o11 = rt::get(&v_lean, rt::k(K + 7 /* subject */))?; if rt::truthy(&o11) { o11 } else { rt::k(K + 3 /*  */).clone() } }))?)?;
        if (rt::truthy(&v_subject) && rt::eq_str(&rt::get(&v_lean, rt::k(K + 9 /* subject_type */))?, "person")) {
            v_who = v_subject.clone();
        }
    }
    if !rt::truthy(&v_who) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    return Ok(rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::method(&rt::g(n::G__MINE), "sub", &[rt::k(K + 11 /* your */).clone(), v_who.clone()], &[("count", V::Int(1))])?)?], &[])?);
}
static SIG__who_said_no: rt::Sig = rt::Sig { name: "_who_said_no", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// A rotten thing answered as rotten, or None.
///
/// Called with the reply the composer chose, because the whole point is that no other module
/// wanted the turn: a line that has an answer of its own keeps it.
pub fn answer_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_reply = a[2].clone();
    let mut v_clean = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_who = V::Undef;
    let mut v_line = V::Undef;
    if !rt::truthy(&self::reads_as_glad(&[v_reply.clone()])?) {
        return Ok(V::None);
    }
    v_memory = { let o13 = v_memory.clone(); if rt::truthy(&o13) { o13 } else { V::dict(rt::Dict::default()) } };
    v_clean = rt::lower(&{ let o15 = rt::get(&{ let o17 = rt::get(&v_memory, rt::k(K + 5 /* understood */))?; if rt::truthy(&o17) { o17 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 12 /* clean */))?; if rt::truthy(&o15) { o15 } else { { let o14 = v_text.clone(); if rt::truthy(&o14) { o14 } else { rt::k(K + 3 /*  */).clone() } } } })?;
    v_clean = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&v_clean)?], &[])?;
    if rt::truthy(&self::reads_the_shake(&[v_clean.clone()])?) {
        if rt::truthy(&self::reads_the_shake_of_someone_else(&[v_clean.clone()])?) {
            v_mine = if rt::truthy(&rt::method(&rt::g(n::G_NEAR_MISS), "search", &[v_clean.clone()], &[])?) { rt::g(n::G_A_NEAR_MISS_ELSE) } else { rt::g(n::G_A_FRIGHT_ELSE) };
        } else {
            if rt::truthy(&rt::method(&rt::g(n::G_NEAR_MISS), "search", &[v_clean.clone()], &[])?) {
                v_mine = rt::g(n::G_A_NEAR_MISS);
            } else {
                v_mine = rt::g(n::G_A_FRIGHT);
            }
        }
        return Ok(crate::compose::pick(&[rt::b(B::list, &[v_mine.clone()], &[])?, v_memory.clone(), v_clean.clone()])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_RESOLVED), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::reads_as_a_meal_missed(&[v_clean.clone()])?) {
        return Ok(crate::compose::pick(&[rt::b(B::list, &[rt::g(n::G_A_MEAL_THEY_WENT_WITHOUT)], &[])?, v_memory.clone(), v_clean.clone()])?);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__A_JOB_NEEDED), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__A_PERSON_NEEDING), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__A_JOB_THAT_IS_SORTED), "search", &[v_clean.clone()], &[])?)) {
        if rt::truthy(&rt::method(&rt::g(n::G__NOT_A_TRADE), "search", &[v_clean.clone()], &[])?) {
            v_pool = if rt::truthy(&self::_a_pile_of_chores(&[v_clean.clone()])?) { rt::g(n::G_A_CHORE_PILE) } else { rt::g(n::G_A_CHORE_WAITING) };
            return Ok(crate::compose::pick(&[rt::b(B::list, &[v_pool.clone()], &[])?, v_memory.clone(), v_clean.clone()])?);
        }
        return Ok(crate::compose::pick(&[rt::b(B::list, &[rt::g(n::G_A_JOB_SOMEBODY_ELSE_DOES)], &[])?, v_memory.clone(), v_clean.clone()])?);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__STILL_NO), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__A_WAIT), "search", &[v_clean.clone()], &[])?)) {
        return Ok(crate::compose::pick(&[rt::b(B::list, &[rt::g(n::G_A_LACK_THAT_IS_STILL_GOING)], &[])?, v_memory.clone(), v_clean.clone()])?);
    }
    if rt::truthy(&self::reads_as_stuck_with_it(&[v_clean.clone()])?) {
        if rt::truthy(&rt::method(&rt::g(n::G__A_DISPUTED_CHARGE), "search", &[v_clean.clone()], &[])?) {
            v_pool = rt::g(n::G_A_BILL_THAT_SAYS_OTHERWISE);
        } else {
            if rt::truthy(&rt::method(&rt::g(n::G__A_REMARK), "search", &[v_clean.clone()], &[])?) {
                v_pool = rt::g(n::G_A_REMARK_THAT_STUNG);
            } else {
                if (rt::truthy(&rt::method(&rt::g(n::G__A_WAIT), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__A_LONG_WAIT), "search", &[v_clean.clone()], &[])?)) {
                    v_pool = rt::g(n::G_A_WAIT_THAT_WENT_ON);
                } else {
                    v_pool = rt::g(n::G_A_THING_THAT_DID_NOT_WORK);
                }
            }
        }
        return Ok(crate::compose::pick(&[rt::b(B::list, &[v_pool.clone()], &[])?, v_memory.clone(), v_clean.clone()])?);
    }
    if !rt::truthy(&self::reads_as_not_good(&[v_clean.clone()])?) {
        if !rt::truthy(&self::reads_as_a_no_they_had(&[v_clean.clone()])?) {
            return Ok(V::None);
        }
        v_who = self::_who_said_no(&[v_clean.clone(), v_memory.clone()])?;
        v_pool = if rt::truthy(&v_who) { rt::g(n::G_A_NO_FROM) } else { rt::g(n::G_A_NO_ALREADY) };
        v_line = crate::compose::pick(&[rt::b(B::list, &[v_pool.clone()], &[])?, v_memory.clone(), rt::add(&rt::add(&v_clean, rt::k(K + 13 /* | */))?, &v_who)?])?;
        return Ok(if rt::truthy(&v_who) { rt::method(&v_line, "format", &[], &[("who", v_who.clone())])? } else { v_line.clone() });
    }
    if rt::truthy(&rt::method(&rt::g(n::G__FALL), "search", &[v_clean.clone()], &[])?) {
        v_pool = if rt::truthy(&rt::method(&rt::g(n::G__SOMEONE_ELSE), "search", &[v_clean.clone()], &[])?) { rt::g(n::G_A_FALL_ELSE) } else { rt::g(n::G_A_FALL) };
    } else {
        if rt::truthy(&rt::method(&rt::g(n::G__FROM_SOMEONE), "search", &[v_clean.clone()], &[])?) {
            v_pool = rt::g(n::G_A_BLOW_FROM_SOMEONE);
        } else {
            v_pool = rt::g(n::G_DAMAGED_OR_TAKEN);
        }
    }
    return Ok(crate::compose::pick(&[rt::b(B::list, &[v_pool.clone()], &[])?, v_memory.clone(), v_clean.clone()])?);
}
static SIG_answer_for: rt::Sig = rt::Sig { name: "answer_for", params: &["text", "memory", "reply"], positional: 3, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_THEIR_PLACE, rt::k(K + 14).clone());
    rt::gset(n::G_THEIR_THING, rt::k(K + 15 /* (?:my|our)\\s+(?:[a-z']+\\s+){0,2} */).clone());
    rt::gset(n::G_NOT_GOOD, V::tuple({ let mut l18: Vec<V> = Vec::new();
    for x19 in rt::iter(&V::tuple(vec![{ let mut s20 = String::new(); s20.push_str("\\b(?:we|i|they)\\s+(?:just\\s+)?had\\s+(?:a|an)\\s+(?:flood|flooding|leak|burst\\s+pipe|burst\\s+radiator|break[- ]?in|burglary|fire)\\b"); V::from(s20) }, { let mut s21 = String::new(); rt::push_str(&mut s21, &rt::g_checked(n::G_THEIR_PLACE, "THEIR_PLACE")?); s21.push_str("[^.!?,]{0,24}\\b(?:flooded|flooding|is flooding|has flooded|caught fire|went on fire|is leaking|was leaking|has water coming in|came through the ceiling)\\b"); V::from(s21) }, rt::k(K + 16).clone(), { let mut s22 = String::new(); rt::push_str(&mut s22, &rt::g_checked(n::G_THEIR_THING, "THEIR_THING")?); s22.push_str("\\b(?:got|was|were|has been|had been|is|are|got\\s+)\\s*(?:keyed|scratched|dented|clamped|towed(?:\\s+away)?|smashed|nicked|stolen|vandalised|vandalized|broken into|pinched|slashed|punctured|kicked in|wrenched off|snapped off|ripped|torn|torched|set (?:on )?fire to)\\b"); V::from(s22) }, rt::k(K + 17).clone(), { let mut s23 = String::new(); rt::push_str(&mut s23, &rt::g_checked(n::G_THEIR_THING, "THEIR_THING")?); s23.push_str("\\b(?:son|daughter|kid|child|boy|girl|lad|lass|teenager|eldest|youngest)\\b[^.!?,]{0,30}\\b(?:suspended|excluded|expelled)\\b"); V::from(s23) }, { let mut s24 = String::new(); rt::push_str(&mut s24, &rt::g_checked(n::G_THEIR_THING, "THEIR_THING")?); s24.push_str("\\b(?:visa|application|claim|mortgage|loan|benefits?|pip|dla|passport|offer|request)\\b[^.!?,]{0,24}\\b(?:refused|rejected|turned down|declined|denied|turned me down|turned them down)\\b"); V::from(s24) }, rt::k(K + 18).clone(), { let mut s25 = String::new(); rt::push_str(&mut s25, &rt::g_checked(n::G_THEIR_THING, "THEIR_THING")?); s25.push_str("\\b(?:car|van|bike|motorbike)\\b[^.!?,]{0,20}\\b(?:got|was|were)\\s+(?:clamped|towed(?:\\s+away)?|keyed|scratched|dented|scraped)\\b"); V::from(s25) }, rt::k(K + 19 /* \\bpranged\\b|\\bscraped the (?:car|van|wing mirror)\\b */).clone(), { let mut s26 = String::new(); s26.push_str("(?:"); rt::push_str(&mut s26, &rt::g_checked(n::G_THEIR_PLACE, "THEIR_PLACE")?); s26.push_str("|\\b(?:ceiling|roof|fence|gate|wall|greenhouse|tree|branch|tiles?|guttering|gutter|chimney pot|carport|awning))\\b[^.!?,]{0,24}\\b(?:came down|collapsed|caved in|blew (?:away|down|off|over)|got blown (?:away|down|off))\\b"); V::from(s26) }]))? {
    let v_pattern = x19;
    l18.push(rt::pattern(&v_pattern, &V::Int(0))?);
    }
l18 }));
    rt::gset(n::G_NOT_GOOD_DESPITE, rt::pattern(rt::k(K + 20), &V::Int(0))?);
    rt::gset(n::G_GLAD_OPENER, rt::pattern(rt::k(K + 21), &V::Int(0))?);
    rt::gset(n::G_BLANK_OR_THIN, rt::pattern(rt::k(K + 22), &V::Int(0))?);
    rt::gset(n::G_GLAD_ANYWHERE, rt::pattern(rt::k(K + 23), &V::Int(0))?);
    rt::gset(n::G__A_SAID_NO, rt::pattern(rt::k(K + 24), &V::Int(2))?);
    rt::gset(n::G__A_REFUSED, rt::pattern(rt::k(K + 25), &V::Int(2))?);
    rt::gset(n::G_A_NO_ALREADY, rt::k(K + 26).clone());
    rt::gset(n::G_A_NO_FROM, rt::k(K + 27).clone());
    rt::gset(n::G__MINE, rt::pattern(rt::k(K + 28 /* \\b(?:my|our)\\b */), &V::Int(2))?);
    rt::gset(n::G__A_NO_STILL_BEING_WEIGHED, rt::pattern(rt::k(K + 29), &V::Int(2))?);
    rt::gset(n::G__A_REFUSAL_IN_THE_PASSIVE, rt::pattern(rt::k(K + 30), &V::Int(2))?);
    rt::gset(n::G_RESOLVED, rt::pattern(rt::k(K + 31), &V::Int(0))?);
    rt::gset(n::G_DAMAGED_OR_TAKEN, rt::k(K + 32).clone());
    rt::gset(n::G_A_BLOW_FROM_SOMEONE, rt::k(K + 33).clone());
    rt::gset(n::G_A_FALL, rt::k(K + 34).clone());
    rt::gset(n::G_A_FALL_ELSE, rt::k(K + 35).clone());
    rt::gset(n::G__SOMEONE_ELSE, rt::pattern(rt::k(K + 36), &V::Int(0))?);
    rt::gset(n::G__FALL, rt::pattern(rt::k(K + 37), &V::Int(0))?);
    rt::gset(n::G_MISHAP, rt::k(K + 38).clone());
    rt::gset(n::G_NEAR_MISS, rt::pattern(&rt::add(&rt::add(rt::k(K + 39), &rt::g_checked(n::G_MISHAP, "MISHAP")?)?, rt::k(K + 40))?, &V::Int(0))?);
    rt::gset(n::G_FRIGHT, rt::pattern(rt::k(K + 41), &V::Int(0))?);
    rt::gset(n::G_NOT_A_FRIGHT, rt::pattern(rt::k(K + 42), &V::Int(0))?);
    rt::gset(n::G__A_PLAN_THAT_FELL_THROUGH, rt::pattern(rt::k(K + 43), &V::Int(0))?);
    rt::gset(n::G__A_BARE_NEAR_MISS, rt::pattern(rt::k(K + 44 /* \\b(?:near\\s+miss|close\\s+call|narrow\\s+escape)\\b */), &V::Int(0))?);
    rt::gset(n::G__A_BODY_CAN_BE_HURT, rt::pattern(rt::k(K + 45), &V::Int(0))?);
    rt::gset(n::G__A_THING_WITH_NO_BODY, rt::pattern(rt::k(K + 46), &V::Int(0))?);
    rt::gset(n::G_A_FRIGHT, rt::k(K + 47).clone());
    rt::gset(n::G_A_NEAR_MISS, rt::k(K + 48).clone());
    rt::gset(n::G_A_FRIGHT_ELSE, rt::k(K + 49).clone());
    rt::gset(n::G_A_NEAR_MISS_ELSE, rt::k(K + 50).clone());
    rt::gset(n::G__FROM_SOMEONE, rt::pattern(rt::k(K + 51), &V::Int(0))?);
    rt::gset(n::G_A_THING_THAT_DID_NOT_WORK, rt::k(K + 52).clone());
    rt::gset(n::G_A_WAIT_THAT_WENT_ON, rt::k(K + 53).clone());
    rt::gset(n::G_A_REMARK_THAT_STUNG, rt::k(K + 54).clone());
    rt::gset(n::G_A_BILL_THAT_SAYS_OTHERWISE, rt::k(K + 55).clone());
    rt::gset(n::G_A_MEAL_THEY_WENT_WITHOUT, rt::k(K + 56).clone());
    rt::gset(n::G__A_JOB_NEEDED, rt::pattern(rt::k(K + 57), &V::Int(0))?);
    rt::gset(n::G__NOT_A_TRADE, rt::pattern(rt::k(K + 58), &V::Int(0))?);
    rt::gset(n::G__A_PERSON_NEEDING, rt::pattern(rt::k(K + 59), &V::Int(0))?);
    rt::gset(n::G__A_JOB_THAT_IS_SORTED, rt::pattern(rt::k(K + 60), &V::Int(0))?);
    rt::gset(n::G_A_CHORE_WAITING, rt::k(K + 61).clone());
    rt::gset(n::G_A_CHORE_PILE, rt::k(K + 62).clone());
    rt::gset(n::G__PILE_WORDS, rt::pattern(rt::k(K + 63), &V::Int(0))?);
    rt::gset(n::G__CHORE_THINGS, rt::pattern(rt::k(K + 64), &V::Int(0))?);
    rt::gset(n::G__a_pile_of_chores, rt::def(&SIG__a_pile_of_chores, vec![], self::_a_pile_of_chores));
    rt::gset(n::G_A_JOB_SOMEBODY_ELSE_DOES, rt::k(K + 65).clone());
    rt::gset(n::G__TRIED_AND_IT_DID_NOT, rt::pattern(rt::k(K + 66), &V::Int(0))?);
    rt::gset(n::G__STILL_NO, rt::pattern(rt::k(K + 67), &V::Int(0))?);
    rt::gset(n::G_A_LACK_THAT_IS_STILL_GOING, rt::k(K + 68).clone());
    rt::gset(n::G__A_WAIT, rt::pattern(rt::k(K + 69), &V::Int(0))?);
    rt::gset(n::G__A_LONG_WAIT, rt::pattern(rt::k(K + 70), &V::Int(0))?);
    rt::gset(n::G__A_REMARK, rt::pattern(rt::k(K + 71), &V::Int(0))?);
    rt::gset(n::G__A_DISPUTED_CHARGE, rt::pattern(rt::k(K + 72), &V::Int(0))?);
    rt::gset(n::G__A_MEAL_MISSED, rt::pattern(rt::k(K + 73), &V::Int(0))?);
    rt::gset(n::G__A_MEAL_ON_PURPOSE, rt::pattern(rt::k(K + 74), &V::Int(0))?);
    rt::gset(n::G__SOMEBODY_ELSES_MEAL, rt::pattern(rt::k(K + 75), &V::Int(0))?);
    rt::gset(n::G__MINE_OR_OURS, rt::pattern(rt::k(K + 76 /* \\b(?:i|ive|i'?m|im|i'?ve|we|weve|we'?ve|myself)\\b */), &V::Int(0))?);
    rt::gset(n::G__AN_ASK_OPENING, rt::pattern(rt::k(K + 77), &V::Int(0))?);
    rt::gset(n::G_reads_as_stuck_with_it, rt::def(&SIG_reads_as_stuck_with_it, vec![], self::reads_as_stuck_with_it));
    rt::gset(n::G_reads_as_not_good, rt::def(&SIG_reads_as_not_good, vec![], self::reads_as_not_good));
    rt::gset(n::G_reads_the_shake, rt::def(&SIG_reads_the_shake, vec![], self::reads_the_shake));
    rt::gset(n::G__SHAKE_IS_THEIRS, rt::pattern(rt::k(K + 78 /* ^\\s*(?:he|she|they|him|them|his|her|their)\\b */), &V::Int(0))?);
    rt::gset(n::G_reads_the_shake_of_someone_else, rt::def(&SIG_reads_the_shake_of_someone_else, vec![], self::reads_the_shake_of_someone_else));
    rt::gset(n::G_reads_as_glad, rt::def(&SIG_reads_as_glad, vec![], self::reads_as_glad));
    rt::gset(n::G_reads_as_a_meal_missed, rt::def(&SIG_reads_as_a_meal_missed, vec![], self::reads_as_a_meal_missed));
    rt::gset(n::G_reads_as_a_no_they_had, rt::def(&SIG_reads_as_a_no_they_had, vec![], self::reads_as_a_no_they_had));
    rt::gset(n::G__who_said_no, rt::def(&SIG__who_said_no, vec![], self::_who_said_no));
    rt::gset(n::G_answer_for, rt::def(&SIG_answer_for, vec![V::Undef, V::None, V::None], self::answer_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
