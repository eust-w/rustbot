//! Generated from `bot/compose/find_a_place.py` by tools/py2rs.py.
//!
//! Where to get a thing, or somebody to do a job, when the bot has no map and no branch list.
//!
//! People ask this constantly - "where do i get seed from", "is there a launderette near me", "where
//! can i get my bike fixed", "is there a pharmacy open near me on sunday" - and every one of them
//! reached either the search hedge ("A quick search online will get you a solid answer") or, worse,
//! the composer's flat nod:
//!
//!     where do i get seed from                    -> I'm not sure about that one... A quick search
//!     is there a launderette near me              -> I don't know enough to answer that honestly
//!     any decent chippy near me                   -> Thanks for telling me - I'm here if you want
//!                                                    to dig into any of that
//!     where do i get the part                     (after "its a mixer tap") -> I don't know enough
//!
//! A search is not wrong here, but it is thin: it does not say *what* the bot cannot see, and it does
//! not name the one move that does work. What is true on this side is small and worth saying: there
//! is no map, no list of what is near them, no live opening times and no recommendations - and the
//! move that works is a map app with their own town in it, or two neighbours, and a phone call before
//! they go out of their way.
//!
//! So this reader says the true part, names the move, and keeps it short. It is a fallback and it is
//! written to be one: it only replaces a hedge or the composer's nod (`NEUTRAL`, `A_SMALL_DAY`), and
//! any entry, any card, or the composer's own line keeps the turn.
//!
//! Three kinds, because the answer is different for each:
//!
//!     a thing to buy        - "where do i get seed from", "is there a launderette near me"
//!                             a map app with the thing and their town; the branch page for stock
//!     a person for a job    - "where can i get my bike fixed", "where do i find someone to service
//!                             it" - neighbours and a local group, then a trade body's register
//!                             (Gas Safe for gas) and the price in writing
//!     one with hours        - "is there a pharmacy open near me on sunday" - a map app's "open now",
//!                             and the NHS pharmacy finder for a pharmacy
//!
//! What it never does is invent a shop, a name, a price or a time. It reads the thing out of the
//! person's own line ("a christmas tree", "seed", "dry cleaning") so the reply names what they asked
//! about instead of "it".

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 29;
const K: u32 = 3482;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 5398;
    pub const G_fallback_data: u32 = 5399;
    pub const G_finding_out: u32 = 5400;
    pub const G_pick: u32 = 5401;
    pub const G_WHERE_TO_GET: u32 = 5402;
    pub const G_THERE_IS: u32 = 5403;
    pub const G_NEARBY: u32 = 5404;
    pub const G_A_RECOMMEND: u32 = 5405;
    pub const G_A_ASKING_MY_OPINION: u32 = 5406;
    pub const G_A_NAME_FOR_SOMEBODY: u32 = 5407;
    pub const G_HOURS: u32 = 5408;
    pub const G_SOMEBODY: u32 = 5409;
    pub const G_A_TRADE: u32 = 5410;
    pub const G_A_JOB_ON_A_THING: u32 = 5411;
    pub const G_A_LEAD: u32 = 5412;
    pub const G_A_TAIL: u32 = 5413;
    pub const G_NO_THING: u32 = 5414;
    pub const G_NOT_A_PLACE: u32 = 5415;
    pub const G_BARE_ANY: u32 = 5416;
    pub const G_ANY_ABSTRACT: u32 = 5417;
    pub const G_CASH_MACHINE: u32 = 5418;
    pub const G_ALREADY_A_PLAN: u32 = 5419;
    pub const G_A_NOD: u32 = 5420;
    pub const G_ALREADY_A_ROUTE: u32 = 5421;
    pub const G_A_HAD_IT: u32 = 5422;
    pub const G_A_THING_TO_HELP_WITH: u32 = 5423;
    pub const G_ROUTE_POOLS: u32 = 5424;
    pub const G__ROUTE_HEADS: u32 = 5425;
    pub const G_already_a_route: u32 = 5426;
    pub const G__clean: u32 = 5427;
    pub const G__a_thing: u32 = 5428;
    pub const G__the_thing: u32 = 5429;
    pub const G_NO_MAP: u32 = 5430;
    pub const G_NO_MAP_UNNAMED: u32 = 5431;
    pub const G_A_HAND: u32 = 5432;
    pub const G_THE_HOURS: u32 = 5433;
    pub const G__a_person_for_the_job: u32 = 5434;
    pub const G_answer_for: u32 = 5435;
}


