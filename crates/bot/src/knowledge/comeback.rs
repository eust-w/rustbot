//! Generated from `bot/knowledge/comeback.py` by tools/py2rs.py.
//!
//! Two "start again" questions: running and cycling, the two people come back to most.
//!
//! Both had an answer, and both were the wrong one. A line about wanting to run again reached the
//! coming-back-after-illness rule, so a person asking how to restart was told what to do if they had
//! flu. A line about wanting to cycle again reached the menstrual-cycle entry, and "start again" on
//! its own reached a laptop that keeps asking to restart.
//!
//!   how do i start running again                    the illness rule ("above the neck and no
//!                                                   temperature")
//!   i used to run and want to start again           "An update is waiting and will keep asking"
//!   how do i start cycling again                    nothing at all
//!   i stopped cycling and want to start again       "An update is waiting and will keep asking"
//!   i want to get back on my bike                   "What's stopped it happening so far?"
//!
//! Every one of them is a return, not a first go and not an illness, so the return words in the key
//! are what the row asks for: without "again", "back" or "used to", a plain "how do i start running"
//! is the beginner plan that already answers it well.
//!
//! The answer for both is the same shape: less than you think, every other day, add a little each
//! week, and no speed for six weeks. That is what makes a comeback stick, and it is what neither the
//! illness rule nor a laptop update says.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 147;
const K: u32 = 13955;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 11953;
    pub const G_entry: u32 = 11954;
    pub const G_ANSWERS: u32 = 11955;
    pub const G_RETURN_WORDS: u32 = 11956;
    pub const G_ILL_OR_HURT: u32 = 11957;
    pub const G_RUNS_BUT_IS_NOT_YOU: u32 = 11958;
    pub const G_TEAM_SPORTS: u32 = 11959;
    pub const G_TEAM_RETURN_WORDS: u32 = 11960;
    pub const G_CLUB_SEARCH: u32 = 11961;
    pub const G__FIRST_PERSON_WITHOUT_THE_PRONOUN: u32 = 11962;
    pub const G_A_CHILD: u32 = 11963;
    pub const G_MY_OWN_CHILDHOOD: u32 = 11964;
    pub const G__A_RETURN_WORD: u32 = 11965;
    pub const G__a_return_to_team_sport: u32 = 11966;
    pub const G_ENTRIES: u32 = 11967;
}


/// True when the line is the person coming back to it, not asking where to play.
///
/// The row and sport.py's taster-session card both fit "when can i play football again" - a sport
/// and "again" - and that card is the wrong answer to a when. This keeps the row to the return
/// itself: the person has to be the one playing, and nothing in the line can be about finding,
/// joining or watching a team.
pub fn _a_return_to_team_sport(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_said = V::Undef;
    v_reading = { let o2 = v_reading.clone(); if rt::truthy(&o2) { o2 } else { V::dict(rt::Dict::default()) } };
    v_said = rt::lower(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o4 = rt::get(&v_reading, rt::k(K + 3 /* clean */))?; if rt::truthy(&o4) { o4 } else { { let o3 = rt::get(&v_reading, rt::k(K + 2 /* text */))?; if rt::truthy(&o3) { o3 } else { rt::k(K + 1 /*  */).clone() } } } }))?], &[])?)?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    if { let mut r5 = false;
    'g5: for x6 in rt::iter(&rt::g(n::G_CLUB_SEARCH))? {
    let v_word = x6;
    if rt::contains(&v_said, &v_word)? { r5 = true; break 'g5; }
    }
r5 } {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_CHILD), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_MY_OWN_CHILDHOOD), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if !{ let mut r7 = false;
    'g7: for x8 in rt::iter(&rt::g(n::G__A_RETURN_WORD))? {
    let v_word = x8;
    if rt::contains(&v_said, &v_word)? { r7 = true; break 'g7; }
    }
r7 } {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 4 /* \\b(?:i|im|i'm|ive|i've|we|my)\\b */).clone(), v_said.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__FIRST_PERSON_WITHOUT_THE_PRONOUN), "search", &[v_said.clone()], &[])?)));
}
static SIG__a_return_to_team_sport: rt::Sig = rt::Sig { name: "_a_return_to_team_sport", params: &["reading"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 5).clone());
    rt::gset(n::G_RETURN_WORDS, rt::k(K + 6).clone());
    rt::gset(n::G_ILL_OR_HURT, rt::k(K + 7).clone());
    rt::gset(n::G_RUNS_BUT_IS_NOT_YOU, rt::k(K + 8).clone());
    rt::gset(n::G_TEAM_SPORTS, rt::k(K + 9).clone());
    rt::gset(n::G_TEAM_RETURN_WORDS, rt::add(&rt::g_checked(n::G_RETURN_WORDS, "RETURN_WORDS")?, rt::k(K + 10))?);
    rt::gset(n::G_CLUB_SEARCH, rt::k(K + 11).clone());
    rt::gset(n::G__FIRST_PERSON_WITHOUT_THE_PRONOUN, rt::pattern(rt::k(K + 12), &V::Int(0))?);
    rt::gset(n::G_A_CHILD, rt::pattern(rt::k(K + 13), &V::Int(0))?);
    rt::gset(n::G_MY_OWN_CHILDHOOD, rt::pattern(rt::k(K + 14), &V::Int(0))?);
    rt::gset(n::G__A_RETURN_WORD, rt::k(K + 15).clone());
    rt::gset(n::G__a_return_to_team_sport, rt::def(&SIG__a_return_to_team_sport, vec![], self::_a_return_to_team_sport));
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 16 /* running-again */).clone(), rt::k(K + 17).clone(), rt::k(K + 18).clone(), rt::add(&rt::add(&rt::g_checked(n::G_ILL_OR_HURT, "ILL_OR_HURT")?, &rt::g_checked(n::G_RUNS_BUT_IS_NOT_YOU, "RUNS_BUT_IS_NOT_YOU")?)?, rt::k(K + 19))?, V::Int(5), rt::g_checked(n::G_RETURN_WORDS, "RETURN_WORDS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 20 /* cycling-again */).clone(), rt::k(K + 21).clone(), rt::k(K + 22).clone(), rt::add(&rt::g_checked(n::G_ILL_OR_HURT, "ILL_OR_HURT")?, rt::k(K + 23))?, V::Int(5), rt::g_checked(n::G_RETURN_WORDS, "RETURN_WORDS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 24 /* team-sport-again */).clone(), V::tuple(vec![rt::g_checked(n::G_TEAM_SPORTS, "TEAM_SPORTS")?, rt::g_checked(n::G_TEAM_RETURN_WORDS, "TEAM_RETURN_WORDS")?]), rt::k(K + 25).clone(), rt::add(&rt::add(&rt::g_checked(n::G_ILL_OR_HURT, "ILL_OR_HURT")?, &rt::g_checked(n::G_CLUB_SEARCH, "CLUB_SEARCH")?)?, rt::k(K + 26))?, V::Int(5), rt::g_checked(n::G_TEAM_RETURN_WORDS, "TEAM_RETURN_WORDS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_return_to_team_sport), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
