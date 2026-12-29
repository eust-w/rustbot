//! Generated from `bot/compose/how_it_went.py` by tools/py2rs.py.
//!
//! A question about how a thing of theirs went is theirs to answer, not a search.
//!
//! On main "how was the wedding", "how did the scan go", "how are the kids" and "how is work" all
//! reach the composer's search hedge: "A quick search online will get you a solid answer". Nothing a
//! search turns up about the wedding is the wedding the person went to. The bot was not there and
//! cannot see the person's week; the one who knows is the person, and what a friend does with the
//! question is ask it back and let them tell it.
//!
//! The reading is whose the thing is, which is the possessive in the line:
//!
//!     how was the wedding        a thing of theirs     -> "How did it go?"
//!     how did the scan go        a thing of theirs     -> "I hope it went as well as it could"
//!     how are the kids           people of theirs     -> "How are they doing?"
//!     how is work                theirs              -> "How is it going?"
//!     how was your day           the bot's own day  -> not this file (the manners pools)
//!     how was the roman empire   a thing in the world -> not this file
//!     how long do i boil an egg  a how-to           -> not this file
//!
//! "my/our/his/her/their <anything>" is a thing of the person's that the bot has no way to know, so
//! any noun after it is read as theirs. "the <thing>" is theirs only when the thing is the kind that
//! sits in a person's own life - an event, a person, a pet, work, the house, a meal, a journey - so
//! that list is what keeps "how was the war" and "how was the empire" out. A line with the bot in it
//! ("how was your day", "how are you") is the manners question and stands down here.
//!
//! Every reply says only what is true - the bot was not there and only has the person's words - and
//! gives the question back in the same words for any noun, so nothing is invented to fill the gap.
//! The medical ones are careful: a cheerful "how was it?" is the wrong tone for a scan, so those
//! say they hope it went as well as it could.
//!
//! This is a last resort and it is written to be one: `bot/modules/greeting.py` asks it in the same
//! place as the other readers of a hedge, and the composer is asked first, so a line any entry, any
//! module or the composer can answer never reaches this file. Only a hedge is replaced.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 42;
const K: u32 = 4983;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 6687;
    pub const G_pick: u32 = 6688;
    pub const G_THEIRS: u32 = 6689;
    pub const G_NOT_AN_EVENT: u32 = 6690;
    pub const G_HEAVY: u32 = 6691;
    pub const G_HOW: u32 = 6692;
    pub const G_FELT: u32 = 6693;
    pub const G_THE_BOT: u32 = 6694;
    pub const G_PAST: u32 = 6695;
    pub const G_STILL_PLURAL: u32 = 6696;
    pub const G_STILL_SINGLE: u32 = 6697;
    pub const G_CAREFUL: u32 = 6698;
    pub const G_MORE_THAN_ONE: u32 = 6699;
    pub const G_SINGULAR_ENDS_IN_S: u32 = 6700;
    pub const G_a_kind_of_theirs: u32 = 6701;
    pub const G_more_than_one: u32 = 6702;
    pub const G__head: u32 = 6703;
    pub const G_answer_for: u32 = 6704;
    pub const G_LEAD: u32 = 6705;
    pub const G_COMPARE: u32 = 6706;
    pub const G_SOFT: u32 = 6707;
    pub const G_COPULA: u32 = 6708;
    pub const G_MINE: u32 = 6709;
    pub const G_HOPED: u32 = 6710;
    pub const G_THAN: u32 = 6711;
    pub const G_COMPARED: u32 = 6712;
    pub const G_NOT_AS: u32 = 6713;
    pub const G_AS_EXPECTED: u32 = 6714;
    pub const G_EXPECTED_BARE: u32 = 6715;
    pub const G_WHICH_WAS_THE_AIM: u32 = 6716;
    pub const G_NOTHING_WENT_WRONG: u32 = 6717;
    pub const G_STANDS_ALONE: u32 = 6718;
    pub const G_COMPARE_WORD: u32 = 6719;
    pub const G_LEAD_STRIP: u32 = 6720;
    pub const G_BETTER: u32 = 6721;
    pub const G_WORSE: u32 = 6722;
    pub const G_RELIEF: u32 = 6723;
    pub const G_NO_SURPRISES: u32 = 6724;
    pub const G_WANTED_IT: u32 = 6725;
    pub const G_LOW: u32 = 6726;
    pub const G_NOT_SO_BAD: u32 = 6727;
    pub const G__opens_on_the_comparison: u32 = 6728;
    pub const G_the_answer_they_gave: u32 = 6729;
}


