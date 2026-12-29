//! Generated from `bot/compose/place_facts.py` by tools/py2rs.py.
//!
//! A fact that belongs to one particular place, said honestly.
//!
//! Whether a pub has a car park, whether a hotel takes dogs, whether a leisure centre has a pool: the
//! bot cannot know any of it. The line it used to give was the generic search hedge ("A quick search
//! online will get you a solid answer"), which is the worst reply for this shape, because the answer
//! exists and is one tap away on the place's own page. The bot already answers opening hours that way
//! ("I can't check today's opening hours, sorry. The venue's own page or its map listing shows them"),
//! and a place's own facilities are the same kind of fact: it belongs to that place, it changes, and
//! nobody but them can confirm it.
//!
//! `bot/compose/fallback.py` asks this first thing in `_live`, so it only ever replaces a hedge or a
//! shrug. The ask has to be put to a place, and it has to name a thing that belongs to one.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 73;
const K: u32 = 6626;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 8214;
    pub const G_PLACE_ASKS: u32 = 8215;
    pub const G_PLACE_ASKS_OF_ITS_OWN: u32 = 8216;
    pub const G_PLACE_OF_ITS_OWN: u32 = 8217;
    pub const G_PLACE_WITH_A_VENUE: u32 = 8218;
    pub const G_PLACE_ASKS_WITH_NO_SUBJECT: u32 = 8219;
    pub const G_PLACE_ANIMALS: u32 = 8220;
    pub const G_PLACE_PERMISSION: u32 = 8221;
    pub const G_PLACE_LETS_ANIMALS: u32 = 8222;
    pub const G_BARE_PLACE_SUBJECT: u32 = 8223;
    pub const G_A_BRING_ASK: u32 = 8224;
    pub const G_A_DESTINATION: u32 = 8225;
    pub const G_A_HOME_OF_THEIR_OWN: u32 = 8226;
    pub const G_PLACE_IS_THERE: u32 = 8227;
    pub const G_PLACE_VENUES: u32 = 8228;
    pub const G_PLACE_LINES: u32 = 8229;
    pub const G_A_DAY: u32 = 8230;
    pub const G_ON_A_DAY: u32 = 8231;
    pub const G_A_CLOCK_ASK: u32 = 8232;
    pub const G_A_CROWD_ASK: u32 = 8233;
    pub const G_A_SWITCHED_ON_THING: u32 = 8234;
    pub const G_PLACE_EVENTS: u32 = 8235;
    pub const G_PLACE_ON_A_DAY_LINES: u32 = 8236;
    pub const G_A_FREE_ASK: u32 = 8237;
    pub const G_PLACE_FREE_LINES: u32 = 8238;
    pub const G__bounded: u32 = 8239;
    pub const G__has: u32 = 8240;
    pub const G__a_place_they_are_bringing_somebody_to: u32 = 8241;
    pub const G_PLACE_FACILITIES: u32 = 8242;
    pub const G_A_FIXTURE: u32 = 8243;
    pub const G_A_RUNS_TO_A_CALENDAR: u32 = 8244;
    pub const G_A_STANDING_DAY: u32 = 8245;
    pub const G_the_line: u32 = 8246;
    pub const G__a_day_ask: u32 = 8247;
}


pub fn _bounded(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    return Ok(rt::b(B::re_compile, &[rt::add(&rt::add(rt::k(K + 0 /* (?<![a-z0-9]) */), &rt::b(B::re_escape, &[v_phrase.clone()], &[])?)?, rt::k(K + 1 /* (?![a-z0-9]) */))?], &[])?);
}
static SIG__bounded: rt::Sig = rt::Sig { name: "_bounded", params: &["phrase"], positional: 1, vararg: false, kwarg: false };

