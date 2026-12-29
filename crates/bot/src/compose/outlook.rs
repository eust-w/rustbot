//! Generated from `bot/compose/outlook.py` by tools/py2rs.py.
//!
//! A follow-up that asks how the thing turns out, and the lines that answer it inside the thread.
//!
//! The safety answer says what to do now. The line after it is often not "is that bad" but "does it
//! get better", "will i always feel like this", "will things get better" - the person asking about the
//! outcome, with the subject pointed at rather than named. No pool held an answer to that, so the floor
//! guessed at what the pronoun meant:
//!
//!     i cut myself off and i wont be around / does it get better
//!       "Say what you are asking about and I'll answer it properly rather than guess."
//!     my husband hit me / will things get better
//!       "I'm not sure about that one, sorry - a quick search will get you a long way."
//!     i cant breathe / will i always feel like this
//!       "I don't know enough to answer that honestly. A search should sort you out quickly."
//!
//! A punt and a search hedge are the worst thing the bot can say to a person who has just said they
//! may not be around. Four of sixty turns of that battery were a punt, four a hedge, and the rest a card
//! about something else entirely: an overdose answered with "Compare the price per kilo or per 100g on
//! the shelf label".
//!
//! Three things are read here, and nothing else:
//!
//! * `asks_the_outlook` - the line asks how it turns out, with a pronoun for the subject and nothing of
//!   its own. A line that names the symptom ("will it stop bleeding") is about the symptom, and the
//!   safety answer has already answered that.
//! * `points_at_the_thread` - the same pronoun shape without the outcome word. The arbiter uses it to
//!   say that a follow-up has no subject of its own, so the thread it points at owns the turn whatever
//!   the understanding engine's topic label says about it.
//! * the pools. Three of them, because the true thing to say is not the same in a crisis, in a crisis
//!   with help already on the way, and after first aid.
//!
//! The wording keeps to what is true: nobody can promise how it goes, and the line is the part that can
//! be acted on now. A pool line never repeats one already said in this conversation - `_choose` in
//! `bot/compose/fallback_chain.py` reads the memory for that, the same as the pools beside it.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 69;
const K: u32 = 6441;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 8067;
    pub const G__WORDS: u32 = 8068;
    pub const G__POINTS_AT_THE_THREAD: u32 = 8069;
    pub const G__OUTCOME: u32 = 8070;
    pub const G_BODY_PARTS: u32 = 8071;
    pub const G_HEALTH_WORDS: u32 = 8072;
    pub const G_SYMPTOM_WORDS: u32 = 8073;
    pub const G__THE_THING_ITSELF: u32 = 8074;
    pub const G_LINES_IN_CRISIS: u32 = 8075;
    pub const G_LINES_IN_AN_EMERGENCY: u32 = 8076;
    pub const G_LINES_WITH_HELP: u32 = 8077;
    pub const G_LINES_WHEN_SOMEONE_IS_HURTING_YOU: u32 = 8078;
    pub const G_points_at_the_thread: u32 = 8079;
    pub const G_asks_the_outlook: u32 = 8080;
    pub const G_the_pool: u32 = 8081;
}


/// True for a short line whose whole subject is a pronoun standing for the thread above.
pub fn points_at_the_thread(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_clean) || rt::gt(&V::int(rt::len(&rt::split(&v_clean)?)?), &V::Int(12))?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__POINTS_AT_THE_THREAD), "match", &[v_clean.clone()], &[])?)));
}
static SIG_points_at_the_thread: rt::Sig = rt::Sig { name: "points_at_the_thread", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks how the thing turns out, pointing at it with a pronoun.
///
/// `clean` is the normalised line when the caller has one; the reading is the same either way.
pub fn asks_the_outlook(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_clean = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&if !rt::is_none(&v_clean) { v_clean.clone() } else { { let o2 = v_text.clone(); if rt::truthy(&o2) { o2 } else { rt::k(K + 1 /*  */).clone() } } }))?)?], &[])?;
    if (!rt::truthy(&v_said) || rt::gt(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(9))?) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G__OUTCOME), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::g(n::G__THE_THING_ITSELF)) && rt::meets(&rt::b(B::set, &[rt::method(&rt::g(n::G__WORDS), "findall", &[v_said.clone()], &[])?], &[])?, &rt::g(n::G__THE_THING_ITSELF))?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__POINTS_AT_THE_THREAD), "match", &[v_said.clone()], &[])?)));
}
static SIG_asks_the_outlook: rt::Sig = rt::Sig { name: "asks_the_outlook", params: &["text", "clean"], positional: 2, vararg: false, kwarg: false };

