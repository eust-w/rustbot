//! Generated from `bot/modules/talkto.py` by tools/py2rs.py.
//!
//! Somebody asks this bot for its ear and names the thing: an answer, not a shrug.
//!
//! "can you talk to me about my anxiety" was answered with the search hedge ("I don't know enough to
//! answer that honestly. A search should sort you out quickly") and "can you help me think about my
//! options" with "I'm not sure about that one, sorry - I'd rather not guess": two ways of telling a
//! person to go and look it up, when what they asked for was to talk it through. The bot cannot know
//! their anxiety, but it can do the one thing asked for, so the reply is a yes in a few words and the
//! question that starts it (bot/compose/talkto.py, STYLE.md "Not knowing, honestly" and its one short
//! question).
//!
//! Nothing that answers the line is displaced, and that is declared rather than hoped for (the routing
//! contract, tests/test_routing_contract.py). `ANSWERS_INSTEAD` says the line read whole is small talk
//! - somebody asking for the bot's ear - so the small-talk entries do not answer it on a word of their
//! key. `DEFERS_TO` says the rest: every entry that answers the thing named keeps the turn, because a
//! card knows more than an opener does - "can we talk about my mum" is the carers card, "can you help
//! me think about my options for childcare" the cost of nursery. And the composer's own route to a
//! person is a better answer than an opener too: "can you help me think about my tax" already names
//! Citizens Advice, and that survives (see `_the_composer_says_a_route`).

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 490;
const K: u32 = 73106;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 38855;
    pub const G_talkto: u32 = 38856;
    pub const G_urgent: u32 = 38857;
    pub const G_WHO_TO_ASK: u32 = 38858;
    pub const G_find_entry: u32 = 38859;
    pub const G_PRIORITY: u32 = 38860;
    pub const G_ANSWERS_INSTEAD: u32 = 38861;
    pub const G__A_GENERIC_OPENER: u32 = 38862;
    pub const G__ROUTES: u32 = 38863;
    pub const G__the_entry_for: u32 = 38864;
    pub const G_DEFERS_TO: u32 = 38865;
    pub const G__A_LIFE_AT_RISK: u32 = 38866;
    pub const G__the_entry_the_line_reached: u32 = 38867;
    pub const G__is_the_opener: u32 = 38868;
    pub const G__a_route_is_named: u32 = 38869;
    pub const G__the_composer_says_a_route: u32 = 38870;
    pub const G_respond: u32 = 38871;
}


