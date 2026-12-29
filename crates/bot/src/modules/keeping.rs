//! Generated from `bot/modules/keeping.py` by tools/py2rs.py.
//!
//! A question about this conversation itself is answered plainly, by the bot, in its own words.
//!
//! "How long can we talk for", "is there a limit to how long we can talk", "have you got all day" and
//! "how many messages can i send you" ask how long the conversation can run, and "am i boring you",
//! "am i keeping you up", "am i talking too much", "do you want me to stop" ask whether the person is
//! being a nuisance. Both are questions only the bot can answer, and both were answered by something
//! else: the search hedge ("I'd rather not guess - a quick search online will get you a solid
//! answer"), the identity card ("I'm a chatbot - here to help and chat"), the message template (three
//! lines to write to your landlord) and, for "am i boring you", the advice to try a jigsaw.
//!
//! The reading is `bot/understanding/kinds.py`, which says which of the two the line is
//! (`understood["about_bot_kind"]`, `"while"` or `"keeping"`). Nothing here reads words itself: a line
//! that asks about a fridge, a bill, a tablet or a lunch break is not one of these, and the reading
//! says so before this module sees it.
//!
//! The answer is short and honest. Nobody at this end watches a clock, so there is no limit to give;
//! the bot is following what the person says, so the answer to "am i boring you" is no, and it says
//! how it would tell them if it lost the thread. Then it hands the floor back.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 459;
const K: u32 = 69666;

/// Where this module keeps its names.
pub mod n {
    pub const G_hashlib: u32 = 35321;
    pub const G_re: u32 = 35322;
    pub const G_a_stop_ask: u32 = 35323;
    pub const G__A_COUNT: u32 = 35324;
    pub const G_COUNT_LINES: u32 = 35325;
    pub const G_PRIORITY: u32 = 35326;
    pub const G_WHILE_LINES: u32 = 35327;
    pub const G_KEEPING_LINES: u32 = 35328;
    pub const G_WHILE_TAILS: u32 = 35329;
    pub const G_KEEPING_TAILS: u32 = 35330;
    pub const G__seed: u32 = 35331;
    pub const G__pick: u32 = 35332;
    pub const G_THEIR_OWN_STOP: u32 = 35333;
    pub const G__a_bare_stop_about_a_thing: u32 = 35334;
    pub const G__the_kind: u32 = 35335;
    pub const G__already_said: u32 = 35336;
    pub const G_TAKES_AS_IT_COMES: u32 = 35337;
    pub const G_respond: u32 = 35338;
    pub const G__rotate: u32 = 35339;
}


