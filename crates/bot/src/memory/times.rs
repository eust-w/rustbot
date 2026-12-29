//! Generated from `bot/memory/times.py` by tools/py2rs.py.
//!
//! The hours a person's own day runs on: the times they give, and the ask that wants them back.
//!
//! "i get up at six thirty" is filed against the doing, newest winning, and "what time do i get up"
//! three turns later is answered from it. The reader moved here out of `bot/modules/memory_store.py`
//! because that file is at the Hub's 1 MB limit and every reader that leaves it buys back room; the
//! behaviour is the same, so the move is a pure one and every reply it makes is byte-identical.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 389;
const K: u32 = 64309;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 30792;
    pub const G_last_user: u32 = 30793;
    pub const G_CLOCK_SAID: u32 = 30794;
    pub const G_ROUTINE_SAY_BACK: u32 = 30795;
    pub const G_ROUTINE_SUBJECT: u32 = 30796;
    pub const G_ROUTINE_CLAIM: u32 = 30797;
    pub const G_ROUTINE_SHIFT: u32 = 30798;
    pub const G_ROUTINE_WORK_START: u32 = 30799;
    pub const G_ROUTINE_WORK_END: u32 = 30800;
    pub const G__a_routine: u32 = 30801;
    pub const G__the_times: u32 = 30802;
    pub const G__keep_a_time: u32 = 30803;
    pub const G_ROUTINE_MORE: u32 = 30804;
    pub const G_TIME_FIX: u32 = 30805;
    pub const G_keep: u32 = 30806;
    pub const G_ROUTINE_ASK: u32 = 30807;
    pub const G_ROUTINE_ASK_FILLER: u32 = 30808;
    pub const G_answer: u32 = 30809;
    pub const G_is_a_time_ask: u32 = 30810;
}


/// Which part of the day a phrase is about, or "" when it is about none of them.
///
/// The words are a person's own ("i usually get up", "wake up", "i'm up"), so the reading is by
/// the thing named - bed, home, work - and not by the verb. A phrase that names none of them
/// ("i met my friend") is not a routine, and no time is filed from it. `ask` also reads the bare
/// verb a question can carry, where a statement would be too vague to keep: "what time do i
/// finish" is about work, while "i finish at five" could be anything.
pub fn _a_routine(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_ask = a[1].clone();
    let mut v_low = V::Undef;
    let mut v_work = V::Undef;
    v_low = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::b(B::re_sub, &[rt::k(K + 1 /* [^a-z' ] */).clone(), rt::k(K + 0 /*   */).clone(), rt::lower(&v_phrase)?], &[])?)?], &[])?;
    if !rt::truthy(&v_low) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 3 /* \\bbed\\b|\\bsleep\\b|\\bturn in\\b */).clone(), v_low.clone()], &[])?) {
        return Ok(rt::k(K + 4 /* go to bed */).clone());
    }
    v_work = V::Bool((rt::contains(&v_low, rt::k(K + 6 /* work */))? || rt::contains(&v_low, rt::k(K + 7 /* shift */))? || rt::contains(&v_low, rt::k(K + 5 /* job */))?));
    if (rt::truthy(&v_work) && rt::truthy(&rt::method(&rt::g(n::G_ROUTINE_WORK_END), "search", &[v_low.clone()], &[])?)) {
        return Ok(rt::k(K + 8 /* finish work */).clone());
    }
    if (rt::truthy(&v_work) && rt::truthy(&rt::method(&rt::g(n::G_ROUTINE_WORK_START), "search", &[v_low.clone()], &[])?)) {
        return Ok(rt::k(K + 9 /* start work */).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 10 /* \\bhome\\b */).clone(), v_low.clone()], &[])?) {
        return Ok(rt::k(K + 11 /* get home */).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 12 /* \\bup\\b */).clone(), v_low.clone()], &[])?) {
        return Ok(rt::k(K + 13 /* get up */).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 14 /* \\b(?:leave|leaves|leaving|set off|head off|go out)\\b */).clone(), v_low.clone()], &[])?) {
        return Ok(rt::k(K + 15 /* leave */).clone());
    }
    if rt::truthy(&v_ask) {
        if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 16 /* \\b(?:start|starts|begin|begins)\\b */).clone(), v_low.clone()], &[])?) {
            return Ok(rt::k(K + 9 /* start work */).clone());
        }
        if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 17 /* \\b(?:finish|finishes|end|ends|clock out)\\b */).clone(), v_low.clone()], &[])?) {
            return Ok(rt::k(K + 8 /* finish work */).clone());
        }
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG__a_routine: rt::Sig = rt::Sig { name: "_a_routine", params: &["phrase", "ask"], positional: 2, vararg: false, kwarg: false };

