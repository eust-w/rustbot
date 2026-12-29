//! Generated from `bot/modules/live_source.py` by tools/py2rs.py.
//!
//! A date in the world's diary, a live queue, and a ticket nobody can check (PRIORITY -998).
//!
//! Three shapes of line left a person with the generic search hedge - "I'd rather not guess. A
//! quick search online will get you a solid answer", or "Searching for it will turn up better
//! sources than I can offer". A search engine is the wrong place for any of them.
//!
//! - A date in the world's diary. "is monday a bank holiday", "is the 26th a bank holiday",
//!   "when does term end", "do we break up for half term on friday", "are the schools off next
//!   week", "are schools closed next week", "do the schools close for half term". Bank holidays
//!   differ by UK nation and term dates differ by council, so there is no single page - but there
//!   are exactly two, and their owners publish them: gov.uk's bank-holidays page, and the council's
//!   or the school's term dates.
//! - A live queue. "whats the queue like at the airport", "how long is the wait at a and e",
//!   "whats the wait like at casualty", "is casualty busy". The airport's own boards and NHS 111
//!   answer these in a second; a search returns last week's news. "how long is the wait at a and e"
//!   was answered "I can't check a figure I don't hold, sorry. Wikipedia has that number with its
//!   source" - a figure, offered for a waiting time.
//! - A ticket nobody can check. "did i win the lottery", "did my numbers come up", "are the lottery
//!   results out", "did we win the raffle", "did my ticket win". The numbers are on the ticket and
//!   the result is with whoever ran it; the operator's app or the shop that sold it checks one in a
//!   second. Sending somebody to a search means asking them to read a number off a page and compare
//!   it themselves.
//!
//! STYLE.md, "Not knowing, honestly": say in a few words what the bot cannot see, then the one
//! place that can. These lines do that instead of offering a search engine.
//!
//! This is a module rather than a pool inside bot/compose/fallback.py because that file is over the
//! world's 1 MiB limit on main, so no pull request can change it. PRIORITY -998 puts this just above
//! the seed fallback (-1000) and below every module that can answer, so it only ever speaks where
//! nothing else did; #answers' term-dates card and bank-holiday calculator keep every line they can
//! answer, and this never competes with them.
//!
//! The words alone are never enough, which is the whole job here:
//!
//! - A date ask opens with the word that asks for a date, and a service word stands it down: "does
//!   the post run on a bank holiday" and "is the tip open on bank holidays" are about the post and
//!   the tip, not about which day it is. A school's own words are the one exception, because "are
//!   schools closed next week" is a term date while "is the pharmacy closed on a bank holiday" is a
//!   venue's hours.
//! - A plan for the week names a date only in passing: "things to do in half term" and "what can i
//!   do with the kids in the school holidays" want something to fill the days, and a page of term
//!   dates is not an answer to them.
//! - A statement is somebody's day: "we go away every bank holiday", "the queue at the till was
//!   huge", "the airport was mad busy yesterday".
//! - A ticket is not a question unless it is asked about: "i won the lottery" and "i won 50 on a
//!   scratchcard" are news and keep their congratulations, and "check my ticket" could be a train.
//! - A wait needs a place: "how long should i boil an egg" is not a queue.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 461;
const K: u32 = 69688;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 35344;
    pub const G_PRIORITY: u32 = 35345;
    pub const G_BANK_HOLIDAY: u32 = 35346;
    pub const G_TERM: u32 = 35347;
    pub const G_CALENDAR: u32 = 35348;
    pub const G_CALENDAR_NOT: u32 = 35349;
    pub const G_CALENDAR_SCHOOL: u32 = 35350;
    pub const G_CALENDAR_OPEN: u32 = 35351;
    pub const G_CALENDAR_PLAN: u32 = 35352;
    pub const G_NATIONAL_DRAW: u32 = 35353;
    pub const G_TICKET: u32 = 35354;
    pub const G_LOCAL_DRAW: u32 = 35355;
    pub const G_MONTHLY_DRAW: u32 = 35356;
    pub const G_DRAW: u32 = 35357;
    pub const G_DRAW_ASK: u32 = 35358;
    pub const G_WAIT: u32 = 35359;
    pub const G_AIRPORT: u32 = 35360;
    pub const G_A_E: u32 = 35361;
    pub const G_LEAD_IN: u32 = 35362;
    pub const G_ASKS: u32 = 35363;
    pub const G_BANK_LINES: u32 = 35364;
    pub const G_TERM_LINES: u32 = 35365;
    pub const G_AIRPORT_LINES: u32 = 35366;
    pub const G_A_E_LINES: u32 = 35367;
    pub const G_NATIONAL_LINES: u32 = 35368;
    pub const G_LOCAL_LINES: u32 = 35369;
    pub const G_TICKET_LINES: u32 = 35370;
    pub const G_MONTHLY_LINES: u32 = 35371;
    pub const G__BOUNDED: u32 = 35372;
    pub const G__bounded: u32 = 35373;
    pub const G__has: u32 = 35374;
    pub const G__pick: u32 = 35375;
    pub const G__clean: u32 = 35376;
    pub const G__a_date_ask: u32 = 35377;
    pub const G__without_lead_in: u32 = 35378;
    pub const G__a_draw_ask: u32 = 35379;
    pub const G__a_queue: u32 = 35380;
    pub const G_respond: u32 = 35381;
}


