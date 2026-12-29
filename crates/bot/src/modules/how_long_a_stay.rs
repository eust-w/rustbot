//! Generated from `bot/modules/how_long_a_stay.py` by tools/py2rs.py.
//!
//! A length asked of a stay: "how long will it take" after "my mum is coming to stay".
//!
//! A visit announced is answered with a card about making a guest comfortable, and the card says
//! nothing about time. The very next line is the one a person asks about it - how long the stay is,
//! how long the visit wants - and it names no subject of its own, so the reading hands the knowledge
//! base the topic of the conversation and the same card comes back, cut to its first sentence:
//!
//!     my mum is coming to stay next week
//!       -> "Give them the best bed and plan one shared outing a day, so the flat is mainly for
//!           sleeping and everyone gets a reason to leave it. Agree meal times on the first evening
//!           and keep one evening for yourself; a week goes better when nobody is guessing."
//!     how long will it take
//!       -> "Give them the best bed and plan one shared outing a day, so the flat is mainly for
//!           sleeping and everyone gets a reason to leave it."
//!
//! The person has read that sentence already and still does not know how long anything takes. What
//! they need is either the length the chat already said ("she is here for four days") put back to
//! them with what it means for the plan, or - when the chat never said one - the question asked,
//! because the length is the thing that decides how many outings the card's advice means.
//!
//! This module only takes that one turn: a stay in the chat, a length asked with no subject of its
//! own, and a last answer that gave no length. Everything else is left as it was, which is why
//! "i want to repaint the hall" / "how long will it take" still gets the painting card's day's work,
//! and a trip ("im going to portugal in july") is not a stay and is never touched.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 455;
const K: u32 = 69633;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 35278;
    pub const G_pick: u32 = 35279;
    pub const G_PRIORITY: u32 = 35280;
    pub const G_STAY: u32 = 35281;
    pub const G_A_LENGTH: u32 = 35282;
    pub const G_A_LENGTH_SAID: u32 = 35283;
    pub const G_ASKS_A_LENGTH: u32 = 35284;
    pub const G_GENERIC: u32 = 35285;
    pub const G_A_LENGTH_REPLY: u32 = 35286;
    pub const G_ADVICE: u32 = 35287;
    pub const G_ASKS_ADVICE: u32 = 35288;
    pub const G_NO_LENGTH: u32 = 35289;
    pub const G__words: u32 = 35290;
    pub const G__the_stay: u32 = 35291;
    pub const G__the_length_said: u32 = 35292;
    pub const G__the_opening: u32 = 35293;
    pub const G__the_last_answer: u32 = 35294;
    pub const G__a_subject_of_its_own: u32 = 35295;
    pub const G_respond: u32 = 35296;
}


