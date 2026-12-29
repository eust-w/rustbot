//! Generated from `bot/compose/reaction.py` by tools/py2rs.py.
//!
//! A line that reacts to the answer just given: "wow", "really?", "seriously".
//!
//! A reaction to something the *person* said has its own pools in the composer, and they are right:
//! "ouch" after a report of a bad day asks what happened. This is the other reaction - the one aimed
//! at the bot's own answer. "how do i poach an egg" then "wow" got "Alright then — good luck with
//! it", which closes a conversation the person was opening, and "how do i stop my back aching" then
//! "really?" got the same, which leaves somebody who doubts the answer still doubting it.
//!
//! Both are the ack pool's turn today: "wow" and "really" are in its word list, and the pool has no
//! way to see what they were reacting to. So this module reads only that - the line is nothing but
//! one of these reactions, and the reply above it was an answer and not a line of the bot's own -
//! and hands back a reply that answers the answer. It says nothing at all otherwise, which keeps
//! "wow" after a plan on "Good plan. What sparked it?" and "wow, that is a lot" on its own reading.
//!
//! Run it alone:
//!
//!     python -m bot.compose.reaction "wow" --after "Slide it into barely moving water for three."

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 80;
const K: u32 = 7046;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 8455;
    pub const G_PHRASES: u32 = 8456;
    pub const G_LEAD: u32 = 8457;
    pub const G_AWE_REPLIES: u32 = 8458;
    pub const G_DOUBT_REPLIES: u32 = 8459;
    pub const G_NO_ANSWER: u32 = 8460;
    pub const G_A_CARE_ANSWER: u32 = 8461;
    pub const G_A_BODY_LINE: u32 = 8462;
    pub const G_CARE_REPLIES: u32 = 8463;
    pub const G__ASK: u32 = 8464;
    pub const G__TAIL: u32 = 8465;
    pub const G_CHECK: u32 = 8466;
    pub const G_OWN_PLAN: u32 = 8467;
    pub const G_NO_STANCE: u32 = 8468;
    pub const G_CHECK_REPLIES: u32 = 8469;
    pub const G_THEIR_REACTION: u32 = 8470;
    pub const G__checking: u32 = 8471;
    pub const G__bare: u32 = 8472;
    pub const G__an_answer: u32 = 8473;
    pub const G_reply_for: u32 = 8474;
    pub const G_main: u32 = 8475;
}