/// True when a reply already names the finder, the register or the body that keeps it.
///
/// That covers `finding_out`'s own routes as well as the finder lines other readers add, because
/// the point of this reader is to answer where nothing does, not to reword a route already given.
pub fn already_a_route(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::str(&{ let o1 = v_reply.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } });
    if rt::truthy(&rt::method(&rt::g(n::G_ALREADY_A_ROUTE), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r2 = false;
    'g2: for x3 in rt::iter(&rt::g(n::G__ROUTE_HEADS))? {
    let v_head = x3;
    if (rt::truthy(&v_head) && rt::truthy(&rt::method(&v_said, "startswith", &[v_head.clone()], &[])?)) { r2 = true; break 'g2; }
    }
r2 }));
}
static SIG_already_a_route: rt::Sig = rt::Sig { name: "already_a_route", params: &["reply"], positional: 1, vararg: false, kwarg: false };

pub fn _clean(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::method(&rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o4 = v_text.clone(); if rt::truthy(&o4) { o4 } else { rt::k(K + 0 /*  */).clone() } }))?, "replace", &[rt::k(K + 2 /* ’ */).clone(), rt::k(K + 3 /* ' */).clone()], &[])?)?], &[])?, "strip", &[rt::k(K + 4 /*  ?.!, */).clone()], &[])?);
}
static SIG__clean: rt::Sig = rt::Sig { name: "_clean", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The thing trimmed of the ask and the place around it, or None when it names nothing.
pub fn _a_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_trimmed = V::Undef;
    v_thing = rt::strip(&rt::str(&{ let o5 = v_thing.clone(); if rt::truthy(&o5) { o5 } else { rt::k(K + 0 /*  */).clone() } }))?;
    'l6: loop {
        v_trimmed = rt::strip(&rt::method(&rt::g(n::G_A_TAIL), "sub", &[rt::k(K + 0 /*  */).clone(), v_thing.clone()], &[])?)?;
        if rt::eq(&v_trimmed, &v_thing) {
            break 'l6;
        }
        v_thing = v_trimmed.clone();
    }
    if (!rt::truthy(&v_thing) || rt::contains(&rt::g(n::G_NO_THING), &v_thing)? || rt::gt(&V::int(rt::len(&rt::split(&v_thing)?)?), &V::Int(4))?) {
        return Ok(V::None);
    }
    return Ok(v_thing.clone());
}
static SIG__a_thing: rt::Sig = rt::Sig { name: "_a_thing", params: &["thing"], positional: 1, vararg: false, kwarg: false };

