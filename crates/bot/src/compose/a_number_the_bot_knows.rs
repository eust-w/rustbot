//! Generated from `bot/compose/a_number_the_bot_knows.py` by tools/py2rs.py.
//!
//! A person asking for a phone number gets the number the bot already knows.
//!
//! "whats the number for the samaritans", "whats the number for 111", "childline number",
//! "how do i ring acas" - on main every one of those is answered by the same sentence:
//!
//!     "No directory here, sorry. A map app search for the name shows the address and the
//!      number, and the place's own page has the hours."
//!
//! That is the right route for a shop or a surgery, whose number only a directory has. It is the
//! wrong route for a national line, because the bot already states those numbers in its own cards:
//!
//!     116 123        Samaritans, free, any hour   (bot/modules/safety_cards.py, science.py, ...)
//!     0808 2000 247  the domestic abuse helpline  (bot/modules/carers_turn.py)
//!     0300 123 1100  ACAS                         (bot/knowledge/work.py)
//!     111            NHS, free, any hour          (bot/modules/... many)
//!     988            the US crisis line          (bot/knowledge/crisis_replies.py)
//!     999 / 112       the emergency number        (bot/compose/verdict.py)
//!
//! So this adds no fact. It reads the asking, finds which of the lines the person named, and says
//! that number with the one thing that makes it usable (whether it is free, and whether it is open
//! any hour). A person in trouble should not be sent to a map app for the Samaritans, and this is
//! the turn they are most likely to type.
//!
//! Nothing here guesses a number, and a line that names a shop, a surgery or a person - whose
//! number nobody in the tree knows - gets None, so the directory route keeps it.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 6;
const K: u32 = 155;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 124;
    pub const G_LINES: u32 = 125;
    pub const G_ASKS: u32 = 126;
    pub const G_NO_NUMBER_HERE: u32 = 127;
    pub const G__REPEAT_TURNS: u32 = 128;
    pub const G_AND_THE_NEXT: u32 = 129;
    pub const G_A_BARE_NAME: u32 = 130;
    pub const G_ASKS_AGAIN: u32 = 131;
    pub const G__said_before: u32 = 132;
    pub const G__carried_thing: u32 = 133;
    pub const G__IN_FRONT: u32 = 134;
    pub const G__BEHIND: u32 = 135;
    pub const G__asked_about: u32 = 136;
    pub const G__names: u32 = 137;
    pub const G__replies: u32 = 138;
    pub const G_already_said: u32 = 139;
    pub const G_not_a_number: u32 = 140;
    pub const G_answer_for: u32 = 141;
}