/// Is the bare "the X" a kind of thing that sits in a person's own life?
///
/// The plural of a word that is in THEIRS is the same kind of thing, so the list holds the word
/// once ("the tests", "the appointments", "the scans" all read through "test", "appointment",
/// "scan"). That is a rule rather than a second list, so a word added above comes with its
/// plural already.
pub fn a_kind_of_theirs(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_head = a[0].clone();
    let mut v_suffix = V::Undef;
    if rt::contains(&rt::g(n::G_THEIRS), &v_head)? {
        return Ok(V::Bool(true));
    }
    'l2: for x1 in rt::iter(rt::k(K + 0))? {
        v_suffix = x1;
        if (rt::truthy(&rt::method(&v_head, "endswith", &[v_suffix.clone()], &[])?) && rt::contains(&rt::g(n::G_THEIRS), &rt::slice(&v_head, &V::None, &rt::neg(&V::int(rt::len(&v_suffix)?))?, &V::None)?)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG_a_kind_of_theirs: rt::Sig = rt::Sig { name: "a_kind_of_theirs", params: &["head"], positional: 1, vararg: false, kwarg: false };

/// Is the thing the person asks about more than one of something?
pub fn more_than_one(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_head = a[0].clone();
    if rt::contains(&rt::g(n::G_MORE_THAN_ONE), &v_head)? {
        return Ok(V::Bool(true));
    }
    return Ok({ let o3 = rt::method(&v_head, "endswith", &[rt::k(K + 1 /* s */).clone()], &[])?; if !rt::truthy(&o3) { o3 } else { V::Bool(!rt::contains(&rt::g(n::G_SINGULAR_ENDS_IN_S), &v_head)?) } });
}
static SIG_more_than_one: rt::Sig = rt::Sig { name: "more_than_one", params: &["head"], positional: 1, vararg: false, kwarg: false };

/// The last word is what the thing is: "school play" is a play, "first day" is a day.
pub fn _head(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    return Ok(if rt::truthy(&rt::split(&v_thing)?) { rt::method(&rt::index(&rt::split(&v_thing)?, &V::Int(-1))?, "strip", &[rt::k(K + 2 /* ' */).clone()], &[])? } else { rt::k(K + 3 /*  */).clone() });
}
static SIG__head: rt::Sig = rt::Sig { name: "_head", params: &["thing"], positional: 1, vararg: false, kwarg: false };

pub fn answer_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_match = V::Undef;
    let mut v_felt = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_whose = V::Undef;
    let mut v_head = V::Undef;
    let mut v_pool = V::Undef;
    v_line = rt::method(&rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&{ let o4 = v_text.clone(); if rt::truthy(&o4) { o4 } else { rt::k(K + 3 /*  */).clone() } })?)?], &[])?, "rstrip", &[rt::k(K + 5 /*  .!,;: */).clone()], &[])?;
    if (!rt::truthy(&v_line) || rt::truthy(&rt::method(&rt::g(n::G_THE_BOT), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_match = rt::method(&rt::g(n::G_HOW), "match", &[v_line.clone()], &[])?;
    if !rt::truthy(&v_match) {
        v_felt = rt::method(&rt::g(n::G_FELT), "match", &[v_line.clone()], &[])?;
        if rt::truthy(&v_felt) {
            return Ok(crate::compose::pick(&[rt::b(B::list, &[rt::g(n::G_PAST)], &[])?, { let o6 = v_memory.clone(); if rt::truthy(&o6) { o6 } else { V::dict(rt::Dict::default()) } }, v_line.clone()])?);
        }
        return Ok(V::None);
    }
    v_thing = rt::strip(&{ let o7 = rt::method(&v_match, "group", &[rt::k(K + 6 /* thing */).clone()], &[])?; if rt::truthy(&o7) { o7 } else { rt::k(K + 3 /*  */).clone() } })?;
    v_whose = rt::lower(&{ let o8 = rt::method(&v_match, "group", &[rt::k(K + 7 /* whose */).clone()], &[])?; if rt::truthy(&o8) { o8 } else { rt::k(K + 3 /*  */).clone() } })?;
    v_head = self::_head(&[v_thing.clone()])?;
    if (!rt::truthy(&v_head) || rt::contains(&rt::g(n::G_NOT_AN_EVENT), &v_head)?) {
        return Ok(V::None);
    }
    if (!rt::contains(rt::k(K + 8), &v_whose)? && !rt::truthy(&self::a_kind_of_theirs(&[v_head.clone()])?)) {
        return Ok(V::None);
    }
    if rt::contains(&rt::g(n::G_HEAVY), &v_head)? {
        v_pool = rt::g(n::G_CAREFUL);
    } else {
        if rt::truthy(&rt::b(B::re_match, &[rt::k(K + 9).clone(), v_line.clone()], &[])?) {
            v_pool = if rt::truthy(&self::more_than_one(&[v_head.clone()])?) { rt::g(n::G_STILL_PLURAL) } else { rt::g(n::G_STILL_SINGLE) };
        } else {
            v_pool = rt::g(n::G_PAST);
        }
    }
    return Ok(crate::compose::pick(&[rt::b(B::list, &[v_pool.clone()], &[])?, { let o10 = v_memory.clone(); if rt::truthy(&o10) { o10 } else { V::dict(rt::Dict::default()) } }, v_line.clone()])?);
}
static SIG_answer_for: rt::Sig = rt::Sig { name: "answer_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when nothing but the comparison is in front of it.
///
/// "better than i expected" opens on the comparison; "my back is worse than yesterday" opens on
/// a body part, and the reading below is not about bodies.
pub fn _opens_on_the_comparison(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_rest = V::Undef;
    let mut v_first = V::Undef;
    v_rest = rt::method(&rt::g(n::G_LEAD_STRIP), "sub", &[rt::k(K + 3 /*  */).clone(), v_line.clone()], &[])?;
    v_first = if rt::truthy(&rt::split(&v_rest)?) { rt::index(&rt::split(&v_rest)?, &V::Int(0))? } else { rt::k(K + 3 /*  */).clone() };
    return Ok(V::Bool((rt::contains(&rt::g(n::G_STANDS_ALONE), &v_first)? || rt::truthy(&rt::method(&rt::g(n::G_COMPARE_WORD), "match", &[v_first.clone()], &[])?))));
}
static SIG__opens_on_the_comparison: rt::Sig = rt::Sig { name: "_opens_on_the_comparison", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The reply to a person's verdict on how a thing of theirs went, or None.
///
/// Only a line that is nothing but the comparison is read. A line with a subject, a question
/// mark or the bot in it keeps whatever answer it already had.
pub fn the_answer_they_gave(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_aim = V::Undef;
    let mut v_what = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_match = V::Undef;
    let mut v_not_as = V::Undef;
    let mut v_pool = V::Undef;
    v_line = rt::method(&rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&{ let o11 = v_text.clone(); if rt::truthy(&o11) { o11 } else { rt::k(K + 3 /*  */).clone() } })?)?], &[])?, "rstrip", &[rt::k(K + 5 /*  .!,;: */).clone()], &[])?;
    if (!rt::truthy(&v_line) || rt::contains(&v_line, rt::k(K + 10 /* ? */))? || rt::truthy(&rt::method(&rt::g(n::G_THE_BOT), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::gt(&V::int(rt::len(&rt::split(&v_line)?)?), &V::Int(9))? {
        return Ok(V::None);
    }
    v_aim = rt::method(&rt::g(n::G_WHICH_WAS_THE_AIM), "match", &[v_line.clone()], &[])?;
    if rt::truthy(&v_aim) {
        v_what = rt::strip(&rt::method(&v_aim, "group", &[rt::k(K + 11 /* what */).clone()], &[])?)?;
        'l13: for x12 in rt::iter(rt::k(K + 12))? {
            v_lead = x12;
            if rt::truthy(&rt::method(&v_what, "startswith", &[v_lead.clone()], &[])?) {
                v_what = rt::slice(&v_what, &V::int(rt::len(&v_lead)?), &V::None, &V::None)?;
            }
        }
        if (!rt::truthy(&v_what) || rt::truthy(&rt::method(&rt::g(n::G_NOTHING_WENT_WRONG), "search", &[v_what.clone()], &[])?) || rt::gt(&V::int(rt::len(&rt::split(&v_what)?)?), &V::Int(3))?) {
            return Ok(V::None);
        }
        return Ok(crate::compose::pick(&[V::list({ let mut l14: Vec<V> = Vec::new();
        for x15 in rt::iter(&rt::g(n::G_WANTED_IT))? {
        let v_line = x15;
        l14.push(rt::method(&v_line, "format", &[v_what.clone()], &[])?);
        }
l14 }), { let o17 = v_memory.clone(); if rt::truthy(&o17) { o17 } else { V::dict(rt::Dict::default()) } }, v_line.clone()])?);
    }
    if !rt::truthy(&self::_opens_on_the_comparison(&[v_line.clone()])?) {
        return Ok(V::None);
    }
    v_match = rt::method(&rt::g(n::G_COMPARED), "search", &[v_line.clone()], &[])?;
    v_not_as = rt::method(&rt::g(n::G_NOT_AS), "search", &[v_line.clone()], &[])?;
    if rt::truthy(&v_match) {
        v_pool = if rt::contains(&rt::g(n::G_LOW), &rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 13 /* word */).clone()], &[])?)?)? { rt::g(n::G_WORSE) } else { rt::g(n::G_BETTER) };
    } else {
        if rt::truthy(&v_not_as) {
            v_pool = if rt::contains(&rt::g(n::G_NOT_SO_BAD), &rt::lower(&rt::method(&v_not_as, "group", &[rt::k(K + 13 /* word */).clone()], &[])?)?)? { rt::g(n::G_RELIEF) } else { rt::g(n::G_WORSE) };
        } else {
            if (rt::truthy(&rt::method(&rt::g(n::G_AS_EXPECTED), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_EXPECTED_BARE), "search", &[v_line.clone()], &[])?)) {
                v_pool = rt::g(n::G_NO_SURPRISES);
            } else {
                return Ok(V::None);
            }
        }
    }
    return Ok(crate::compose::pick(&[rt::b(B::list, &[v_pool.clone()], &[])?, { let o19 = v_memory.clone(); if rt::truthy(&o19) { o19 } else { V::dict(rt::Dict::default()) } }, v_line.clone()])?);
}
static SIG_the_answer_they_gave: rt::Sig = rt::Sig { name: "the_answer_they_gave", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_THEIRS, rt::b(B::frozenset, &[rt::split(rt::k(K + 14))?], &[])?);
    rt::gset(n::G_NOT_AN_EVENT, rt::b(B::frozenset, &[rt::k(K + 15).clone()], &[])?);
    rt::gset(n::G_HEAVY, rt::b(B::frozenset, &[rt::split(rt::k(K + 16))?], &[])?);
    rt::gset(n::G_HOW, rt::pattern(rt::k(K + 17), &V::Int(2))?);
    rt::gset(n::G_FELT, rt::pattern(rt::k(K + 18), &V::Int(2))?);
    rt::gset(n::G_THE_BOT, rt::pattern(rt::k(K + 19 /* (?<![a-z])(?:you|your|yours|yourself|u|ur)(?![a-z]) */), &V::Int(2))?);
    rt::gset(n::G_PAST, rt::k(K + 20).clone());
    rt::gset(n::G_STILL_PLURAL, rt::k(K + 21).clone());
    rt::gset(n::G_STILL_SINGLE, rt::k(K + 22).clone());
    rt::gset(n::G_CAREFUL, rt::k(K + 23).clone());
    rt::gset(n::G_MORE_THAN_ONE, rt::b(B::frozenset, &[rt::split(rt::k(K + 24))?], &[])?);
    rt::gset(n::G_SINGULAR_ENDS_IN_S, rt::b(B::frozenset, &[rt::split(rt::k(K + 25))?], &[])?);
    rt::gset(n::G_a_kind_of_theirs, rt::def(&SIG_a_kind_of_theirs, vec![], self::a_kind_of_theirs));
    rt::gset(n::G_more_than_one, rt::def(&SIG_more_than_one, vec![], self::more_than_one));
    rt::gset(n::G__head, rt::def(&SIG__head, vec![], self::_head));
    rt::gset(n::G_answer_for, rt::def(&SIG_answer_for, vec![V::Undef, V::None], self::answer_for));
    rt::gset(n::G_LEAD, rt::k(K + 26).clone());
    rt::gset(n::G_COMPARE, rt::k(K + 27).clone());
    rt::gset(n::G_SOFT, rt::k(K + 28).clone());
    rt::gset(n::G_COPULA, rt::k(K + 29).clone());
    rt::gset(n::G_MINE, rt::k(K + 30 /* (?:i|we) */).clone());
    rt::gset(n::G_HOPED, rt::k(K + 31).clone());
    rt::gset(n::G_THAN, rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 32 /* than\\s+(?: */), &rt::g_checked(n::G_MINE, "MINE")?)?, rt::k(K + 33 /* \\s+(?: */))?, &rt::g_checked(n::G_HOPED, "HOPED")?)?, rt::k(K + 34))?);
    rt::gset(n::G_COMPARED, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 35 /* ^ */), &rt::g_checked(n::G_LEAD, "LEAD")?)?, &rt::g_checked(n::G_COPULA, "COPULA")?)?, &rt::g_checked(n::G_SOFT, "SOFT")?)?, rt::k(K + 36 /* (?P<word> */))?, &rt::g_checked(n::G_COMPARE, "COMPARE")?)?, rt::k(K + 37 /* )\\s* */))?, &rt::g_checked(n::G_THAN, "THAN")?)?, &V::Int(2))?);
    rt::gset(n::G_NOT_AS, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 35 /* ^ */), &rt::g_checked(n::G_LEAD, "LEAD")?)?, &rt::g_checked(n::G_COPULA, "COPULA")?)?, rt::k(K + 38))?, &rt::g_checked(n::G_MINE, "MINE")?)?, rt::k(K + 33 /* \\s+(?: */))?, &rt::g_checked(n::G_HOPED, "HOPED")?)?, rt::k(K + 39 /* ) */))?, &V::Int(2))?);
    rt::gset(n::G_AS_EXPECTED, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 35 /* ^ */), &rt::g_checked(n::G_LEAD, "LEAD")?)?, rt::k(K + 40))?, &rt::g_checked(n::G_MINE, "MINE")?)?, rt::k(K + 41 /* \\s+expected\\b */))?, &V::Int(2))?);
    rt::gset(n::G_EXPECTED_BARE, rt::pattern(&rt::add(&rt::add(rt::k(K + 35 /* ^ */), &rt::g_checked(n::G_LEAD, "LEAD")?)?, rt::k(K + 42))?, &V::Int(2))?);
    rt::gset(n::G_WHICH_WAS_THE_AIM, rt::pattern(&rt::add(&rt::add(rt::k(K + 43), &rt::g_checked(n::G_MINE, "MINE")?)?, rt::k(K + 44 /* \\s+(?:wanted|needed|hoped\\s+for|(?:was|were)\\s+after)\\b */))?, &V::Int(2))?);
    rt::gset(n::G_NOTHING_WENT_WRONG, rt::pattern(rt::k(K + 45), &V::Int(2))?);
    rt::gset(n::G_STANDS_ALONE, rt::b(B::frozenset, &[rt::split(rt::k(K + 46))?], &[])?);
    rt::gset(n::G_COMPARE_WORD, rt::pattern(&rt::add(&rt::add(rt::k(K + 47 /* ^(?: */), &rt::g_checked(n::G_COMPARE, "COMPARE")?)?, rt::k(K + 48 /* )$ */))?, &V::Int(2))?);
    rt::gset(n::G_LEAD_STRIP, rt::pattern(&rt::add(rt::k(K + 35 /* ^ */), &rt::g_checked(n::G_LEAD, "LEAD")?)?, &V::Int(0))?);
    rt::gset(n::G_BETTER, rt::k(K + 49).clone());
    rt::gset(n::G_WORSE, rt::k(K + 50).clone());
    rt::gset(n::G_RELIEF, rt::k(K + 51).clone());
    rt::gset(n::G_NO_SURPRISES, rt::k(K + 52).clone());
    rt::gset(n::G_WANTED_IT, rt::k(K + 53).clone());
    rt::gset(n::G_LOW, rt::b(B::frozenset, &[rt::split(rt::k(K + 54 /* worse harder rougher busier heavier longer slower duller */))?], &[])?);
    rt::gset(n::G_NOT_SO_BAD, rt::b(B::frozenset, &[rt::split(rt::k(K + 55 /* bad hard busy expensive scary painful */))?], &[])?);
    rt::gset(n::G__opens_on_the_comparison, rt::def(&SIG__opens_on_the_comparison, vec![], self::_opens_on_the_comparison));
    rt::gset(n::G_the_answer_they_gave, rt::def(&SIG_the_answer_they_gave, vec![V::Undef, V::None], self::the_answer_they_gave));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