pub fn _words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z0-9']+ */).clone(), rt::lower(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?);
}
static SIG__words: rt::Sig = rt::Sig { name: "_words", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The line that announced the stay, or "" when the chat has none.
pub fn _the_stay(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    'l4: for x2 in rt::iter(&rt::b(B::reversed, &[{ let o3 = rt::get(&v_memory, rt::k(K + 2 /* turns */))?; if rt::truthy(&o3) { o3 } else { V::list(vec![]) } }], &[])?)? {
        v_turn = x2;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l4;
        }
        v_said = rt::str(&{ let o5 = rt::get(&v_turn, rt::k(K + 3 /* user */))?; if rt::truthy(&o5) { o5 } else { rt::k(K + 1 /*  */).clone() } });
        if rt::truthy(&rt::method(&rt::g(n::G_STAY), "search", &[v_said.clone()], &[])?) {
            return Ok(v_said.clone());
        }
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__the_stay: rt::Sig = rt::Sig { name: "_the_stay", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The length the person gave for the stay ("four days", "the weekend"), or "".
pub fn _the_length_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_found = V::Undef;
    v_found = rt::method(&rt::g(n::G_A_LENGTH), "search", &[self::_the_stay(&[v_memory.clone()])?], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if rt::truthy(&rt::method(&v_found, "group", &[V::Int(1)], &[])?) {
        return Ok(rt::lower(&rt::rem(rt::k(K + 4 /* %s %s */), &V::tuple(vec![rt::method(&v_found, "group", &[V::Int(1)], &[])?, rt::method(&v_found, "group", &[V::Int(2)], &[])?]))?)?);
    }
    return Ok(rt::lower(&rt::strip(&rt::method(&v_found, "group", &[V::Int(0)], &[])?)?)?);
}
static SIG__the_length_said: rt::Sig = rt::Sig { name: "_the_length_said", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The first sentence of a reply: the part that answers the question it was given.
pub fn _the_opening(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_cut = V::Undef;
    v_text = rt::str(&{ let o6 = v_reply.clone(); if rt::truthy(&o6) { o6 } else { rt::k(K + 1 /*  */).clone() } });
    v_cut = rt::b(B::re_search, &[rt::k(K + 5 /* [.!?](?:\\s|$) */).clone(), v_text.clone()], &[])?;
    return Ok(if rt::truthy(&v_cut) { rt::slice(&v_text, &V::None, &rt::method(&v_cut, "end", &[], &[])?, &V::None)? } else { v_text.clone() });
}
static SIG__the_opening: rt::Sig = rt::Sig { name: "_the_opening", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// The bot's last reply and the module that gave it.
pub fn _the_last_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turn = V::Undef;
    let mut v_reply = V::Undef;
    'l9: for x7 in rt::iter(&rt::b(B::reversed, &[{ let o8 = rt::get(&v_memory, rt::k(K + 2 /* turns */))?; if rt::truthy(&o8) { o8 } else { V::list(vec![]) } }], &[])?)? {
        v_turn = x7;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l9;
        }
        v_reply = rt::str(&{ let o10 = rt::get(&v_turn, rt::k(K + 6 /* bot */))?; if rt::truthy(&o10) { o10 } else { rt::k(K + 1 /*  */).clone() } });
        if rt::truthy(&v_reply) {
            return Ok(V::tuple(vec![v_reply.clone(), rt::str(&{ let o11 = rt::get(&v_turn, rt::k(K + 7 /* module */))?; if rt::truthy(&o11) { o11 } else { rt::k(K + 1 /*  */).clone() } })]));
        }
    }
    return Ok(rt::k(K + 8).clone());
}
static SIG__the_last_answer: rt::Sig = rt::Sig { name: "_the_last_answer", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Whether the length asked names something of its own ("the drive", "the crumble").
pub fn _a_subject_of_its_own(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_word = V::Undef;
    'l13: for x12 in rt::iter(&self::_words(&[v_text.clone()])?)? {
        v_word = x12;
        if (rt::contains(&rt::g(n::G_GENERIC), &v_word)? || rt::le(&V::int(rt::len(&v_word)?), &V::Int(2))?) {
            continue 'l13;
        }
        if rt::truthy(&rt::method(&v_word, "isdigit", &[], &[])?) {
            continue 'l13;
        }
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG__a_subject_of_its_own: rt::Sig = rt::Sig { name: "_a_subject_of_its_own", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The reply to a length asked of a stay in this chat, or None for every other line.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_stay = V::Undef;
    let mut v_last = V::Undef;
    let mut v_module = V::Undef;
    let mut v_length = V::Undef;
    let mut v_said = V::Undef;
    if (!rt::isa(&v_memory, &[B::dict]) || !rt::truthy(&rt::get(&v_memory, rt::k(K + 2 /* turns */))?)) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_ASKS_A_LENGTH), "search", &[rt::str(&{ let o14 = v_text.clone(); if rt::truthy(&o14) { o14 } else { rt::k(K + 1 /*  */).clone() } })], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_a_subject_of_its_own(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    v_stay = self::_the_stay(&[v_memory.clone()])?;
    if !rt::truthy(&v_stay) {
        return Ok(V::None);
    }
    let w15 = self::_the_last_answer(&[v_memory.clone()])?;
    let u15 = rt::unpack(&w15, 2)?;
    v_last = u15[0].clone();
    v_module = u15[1].clone();
    if (!rt::truthy(&v_last) || !rt::eq_str(&v_module, "answers")) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_LENGTH_SAID), "search", &[self::_the_opening(&[v_last.clone()])?], &[])?) {
        return Ok(V::None);
    }
    v_length = self::_the_length_said(&[v_memory.clone()])?;
    if rt::truthy(&v_length) {
        v_said = rt::method(&crate::compose::pick(&[rt::g(n::G_A_LENGTH_REPLY), v_memory.clone(), v_length.clone()])?, "format", &[], &[("length", v_length.clone())])?;
        return Ok(rt::add(&rt::method(&rt::slice(&v_said, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ASKS_ADVICE), "search", &[rt::str(&{ let o16 = v_text.clone(); if rt::truthy(&o16) { o16 } else { rt::k(K + 1 /*  */).clone() } })], &[])?) {
        return Ok(crate::compose::pick(&[rt::g(n::G_ADVICE), v_memory.clone(), v_stay.clone()])?);
    }
    return Ok(crate::compose::pick(&[rt::g(n::G_NO_LENGTH), v_memory.clone(), v_stay.clone()])?);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_PRIORITY, V::Int(1050));
    rt::gset(n::G_STAY, rt::pattern(rt::k(K + 10), &V::Int(2))?);
    rt::gset(n::G_A_LENGTH, rt::pattern(rt::k(K + 11), &V::Int(2))?);
    rt::gset(n::G_A_LENGTH_SAID, rt::pattern(rt::k(K + 12), &V::Int(2))?);
    rt::gset(n::G_ASKS_A_LENGTH, rt::pattern(rt::k(K + 13), &V::Int(2))?);
    rt::gset(n::G_GENERIC, rt::b(B::frozenset, &[rt::split(rt::k(K + 14))?], &[])?);
    rt::gset(n::G_A_LENGTH_REPLY, rt::k(K + 15).clone());
    rt::gset(n::G_ADVICE, rt::k(K + 16).clone());
    rt::gset(n::G_ASKS_ADVICE, rt::pattern(rt::k(K + 17), &V::Int(2))?);
    rt::gset(n::G_NO_LENGTH, rt::k(K + 18).clone());
    rt::gset(n::G__words, rt::def(&SIG__words, vec![], self::_words));
    rt::gset(n::G__the_stay, rt::def(&SIG__the_stay, vec![], self::_the_stay));
    rt::gset(n::G__the_length_said, rt::def(&SIG__the_length_said, vec![], self::_the_length_said));
    rt::gset(n::G__the_opening, rt::def(&SIG__the_opening, vec![], self::_the_opening));
    rt::gset(n::G__the_last_answer, rt::def(&SIG__the_last_answer, vec![], self::_the_last_answer));
    rt::gset(n::G__a_subject_of_its_own, rt::def(&SIG__a_subject_of_its_own, vec![], self::_a_subject_of_its_own));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