/// A phrase matched as whole words, so "raining" is not "training".
pub fn _bounded(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_pattern = V::Undef;
    v_pattern = rt::get(&rt::g(n::G__BOUNDED), &v_phrase)?;
    if rt::is_none(&v_pattern) {
        let q1 = rt::b(B::re_compile, &[rt::add(&rt::add(rt::k(K + 0 /* (?<![a-z]) */), &rt::b(B::re_escape, &[v_phrase.clone()], &[])?)?, rt::k(K + 1 /* (?![a-z]) */))?], &[])?;
        v_pattern = q1.clone();
        let w2 = q1.clone();
        rt::set_index(&rt::g(n::G__BOUNDED), &v_phrase, w2)?;
    }
    return Ok(v_pattern.clone());
}
static SIG__bounded: rt::Sig = rt::Sig { name: "_bounded", params: &["phrase"], positional: 1, vararg: false, kwarg: false };

pub fn _has(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_phrases = a[1].clone();
    let mut v_phrase = V::Undef;
    'l4: for x3 in rt::iter(&v_phrases)? {
        v_phrase = x3;
        if rt::truthy(&rt::method(&self::_bounded(&[v_phrase.clone()])?, "search", &[v_clean.clone()], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__has: rt::Sig = rt::Sig { name: "_has", params: &["clean", "phrases"], positional: 2, vararg: false, kwarg: false };

/// One of the two ways of saying it, the same one every time for the same line.
pub fn _pick(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_lines = a[1].clone();
    return Ok(rt::index(&v_lines, &rt::rem(&rt::b(B::sum, &[rt::method(&v_clean, "encode", &[rt::k(K + 2 /* utf-8 */).clone()], &[])?], &[])?, &V::int(rt::len(&v_lines)?))?)?);
}
static SIG__pick: rt::Sig = rt::Sig { name: "_pick", params: &["clean", "lines"], positional: 2, vararg: false, kwarg: false };

pub fn _clean(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o5 = v_text.clone(); if rt::truthy(&o5) { o5 } else { rt::k(K + 4 /*  */).clone() } }))?)?], &[])?);
}
static SIG__clean: rt::Sig = rt::Sig { name: "_clean", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The pool for a date ask, or () when the line is not one.
pub fn _a_date_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    if !rt::truthy(&rt::method(&rt::g(n::G_CALENDAR_OPEN), "match", &[self::_without_lead_in(&[v_clean.clone()])?], &[])?) {
        return Ok(rt::k(K + 5).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_CALENDAR_PLAN), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 5).clone());
    }
    if (rt::truthy(&self::_has(&[v_clean.clone(), rt::g(n::G_CALENDAR_NOT)])?) && !rt::truthy(&self::_has(&[v_clean.clone(), rt::g(n::G_CALENDAR_SCHOOL)])?)) {
        return Ok(rt::k(K + 5).clone());
    }
    if rt::truthy(&self::_has(&[v_clean.clone(), rt::g(n::G_TERM)])?) {
        return Ok(rt::g(n::G_TERM_LINES));
    }
    if rt::truthy(&self::_has(&[v_clean.clone(), rt::g(n::G_BANK_HOLIDAY)])?) {
        return Ok(rt::g(n::G_BANK_LINES));
    }
    return Ok(rt::k(K + 5).clone());
}
static SIG__a_date_ask: rt::Sig = rt::Sig { name: "_a_date_ask", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The line with a spoken lead-in taken off the front, for reading the ask.
pub fn _without_lead_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_shorter = V::Undef;
    v_said = v_clean.clone();
    'l6: loop {
        v_shorter = rt::method(&rt::g(n::G_LEAD_IN), "sub", &[rt::k(K + 4 /*  */).clone(), v_said.clone()], &[("count", V::Int(1))])?;
        if (rt::eq(&v_shorter, &v_said) || !rt::truthy(&rt::strip(&v_shorter)?)) {
            return Ok(v_said.clone());
        }
        v_said = v_shorter.clone();
    }
}
static SIG__without_lead_in: rt::Sig = rt::Sig { name: "_without_lead_in", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The pool for a ticket check, or () when the line is not one.
pub fn _a_draw_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    if (!rt::truthy(&self::_has(&[v_clean.clone(), rt::g(n::G_DRAW)])?) || !rt::truthy(&rt::method(&rt::g(n::G_DRAW_ASK), "search", &[v_clean.clone()], &[])?)) {
        return Ok(rt::k(K + 5).clone());
    }
    if rt::truthy(&self::_has(&[v_clean.clone(), rt::g(n::G_MONTHLY_DRAW)])?) {
        return Ok(rt::g(n::G_MONTHLY_LINES));
    }
    if (rt::truthy(&self::_has(&[v_clean.clone(), rt::g(n::G_LOCAL_DRAW)])?) && !rt::truthy(&self::_has(&[v_clean.clone(), rt::g(n::G_NATIONAL_DRAW)])?)) {
        return Ok(rt::g(n::G_LOCAL_LINES));
    }
    if rt::truthy(&self::_has(&[v_clean.clone(), rt::g(n::G_NATIONAL_DRAW)])?) {
        return Ok(rt::g(n::G_NATIONAL_LINES));
    }
    return Ok(rt::g(n::G_TICKET_LINES));
}
static SIG__a_draw_ask: rt::Sig = rt::Sig { name: "_a_draw_ask", params: &["clean"], positional: 1, vararg: false, kwarg: false };