pub fn _the_times(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_held = V::Undef;
    v_held = rt::get(&v_memory, rt::k(K + 18 /* times */))?;
    if !rt::isa(&v_held, &[B::list]) {
        v_held = V::list(vec![]);
    }
    return Ok(v_held.clone());
}
static SIG__the_times: rt::Sig = rt::Sig { name: "_the_times", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// File one routine time, newest winning, under the one key the ask is answered from.
pub fn _keep_a_time(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_what = a[1].clone();
    let mut v_at = a[2].clone();
    let mut v_said = a[3].clone();
    let mut v_held = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_item = V::Undef;
    v_at = rt::method(&rt::str(&{ let o1 = v_at.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 2 /*  */).clone() } }), "strip", &[rt::k(K + 19 /*  .,!;:- */).clone()], &[])?;
    if (!rt::truthy(&v_what) || !rt::truthy(&v_at)) {
        return Ok(V::None);
    }
    v_held = self::_the_times(&[v_memory.clone()])?;
    v_turn = V::int(rt::len(&{ let o2 = rt::get(&v_memory, rt::k(K + 20 /* turns */))?; if rt::truthy(&o2) { o2 } else { V::list(vec![]) } })?);
    let mut else4 = true;
    'l4: for x3 in rt::iter(&v_held)? {
        v_item = x3;
        if (rt::isa(&v_item, &[B::dict]) && rt::eq(&rt::get(&v_item, rt::k(K + 21 /* what */))?, &v_what)) {
            let w5 = v_at.clone();
            rt::set_index(&v_item, rt::k(K + 22 /* at */), w5)?;
            let w6 = v_said.clone();
            rt::set_index(&v_item, rt::k(K + 23 /* said */), w6)?;
            let w7 = v_turn.clone();
            rt::set_index(&v_item, rt::k(K + 24 /* turn */), w7)?;
            else4 = false;
            break 'l4;
        }
    }
    if else4 {
        let _ = rt::method(&v_held, "append", &[{ let mut d8 = rt::Dict::default();
rt::dict_put(&mut d8, rt::k(K + 21 /* what */).clone(), v_what.clone())?;
rt::dict_put(&mut d8, rt::k(K + 22 /* at */).clone(), v_at.clone())?;
rt::dict_put(&mut d8, rt::k(K + 23 /* said */).clone(), v_said.clone())?;
rt::dict_put(&mut d8, rt::k(K + 24 /* turn */).clone(), v_turn.clone())?;
V::dict(d8) }], &[])?;
    }
    let w9 = rt::slice(&v_held, &V::Int(-8), &V::None, &V::None)?;
    rt::set_index(&v_memory, rt::k(K + 18 /* times */), w9)?;
    Ok(V::None)
}
static SIG__keep_a_time: rt::Sig = rt::Sig { name: "_keep_a_time", params: &["memory", "what", "at", "said"], positional: 4, vararg: false, kwarg: false };

