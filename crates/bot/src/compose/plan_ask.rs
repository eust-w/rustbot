//! Generated from `bot/compose/plan_ask.py` by tools/py2rs.py.
//!
//! A plan asked for when the thread already holds one.
//!
//! The reader and its patterns live here rather than in `fallback.py` so that the file every lane
//! adds an ending to keeps one line of it, and the walk back over the thread is somewhere a reader
//! can find it.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 74;
const K: u32 = 6656;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 8248;
    pub const G_PLAN_ASK: u32 = 8249;
    pub const G_PLAN_PLACE: u32 = 8250;
    pub const G_PLAN_MEAL: u32 = 8251;
    pub const G_PLAN_BED: u32 = 8252;
    pub const G_PLAN_BOOKED: u32 = 8253;
    pub const G_PLAN_TOGETHER: u32 = 8254;
    pub const G_PLAN_DOORS: u32 = 8255;
    pub const G_PLAN_QUESTION: u32 = 8256;
    pub const G_PLAN_EMPTY: u32 = 8257;
    pub const G__a_statement: u32 = 8258;
    pub const G__the_plan_the_thread_holds: u32 = 8259;
    pub const G__quoted_back: u32 = 8260;
    pub const G_plan_ask_pool: u32 = 8261;
}


/// The line, if it says how the thing will be, with nothing of the plan machinery in it.
pub fn _a_statement(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1 = v_line.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    v_said = rt::method(&v_said, "strip", &[rt::k(K + 2 /*  .!, */).clone()], &[])?;
    if (!rt::truthy(&v_said) || rt::contains(&v_said, rt::k(K + 3 /* ? */))? || rt::truthy(&rt::method(&rt::g(n::G_PLAN_QUESTION), "match", &[v_said.clone()], &[])?)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_words = rt::split(&v_said)?;
    if (rt::lt(&V::int(rt::len(&v_words)?), &V::Int(2))? || rt::gt(&V::int(rt::len(&v_words)?), &V::Int(14))? || rt::le(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::g(n::G_PLAN_EMPTY))?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(v_said.clone());
}
static SIG__a_statement: rt::Sig = rt::Sig { name: "_a_statement", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The thing the plan is for, and up to three things the person has settled about it.
///
/// A plan asked for as a line on its own - "so whats the plan for the day then" - cannot be
/// answered out of a file: the plan is made of what this person has already said, four turns of
/// it, and every part of it is in the thread. What a friend does is put the order round it (the
/// hour that cannot move, the meal, the bed) and say back what has been settled, so the person
/// can see the plan is nearly all decided and only the times are left. So this reads the thread
/// rather than the line: the first thing said is what the plan is for, and the last three
/// statements are the constraints it has to fit.
///
/// It also has to be a day out: a gig, a venue, a train, a hotel. A move or a party is a plan
/// with a different order, and the day-out order said over one of those is a confident wrong
/// answer, so one of the day-out parts has to be named before this reads anything.
pub fn _the_plan_the_thread_holds(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_ask = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    let mut v_thread = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_meal = V::Undef;
    let mut v_bed = V::Undef;
    let mut v_booked = V::Undef;
    let mut v_settled = V::Undef;
    let mut v_one = V::Undef;
    let mut v_order = V::Undef;
    let mut v_book = V::Undef;
    v_turns = V::list({ let mut l2: Vec<V> = Vec::new();
    for x3 in rt::iter(&{ let o4 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o4) { o4 } else { V::list(vec![]) } })? {
    let v_t = x3;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l2.push(v_t.clone());
    }
l2 });
    v_ask = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o5 = v_ask.clone(); if rt::truthy(&o5) { o5 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    v_said = V::list({ let mut l6: Vec<V> = Vec::new();
    for x7 in rt::iter(&v_turns)? {
    let v_t = x7;
    if !!rt::eq(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o8 = rt::get(&v_t, rt::k(K + 5 /* user */))?; if rt::truthy(&o8) { o8 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?, &v_ask) { continue; }
    l6.push(self::_a_statement(&[rt::get(&v_t, rt::k(K + 5 /* user */))?])?);
    }
l6 });
    v_said = V::list({ let mut l9: Vec<V> = Vec::new();
    for x10 in rt::iter(&v_said)? {
    let v_one = x10;
    if !rt::truthy(&v_one) { continue; }
    l9.push(v_one.clone());
    }
l9 });
    if rt::lt(&V::int(rt::len(&v_turns)?), &V::Int(3))? {
        return Ok(V::tuple(vec![V::None, V::list(vec![])]));
    }
    if rt::lt(&V::int(rt::len(&v_said)?), &V::Int(2))? {
        return Ok(V::tuple(vec![V::None, V::list(vec![])]));
    }
    v_thread = rt::method(rt::k(K + 0 /*   */), "join", &[v_said.clone()], &[])?;
    v_parts = rt::b(B::sum, &[rt::generator({ let mut l11: Vec<V> = Vec::new();
    for x12 in rt::iter(&V::tuple(vec![rt::g(n::G_PLAN_PLACE), rt::g(n::G_PLAN_MEAL), rt::g(n::G_PLAN_BED), rt::g(n::G_PLAN_TOGETHER)]))? {
    let v_one = x12;
    l11.push(V::Bool(rt::truthy(&rt::method(&v_one, "search", &[v_thread.clone()], &[])?)));
    }
l11 })], &[])?;
    if (rt::lt(&v_parts, &V::Int(2))? || !(rt::truthy(&rt::method(&rt::g(n::G_PLAN_PLACE), "search", &[v_thread.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_PLAN_BED), "search", &[v_thread.clone()], &[])?))) {
        return Ok(V::tuple(vec![V::None, V::list(vec![])]));
    }
    v_thing = rt::index(&v_said, &V::Int(0))?;
    let p13_0 = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_PLAN_MEAL), "search", &[v_thread.clone()], &[])?));
    let p13_1 = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_PLAN_BED), "search", &[v_thread.clone()], &[])?));
    v_meal = p13_0;
    v_bed = p13_1;
    v_booked = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_PLAN_BOOKED), "search", &[v_thread.clone()], &[])?));
    v_settled = V::list(vec![]);
    'l15: for x14 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?], &[])?)? {
        v_one = x14;
        if rt::contains(&v_settled, &v_one)? {
            continue 'l15;
        }
        let _ = rt::method(&v_settled, "append", &[v_one.clone()], &[])?;
        if rt::eq(&V::int(rt::len(&v_settled)?), &V::Int(2)) {
            break 'l15;
        }
    }
    let _ = rt::method(&v_settled, "reverse", &[], &[])?;
    v_order = rt::k(K + 6 /* the hour that cannot move */).clone();
    if rt::truthy(&v_meal) {
        let z16 = rt::k(K + 7 /* , then the meal */).clone();
        rt::iadd(&mut v_order, &z16)?;
    }
    if rt::truthy(&v_bed) {
        let z17 = rt::k(K + 8 /* , then the bed */).clone();
        rt::iadd(&mut v_order, &z17)?;
    }
    v_book = if (rt::truthy(&v_meal) && rt::truthy(&v_bed)) { rt::k(K + 9 /* the table and the room */).clone() } else { if rt::truthy(&v_meal) { rt::k(K + 10 /* the table */).clone() } else { if rt::truthy(&v_bed) { rt::k(K + 11 /* the room */).clone() } else { rt::k(K + 12 /* the two bookings */).clone() } } };
    return Ok(V::tuple(vec![v_thing.clone(), v_settled.clone(), v_order.clone(), v_book.clone(), v_booked.clone()]));
}
static SIG__the_plan_the_thread_holds: rt::Sig = rt::Sig { name: "_the_plan_the_thread_holds", params: &["memory", "ask"], positional: 2, vararg: false, kwarg: false };