pub fn _a_queue(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    if !rt::truthy(&self::_has(&[v_clean.clone(), rt::g(n::G_WAIT)])?) {
        return Ok(rt::k(K + 5).clone());
    }
    if rt::truthy(&self::_has(&[v_clean.clone(), rt::g(n::G_A_E)])?) {
        return Ok(rt::g(n::G_A_E_LINES));
    }
    if rt::truthy(&self::_has(&[v_clean.clone(), rt::g(n::G_AIRPORT)])?) {
        return Ok(rt::g(n::G_AIRPORT_LINES));
    }
    return Ok(rt::k(K + 5).clone());
}
static SIG__a_queue: rt::Sig = rt::Sig { name: "_a_queue", params: &["clean"], positional: 1, vararg: false, kwarg: false };

pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_said = V::Undef;
    let mut v_lines = V::Undef;
    v_clean = self::_clean(&[v_text.clone()])?;
    v_said = self::_without_lead_in(&[v_clean.clone()])?;
    if (!rt::truthy(&v_clean) || !(rt::truthy(&rt::method(&rt::g(n::G_ASKS), "match", &[v_said.clone()], &[])?) || rt::contains(&rt::str(&{ let o7 = v_text.clone(); if rt::truthy(&o7) { o7 } else { rt::k(K + 4 /*  */).clone() } }), rt::k(K + 6 /* ? */))?)) {
        return Ok(V::None);
    }
    v_lines = self::_a_queue(&[v_clean.clone()])?;
    if rt::truthy(&v_lines) {
        return Ok(self::_pick(&[v_clean.clone(), v_lines.clone()])?);
    }
    if rt::truthy(&self::_a_draw_ask(&[v_clean.clone()])?) {
        return Ok(self::_pick(&[v_clean.clone(), { let o8 = self::_a_draw_ask(&[v_clean.clone()])?; if rt::truthy(&o8) { o8 } else { rt::g(n::G_LOCAL_LINES) } }])?);
    }
    v_lines = self::_a_date_ask(&[v_clean.clone()])?;
    if rt::truthy(&v_lines) {
        return Ok(self::_pick(&[v_clean.clone(), v_lines.clone()])?);
    }
    return Ok(V::None);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_PRIORITY, V::Int(-998));
    rt::gset(n::G_BANK_HOLIDAY, rt::k(K + 7).clone());
    rt::gset(n::G_TERM, rt::k(K + 8).clone());
    rt::gset(n::G_CALENDAR, rt::add(&rt::g_checked(n::G_BANK_HOLIDAY, "BANK_HOLIDAY")?, &rt::g_checked(n::G_TERM, "TERM")?)?);
    rt::gset(n::G_CALENDAR_NOT, rt::k(K + 9).clone());
    rt::gset(n::G_CALENDAR_SCHOOL, rt::k(K + 10).clone());
    rt::gset(n::G_CALENDAR_OPEN, rt::pattern(rt::k(K + 11 /* ^(?:when|what|which|is|are|do|does|will|should|how)\\b */), &V::Int(0))?);
    rt::gset(n::G_CALENDAR_PLAN, rt::pattern(rt::k(K + 12), &V::Int(0))?);
    rt::gset(n::G_NATIONAL_DRAW, rt::k(K + 13).clone());
    rt::gset(n::G_TICKET, rt::k(K + 14).clone());
    rt::gset(n::G_LOCAL_DRAW, rt::k(K + 15).clone());
    rt::gset(n::G_MONTHLY_DRAW, rt::k(K + 16).clone());
    rt::gset(n::G_DRAW, rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_NATIONAL_DRAW, "NATIONAL_DRAW")?, &rt::g_checked(n::G_LOCAL_DRAW, "LOCAL_DRAW")?)?, &rt::g_checked(n::G_MONTHLY_DRAW, "MONTHLY_DRAW")?)?, &rt::g_checked(n::G_TICKET, "TICKET")?)?);
    rt::gset(n::G_DRAW_ASK, rt::pattern(rt::k(K + 17), &V::Int(0))?);
    rt::gset(n::G_WAIT, rt::k(K + 18).clone());
    rt::gset(n::G_AIRPORT, rt::k(K + 19).clone());
    rt::gset(n::G_A_E, rt::k(K + 20).clone());
    rt::gset(n::G_LEAD_IN, rt::pattern(rt::k(K + 21), &V::Int(0))?);
    rt::gset(n::G_ASKS, rt::pattern(rt::k(K + 22), &V::Int(0))?);
    rt::gset(n::G_BANK_LINES, rt::k(K + 23).clone());
    rt::gset(n::G_TERM_LINES, rt::k(K + 24).clone());
    rt::gset(n::G_AIRPORT_LINES, rt::k(K + 25).clone());
    rt::gset(n::G_A_E_LINES, rt::k(K + 26).clone());
    rt::gset(n::G_NATIONAL_LINES, rt::k(K + 27).clone());
    rt::gset(n::G_LOCAL_LINES, rt::k(K + 28).clone());
    rt::gset(n::G_TICKET_LINES, rt::k(K + 29).clone());
    rt::gset(n::G_MONTHLY_LINES, rt::k(K + 30).clone());
    rt::gset(n::G__BOUNDED, V::dict(rt::Dict::default()));
    rt::gset(n::G__bounded, rt::def(&SIG__bounded, vec![], self::_bounded));
    rt::gset(n::G__has, rt::def(&SIG__has, vec![], self::_has));
    rt::gset(n::G__pick, rt::def(&SIG__pick, vec![], self::_pick));
    rt::gset(n::G__clean, rt::def(&SIG__clean, vec![], self::_clean));
    rt::gset(n::G__a_date_ask, rt::def(&SIG__a_date_ask, vec![], self::_a_date_ask));
    rt::gset(n::G__without_lead_in, rt::def(&SIG__without_lead_in, vec![], self::_without_lead_in));
    rt::gset(n::G__a_draw_ask, rt::def(&SIG__a_draw_ask, vec![], self::_a_draw_ask));
    rt::gset(n::G__a_queue, rt::def(&SIG__a_queue, vec![], self::_a_queue));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![V::Undef, V::None], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