/// Keep the times the person's day runs on, and the one they put right on the next line.
pub fn keep(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_low = V::Undef;
    let mut v_filed = V::Undef;
    let mut v_match = V::Undef;
    let mut v_start = V::Undef;
    let mut v_what = V::Undef;
    let mut v_held = V::Undef;
    let mut v_more = V::Undef;
    let mut v_last = V::Undef;
    let mut v_which = V::Undef;
    let mut v_fixed = V::Undef;
    let mut v_was = V::Undef;
    if (!rt::isa(&v_text, &[B::str]) || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(V::None);
    }
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&v_text)?], &[])?;
    v_low = rt::lower(&v_said)?;
    v_filed = V::Bool(false);
    'l11: for x10 in rt::iter(&rt::method(&rt::g(n::G_ROUTINE_SHIFT), "finditer", &[v_low.clone()], &[])?)? {
        v_match = x10;
        v_start = rt::method(&rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 25 /* verb */).clone()], &[])?)?, "startswith", &[rt::k(K + 26).clone()], &[])?;
        let _ = self::_keep_a_time(&[v_memory.clone(), if rt::truthy(&v_start) { rt::k(K + 9 /* start work */).clone() } else { rt::k(K + 8 /* finish work */).clone() }, rt::method(&v_match, "group", &[rt::k(K + 22 /* at */).clone()], &[])?, v_said.clone()])?;
        v_filed = V::Bool(true);
    }
    'l13: for x12 in rt::iter(&rt::method(&rt::g(n::G_ROUTINE_CLAIM), "finditer", &[v_low.clone()], &[])?)? {
        v_match = x12;
        v_what = self::_a_routine(&[rt::method(&v_match, "group", &[rt::k(K + 27 /* mid */).clone()], &[])?, V::Bool(false)])?;
        if rt::truthy(&v_what) {
            let _ = self::_keep_a_time(&[v_memory.clone(), v_what.clone(), rt::method(&v_match, "group", &[rt::k(K + 22 /* at */).clone()], &[])?, v_said.clone()])?;
            v_filed = V::Bool(true);
        }
    }
    if rt::truthy(&v_filed) {
        return Ok(V::None);
    }
    v_held = self::_the_times(&[v_memory.clone()])?;
    v_more = rt::method(&rt::g(n::G_ROUTINE_MORE), "match", &[rt::method(&v_low, "strip", &[rt::k(K + 28 /*  .,!; */).clone()], &[])?], &[])?;
    if (rt::truthy(&v_more) && rt::truthy(&v_held) && rt::isa(&rt::index(&v_held, &V::Int(-1))?, &[B::dict])) {
        v_last = rt::index(&v_held, &V::Int(-1))?;
        if rt::contains(rt::k(K + 29), &rt::get(&v_last, rt::k(K + 21 /* what */))?)? {
            if rt::le(&rt::sub(&V::int(rt::len(&{ let o14 = rt::get(&v_memory, rt::k(K + 20 /* turns */))?; if rt::truthy(&o14) { o14 } else { V::list(vec![]) } })?), &rt::b(B::int, &[{ let o15 = rt::get(&v_last, rt::k(K + 24 /* turn */))?; if rt::truthy(&o15) { o15 } else { V::Int(0) } }], &[])?)?, &V::Int(1))? {
                v_which = if rt::truthy(&rt::method(&rt::lower(&rt::method(&v_more, "group", &[rt::k(K + 25 /* verb */).clone()], &[])?)?, "startswith", &[rt::k(K + 30).clone()], &[])?) { rt::k(K + 8 /* finish work */).clone() } else { rt::k(K + 9 /* start work */).clone() };
                let _ = self::_keep_a_time(&[v_memory.clone(), v_which.clone(), rt::method(&v_more, "group", &[rt::k(K + 22 /* at */).clone()], &[])?, v_said.clone()])?;
                return Ok(V::None);
            }
        }
    }
    v_held = self::_the_times(&[v_memory.clone()])?;
    v_fixed = rt::method(&rt::g(n::G_TIME_FIX), "match", &[rt::method(&v_low, "strip", &[rt::k(K + 28 /*  .,!; */).clone()], &[])?], &[])?;
    if (!rt::truthy(&v_held) || !rt::truthy(&v_fixed)) {
        return Ok(V::None);
    }
    v_last = rt::index(&v_held, &V::Int(-1))?;
    if !rt::isa(&v_last, &[B::dict]) {
        return Ok(V::None);
    }
    if rt::gt(&rt::sub(&V::int(rt::len(&{ let o16 = rt::get(&v_memory, rt::k(K + 20 /* turns */))?; if rt::truthy(&o16) { o16 } else { V::list(vec![]) } })?), &rt::b(B::int, &[{ let o17 = rt::get(&v_last, rt::k(K + 24 /* turn */))?; if rt::truthy(&o17) { o17 } else { V::Int(0) } }], &[])?)?, &V::Int(1))? {
        if !rt::truthy(&self::answer(&[{ let o18 = crate::memory::last_user(&[v_memory.clone(), V::Int(1)])?; if rt::truthy(&o18) { o18 } else { rt::k(K + 2 /*  */).clone() } }, v_memory.clone()])?) {
            return Ok(V::None);
        }
    }
    v_was = rt::strip(&rt::str(&{ let o19 = rt::get(&v_last, rt::k(K + 22 /* at */))?; if rt::truthy(&o19) { o19 } else { rt::k(K + 2 /*  */).clone() } }))?;
    let w20 = rt::method(&rt::method(&v_fixed, "group", &[rt::k(K + 22 /* at */).clone()], &[])?, "strip", &[rt::k(K + 31 /*  .,!;: */).clone()], &[])?;
    rt::set_index(&v_last, rt::k(K + 22 /* at */), w20)?;
    let w21 = v_said.clone();
    rt::set_index(&v_last, rt::k(K + 23 /* said */), w21)?;
    let w23 = V::int(rt::len(&{ let o22 = rt::get(&v_memory, rt::k(K + 20 /* turns */))?; if rt::truthy(&o22) { o22 } else { V::list(vec![]) } })?);
    rt::set_index(&v_last, rt::k(K + 24 /* turn */), w23)?;
    let w25 = { let mut d24 = rt::Dict::default();
rt::dict_put(&mut d24, rt::k(K + 21 /* what */).clone(), rt::get(&v_last, rt::k(K + 21 /* what */))?)?;
rt::dict_put(&mut d24, rt::k(K + 22 /* at */).clone(), rt::index(&v_last, rt::k(K + 22 /* at */))?)?;
rt::dict_put(&mut d24, rt::k(K + 32 /* from */).clone(), v_was.clone())?;
rt::dict_put(&mut d24, rt::k(K + 24 /* turn */).clone(), rt::index(&v_last, rt::k(K + 24 /* turn */))?)?;
rt::dict_put(&mut d24, rt::k(K + 23 /* said */).clone(), v_said.clone())?;
V::dict(d24) };
    rt::set_index(&v_memory, rt::k(K + 33 /* fixed_time */), w25)?;
    Ok(V::None)
}
static SIG_keep: rt::Sig = rt::Sig { name: "keep", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The time of their own day the ask names, said back in the words they gave it in.
pub fn answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_asked = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_held = V::Undef;
    let mut v_what = V::Undef;
    let mut v_start_at = V::Undef;
    let mut v_end_at = V::Undef;
    let mut v_words = V::Undef;
    let mut v_at = V::Undef;
    let mut v_said_back = V::Undef;
    if (!rt::isa(&v_text, &[B::str]) || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(V::None);
    }
    v_asked = rt::method(&rt::g(n::G_ROUTINE_ASK), "match", &[rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&v_text)?], &[])?], &[])?;
    if !rt::truthy(&v_asked) {
        return Ok(V::None);
    }
    v_rest = rt::method(&v_asked, "group", &[rt::k(K + 34 /* rest */).clone()], &[])?;
    v_held = { let mut d26 = rt::Dict::default();
    for x27 in rt::iter(&self::_the_times(&[v_memory.clone()])?)? {
    let v_item = x27;
    if !(rt::isa(&v_item, &[B::dict]) && rt::truthy(&rt::get(&v_item, rt::k(K + 22 /* at */))?)) { continue; }
    let (a26, b26) = (rt::get(&v_item, rt::k(K + 21 /* what */))?, rt::get(&v_item, rt::k(K + 22 /* at */))?);
    rt::dict_put(&mut d26, a26, b26)?;
    }
V::dict(d26) };
    if !rt::truthy(&v_held) {
        return Ok(V::None);
    }
    v_what = self::_a_routine(&[v_rest.clone(), V::Bool(true)])?;
    if !rt::truthy(&v_what) {
        if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 35 /* \\b(?:shift|work|job)\\b */).clone(), rt::lower(&v_rest)?], &[])?) {
            let p28_0 = rt::get(&v_held, rt::k(K + 9 /* start work */))?;
            let p28_1 = rt::get(&v_held, rt::k(K + 8 /* finish work */))?;
            v_start_at = p28_0;
            v_end_at = p28_1;
            if (rt::truthy(&v_start_at) && rt::truthy(&v_end_at)) {
                return Ok(rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 36 /* Your shift runs from  */), &v_start_at)?, rt::k(K + 37 /*  to  */))?, &v_end_at)?, rt::k(K + 38 /* . */))?);
            }
            v_what = if rt::truthy(&v_start_at) { rt::k(K + 9 /* start work */).clone() } else { if rt::truthy(&v_end_at) { rt::k(K + 8 /* finish work */).clone() } else { rt::k(K + 2 /*  */).clone() } };
        }
        if !rt::truthy(&v_what) {
            return Ok(V::None);
        }
    }
    v_words = V::list({ let mut l29: Vec<V> = Vec::new();
    for x30 in rt::iter(&rt::split(&rt::b(B::re_sub, &[rt::k(K + 1 /* [^a-z' ] */).clone(), rt::k(K + 0 /*   */).clone(), rt::lower(&v_rest)?], &[])?)?)? {
    let v_word = x30;
    if !!rt::contains(&rt::g(n::G_ROUTINE_ASK_FILLER), &v_word)? { continue; }
    l29.push(v_word.clone());
    }
l29 });
    if rt::gt(&V::int(rt::len(&v_words)?), &V::Int(3))? {
        return Ok(V::None);
    }
    v_at = rt::get(&v_held, &v_what)?;
    if !rt::truthy(&v_at) {
        return Ok(V::None);
    }
    v_said_back = { let o31 = rt::get(&rt::g(n::G_ROUTINE_SAY_BACK), &v_what)?; if rt::truthy(&o31) { o31 } else { rt::k(K + 39 /* You {what} at {at}. */).clone() } };
    return Ok(rt::method(&v_said_back, "format", &[], &[("at", v_at.clone()), ("what", v_what.clone())])?);
}
static SIG_answer: rt::Sig = rt::Sig { name: "answer", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Is this line only the ask for one of the times the store keeps?
pub fn is_a_time_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_asked = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_what = V::Undef;
    let mut v_words = V::Undef;
    if !rt::truthy(&self::answer(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_asked = rt::method(&rt::g(n::G_ROUTINE_ASK), "match", &[rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o32 = v_text.clone(); if rt::truthy(&o32) { o32 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?], &[])?;
    if !rt::truthy(&v_asked) {
        return Ok(V::Bool(false));
    }
    v_rest = rt::method(&v_asked, "group", &[rt::k(K + 34 /* rest */).clone()], &[])?;
    v_what = { let o33 = self::_a_routine(&[v_rest.clone(), V::Bool(true)])?; if rt::truthy(&o33) { o33 } else { rt::k(K + 2 /*  */).clone() } };
    if (!rt::truthy(&v_what) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 35 /* \\b(?:shift|work|job)\\b */).clone(), rt::lower(&v_rest)?], &[])?)) {
        v_what = rt::k(K + 9 /* start work */).clone();
    }
    if !rt::truthy(&v_what) {
        return Ok(V::Bool(false));
    }
    v_words = V::list({ let mut l34: Vec<V> = Vec::new();
    for x35 in rt::iter(&rt::split(&rt::b(B::re_sub, &[rt::k(K + 1 /* [^a-z' ] */).clone(), rt::k(K + 0 /*   */).clone(), rt::lower(&v_rest)?], &[])?)?)? {
    let v_word = x35;
    if !!rt::contains(&rt::g(n::G_ROUTINE_ASK_FILLER), &v_word)? { continue; }
    l34.push(v_word.clone());
    }
l34 });
    return Ok(V::Bool(rt::le(&V::int(rt::len(&v_words)?), &V::Int(2))?));
}
static SIG_is_a_time_ask: rt::Sig = rt::Sig { name: "is_a_time_ask", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_last_user, rt::import_from(crate::memory::ID, "last_user")?);
    rt::gset(n::G_CLOCK_SAID, rt::import_from(crate::memory::store_lines::ID, "CLOCK_SAID")?);
    rt::gset(n::G_ROUTINE_SAY_BACK, rt::import_from(crate::memory::store_lines::ID, "ROUTINE_SAY_BACK")?);
    rt::gset(n::G_ROUTINE_SUBJECT, rt::import_from(crate::memory::store_lines::ID, "ROUTINE_SUBJECT")?);
    rt::gset(n::G_ROUTINE_CLAIM, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 40 /* \\b */), &rt::g_checked(n::G_ROUTINE_SUBJECT, "ROUTINE_SUBJECT")?)?, rt::k(K + 41))?, &rt::g_checked(n::G_CLOCK_SAID, "CLOCK_SAID")?)?, rt::k(K + 42 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G_ROUTINE_SHIFT, rt::pattern(&rt::add(&rt::add(rt::k(K + 43), &rt::g_checked(n::G_CLOCK_SAID, "CLOCK_SAID")?)?, rt::k(K + 42 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G_ROUTINE_WORK_START, rt::pattern(rt::k(K + 44), &V::Int(0))?);
    rt::gset(n::G_ROUTINE_WORK_END, rt::pattern(rt::k(K + 45), &V::Int(0))?);
    rt::gset(n::G__a_routine, rt::def(&SIG__a_routine, vec![V::Undef, V::Bool(false)], self::_a_routine));
    rt::gset(n::G__the_times, rt::def(&SIG__the_times, vec![], self::_the_times));
    rt::gset(n::G__keep_a_time, rt::def(&SIG__keep_a_time, vec![], self::_keep_a_time));
    rt::gset(n::G_ROUTINE_MORE, rt::pattern(&rt::add(&rt::add(rt::k(K + 46), &rt::g_checked(n::G_CLOCK_SAID, "CLOCK_SAID")?)?, rt::k(K + 47 /* )[\\s.!]*$ */))?, &V::Int(2))?);
    rt::gset(n::G_TIME_FIX, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 48), &rt::g_checked(n::G_CLOCK_SAID, "CLOCK_SAID")?)?, rt::k(K + 49))?, &rt::g_checked(n::G_CLOCK_SAID, "CLOCK_SAID")?)?, rt::k(K + 50 /* ))?[\\s.!?]*$ */))?, &V::Int(2))?);
    rt::gset(n::G_keep, rt::def(&SIG_keep, vec![], self::keep));
    rt::gset(n::G_ROUTINE_ASK, rt::pattern(rt::k(K + 51), &V::Int(2))?);
    rt::gset(n::G_ROUTINE_ASK_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 52))?], &[])?);
    rt::gset(n::G_answer, rt::def(&SIG_answer, vec![], self::answer));
    rt::gset(n::G_is_a_time_ask, rt::def(&SIG_is_a_time_ask, vec![], self::is_a_time_ask));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