/// True when one of these phrases is in the line as whole words.
pub fn _has(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_phrases = a[1].clone();
    let mut v_phrase = V::Undef;
    'l2: for x1 in rt::iter(&v_phrases)? {
        v_phrase = x1;
        if rt::truthy(&rt::method(&self::_bounded(&[v_phrase.clone()])?, "search", &[v_clean.clone()], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__has: rt::Sig = rt::Sig { name: "_has", params: &["clean", "phrases"], positional: 2, vararg: false, kwarg: false };

/// True when the line asks to bring an animal or a child to a place it names.
pub fn _a_place_they_are_bringing_somebody_to(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    if !rt::truthy(&rt::method(&rt::g(n::G_A_BRING_ASK), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_DESTINATION), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&self::_has(&[v_clean.clone(), rt::g(n::G_PLACE_VENUES)])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__a_place_they_are_bringing_somebody_to: rt::Sig = rt::Sig { name: "_a_place_they_are_bringing_somebody_to", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The honest line for a fact that belongs to one place, or None.
pub fn the_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_of_its_own = V::Undef;
    let mut v_bringing = V::Undef;
    let mut v_lets_animals = V::Undef;
    if (rt::truthy(&rt::method(&rt::g(n::G_A_HOME_OF_THEIR_OWN), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&self::_has(&[v_clean.clone(), rt::g(n::G_PLACE_VENUES)])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_PLACE_IS_THERE), "search", &[v_clean.clone()], &[])?) && rt::truthy(&self::_has(&[v_clean.clone(), rt::g(n::G_PLACE_FACILITIES)])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_FIXTURE), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_RUNS_TO_A_CALENDAR), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_of_its_own = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_PLACE_ASKS_OF_ITS_OWN), "search", &[v_clean.clone()], &[])?));
    v_bringing = self::_a_place_they_are_bringing_somebody_to(&[v_clean.clone()])?;
    v_lets_animals = V::Bool((rt::truthy(&rt::method(&rt::g(n::G_PLACE_LETS_ANIMALS), "search", &[v_clean.clone()], &[])?) && rt::truthy(&self::_has(&[v_clean.clone(), rt::g(n::G_PLACE_ANIMALS)])?)));
    if !(rt::truthy(&v_of_its_own) || rt::truthy(&v_bringing) || rt::truthy(&v_lets_animals) || rt::truthy(&rt::method(&rt::g(n::G_PLACE_ASKS), "search", &[v_clean.clone()], &[])?)) {
        return Ok(self::_a_day_ask(&[v_clean.clone()])?);
    }
    if !(rt::truthy(&v_of_its_own) || rt::truthy(&v_bringing) || rt::truthy(&v_lets_animals) || rt::truthy(&self::_has(&[v_clean.clone(), rt::g(n::G_PLACE_OF_ITS_OWN)])?) || (rt::truthy(&self::_has(&[v_clean.clone(), rt::g(n::G_PLACE_VENUES)])?) && rt::truthy(&self::_has(&[v_clean.clone(), rt::g(n::G_PLACE_WITH_A_VENUE)])?)) || (rt::truthy(&rt::method(&rt::g(n::G_BARE_PLACE_SUBJECT), "search", &[v_clean.clone()], &[])?) && rt::truthy(&self::_has(&[v_clean.clone(), rt::g(n::G_PLACE_ASKS_WITH_NO_SUBJECT)])?)) || (rt::truthy(&rt::method(&rt::g(n::G_PLACE_IS_THERE), "search", &[v_clean.clone()], &[])?) && rt::truthy(&self::_has(&[v_clean.clone(), rt::g(n::G_PLACE_ASKS_WITH_NO_SUBJECT)])?) && !(rt::truthy(&rt::method(&rt::g(n::G_A_HOME_OF_THEIR_OWN), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&self::_has(&[v_clean.clone(), rt::g(n::G_PLACE_VENUES)])?))) || (rt::truthy(&rt::method(&rt::g(n::G_BARE_PLACE_SUBJECT), "search", &[v_clean.clone()], &[])?) && rt::truthy(&self::_has(&[v_clean.clone(), rt::g(n::G_PLACE_ANIMALS)])?) && rt::truthy(&rt::method(&rt::g(n::G_PLACE_PERMISSION), "search", &[v_clean.clone()], &[])?))) {
        return Ok(self::_a_day_ask(&[v_clean.clone()])?);
    }
    return Ok(rt::g(n::G_PLACE_LINES));
}
static SIG_the_line: rt::Sig = rt::Sig { name: "the_line", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The lines for a place or an event asked about on a named day, or None.
///
/// Read after the asks above, because "is the pub free on sunday" is both a price and a place's
/// fact and the price is the part the person is asking.
pub fn _a_day_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    if rt::truthy(&self::_has(&[v_clean.clone(), rt::g(n::G_A_CLOCK_ASK)])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_FREE_ASK), "search", &[v_clean.clone()], &[])?) && (rt::truthy(&self::_has(&[v_clean.clone(), rt::g(n::G_PLACE_VENUES)])?) || rt::truthy(&self::_has(&[v_clean.clone(), rt::g(n::G_PLACE_EVENTS)])?) || rt::truthy(&rt::method(&rt::g(n::G_A_DAY), "search", &[v_clean.clone()], &[])?))) {
        if !rt::truthy(&self::_has(&[v_clean.clone(), rt::g(n::G_A_SWITCHED_ON_THING)])?) {
            return Ok(rt::g(n::G_PLACE_FREE_LINES));
        }
    }
    if rt::truthy(&self::_has(&[v_clean.clone(), rt::g(n::G_A_CROWD_ASK)])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_STANDING_DAY), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G_ON_A_DAY), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_A_DAY), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_has(&[v_clean.clone(), rt::g(n::G_A_SWITCHED_ON_THING)])?) {
        return Ok(V::None);
    }
    if !(rt::truthy(&self::_has(&[v_clean.clone(), rt::g(n::G_PLACE_VENUES)])?) || rt::truthy(&self::_has(&[v_clean.clone(), rt::g(n::G_PLACE_EVENTS)])?)) {
        return Ok(V::None);
    }
    return Ok(rt::g(n::G_PLACE_ON_A_DAY_LINES));
}
static SIG__a_day_ask: rt::Sig = rt::Sig { name: "_a_day_ask", params: &["clean"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_PLACE_ASKS, rt::pattern(rt::k(K + 2), &V::Int(2))?);
    rt::gset(n::G_PLACE_ASKS_OF_ITS_OWN, rt::pattern(rt::k(K + 3), &V::Int(2))?);
    rt::gset(n::G_PLACE_OF_ITS_OWN, rt::k(K + 4).clone());
    rt::gset(n::G_PLACE_WITH_A_VENUE, rt::k(K + 5).clone());
    rt::gset(n::G_PLACE_ASKS_WITH_NO_SUBJECT, rt::k(K + 6).clone());
    rt::gset(n::G_PLACE_ANIMALS, rt::k(K + 7).clone());
    rt::gset(n::G_PLACE_PERMISSION, rt::pattern(rt::k(K + 8), &V::Int(2))?);
    rt::gset(n::G_PLACE_LETS_ANIMALS, rt::pattern(rt::k(K + 9), &V::Int(2))?);
    rt::gset(n::G_BARE_PLACE_SUBJECT, rt::pattern(rt::k(K + 10), &V::Int(0))?);
    rt::gset(n::G_A_BRING_ASK, rt::pattern(rt::k(K + 11), &V::Int(2))?);
    rt::gset(n::G_A_DESTINATION, rt::pattern(rt::k(K + 12 /* \\bto\\b */), &V::Int(2))?);
    rt::gset(n::G_A_HOME_OF_THEIR_OWN, rt::pattern(rt::k(K + 13), &V::Int(2))?);
    rt::gset(n::G_PLACE_IS_THERE, rt::pattern(rt::k(K + 14 /* \\b(?:is|are)\\s+there\\b */), &V::Int(0))?);
    rt::gset(n::G_PLACE_VENUES, rt::k(K + 15).clone());
    rt::gset(n::G_PLACE_LINES, rt::k(K + 16).clone());
    rt::gset(n::G_A_DAY, rt::pattern(rt::k(K + 17), &V::Int(0))?);
    rt::gset(n::G_ON_A_DAY, rt::pattern(rt::k(K + 18), &V::Int(0))?);
    rt::gset(n::G_A_CLOCK_ASK, rt::k(K + 19).clone());
    rt::gset(n::G_A_CROWD_ASK, rt::k(K + 20).clone());
    rt::gset(n::G_A_SWITCHED_ON_THING, rt::k(K + 21).clone());
    rt::gset(n::G_PLACE_EVENTS, rt::k(K + 22).clone());
    rt::gset(n::G_PLACE_ON_A_DAY_LINES, rt::k(K + 23).clone());
    rt::gset(n::G_A_FREE_ASK, rt::pattern(rt::k(K + 24), &V::Int(0))?);
    rt::gset(n::G_PLACE_FREE_LINES, rt::k(K + 25).clone());
    rt::gset(n::G__bounded, rt::def(&SIG__bounded, vec![], self::_bounded));
    rt::gset(n::G__has, rt::def(&SIG__has, vec![], self::_has));
    rt::gset(n::G__a_place_they_are_bringing_somebody_to, rt::def(&SIG__a_place_they_are_bringing_somebody_to, vec![], self::_a_place_they_are_bringing_somebody_to));
    rt::gset(n::G_PLACE_FACILITIES, rt::b(B::frozenset, &[rt::split(rt::k(K + 26))?], &[])?);
    rt::gset(n::G_A_FIXTURE, rt::pattern(rt::k(K + 27), &V::Int(2))?);
    rt::gset(n::G_A_RUNS_TO_A_CALENDAR, rt::pattern(rt::k(K + 28), &V::Int(2))?);
    rt::gset(n::G_A_STANDING_DAY, rt::pattern(rt::k(K + 29), &V::Int(2))?);
    rt::gset(n::G_the_line, rt::def(&SIG_the_line, vec![], self::the_line));
    rt::gset(n::G__a_day_ask, rt::def(&SIG__a_day_ask, vec![], self::_a_day_ask));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