/// The line this module gave on the last turn, if that is what the last turn was, else "".
pub fn _said_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_replies = V::Undef;
    let mut v_last = V::Undef;
    let mut v__names_ = V::Undef;
    let mut v_said = V::Undef;
    v_replies = V::list({ let mut l1: Vec<V> = Vec::new();
    for x2 in rt::iter(&self::_replies(&[v_memory.clone()])?)? {
    let v_reply = x2;
    if !rt::truthy(&v_reply) { continue; }
    l1.push(v_reply.clone());
    }
l1 });
    if !rt::truthy(&v_replies) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_last = rt::index(&v_replies, &V::Int(-1))?;
    'l4: for x3 in rt::iter(&rt::add(&rt::g(n::G_LINES), &rt::g(n::G_NO_NUMBER_HERE))?)? {
        let w5 = x3;
        let u5 = rt::unpack(&w5, 2)?;
        v__names_ = u5[0].clone();
        v_said = u5[1].clone();
        if rt::eq(&v_last, &rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::str(&v_said))?], &[])?) {
            return Ok(v_said.clone());
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__said_before: rt::Sig = rt::Sig { name: "_said_before", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The thing a line that only points back at the last question is asking about, or "".
pub fn _carried_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_found = V::Undef;
    v_line = rt::method(&rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o6 = v_text.clone(); if rt::truthy(&o6) { o6 } else { rt::k(K + 0 /*  */).clone() } }))?, "replace", &[rt::k(K + 2 /* ’ */).clone(), rt::k(K + 3 /* ' */).clone()], &[])?)?], &[])?, "strip", &[rt::k(K + 4 /*  ?!., */).clone()], &[])?;
    v_found = rt::method(&rt::g(n::G_AND_THE_NEXT), "match", &[v_line.clone()], &[])?;
    if rt::truthy(&v_found) {
        return Ok(rt::method(&rt::method(&v_found, "group", &[V::Int(1)], &[])?, "strip", &[rt::k(K + 5 /*  ?!.,'\" */).clone()], &[])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_BARE_NAME), "match", &[v_line.clone()], &[])?) {
        return Ok(v_line.clone());
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__carried_thing: rt::Sig = rt::Sig { name: "_carried_thing", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The thing whose number is wanted, cleaned of trailing punctuation, or "".
pub fn _asked_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_ask = V::Undef;
    let mut v_found = V::Undef;
    let mut v_thing = V::Undef;
    v_line = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o7 = v_text.clone(); if rt::truthy(&o7) { o7 } else { rt::k(K + 0 /*  */).clone() } }))?, "replace", &[rt::k(K + 2 /* ’ */).clone(), rt::k(K + 3 /* ' */).clone()], &[])?)?], &[])?;
    v_line = rt::method(&v_line, "strip", &[rt::k(K + 4 /*  ?!., */).clone()], &[])?;
    v_line = rt::method(&rt::method(&rt::g(n::G__IN_FRONT), "sub", &[rt::k(K + 0 /*  */).clone(), rt::method(&rt::g(n::G__BEHIND), "sub", &[rt::k(K + 0 /*  */).clone(), v_line.clone()], &[])?], &[])?, "strip", &[rt::k(K + 4 /*  ?!., */).clone()], &[])?;
    if !rt::truthy(&v_line) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    'l9: for x8 in rt::iter(&rt::g(n::G_ASKS))? {
        v_ask = x8;
        v_found = rt::method(&v_ask, "search", &[v_line.clone()], &[])?;
        if rt::truthy(&v_found) {
            v_thing = rt::method(&rt::method(&v_found, "group", &[V::Int(1)], &[])?, "strip", &[rt::k(K + 5 /*  ?!.,'\" */).clone()], &[])?;
            v_thing = rt::b(B::re_sub, &[rt::k(K + 6 /* ^(?:the|a|an)\\s+ */).clone(), rt::k(K + 0 /*  */).clone(), v_thing.clone()], &[])?;
            if rt::truthy(&v_thing) {
                return Ok(v_thing.clone());
            }
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__asked_about: rt::Sig = rt::Sig { name: "_asked_about", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the thing wanted is one of the names, as a whole word or a whole phrase.
///
/// Whole words, because "refuge" is inside "refugees" and "111" inside "1111": the number asked
/// about has to be the one named, not a word that holds it.
pub fn _names(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_names = a[1].clone();
    let mut v_name = V::Undef;
    'l11: for x10 in rt::iter(&v_names)? {
        v_name = x10;
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 7 /* (?<![a-z0-9]) */), &rt::b(B::re_escape, &[v_name.clone()], &[])?)?, rt::k(K + 8 /* (?![a-z0-9]) */))?, v_thing.clone()], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__names: rt::Sig = rt::Sig { name: "_names", params: &["thing", "names"], positional: 2, vararg: false, kwarg: false };