/// The pool for the threads a forecast line does not fit, or None.
///
/// Three cases, because in each the forecast pool's "the ones treating you can see it" is not
/// true: somebody being hurt (the outcome asked about is the relationship), a crisis line with
/// the call not made (the number stays open), and a crisis with help on the way (what they say
/// comes first). A card that said ring 999 now counts as a crisis for this: the call is the next
/// step, made or not.
///
/// Everything else comes back None, and the caller uses the forecast line the composer already
/// has for a thread it has just answered: that one fits a condition as well as an injury, which
/// "most of these settle in a day or two" does not.
pub fn the_pool(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_in_crisis = a[0].clone();
    let mut v_help_is_coming = a[1].clone();
    let mut v_asked_them_to_call = a[2].clone();
    let mut v_abuse = a[3].clone();
    if rt::truthy(&v_abuse) {
        return Ok(rt::g(n::G_LINES_WHEN_SOMEONE_IS_HURTING_YOU));
    }
    if rt::truthy(&v_in_crisis) {
        return Ok(if rt::truthy(&v_help_is_coming) { rt::g(n::G_LINES_WITH_HELP) } else { rt::g(n::G_LINES_IN_CRISIS) });
    }
    if rt::truthy(&v_asked_them_to_call) {
        return Ok(if rt::truthy(&v_help_is_coming) { rt::g(n::G_LINES_WITH_HELP) } else { rt::g(n::G_LINES_IN_AN_EMERGENCY) });
    }
    return Ok(V::None);
}
static SIG_the_pool: rt::Sig = rt::Sig { name: "the_pool", params: &["in_crisis", "help_is_coming", "asked_them_to_call", "abuse"], positional: 4, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G__WORDS, rt::pattern(rt::k(K + 2 /* [a-z0-9']+ */), &V::Int(0))?);
    rt::gset(n::G__POINTS_AT_THE_THREAD, rt::pattern(rt::k(K + 3), &V::Int(0))?);
    rt::gset(n::G__OUTCOME, rt::pattern(rt::k(K + 4), &V::Int(0))?);
    let r3: Result<(), rt::Exc> = 't3: {
        rt::gset(n::G_BODY_PARTS, rt::tr!('t3, rt::import_from(crate::compose::fallback_data::ID, "BODY_PARTS")));
        rt::gset(n::G_HEALTH_WORDS, rt::tr!('t3, rt::import_from(crate::compose::fallback_data::ID, "HEALTH_WORDS")));
        rt::gset(n::G_SYMPTOM_WORDS, rt::tr!('t3, rt::import_from(crate::compose::fallback_data::ID, "SYMPTOM_WORDS")));
        rt::gset(n::G__THE_THING_ITSELF, rt::tr!('t3, rt::b(B::frozenset, &[rt::tr!('t3, rt::bit_or(&rt::tr!('t3, rt::bit_or(&rt::tr!('t3, rt::g_checked(n::G_BODY_PARTS, "BODY_PARTS")), &rt::tr!('t3, rt::g_checked(n::G_HEALTH_WORDS, "HEALTH_WORDS")))), &rt::tr!('t3, rt::g_checked(n::G_SYMPTOM_WORDS, "SYMPTOM_WORDS"))))], &[])));
        Ok(())
    };
    if let Err(e3) = r3 {
        {
            rt::gset(n::G__THE_THING_ITSELF, rt::b(B::frozenset, &[], &[])?);
        }
    }
    rt::gset(n::G_LINES_IN_CRISIS, rt::k(K + 5).clone());
    rt::gset(n::G_LINES_IN_AN_EMERGENCY, rt::k(K + 6).clone());
    rt::gset(n::G_LINES_WITH_HELP, rt::k(K + 7).clone());
    rt::gset(n::G_LINES_WHEN_SOMEONE_IS_HURTING_YOU, rt::k(K + 8).clone());
    rt::gset(n::G_points_at_the_thread, rt::def(&SIG_points_at_the_thread, vec![], self::points_at_the_thread));
    rt::gset(n::G_asks_the_outlook, rt::def(&SIG_asks_the_outlook, vec![V::Undef, V::None], self::asks_the_outlook));
    rt::gset(n::G_the_pool, rt::def(&SIG_the_pool, vec![V::Undef, V::Undef, V::Bool(false), V::Bool(false)], self::the_pool));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