/// The entry the line's own words reach, or None when nothing fits.
///
/// Asked about the line `bot/compose/talkto.py` read, with the named day taken out, because the
/// lookup has to see the thing named and nothing else: "can we talk tomorrow about my mum" reaches
/// the carers card only once "tomorrow" is out of the way, and with it in the lookup found the
/// small-talk opener instead and this module took a turn the card answers better.
pub fn _the_entry_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    let r1: Result<(), rt::Exc> = 't1: {
        v_text = rt::tr!('t1, crate::compose::talkto::the_line_as_read(&[v_text.clone()]));
        Ok(())
    };
    if let Err(e1) = r1 {
        {
            v_text = v_text.clone();
        }
    }
    v_words = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&{ let o2 = v_text.clone(); if rt::truthy(&o2) { o2 } else { rt::k(K + 1 /*  */).clone() } })?)?], &[])?;
    if !rt::truthy(&v_words) {
        return Ok(V::None);
    }
    let r3: Result<(), rt::Exc> = 't3: {
        return Ok(rt::tr!('t3, crate::knowledge::lookup::find(&[{ let mut d4 = rt::Dict::default();
rt::tr!('t3, rt::dict_put(&mut d4, rt::k(K + 2 /* clean */).clone(), v_words.clone()));
rt::tr!('t3, rt::dict_put(&mut d4, rt::k(K + 3 /* words */).clone(), rt::tr!('t3, rt::split(&v_words))));
V::dict(d4) }, V::None, V::None, V::Bool(false)])));
        Ok(())
    };
    if let Err(e3) = r3 {
        {
            return Ok(V::None);
        }
    }
    unreachable!();
}
static SIG__the_entry_for: rt::Sig = rt::Sig { name: "_the_entry_for", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Yes for every entry that answers the line: the opener row is the one exception.
///
/// A card about the thing named is a better answer than an opener about it, so it keeps the turn.
/// The small-talk opener is not: it matched the word "about", and its advice is for somebody
/// standing in a queue next to a stranger. That row alone does not keep the turn, or the yes never
/// reaches the person who asked for it.
pub fn DEFERS_TO(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_found = V::Undef;
    v_found = self::_the_entry_for(&[v_text.clone()])?;
    return Ok(V::Bool((rt::is_none(&v_found) || !rt::contains(&rt::g(n::G__A_GENERIC_OPENER), &rt::getattr(&v_found, "id")?)?)));
}
static SIG_DEFERS_TO: rt::Sig = rt::Sig { name: "DEFERS_TO", params: &["reply", "text"], positional: 2, vararg: false, kwarg: false };

/// The entry the understanding engine's reading reaches, or None.
pub fn _the_entry_the_line_reached(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = V::Undef;
    v_understood = rt::get(&v_memory, rt::k(K + 4 /* understood */))?;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::None);
    }
    let r5: Result<(), rt::Exc> = 't5: {
        return Ok(rt::tr!('t5, crate::knowledge::lookup::find(&[v_understood.clone(), V::None, V::None, V::Bool(false)])));
        Ok(())
    };
    if let Err(e5) = r5 {
        {
            return Ok(V::None);
        }
    }
    unreachable!();
}
static SIG__the_entry_the_line_reached: rt::Sig = rt::Sig { name: "_the_entry_the_line_reached", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the only thing the line reached is the small-talk opener row.
pub fn _is_the_opener(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_entry = a[0].clone();
    return Ok(V::Bool((!rt::is_none(&v_entry) && rt::contains(&rt::g(n::G__A_GENERIC_OPENER), &rt::getattr(&v_entry, "id")?)?)));
}
static SIG__is_the_opener: rt::Sig = rt::Sig { name: "_is_the_opener", params: &["entry"], positional: 1, vararg: false, kwarg: false };

pub fn _a_route_is_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::strip(&{ let o6 = v_reply.clone(); if rt::truthy(&o6) { o6 } else { rt::k(K + 1 /*  */).clone() } })?;
    return Ok(V::Bool((rt::truthy(&v_said) && { let mut r9 = false;
    'g9: for x10 in rt::iter(&rt::g(n::G__ROUTES))? {
    let v_who = x10;
    if rt::truthy(&rt::method(&v_said, "startswith", &[v_who.clone()], &[])?) { r9 = true; break 'g9; }
    }
r9 })));
}
static SIG__a_route_is_named: rt::Sig = rt::Sig { name: "_a_route_is_named", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// True when the composer's own reply to this line names somebody to ask.
pub fn _the_composer_says_a_route(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let _ = rt::import_from(crate::modules::ID, "greeting")?;
    let r11: Result<(), rt::Exc> = 't11: {
        v_said = rt::tr!('t11, rt::call(&rt::g(crate::modules::greeting::n::G_respond), &[v_text.clone(), rt::tr!('t11, rt::b(B::dict, &[v_memory.clone()], &[]))], &[]));
        Ok(())
    };
    if let Err(e11) = r11 {
        {
            return Ok(V::Bool(false));
        }
    }
    return Ok(self::_a_route_is_named(&[v_said.clone()])?);
}
static SIG__the_composer_says_a_route: rt::Sig = rt::Sig { name: "_the_composer_says_a_route", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The yes and the one question, or None for every other line.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_entry = V::Undef;
    let mut v_found = V::Undef;
    let mut v_understood = V::Undef;
    let mut v_clean = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        v_memory = V::dict(rt::Dict::default());
    }
    if rt::truthy(&crate::compose::urgent::reply_for(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_LIFE_AT_RISK), "search", &[v_text.clone()], &[])?) {
        return Ok(V::None);
    }
    v_entry = self::_the_entry_the_line_reached(&[v_memory.clone()])?;
    if (!rt::is_none(&v_entry) && !rt::truthy(&self::_is_the_opener(&[v_entry.clone()])?)) {
        return Ok(V::None);
    }
    if rt::is_none(&v_entry) {
        v_found = self::_the_entry_for(&[v_text.clone()])?;
        if (!rt::is_none(&v_found) && !rt::truthy(&self::_is_the_opener(&[v_found.clone()])?)) {
            return Ok(V::None);
        }
    }
    if (!rt::truthy(&self::_is_the_opener(&[v_entry.clone()])?) && rt::truthy(&self::_the_composer_says_a_route(&[v_text.clone(), v_memory.clone()])?)) {
        return Ok(V::None);
    }
    v_understood = rt::get(&v_memory, rt::k(K + 4 /* understood */))?;
    v_clean = if rt::isa(&v_understood, &[B::dict]) { rt::get(&v_understood, rt::k(K + 2 /* clean */))? } else { rt::k(K + 1 /*  */).clone() };
    return Ok({ let o13 = crate::compose::talkto::answer_for(&[{ let o14 = v_clean.clone(); if rt::truthy(&o14) { o14 } else { v_text.clone() } }, v_memory.clone()])?; if rt::truthy(&o13) { o13 } else { V::None } });
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_talkto, rt::import_from(crate::compose::ID, "talkto")?);
    rt::gset(n::G_urgent, rt::import_from(crate::compose::ID, "urgent")?);
    rt::gset(n::G_WHO_TO_ASK, rt::import_from(crate::compose::fallback_data::ID, "WHO_TO_ASK")?);
    rt::gset(n::G_find_entry, rt::import_from(crate::knowledge::lookup::ID, "find")?);
    rt::gset(n::G_PRIORITY, V::Int(-500));
    rt::gset(n::G_ANSWERS_INSTEAD, rt::k(K + 5).clone());
    rt::gset(n::G__A_GENERIC_OPENER, rt::b(B::frozenset, &[rt::k(K + 6).clone()], &[])?);
    rt::gset(n::G__ROUTES, rt::b(B::tuple, &[rt::b(B::sorted, &[V::set({ let mut t15 = rt::Set::default();
    for x16 in rt::iter(&rt::g_checked(n::G_WHO_TO_ASK, "WHO_TO_ASK")?)? {
    let u17 = rt::unpack(&x16, 2)?;
    let v__ = u17[0].clone();
    let v_who = u17[1].clone();
    let y15 = v_who.clone();
    rt::set_put(&mut t15, y15)?;
    }
t15 })], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?);
    rt::gset(n::G__the_entry_for, rt::def(&SIG__the_entry_for, vec![], self::_the_entry_for));
    rt::gset(n::G_DEFERS_TO, rt::def(&SIG_DEFERS_TO, vec![], self::DEFERS_TO));
    rt::gset(n::G__A_LIFE_AT_RISK, rt::pattern(rt::k(K + 7), &V::Int(2))?);
    rt::gset(n::G__the_entry_the_line_reached, rt::def(&SIG__the_entry_the_line_reached, vec![], self::_the_entry_the_line_reached));
    rt::gset(n::G__is_the_opener, rt::def(&SIG__is_the_opener, vec![], self::_is_the_opener));
    rt::gset(n::G__a_route_is_named, rt::def(&SIG__a_route_is_named, vec![], self::_a_route_is_named));
    rt::gset(n::G__the_composer_says_a_route, rt::def(&SIG__the_composer_says_a_route, vec![], self::_the_composer_says_a_route));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