/// What the bot said on each turn, whichever shape the store keeps a turn in.
///
/// The store keeps a turn as a dict in some builds and as a (user, bot) pair in others, so reading
/// only the dict shape made both the guard below and the "asked again" reader above silently never
/// fire - the fault that let "sorry, what was it again" be answered with a hedge.
pub fn _replies(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_turn = V::Undef;
    v_out = V::list(vec![]);
    'l16: for x12 in rt::iter(&{ let o13 = rt::get(&{ let o15 = v_memory.clone(); if rt::truthy(&o15) { o15 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 10 /* turns */))?; if rt::truthy(&o13) { o13 } else { rt::k(K + 9).clone() } })? {
        v_turn = x12;
        if rt::isa(&v_turn, &[B::dict]) {
            let _ = rt::method(&v_out, "append", &[rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::str(&{ let o18 = rt::get(&v_turn, rt::k(K + 12 /* bot */))?; if rt::truthy(&o18) { o18 } else { { let o17 = rt::get(&v_turn, rt::k(K + 11 /* reply */))?; if rt::truthy(&o17) { o17 } else { rt::k(K + 0 /*  */).clone() } } } }))?], &[])?], &[])?;
        } else {
            if (rt::isa(&v_turn, &[B::list, B::tuple]) && rt::ge(&V::int(rt::len(&v_turn)?), &V::Int(2))?) {
                let _ = rt::method(&v_out, "append", &[rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::str(&{ let o19 = rt::index(&v_turn, &V::Int(1))?; if rt::truthy(&o19) { o19 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?], &[])?;
            } else {
                let _ = rt::method(&v_out, "append", &[rt::k(K + 0 /*  */).clone()], &[])?;
            }
        }
    }
    return Ok(v_out.clone());
}
static SIG__replies: rt::Sig = rt::Sig { name: "_replies", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the bot has said this number in the last few turns.
pub fn already_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_number = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_reply = V::Undef;
    v_said = rt::method(&rt::str(&v_number), "replace", &[rt::k(K + 1 /*   */).clone(), rt::k(K + 0 /*  */).clone()], &[])?;
    'l21: for x20 in rt::iter(&rt::slice(&self::_replies(&[v_memory.clone()])?, &rt::neg(&rt::g(n::G__REPEAT_TURNS))?, &V::None, &V::None)?)? {
        v_reply = x20;
        if (rt::truthy(&v_said) && rt::contains(&rt::method(&v_reply, "replace", &[rt::k(K + 1 /*   */).clone(), rt::k(K + 0 /*  */).clone()], &[])?, &v_said)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG_already_said: rt::Sig = rt::Sig { name: "already_said", params: &["number", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the reply the bot is about to send holds no number at all.
///
/// "i need to talk to someone, whats the samaritans number" was answered "Worth doing. What would
/// you like help with first?" - a question about the person's day when they asked for a crisis
/// line. A reply with no digit in it cannot be the answer to a number asked for, so the number the
/// bot knows is given instead. It only matters for the lines above, which are few and named.
pub fn not_a_number(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    return Ok(V::Bool(!rt::truthy(&rt::b(B::re_search, &[rt::k(K + 13 /* \\d */).clone(), rt::str(&{ let o22 = v_reply.clone(); if rt::truthy(&o22) { o22 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)));
}
static SIG_not_a_number: rt::Sig = rt::Sig { name: "not_a_number", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// The number, when the person asked for one this bot knows. None for everything else.
pub fn answer_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_again = V::Undef;
    let mut v_before = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_names = V::Undef;
    let mut v_said = V::Undef;
    let mut v_number = V::Undef;
    v_line = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o23 = v_text.clone(); if rt::truthy(&o23) { o23 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    v_again = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_ASKS_AGAIN), "search", &[v_line.clone()], &[])?));
    v_before = self::_said_before(&[v_memory.clone()])?;
    v_thing = self::_asked_about(&[v_text.clone()])?;
    if (!rt::truthy(&v_thing) && rt::truthy(&v_before)) {
        v_thing = self::_carried_thing(&[v_text.clone()])?;
    }
    if rt::truthy(&v_thing) {
        'l25: for x24 in rt::iter(&rt::g(n::G_LINES))? {
            let w26 = x24;
            let u26 = rt::unpack(&w26, 2)?;
            v_names = u26[0].clone();
            v_said = u26[1].clone();
            if !rt::truthy(&self::_names(&[v_thing.clone(), v_names.clone()])?) {
                continue 'l25;
            }
            v_number = rt::b(B::re_search, &[rt::k(K + 14 /* \\d[\\d ]{2,} */).clone(), v_said.clone()], &[])?;
            if (rt::truthy(&v_number) && rt::truthy(&self::already_said(&[rt::method(&v_number, "group", &[V::Int(0)], &[])?, v_memory.clone()])?) && !rt::truthy(&v_again)) {
                return Ok(V::None);
            }
            return Ok(v_said.clone());
        }
        'l28: for x27 in rt::iter(&rt::g(n::G_NO_NUMBER_HERE))? {
            let w29 = x27;
            let u29 = rt::unpack(&w29, 2)?;
            v_names = u29[0].clone();
            v_said = u29[1].clone();
            if rt::truthy(&self::_names(&[v_thing.clone(), v_names.clone()])?) {
                return Ok(v_said.clone());
            }
        }
    }
    if (rt::truthy(&v_before) && rt::truthy(&v_again)) {
        return Ok(v_before.clone());
    }
    return Ok(V::None);
}
static SIG_answer_for: rt::Sig = rt::Sig { name: "answer_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_LINES, rt::k(K + 15).clone());
    rt::gset(n::G_ASKS, V::tuple(vec![rt::pattern(rt::k(K + 16), &V::Int(0))?, rt::pattern(rt::k(K + 17), &V::Int(0))?, rt::pattern(rt::k(K + 18), &V::Int(0))?, rt::pattern(rt::k(K + 19), &V::Int(0))?, rt::pattern(rt::k(K + 20 /* ^(.{2,40}?)(?:'s|s)?\\s+(?:phone\\s+)?number$ */), &V::Int(0))?, rt::pattern(rt::k(K + 21 /* ^(.{2,40}?)\\s+(?:phone\\s+)?number\\s*\\?*$ */), &V::Int(0))?, rt::pattern(rt::k(K + 22), &V::Int(0))?]));
    rt::gset(n::G_NO_NUMBER_HERE, rt::k(K + 23).clone());
    rt::gset(n::G__REPEAT_TURNS, V::Int(3));
    rt::gset(n::G_AND_THE_NEXT, rt::pattern(rt::k(K + 24), &V::Int(0))?);
    rt::gset(n::G_A_BARE_NAME, rt::pattern(rt::k(K + 25 /* ^[a-z][a-z' ]{1,30}$ */), &V::Int(0))?);
    rt::gset(n::G_ASKS_AGAIN, rt::pattern(rt::k(K + 26), &V::Int(0))?);
    rt::gset(n::G__said_before, rt::def(&SIG__said_before, vec![], self::_said_before));
    rt::gset(n::G__carried_thing, rt::def(&SIG__carried_thing, vec![], self::_carried_thing));
    rt::gset(n::G__IN_FRONT, rt::pattern(rt::k(K + 27), &V::Int(0))?);
    rt::gset(n::G__BEHIND, rt::pattern(rt::k(K + 28), &V::Int(0))?);
    rt::gset(n::G__asked_about, rt::def(&SIG__asked_about, vec![], self::_asked_about));
    rt::gset(n::G__names, rt::def(&SIG__names, vec![], self::_names));
    rt::gset(n::G__replies, rt::def(&SIG__replies, vec![], self::_replies));
    rt::gset(n::G_already_said, rt::def(&SIG_already_said, vec![], self::already_said));
    rt::gset(n::G_not_a_number, rt::def(&SIG_not_a_number, vec![], self::not_a_number));
    rt::gset(n::G_answer_for, rt::def(&SIG_answer_for, vec![V::Undef, V::None], self::answer_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
