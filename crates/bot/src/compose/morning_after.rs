//! Generated from `bot/compose/morning_after.py` by tools/py2rs.py.
//!
//! A night of drinking, reported the day after.
//!
//! People say this in one breath and mean one of two things - "i got really drunk last night" can be
//! a good story or a regret - and the bot answered both badly:
//!
//!     i was blind drunk last night      -> "Good to hear. What was the best bit?"
//!     i got pissed last night           -> "Good to hear. What was the best bit?"
//!     i had one too many at the pub     -> "Nice one. How did the rest of it go?"
//!     i went on a bender last night     -> "Sounds alright. Anything good in it?"
//!     i got wasted at the party         -> "Noted: you got wasted at the party."
//!     i was bladdered at the do         -> "Bladdered is a thing you already know how to do..."
//!     i woke up still drunk             -> "Thanks for telling me — I'm here if you want to dig in..."
//!
//! The cheers are the day pools reading a past-tense account of an evening as an evening that went
//! well, which is the one reply a person who is not proud of it cannot use; the receipt and the
//! skills line read a single word ("wasted", "bladdered") for its own subject. What a friend says to
//! either telling is the same thing: how are you today, and here is the one thing that helps. So
//! this is one reading for the whole family, and it never tells them the night was good or bad -
//! the person already knows which it was.
//!
//! The reading turns on which word it is. "drunk", "plastered", "bladdered", "off my face", "on the
//! lash", "one too many" are only ever about drink, so they carry the reading on their own. "wasted",
//! "smashed", "steaming", "tipsy", "boozy" and the bare "drinking" are ordinary words in other
//! lines - "i wasted my money on that", "i smashed my phone", "i drink too much coffee in the
//! morning" - so they need a night that has gone ("last night", "this morning", "woke up") beside
//! them. "hangover" and "hanging" are the weakest of all and need the morning said out loud, because
//! "hanging the curtains" is a job, and "rough" is left out altogether: "im rough today" is as likely
//! to be a bug as a night out.
//!
//! It stands down for somebody else's drinking ("my husband was drunk again last night" is the
//! relationship card's, "we got drunk at the wedding" is a wedding), for a question about drinking
//! ("should i stop drinking" has an answer in the knowledge base), for whatever the night did
//! afterwards ("i was drunk and i said something stupid" wants the apology, "i got drunk and drove
//! home" is the driving, "i was plastered and fell over" is the fall), and for the night that ended
//! in an ambulance, which the safety readers own.
//!
//! It is asked early in the chain, because the six shapes above were answered by six different pools
//! deep inside it - the day pools, the echo, the skills line, the task line and the sober-years pool
//! that read "plastered" as "off the drink" - and a reading that sits next to the day pools never
//! sees the other five. A knowledge card still wins the turn, since the composer is last: "i have
//! such a hangover" keeps the water, sleep and food card.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 54;
const K: u32 = 5760;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 7501;
    pub const G_A_STRONG_STATE: u32 = 7502;
    pub const G_A_WEAK_STATE: u32 = 7503;
    pub const G_A_TIME_THAT_HAS_GONE: u32 = 7504;
    pub const G_A_HANGOVER: u32 = 7505;
    pub const G_A_MORNING: u32 = 7506;
    pub const G_A_CONSEQUENCE: u32 = 7507;
    pub const G_A_STILL_TO_COME: u32 = 7508;
    pub const G_SOMEONE_ELSE: u32 = 7509;
    pub const G_AN_EMERGENCY: u32 = 7510;
    pub const G_A_QUESTION_ABOUT_IT: u32 = 7511;
    pub const G_A_MORNING_AFTER: u32 = 7512;
    pub const G_reads_as_a_morning_after: u32 = 7513;
}


/// True when the line reports a night of drinking that has already happened.
///
/// `clean` is the understood line: lowercased, with the punctuation tidied.
pub fn reads_as_a_morning_after(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_gone = V::Undef;
    let mut v_strong = V::Undef;
    let mut v_weak = V::Undef;
    let mut v_hangover = V::Undef;
    let mut v_said = V::Undef;
    if !rt::truthy(&v_clean) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_AN_EMERGENCY), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_QUESTION_ABOUT_IT), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_CONSEQUENCE), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_gone = rt::method(&rt::g(n::G_A_TIME_THAT_HAS_GONE), "search", &[v_clean.clone()], &[])?;
    v_strong = rt::method(&rt::g(n::G_A_STRONG_STATE), "search", &[v_clean.clone()], &[])?;
    v_weak = if rt::truthy(&v_gone) { rt::method(&rt::g(n::G_A_WEAK_STATE), "search", &[v_clean.clone()], &[])? } else { V::None };
    v_hangover = if rt::truthy(&rt::method(&rt::g(n::G_A_MORNING), "search", &[v_clean.clone()], &[])?) { rt::method(&rt::g(n::G_A_HANGOVER), "search", &[v_clean.clone()], &[])? } else { V::None };
    v_said = { let o2 = v_strong.clone(); if rt::truthy(&o2) { o2 } else { { let o1 = v_weak.clone(); if rt::truthy(&o1) { o1 } else { v_hangover.clone() } } } };
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_SOMEONE_ELSE), "search", &[rt::slice(&v_clean, &V::None, &rt::method(&v_said, "start", &[], &[])?, &V::None)?], &[])?) {
        return Ok(V::Bool(false));
    }
    if (!rt::truthy(&v_gone) && rt::truthy(&rt::method(&rt::g(n::G_A_STILL_TO_COME), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG_reads_as_a_morning_after: rt::Sig = rt::Sig { name: "reads_as_a_morning_after", params: &["clean"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_A_STRONG_STATE, rt::pattern(rt::k(K + 0), &V::Int(2))?);
    rt::gset(n::G_A_WEAK_STATE, rt::pattern(rt::k(K + 1), &V::Int(2))?);
    rt::gset(n::G_A_TIME_THAT_HAS_GONE, rt::pattern(rt::k(K + 2), &V::Int(2))?);
    rt::gset(n::G_A_HANGOVER, rt::pattern(rt::k(K + 3), &V::Int(2))?);
    rt::gset(n::G_A_MORNING, rt::pattern(rt::k(K + 4 /* \\b(?:this\\s+morning|today|now|after\\s+last\\s+night)\\b */), &V::Int(2))?);
    rt::gset(n::G_A_CONSEQUENCE, rt::pattern(rt::k(K + 5), &V::Int(2))?);
    rt::gset(n::G_A_STILL_TO_COME, rt::pattern(rt::k(K + 6), &V::Int(2))?);
    rt::gset(n::G_SOMEONE_ELSE, rt::pattern(rt::k(K + 7), &V::Int(2))?);
    rt::gset(n::G_AN_EMERGENCY, rt::pattern(rt::k(K + 8), &V::Int(2))?);
    rt::gset(n::G_A_QUESTION_ABOUT_IT, rt::pattern(rt::k(K + 9), &V::Int(2))?);
    rt::gset(n::G_A_MORNING_AFTER, rt::k(K + 10).clone());
    rt::gset(n::G_reads_as_a_morning_after, rt::def(&SIG_reads_as_a_morning_after, vec![], self::reads_as_a_morning_after));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