/// The thing the line asks for, in the person's own words, or None when it names none.
///
/// Three read-backs, because people ask three ways: "where do i get a christmas tree", "is there
/// a launderette near me", "anywhere round here that does dry cleaning". The thing is taken as
/// they said it so the reply can hand them a search they can type.
pub fn _the_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_thing = V::Undef;
    v_found = rt::b(B::re_search, &[rt::k(K + 5).clone(), v_clean.clone()], &[])?;
    if rt::truthy(&v_found) {
        return Ok(self::_a_thing(&[rt::method(&v_found, "group", &[V::Int(1)], &[])?])?);
    }
    v_found = rt::b(B::re_search, &[rt::k(K + 6).clone(), v_clean.clone()], &[])?;
    if rt::truthy(&v_found) {
        return Ok(self::_a_thing(&[rt::method(&rt::g(n::G_A_LEAD), "sub", &[rt::k(K + 0 /*  */).clone(), rt::strip(&rt::method(&v_found, "group", &[V::Int(1)], &[])?)?], &[])?])?);
    }
    v_found = rt::b(B::re_match, &[rt::k(K + 7).clone(), v_clean.clone()], &[])?;
    if rt::truthy(&v_found) {
        return Ok(self::_a_thing(&[rt::method(&rt::g(n::G_A_LEAD), "sub", &[rt::k(K + 0 /*  */).clone(), rt::strip(&rt::method(&v_found, "group", &[V::Int(1)], &[])?)?], &[])?])?);
    }
    v_found = rt::b(B::re_search, &[rt::k(K + 8).clone(), v_clean.clone()], &[])?;
    if rt::truthy(&v_found) {
        v_thing = self::_a_thing(&[rt::method(&rt::g(n::G_A_LEAD), "sub", &[rt::k(K + 0 /*  */).clone(), rt::strip(&rt::method(&v_found, "group", &[V::Int(1)], &[])?)?], &[])?])?;
        if (rt::truthy(&v_thing) && !rt::contains(rt::k(K + 9), &v_thing)?) {
            return Ok(v_thing.clone());
        }
    }
    v_found = rt::b(B::re_search, &[rt::k(K + 10).clone(), v_clean.clone()], &[])?;
    if rt::truthy(&v_found) {
        return Ok(self::_a_thing(&[rt::method(&rt::g(n::G_A_LEAD), "sub", &[rt::k(K + 0 /*  */).clone(), rt::strip(&rt::method(&v_found, "group", &[V::Int(1)], &[])?)?], &[])?])?);
    }
    return Ok(V::None);
}
static SIG__the_thing: rt::Sig = rt::Sig { name: "_the_thing", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the person is asking for somebody to do the work rather than a shop.
pub fn _a_person_for_the_job(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    if (rt::truthy(&rt::method(&rt::g(n::G_SOMEBODY), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_TRADE), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_A_JOB_ON_A_THING), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 11 /* \\b(?:my|our|the)\\b */).clone(), v_clean.clone()], &[])?))));
}
static SIG__a_person_for_the_job: rt::Sig = rt::Sig { name: "_a_person_for_the_job", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// A reply for a where-to-get-it ask, or None.
///
/// Only a place ask reaches here: a shape ("where can i get", "is there a ... near me") and,
/// for the yes/no shapes, a near-word. Everything the bot does know - a card, a name, the
/// composer's own line - keeps its turn before this is asked.
pub fn answer_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_words = V::Undef;
    let mut v_bare_any = V::Undef;
    let mut v_for_the_place_test = V::Undef;
    let mut v_asking_where = V::Undef;
    let mut v_asking_if_there_is = V::Undef;
    let mut v_asking_for_a_name = V::Undef;
    let mut v_who_does = V::Undef;
    let mut v_thing = V::Undef;
    v_clean = self::_clean(&[v_text.clone()])?;
    if !rt::truthy(&v_clean) {
        return Ok(V::None);
    }
    v_words = rt::split(&v_clean)?;
    if (rt::lt(&V::int(rt::len(&v_words)?), &V::Int(3))? || rt::gt(&V::int(rt::len(&v_words)?), &V::Int(16))?) {
        return Ok(V::None);
    }
    v_bare_any = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_BARE_ANY), "match", &[v_clean.clone()], &[])?));
    v_for_the_place_test = rt::method(&rt::g(n::G_CASH_MACHINE), "sub", &[rt::k(K + 12 /* cash_machine */).clone(), v_clean.clone()], &[])?;
    if (rt::truthy(&v_bare_any) && !rt::truthy(&rt::method(&rt::g(n::G_THERE_IS), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_ANY_ABSTRACT), "search", &[v_for_the_place_test.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_NOT_A_PLACE), "search", &[v_for_the_place_test.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ALREADY_A_PLAN), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_asking_where = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_WHERE_TO_GET), "search", &[v_clean.clone()], &[])?));
    v_asking_if_there_is = V::Bool(((rt::truthy(&rt::method(&rt::g(n::G_THERE_IS), "search", &[v_clean.clone()], &[])?) || rt::truthy(&v_bare_any)) && rt::truthy(&rt::method(&rt::g(n::G_NEARBY), "search", &[v_clean.clone()], &[])?)));
    if (rt::truthy(&v_bare_any) && !rt::truthy(&v_asking_if_there_is)) {
        v_asking_if_there_is = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_HOURS), "search", &[v_clean.clone()], &[])?));
    }
    v_asking_for_a_name = { let o12 = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_RECOMMEND), "search", &[v_clean.clone()], &[])?)); if !rt::truthy(&o12) { o12 } else { { let o11 = V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_A_ASKING_MY_OPINION), "search", &[v_clean.clone()], &[])?)); if !rt::truthy(&o11) { o11 } else { { let o10 = V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_A_HAD_IT), "search", &[v_clean.clone()], &[])?)); if !rt::truthy(&o10) { o10 } else { { let o9 = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_NAME_FOR_SOMEBODY), "search", &[v_clean.clone()], &[])?)); if rt::truthy(&o9) { o9 } else { { let o8 = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_TRADE), "search", &[v_clean.clone()], &[])?)); if rt::truthy(&o8) { o8 } else { { let o7 = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_THING_TO_HELP_WITH), "search", &[v_clean.clone()], &[])?)); if rt::truthy(&o7) { o7 } else { V::Bool((rt::truthy(&rt::method(&rt::g(n::G_SOMEBODY), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_A_JOB_ON_A_THING), "search", &[v_clean.clone()], &[])?))) } } } } } } } } } } } };
    if (!rt::truthy(&v_asking_where) && !rt::truthy(&v_asking_if_there_is) && !rt::truthy(&v_asking_for_a_name)) {
        return Ok(V::None);
    }
    if rt::truthy(&v_asking_for_a_name) {
        return Ok(crate::compose::pick(&[rt::b(B::list, &[rt::g(n::G_A_HAND)], &[])?, v_memory.clone(), v_clean.clone()])?);
    }
    v_who_does = { let o13 = rt::b(B::re_search, &[rt::k(K + 13 /* \\bwho (?:does|sells|fixes|repairs|makes)\\b */).clone(), v_clean.clone()], &[])?; if !rt::truthy(&o13) { o13 } else { rt::method(&rt::g(n::G_NEARBY), "search", &[v_clean.clone()], &[])? } };
    if (rt::truthy(&v_asking_where) && !rt::truthy(&v_who_does) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 14 /* \\b(?:get|buy|find|hire|pick up|source)\\b */).clone(), v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_NEARBY), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_HOURS), "search", &[v_clean.clone()], &[])?) {
        return Ok(crate::compose::pick(&[rt::b(B::list, &[rt::g(n::G_THE_HOURS)], &[])?, v_memory.clone(), v_clean.clone()])?);
    }
    if rt::truthy(&self::_a_person_for_the_job(&[v_clean.clone()])?) {
        return Ok(crate::compose::pick(&[rt::b(B::list, &[rt::g(n::G_A_HAND)], &[])?, v_memory.clone(), v_clean.clone()])?);
    }
    v_thing = self::_the_thing(&[v_clean.clone()])?;
    if rt::truthy(&v_thing) {
        return Ok(rt::method(&crate::compose::pick(&[rt::b(B::list, &[rt::g(n::G_NO_MAP)], &[])?, v_memory.clone(), v_clean.clone()])?, "format", &[], &[("thing", v_thing.clone())])?);
    }
    return Ok(crate::compose::pick(&[rt::b(B::list, &[rt::g(n::G_NO_MAP_UNNAMED)], &[])?, v_memory.clone(), v_clean.clone()])?);
}
static SIG_answer_for: rt::Sig = rt::Sig { name: "answer_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_fallback_data, rt::import_from(crate::compose::ID, "fallback_data")?);
    rt::gset(n::G_finding_out, rt::import_from(crate::compose::ID, "finding_out")?);
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_WHERE_TO_GET, rt::pattern(rt::k(K + 15), &V::Int(0))?);
    rt::gset(n::G_THERE_IS, rt::pattern(rt::k(K + 16), &V::Int(0))?);
    rt::gset(n::G_NEARBY, rt::pattern(rt::k(K + 17), &V::Int(0))?);
    rt::gset(n::G_A_RECOMMEND, rt::pattern(rt::k(K + 18), &V::Int(0))?);
    rt::gset(n::G_A_ASKING_MY_OPINION, rt::pattern(rt::k(K + 19), &V::Int(0))?);
    rt::gset(n::G_A_NAME_FOR_SOMEBODY, rt::pattern(rt::k(K + 20), &V::Int(0))?);
    rt::gset(n::G_HOURS, rt::pattern(rt::k(K + 21), &V::Int(0))?);
    rt::gset(n::G_SOMEBODY, rt::pattern(rt::k(K + 22), &V::Int(0))?);
    rt::gset(n::G_A_TRADE, rt::pattern(rt::k(K + 23), &V::Int(0))?);
    rt::gset(n::G_A_JOB_ON_A_THING, rt::pattern(rt::k(K + 24), &V::Int(0))?);
    rt::gset(n::G_A_LEAD, rt::pattern(rt::k(K + 25 /* ^(?:a|an|the|some|any|my|our|his|her|their)\\s+ */), &V::Int(0))?);
    rt::gset(n::G_A_TAIL, rt::pattern(rt::k(K + 26), &V::Int(0))?);
    rt::gset(n::G_NO_THING, rt::b(B::frozenset, &[rt::k(K + 27).clone()], &[])?);
    rt::gset(n::G_NOT_A_PLACE, rt::pattern(rt::k(K + 28), &V::Int(0))?);
    rt::gset(n::G_BARE_ANY, rt::pattern(rt::k(K + 29 /* ^(?:any|anywhere|somewhere)\\b */), &V::Int(0))?);
    rt::gset(n::G_ANY_ABSTRACT, rt::pattern(rt::k(K + 30), &V::Int(0))?);
    rt::gset(n::G_CASH_MACHINE, rt::pattern(rt::k(K + 31), &V::Int(0))?);
    rt::gset(n::G_ALREADY_A_PLAN, rt::pattern(rt::k(K + 32), &V::Int(0))?);
    rt::gset(n::G_A_NOD, rt::b(B::frozenset, &[rt::add(&rt::g_checked(crate::compose::fallback_data::n::G_NEUTRAL, "NEUTRAL")?, &rt::g_checked(crate::compose::fallback_data::n::G_A_SMALL_DAY, "A_SMALL_DAY")?)?], &[])?);
    rt::gset(n::G_ALREADY_A_ROUTE, rt::pattern(rt::k(K + 33), &V::Int(2))?);
    rt::gset(n::G_A_HAD_IT, rt::pattern(rt::k(K + 34), &V::Int(0))?);
    rt::gset(n::G_A_THING_TO_HELP_WITH, rt::pattern(rt::k(K + 35), &V::Int(0))?);
    rt::gset(n::G_ROUTE_POOLS, V::tuple({ let mut l14: Vec<V> = Vec::new();
    for x15 in rt::iter(rt::k(K + 36))? {
    let v_name = x15;
    if !rt::truthy(&rt::b(B::hasattr, &[V::Module(crate::compose::finding_out::ID), v_name.clone()], &[])?) { continue; }
    l14.push(rt::b(B::getattr_, &[V::Module(crate::compose::finding_out::ID), v_name.clone()], &[])?);
    }
l14 }));
    rt::gset(n::G__ROUTE_HEADS, rt::freeze({ let mut t16 = rt::Set::default();
    for x17 in rt::iter(&rt::g_checked(n::G_ROUTE_POOLS, "ROUTE_POOLS")?)? {
    let v_pool = x17;
    for x18 in rt::iter(&v_pool)? {
    let v_line = x18;
    let y16 = rt::slice(&rt::strip(&rt::index(&rt::method(&v_line, "split", &[rt::k(K + 37 /* { */).clone()], &[])?, &V::Int(0))?)?, &V::None, &V::Int(34), &V::None)?;
    rt::set_put(&mut t16, y16)?;
    }
    }
t16 }));
    rt::gset(n::G_already_a_route, rt::def(&SIG_already_a_route, vec![], self::already_a_route));
    rt::gset(n::G__clean, rt::def(&SIG__clean, vec![], self::_clean));
    rt::gset(n::G__a_thing, rt::def(&SIG__a_thing, vec![], self::_a_thing));
    rt::gset(n::G__the_thing, rt::def(&SIG__the_thing, vec![], self::_the_thing));
    rt::gset(n::G_NO_MAP, rt::k(K + 38).clone());
    rt::gset(n::G_NO_MAP_UNNAMED, rt::k(K + 39).clone());
    rt::gset(n::G_A_HAND, rt::k(K + 40).clone());
    rt::gset(n::G_THE_HOURS, rt::k(K + 41).clone());
    rt::gset(n::G__a_person_for_the_job, rt::def(&SIG__a_person_for_the_job, vec![], self::_a_person_for_the_job));
    rt::gset(n::G_answer_for, rt::def(&SIG_answer_for, vec![], self::answer_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