/// A number that stands for this line, so the same words always get the same reply.
pub fn _seed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::b(B::int_from_bytes, &[rt::slice(&rt::method(&rt::b(B::hashlib_sha1, &[rt::method(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } }), "encode", &[rt::k(K + 1 /* utf-8 */).clone()], &[])?], &[])?, "digest", &[], &[])?, &V::None, &V::Int(6), &V::None)?, rt::k(K + 2 /* big */).clone()], &[])?);
}
static SIG__seed: rt::Sig = rt::Sig { name: "_seed", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// One line, chosen by the line itself, so the same words get the same reply.
pub fn _pick(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_lines = a[0].clone();
    let mut v_text = a[1].clone();
    return Ok(rt::index(&v_lines, &rt::rem(&self::_seed(&[v_text.clone()])?, &V::int(rt::len(&v_lines)?))?)?);
}
static SIG__pick: rt::Sig = rt::Sig { name: "_pick", params: &["lines", "text"], positional: 2, vararg: false, kwarg: false };

/// True when a bare "should i stop" is about the thing the chat is on, not about the chat.
pub fn _a_bare_stop_about_a_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_topic = V::Undef;
    v_said = rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o2 = v_text.clone(); if rt::truthy(&o2) { o2 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&rt::method(&rt::g(n::G_THEIR_OWN_STOP), "fullmatch", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&crate::understanding::kinds::a_stop_ask(&[v_said.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_topic = { let o4 = rt::get(&{ let o6 = v_memory.clone(); if rt::truthy(&o6) { o6 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* topic */))?; if rt::truthy(&o4) { o4 } else { V::dict(rt::Dict::default()) } };
    return Ok(V::Bool(rt::truthy(&rt::strip(&rt::str(&{ let o7 = rt::get(&v_topic, rt::k(K + 5 /* text */))?; if rt::truthy(&o7) { o7 } else { rt::k(K + 0 /*  */).clone() } }))?)));
}
static SIG__a_bare_stop_about_a_thing: rt::Sig = rt::Sig { name: "_a_bare_stop_about_a_thing", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

pub fn _the_kind(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_kind = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::None);
    }
    v_kind = rt::get(&v_understood, rt::k(K + 6 /* about_bot_kind */))?;
    return Ok(if rt::contains(rt::k(K + 7), &v_kind)? { v_kind.clone() } else { V::None });
}
static SIG__the_kind: rt::Sig = rt::Sig { name: "_the_kind", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// What the bot said last, so the same sentence is not repeated to a person who asks twice.
pub fn _already_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 8 /* turns */))? } else { V::None };
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_last = rt::index(&v_turns, &V::Int(-1))?;
    if rt::isa(&v_last, &[B::dict]) {
        return Ok(rt::str(&{ let o8 = rt::get(&v_last, rt::k(K + 9 /* bot */))?; if rt::truthy(&o8) { o8 } else { rt::k(K + 0 /*  */).clone() } }));
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__already_said: rt::Sig = rt::Sig { name: "_already_said", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// This line is answered as it comes: nobody else can answer a question about this chat.
///
/// The store takes these lines itself ("do i talk too much" was read as a thing called "too
/// much", and answered "There's nothing on too much in what I keep"), and a take is settled by
/// PRIORITY: this module sits above the store so the claim is its own.
pub fn TAKES_AS_IT_COMES(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_understood = V::Undef;
    v_understood = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 10 /* understood */))? } else { V::None };
    return Ok(V::Bool(!rt::is_none(&self::_the_kind(&[v_understood.clone()])?)));
}
static SIG_TAKES_AS_IT_COMES: rt::Sig = rt::Sig { name: "TAKES_AS_IT_COMES", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The reply for a question about how long this chat can go, or whether they are a nuisance.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_understood = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_said = V::Undef;
    let mut v_lines = V::Undef;
    let mut v_tails = V::Undef;
    let mut v_order = V::Undef;
    let mut v_line = V::Undef;
    let mut v_tail = V::Undef;
    v_understood = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 10 /* understood */))? } else { V::None };
    v_kind = self::_the_kind(&[v_understood.clone()])?;
    if rt::is_none(&v_kind) {
        return Ok(V::None);
    }
    if (rt::eq_str(&v_kind, "keeping") && rt::truthy(&self::_a_bare_stop_about_a_thing(&[v_text.clone(), v_memory.clone()])?)) {
        return Ok(V::None);
    }
    v_said = self::_already_said(&[v_memory.clone()])?;
    if (rt::eq_str(&v_kind, "while") && rt::truthy(&rt::method(&rt::g(n::G__A_COUNT), "search", &[rt::str(&{ let o9 = v_text.clone(); if rt::truthy(&o9) { o9 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)) {
        let p10_0 = rt::g(n::G_COUNT_LINES);
        let p10_1 = rt::k(K + 13).clone();
        v_lines = p10_0;
        v_tails = p10_1;
    } else {
        if rt::eq_str(&v_kind, "while") {
            let p11_0 = rt::g(n::G_WHILE_LINES);
            let p11_1 = rt::g(n::G_WHILE_TAILS);
            v_lines = p11_0;
            v_tails = p11_1;
        } else {
            let p12_0 = rt::g(n::G_KEEPING_LINES);
            let p12_1 = rt::g(n::G_KEEPING_TAILS);
            v_lines = p12_0;
            v_tails = p12_1;
        }
    }
    v_order = self::_rotate(&[v_lines.clone(), v_text.clone()])?;
    let mut else14 = true;
    'l14: for x13 in rt::iter(&v_order)? {
        v_line = x13;
        if !rt::contains(&v_said, &v_line)? {
            else14 = false;
            break 'l14;
        }
    }
    if else14 {
        v_line = rt::index(&v_order, &V::Int(0))?;
    }
    v_tail = self::_pick(&[v_tails.clone(), rt::add(&v_text, rt::k(K + 14 /*  tail */))?])?;
    return Ok(rt::strip(&rt::add(&rt::bound(&v_line, "line")?, &if rt::truthy(&v_tail) { rt::add(rt::k(K + 3 /*   */), &v_tail)? } else { rt::k(K + 0 /*  */).clone() })?)?);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The pool in an order that starts where this line's digest points.
pub fn _rotate(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_lines = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_at = V::Undef;
    v_at = rt::rem(&self::_seed(&[v_text.clone()])?, &V::int(rt::len(&v_lines)?))?;
    return Ok(rt::add(&rt::b(B::tuple, &[rt::slice(&v_lines, &v_at, &V::None, &V::None)?], &[])?, &rt::b(B::tuple, &[rt::slice(&v_lines, &V::None, &v_at, &V::None)?], &[])?)?);
}
static SIG__rotate: rt::Sig = rt::Sig { name: "_rotate", params: &["lines", "text"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_a_stop_ask, rt::import_from(crate::understanding::kinds::ID, "a_stop_ask")?);
    rt::gset(n::G__A_COUNT, rt::pattern(rt::k(K + 15 /* \\bhow\\s+many\\b */), &V::Int(2))?);
    rt::gset(n::G_COUNT_LINES, rt::k(K + 16).clone());
    rt::gset(n::G_PRIORITY, V::Int(7400));
    rt::gset(n::G_WHILE_LINES, rt::k(K + 17).clone());
    rt::gset(n::G_KEEPING_LINES, rt::k(K + 18).clone());
    rt::gset(n::G_WHILE_TAILS, rt::k(K + 19).clone());
    rt::gset(n::G_KEEPING_TAILS, rt::k(K + 13).clone());
    rt::gset(n::G__seed, rt::def(&SIG__seed, vec![], self::_seed));
    rt::gset(n::G__pick, rt::def(&SIG__pick, vec![], self::_pick));
    rt::gset(n::G_THEIR_OWN_STOP, rt::pattern(rt::k(K + 20), &V::Int(0))?);
    rt::gset(n::G__a_bare_stop_about_a_thing, rt::def(&SIG__a_bare_stop_about_a_thing, vec![], self::_a_bare_stop_about_a_thing));
    rt::gset(n::G__the_kind, rt::def(&SIG__the_kind, vec![], self::_the_kind));
    rt::gset(n::G__already_said, rt::def(&SIG__already_said, vec![], self::_already_said));
    rt::gset(n::G_TAKES_AS_IT_COMES, rt::def(&SIG_TAKES_AS_IT_COMES, vec![V::Undef, V::None], self::TAKES_AS_IT_COMES));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    rt::gset(n::G__rotate, rt::def(&SIG__rotate, vec![], self::_rotate));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