/// Whether the line asks the bot to judge the answer it has just given.
pub fn _checking(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G_THEIR_REACTION), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_CHECK), "search", &[v_said.clone()], &[])?)));
}
static SIG__checking: rt::Sig = rt::Sig { name: "_checking", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Which kind of reaction a line that is nothing but a reaction is, or "".
pub fn _bare(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_clean = V::Undef;
    let mut v_words = V::Undef;
    let mut v_size = V::Undef;
    let mut v_start = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_rest = V::Undef;
    v_clean = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o2 = v_text.clone(); if rt::truthy(&o2) { o2 } else { rt::k(K + 1 /*  */).clone() } }))?, "replace", &[rt::k(K + 2 /* ’ */).clone(), rt::k(K + 3 /* ' */).clone()], &[])?)?], &[])?;
    v_clean = rt::method(&v_clean, "strip", &[rt::k(K + 4 /*  .,!?;:\"' */).clone()], &[])?;
    v_words = rt::b(B::re_findall, &[rt::k(K + 5 /* [a-z']+ */).clone(), v_clean.clone()], &[])?;
    if (!rt::truthy(&v_words) || rt::gt(&V::int(rt::len(&v_words)?), &V::Int(5))?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    'l4: for x3 in rt::iter(rt::k(K + 6))? {
        v_size = x3;
        'l6: for x5 in rt::iter(&rt::b(B::range, &[V::Int(0), rt::add(&rt::sub(&V::int(rt::len(&v_words)?), &v_size)?, &V::Int(1))?], &[])?)? {
            v_start = x5;
            v_kind = rt::get(&rt::g(n::G_PHRASES), &rt::method(rt::k(K + 0 /*   */), "join", &[rt::slice(&v_words, &v_start, &rt::add(&v_start, &v_size)?, &V::None)?], &[])?)?;
            if !rt::truthy(&v_kind) {
                continue 'l6;
            }
            v_rest = rt::add(&rt::slice(&v_words, &V::None, &v_start, &V::None)?, &rt::slice(&v_words, &rt::add(&v_start, &v_size)?, &V::None, &V::None)?)?;
            if { let mut r7 = true;
            'g7: for x8 in rt::iter(&v_rest)? {
            let v_word = x8;
            if !rt::contains(&rt::g(n::G_LEAD), &v_word)? { r7 = false; break 'g7; }
            }
r7 } {
                return Ok(v_kind.clone());
            }
        }
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__bare: rt::Sig = rt::Sig { name: "_bare", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the bot's last line was an answer rather than a nod, a question or a hello.
pub fn _an_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_line = V::Undef;
    v_line = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o9 = v_reply.clone(); if rt::truthy(&o9) { o9 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    if rt::lt(&V::int(rt::len(&v_line)?), &V::Int(60))? {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&v_line, "endswith", &[rt::k(K + 7 /* ? */).clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_NO_ANSWER), "search", &[rt::lower(&v_line)?], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__an_answer: rt::Sig = rt::Sig { name: "_an_answer", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// The reply to a line that is only a reaction to the answer above, or None.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_kind = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_said = V::Undef;
    let mut v_plan = V::Undef;
    let mut v_plan_line = V::Undef;
    let mut v_above_text = V::Undef;
    let mut v_care = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_seen = V::Undef;
    let mut v_above = V::Undef;
    let mut v_seed = V::Undef;
    let mut v_index = V::Undef;
    v_kind = self::_bare(&[v_text.clone()])?;
    if !rt::truthy(&v_kind) {
        v_kind = if rt::truthy(&self::_checking(&[v_text.clone()])?) { rt::k(K + 8 /* check */).clone() } else { rt::k(K + 1 /*  */).clone() };
    }
    if !rt::truthy(&v_kind) {
        return Ok(V::None);
    }
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 9 /* turns */))? } else { V::None };
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(V::None);
    }
    v_last = if rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict]) { rt::index(&v_turns, &V::Int(-1))? } else { V::dict(rt::Dict::default()) };
    if !rt::truthy(&self::_an_answer(&[rt::get(&v_last, rt::k(K + 10 /* bot */))?])?) {
        return Ok(V::None);
    }
    v_said = rt::lower(&rt::str(&{ let o11 = rt::get(&v_last, rt::k(K + 11 /* user */))?; if rt::truthy(&o11) { o11 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if (rt::eq_str(&v_kind, "check") && rt::truthy(&rt::method(&rt::g(n::G_OWN_PLAN), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::eq_str(&v_kind, "check") {
        let _ = rt::import_from(crate::compose::ID, "fallback")?;
        let w12 = crate::compose::fallback::_the_plan_and_its_line(&[v_memory.clone()])?;
        let u12 = rt::unpack(&w12, 2)?;
        v_plan = u12[0].clone();
        v_plan_line = u12[1].clone();
        if (rt::truthy(&v_plan) || rt::truthy(&v_plan_line)) {
            return Ok(V::None);
        }
    }
    v_above_text = rt::lower(&rt::str(&{ let o13 = rt::get(&v_last, rt::k(K + 10 /* bot */))?; if rt::truthy(&o13) { o13 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if (rt::eq_str(&v_kind, "check") && rt::truthy(&rt::method(&rt::g(n::G_NO_STANCE), "search", &[v_above_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_care = { let o14 = rt::method(&rt::g(n::G_A_BODY_LINE), "search", &[v_said.clone()], &[])?; if !rt::truthy(&o14) { o14 } else { rt::method(&rt::g(n::G_A_CARE_ANSWER), "search", &[v_above_text.clone()], &[])? } };
    if (rt::eq_str(&v_kind, "check") && rt::truthy(&v_care)) {
        return Ok(V::None);
    }
    if rt::eq_str(&v_kind, "check") {
        v_pool = rt::g(n::G_CHECK_REPLIES);
    } else {
        if rt::truthy(&v_care) {
            v_pool = rt::g(n::G_CARE_REPLIES);
        } else {
            v_pool = if rt::eq_str(&v_kind, "awe") { rt::g(n::G_AWE_REPLIES) } else { rt::g(n::G_DOUBT_REPLIES) };
        }
    }
    v_seen = rt::b(B::sum, &[rt::generator({ let mut l15: Vec<V> = Vec::new();
    for x16 in rt::iter(&v_turns)? {
    let v_turn = x16;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l15.push(V::Int(1));
    }
l15 })], &[])?;
    v_above = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o17 = rt::get(&v_last, rt::k(K + 10 /* bot */))?; if rt::truthy(&o17) { o17 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    v_seed = rt::add(&rt::add(&rt::add(&rt::add(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o18 = v_text.clone(); if rt::truthy(&o18) { o18 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?, rt::k(K + 13 /* | */))?, &rt::str(&v_seen))?, rt::k(K + 13 /* | */))?, &v_above)?;
    v_index = rt::rem(&rt::b(B::sum, &[rt::generator({ let mut l19: Vec<V> = Vec::new();
    for x20 in rt::iter(&rt::b(B::enumerate, &[v_seed.clone()], &[])?)? {
    let u21 = rt::unpack(&x20, 2)?;
    let v_i = u21[0].clone();
    let v_letter = u21[1].clone();
    l19.push(rt::mul(&rt::add(&v_i, &V::Int(1))?, &rt::b(B::ord, &[v_letter.clone()], &[])?)?);
    }
l19 })], &[])?, &V::int(rt::len(&v_pool)?))?;
    return Ok(rt::index(&v_pool, &v_index)?);
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

pub fn main(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_argv = a[0].clone();
    let mut v_args = V::Undef;
    let mut v_said = V::Undef;
    let mut v_after = V::Undef;
    let mut v_rest = V::Undef;
    v_args = rt::b(B::list, &[if rt::is_none(&v_argv) { rt::slice(&V::list(vec![]), &V::Int(1), &V::None, &V::None)? } else { v_argv.clone() }], &[])?;
    v_said = if rt::truthy(&v_args) { rt::index(&v_args, &V::Int(0))? } else { rt::k(K + 14 /* wow */).clone() };
    v_after = rt::k(K + 1 /*  */).clone();
    if rt::contains(&v_args, rt::k(K + 15 /* --after */))? {
        v_rest = rt::slice(&v_args, &rt::add(&rt::method(&v_args, "index", &[rt::k(K + 15 /* --after */).clone()], &[])?, &V::Int(1))?, &V::None, &V::None)?;
        v_after = if rt::truthy(&v_rest) { rt::index(&v_rest, &V::Int(0))? } else { rt::k(K + 1 /*  */).clone() };
    }
    if !rt::truthy(&v_after) {
        let _ = rt::b(B::print, &[{ let o22 = self::_bare(&[v_said.clone()])?; if rt::truthy(&o22) { o22 } else { rt::k(K + 16 /* (nothing) */).clone() } }], &[])?;
        return Ok(V::None);
    }
    let _ = rt::b(B::print, &[{ let o23 = self::reply_for(&[v_said.clone(), { let mut d24 = rt::Dict::default();
rt::dict_put(&mut d24, rt::k(K + 9 /* turns */).clone(), V::list(vec![{ let mut d25 = rt::Dict::default();
rt::dict_put(&mut d25, rt::k(K + 11 /* user */).clone(), rt::k(K + 1 /*  */).clone())?;
rt::dict_put(&mut d25, rt::k(K + 10 /* bot */).clone(), v_after.clone())?;
V::dict(d25) }]))?;
V::dict(d24) }])?; if rt::truthy(&o23) { o23 } else { rt::k(K + 16 /* (nothing) */).clone() } }], &[])?;
    Ok(V::None)
}
static SIG_main: rt::Sig = rt::Sig { name: "main", params: &["argv"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_PHRASES, rt::k(K + 17).clone());
    rt::gset(n::G_LEAD, rt::b(B::frozenset, &[rt::k(K + 18).clone()], &[])?);
    rt::gset(n::G_AWE_REPLIES, rt::k(K + 19).clone());
    rt::gset(n::G_DOUBT_REPLIES, rt::k(K + 20).clone());
    rt::gset(n::G_NO_ANSWER, rt::pattern(rt::k(K + 21), &V::Int(0))?);
    rt::gset(n::G_A_CARE_ANSWER, rt::pattern(rt::k(K + 22), &V::Int(0))?);
    rt::gset(n::G_A_BODY_LINE, rt::pattern(rt::k(K + 23), &V::Int(0))?);
    rt::gset(n::G_CARE_REPLIES, rt::k(K + 24).clone());
    rt::gset(n::G__ASK, rt::k(K + 25).clone());
    rt::gset(n::G__TAIL, rt::k(K + 26 /* (?:\\s+(?:then|though|honestly|yeah|for\\s+me))?\\s*[.?!]*\\s*$ */).clone());
    rt::gset(n::G_CHECK, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 27), &rt::g_checked(n::G__ASK, "_ASK")?)?, &rt::g_checked(n::G__TAIL, "_TAIL")?)?, rt::k(K + 28))?, &rt::g_checked(n::G__ASK, "_ASK")?)?, &rt::g_checked(n::G__TAIL, "_TAIL")?)?, rt::k(K + 29 /* |\\bare\\s+you\\s+sure */))?, &rt::g_checked(n::G__TAIL, "_TAIL")?)?, &V::Int(2))?);
    rt::gset(n::G_OWN_PLAN, rt::pattern(rt::k(K + 30), &V::Int(2))?);
    rt::gset(n::G_NO_STANCE, rt::pattern(rt::k(K + 31), &V::Int(2))?);
    rt::gset(n::G_CHECK_REPLIES, rt::k(K + 32).clone());
    rt::gset(n::G_THEIR_REACTION, rt::pattern(rt::k(K + 33 /* \\bam i\\b|\\boverreacting\\b|\\bbeing (?:silly|daft|mad)\\b */), &V::Int(2))?);
    rt::gset(n::G__checking, rt::def(&SIG__checking, vec![], self::_checking));
    rt::gset(n::G__bare, rt::def(&SIG__bare, vec![], self::_bare));
    rt::gset(n::G__an_answer, rt::def(&SIG__an_answer, vec![], self::_an_answer));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![], self::reply_for));
    rt::gset(n::G_main, rt::def(&SIG_main, vec![V::None], self::main));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