/// The lines said back in the person's own words, joined the way a person says a list.
pub fn _quoted_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_settled = a[0].clone();
    let mut v_quoted = V::Undef;
    v_quoted = V::list({ let mut l18: Vec<V> = Vec::new();
    for x19 in rt::iter(&v_settled)? {
    let v_one = x19;
    l18.push(rt::rem(rt::k(K + 13 /* \"%s\" */), &v_one)?);
    }
l18 });
    if rt::eq(&V::int(rt::len(&v_quoted)?), &V::Int(1)) {
        return Ok(rt::index(&v_quoted, &V::Int(0))?);
    }
    if rt::eq(&V::int(rt::len(&v_quoted)?), &V::Int(2)) {
        return Ok(rt::rem(rt::k(K + 14 /* %s and %s */), &V::tuple(vec![rt::index(&v_quoted, &V::Int(0))?, rt::index(&v_quoted, &V::Int(1))?]))?);
    }
    return Ok(rt::rem(rt::k(K + 14 /* %s and %s */), &V::tuple(vec![rt::method(rt::k(K + 15 /* ,  */), "join", &[rt::slice(&v_quoted, &V::None, &V::Int(-1), &V::None)?], &[])?, rt::index(&v_quoted, &V::Int(-1))?]))?);
}
static SIG__quoted_back: rt::Sig = rt::Sig { name: "_quoted_back", params: &["settled"], positional: 1, vararg: false, kwarg: false };

/// The pool for "what's the plan" when the thread already holds one, else None.
///
/// Every part of a day out is in the thread - three of them, eating first, staying over, cheap
/// and cheerful - and the line that asks for the plan of it was answered "That's beyond what I
/// know well, sorry. Searching for it will turn up better sources": the one thing nobody can
/// look up is their own day. The order is not knowledge, it is how a day works, and the
/// constraints are the person's own words, so the bot can lay both out and hand back the single
/// thing it cannot know: the hour the doors open.
pub fn plan_ask_pool(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v__plan = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_settled = V::Undef;
    let mut v_order = V::Undef;
    let mut v_book = V::Undef;
    let mut v_booked = V::Undef;
    let mut v_named = V::Undef;
    let mut v_said_back = V::Undef;
    let mut v_left = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_close = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o20 = v_clean.clone(); if rt::truthy(&o20) { o20 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&rt::method(&rt::g(n::G_PLAN_ASK), "search", &[v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    v__plan = self::_the_plan_the_thread_holds(&[if rt::isa(&v_memory, &[B::dict]) { v_memory.clone() } else { V::dict(rt::Dict::default()) }, v_said.clone()])?;
    if !rt::truthy(&rt::index(&v__plan, &V::Int(1))?) {
        return Ok(V::None);
    }
    let w22 = v__plan.clone();
    let u22 = rt::unpack(&w22, 5)?;
    v_thing = u22[0].clone();
    v_settled = u22[1].clone();
    v_order = u22[2].clone();
    v_book = u22[3].clone();
    v_booked = u22[4].clone();
    v_named = self::_quoted_back(&[rt::add(&V::list(vec![v_thing.clone()]), &rt::b(B::list, &[v_settled.clone()], &[])?)?])?;
    v_said_back = v_named.clone();
    v_left = if rt::truthy(&rt::method(&rt::g(n::G_PLAN_DOORS), "search", &[rt::add(&rt::add(&rt::method(rt::k(K + 0 /*   */), "join", &[v_settled.clone()], &[])?, rt::k(K + 0 /*   */))?, &v_thing)?], &[])?) { rt::k(K + 16 /* the doors time - the venue's own page has that */).clone() } else { rt::k(K + 17 /* the hour you have to be there - the booking page has that */).clone() };
    if rt::truthy(&v_booked) {
        v_tail = rt::k(K + 18).clone();
        v_close = rt::k(K + 19 /* Fix the hours round it and the day runs itself. */).clone();
    } else {
        v_tail = rt::rem(rt::k(K + 20 /* Book %s tonight: the rest is only times. */), &v_book)?;
        v_close = rt::rem(rt::k(K + 21 /* Get %s settled and the day runs itself. */), &v_book)?;
    }
    return Ok(V::tuple(vec![rt::rem(rt::k(K + 22 /* You have told me %s, so the order is %s. %s */), &V::tuple(vec![v_said_back.clone(), v_order.clone(), v_tail.clone()]))?, rt::rem(rt::k(K + 23), &V::tuple(vec![v_said_back.clone(), v_order.clone(), v_left.clone()]))?, rt::rem(rt::k(K + 24), &V::tuple(vec![v_said_back.clone(), v_order.clone(), v_close.clone()]))?]));
}
static SIG_plan_ask_pool: rt::Sig = rt::Sig { name: "plan_ask_pool", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_PLAN_ASK, rt::pattern(rt::k(K + 25), &V::Int(0))?);
    rt::gset(n::G_PLAN_PLACE, rt::pattern(rt::k(K + 26), &V::Int(0))?);
    rt::gset(n::G_PLAN_MEAL, rt::pattern(rt::k(K + 27), &V::Int(0))?);
    rt::gset(n::G_PLAN_BED, rt::pattern(rt::k(K + 28), &V::Int(0))?);
    rt::gset(n::G_PLAN_BOOKED, rt::pattern(rt::k(K + 29), &V::Int(0))?);
    rt::gset(n::G_PLAN_TOGETHER, rt::pattern(rt::k(K + 30), &V::Int(0))?);
    rt::gset(n::G_PLAN_DOORS, rt::pattern(rt::k(K + 31), &V::Int(0))?);
    rt::gset(n::G_PLAN_QUESTION, rt::pattern(rt::k(K + 32), &V::Int(0))?);
    rt::gset(n::G_PLAN_EMPTY, rt::b(B::frozenset, &[rt::split(rt::k(K + 33))?], &[])?);
    rt::gset(n::G__a_statement, rt::def(&SIG__a_statement, vec![], self::_a_statement));
    rt::gset(n::G__the_plan_the_thread_holds, rt::def(&SIG__the_plan_the_thread_holds, vec![V::Undef, rt::k(K + 1 /*  */).clone()], self::_the_plan_the_thread_holds));
    rt::gset(n::G__quoted_back, rt::def(&SIG__quoted_back, vec![], self::_quoted_back));
    rt::gset(n::G_plan_ask_pool, rt::def(&SIG_plan_ask_pool, vec![V::Undef, V::None], self::plan_ask_pool));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
