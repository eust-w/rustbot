//! Generated from `bot/memory/not_this.py` by tools/py2rs.py.
//!
//! A line that only rules a place out is not a line about that place.
//!
//! ```
//! we want to go to italy / not rome   -> "In Rome: the Colosseum with a timed ticket, the Pantheon..."
//! im going to spain / not portugal    -> "Portugal: Lisbon for trams, tarts and the river..."
//! ```
//!
//! The person took the place back and the bot answered with the card for the place they had just
//! ruled out. It reads as if it had not heard them, and it is the one reply that cannot help: what
//! they want is somewhere else.
//!
//! `bot/compose/ruledout.py` reads the shape of a rule-out a thing arrives in - "not a series",
//! "not the chemical stuff", "its not the trap" - and every arm of it needs a determiner or a plural,
//! so a bare name slips through: "not portugal" and "not rome" name a place with no article and no
//! plural, and were read as a fresh mention of it. A name is the one kind of thing that needs no
//! determiner, so it is read here, where the store already knows which words are places
//! (`bot.memory.facts.place_value`, and the towns and countries the knowledge base has a card for).
//!
//! The reply says what is left standing: the other place the chat is on ("Spain, then - no Portugal"),
//! and when nothing else is on the table it says the place is out and asks where instead. A line that
//! names a thing that is not a place is left to the readers that know about it.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 341;
const K: u32 = 59725;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 27195;
    pub const G_pick: u32 = 27196;
    pub const G_travel: u32 = 27197;
    pub const G_facts: u32 = 27198;
    pub const G_user: u32 = 27199;
    pub const G__AFTER_THE_NAME: u32 = 27200;
    pub const G_NOT_A_PLACE: u32 = 27201;
    pub const G__BE_WILL: u32 = 27202;
    pub const G__CONTRACTIONS: u32 = 27203;
    pub const G_STANDS: u32 = 27204;
    pub const G_OUT: u32 = 27205;
    pub const G_OUT_AFTER_A_QUESTION: u32 = 27206;
    pub const G__the_place_the_chat_is_on: u32 = 27207;
    pub const G__the_name_in: u32 = 27208;
    pub const G__a_place_in_play: u32 = 27209;
    pub const G__asked_last: u32 = 27210;
    pub const G__a_place_the_chat_knows: u32 = 27211;
    pub const G__in_plain_words: u32 = 27212;
    pub const G_the_place_ruled_out: u32 = 27213;
    pub const G__the_place_ruled_out: u32 = 27214;
    pub const G_reply_for: u32 = 27215;
}


/// The place the chat holds that is not the one they ruled out, or "".
///
/// What the store keeps is the line they typed ("Go to italy"), not a name, and a name is what
/// the reply has a slot for: "So Go to italy it is, without Rome." puts a capital mid-sentence and
/// a whole sentence where "Italy" belongs. The place is named the way the knowledge base holds
/// it, and a stored line with no place in it is no place to say.
pub fn _the_place_the_chat_is_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_gone = a[1].clone();
    let mut v_held = V::Undef;
    let mut v_place = V::Undef;
    let mut v_plan = V::Undef;
    let mut v_named = V::Undef;
    v_held = V::list(vec![]);
    'l3: for x1 in rt::iter(&rt::b(B::reversed, &[{ let o2 = rt::get(&crate::memory::user(&[v_memory.clone()])?, rt::k(K + 1 /* places */))?; if rt::truthy(&o2) { o2 } else { rt::k(K + 0).clone() } }], &[])?)? {
        v_place = x1;
        if (rt::isa(&v_place, &[B::str]) && rt::truthy(&rt::strip(&v_place)?)) {
            let _ = rt::method(&v_held, "append", &[rt::strip(&v_place)?], &[])?;
        }
    }
    v_plan = rt::get(&crate::memory::user(&[v_memory.clone()])?, rt::k(K + 2 /* plan */))?;
    if (rt::isa(&v_plan, &[B::str]) && rt::truthy(&rt::strip(&v_plan)?)) {
        let _ = rt::method(&v_held, "append", &[rt::strip(&v_plan)?], &[])?;
    }
    'l5: for x4 in rt::iter(&v_held)? {
        v_place = x4;
        if rt::eq(&rt::lower(&v_place)?, &rt::lower(&v_gone)?) {
            continue 'l5;
        }
        v_named = self::_the_name_in(&[v_place.clone(), v_gone.clone()])?;
        if rt::truthy(&v_named) {
            return Ok(v_named.clone());
        }
    }
    return Ok(rt::k(K + 3 /*  */).clone());
}
static SIG__the_place_the_chat_is_on: rt::Sig = rt::Sig { name: "_the_place_the_chat_is_on", params: &["memory", "gone"], positional: 2, vararg: false, kwarg: false };

/// The place the knowledge base knows inside a stored line, or "".
pub fn _the_name_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_gone = a[1].clone();
    let mut v_whole = V::Undef;
    let mut v_found = V::Undef;
    let mut v_word = V::Undef;
    let mut v_named = V::Undef;
    v_whole = self::_a_place_the_chat_knows(&[v_said.clone()])?;
    if (rt::truthy(&v_whole) && !rt::eq(&rt::lower(&v_whole)?, &rt::lower(&v_gone)?)) {
        return Ok(v_whole.clone());
    }
    v_found = rt::k(K + 3 /*  */).clone();
    'l7: for x6 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 4 /* [a-z][a-z']* */).clone(), rt::lower(&v_said)?], &[])?)? {
        v_word = x6;
        if rt::eq(&v_word, &rt::lower(&v_gone)?) {
            continue 'l7;
        }
        v_named = self::_a_place_the_chat_knows(&[v_word.clone()])?;
        if rt::truthy(&v_named) {
            v_found = v_named.clone();
        }
    }
    return Ok(v_found.clone());
}
static SIG__the_name_in: rt::Sig = rt::Sig { name: "_the_name_in", params: &["said", "gone"], positional: 2, vararg: false, kwarg: false };

/// True when the chat is on a place, so a ruled-out place is a place they were going to.
///
/// "im going to spain" / "not portugal" is a person narrowing a trip, and the store holds Spain.
/// "i watched a film last night" / "not rome" is a place name out of nowhere: nothing in the ~chat
/// is about somewhere, and a wire reply about Rome would be about a conversation that never
/// happened, so the line is left to the readers that know what it is about.
pub fn _a_place_in_play(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_place = a[1].clone();
    let mut v_held = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_word = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_held = crate::memory::user(&[v_memory.clone()])?;
    if (rt::truthy(&rt::get(&v_held, rt::k(K + 1 /* places */))?) || rt::truthy(&rt::get(&v_held, rt::k(K + 2 /* plan */))?) || rt::truthy(&rt::get(&v_held, rt::k(K + 5 /* city */))?)) {
        return Ok(V::Bool(true));
    }
    v_turns = rt::get(&v_memory, rt::k(K + 6 /* turns */))?;
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(V::Bool(false));
    }
    'l9: for x8 in rt::iter(&rt::slice(&v_turns, &V::Int(-6), &V::None, &V::None)?)? {
        v_turn = x8;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l9;
        }
        'l11: for x10 in rt::iter(&V::tuple(vec![rt::get(&v_turn, rt::k(K + 7 /* user */))?, rt::get(&v_turn, rt::k(K + 8 /* bot */))?]))? {
            v_said = x10;
            if !rt::isa(&v_said, &[B::str]) {
                continue 'l11;
            }
            'l13: for x12 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 4 /* [a-z][a-z']* */).clone(), rt::lower(&v_said)?], &[])?)? {
                v_word = x12;
                if (!rt::eq(&v_word, &rt::lower(&v_place)?) && rt::truthy(&self::_a_place_the_chat_knows(&[v_word.clone()])?)) {
                    return Ok(V::Bool(true));
                }
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_place_in_play: rt::Sig = rt::Sig { name: "_a_place_in_play", params: &["memory", "place"], positional: 2, vararg: false, kwarg: false };

/// True when the bot's own last line asked something.
pub fn _asked_last(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_said = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 6 /* turns */))? } else { V::None };
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(V::Bool(false));
    }
    v_last = rt::index(&v_turns, &V::Int(-1))?;
    v_said = if rt::isa(&v_last, &[B::dict]) { rt::get(&v_last, rt::k(K + 8 /* bot */))? } else { V::None };
    return Ok({ let o14 = V::Bool(rt::isa(&v_said, &[B::str])); if !rt::truthy(&o14) { o14 } else { rt::method(&rt::strip(&v_said)?, "endswith", &[rt::k(K + 9 /* ? */).clone()], &[])? } });
}
static SIG__asked_last: rt::Sig = rt::Sig { name: "_asked_last", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The name written as the knowledge base holds it, or "" for a word that is no place.
pub fn _a_place_the_chat_knows(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_place = a[0].clone();
    let mut v_word = V::Undef;
    v_word = rt::lower(&rt::strip(&rt::str(&{ let o15 = v_place.clone(); if rt::truthy(&o15) { o15 } else { rt::k(K + 3 /*  */).clone() } }))?)?;
    if !rt::truthy(&v_word) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    if (rt::contains(&rt::g(crate::knowledge::travel::n::G_CITIES), &v_word)? || rt::contains(&rt::g(crate::knowledge::travel::n::G_CITY_COUNTRY), &v_word)?) {
        return Ok({ let o16 = crate::memory::facts::place_value(&[v_word.clone()])?; if rt::truthy(&o16) { o16 } else { rt::method(&v_word, "capitalize", &[], &[])? } });
    }
    if (rt::contains(&rt::b(B::set, &[rt::method(&rt::g(crate::knowledge::travel::n::G_CITY_COUNTRY), "values", &[], &[])?], &[])?, &v_word)? || rt::contains(&rt::g(crate::knowledge::travel::n::G_CAPITALS), &v_word)?) {
        return Ok(rt::method(&v_word, "capitalize", &[], &[])?);
    }
    return Ok(rt::k(K + 3 /*  */).clone());
}
static SIG__a_place_the_chat_knows: rt::Sig = rt::Sig { name: "_a_place_the_chat_knows", params: &["place"], positional: 1, vararg: false, kwarg: false };

/// The line in long form, lower case, single-spaced and with its end stop taken off.
pub fn _in_plain_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_shape = V::Undef;
    let mut v_long_form = V::Undef;
    v_line = rt::method(&rt::lower(&rt::strip(&rt::str(&{ let o17 = v_text.clone(); if rt::truthy(&o17) { o17 } else { rt::k(K + 3 /*  */).clone() } }))?)?, "replace", &[rt::k(K + 10 /* ’ */).clone(), rt::k(K + 11 /* ' */).clone()], &[])?;
    'l19: for x18 in rt::iter(&rt::g(n::G__CONTRACTIONS))? {
        let w20 = x18;
        let u20 = rt::unpack(&w20, 2)?;
        v_shape = u20[0].clone();
        v_long_form = u20[1].clone();
        v_line = rt::method(&v_shape, "sub", &[v_long_form.clone(), v_line.clone()], &[])?;
    }
    return Ok(rt::method(&rt::method(rt::k(K + 12 /*   */), "join", &[rt::split(&v_line)?], &[])?, "rstrip", &[rt::k(K + 13 /* .!, */).clone()], &[])?);
}
static SIG__in_plain_words: rt::Sig = rt::Sig { name: "_in_plain_words", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The place a line of nothing but its rejection names, or "".
pub fn the_place_ruled_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_shape = V::Undef;
    let mut v_found = V::Undef;
    let mut v_place = V::Undef;
    if !rt::isa(&v_text, &[B::str]) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_line = self::_in_plain_words(&[v_text.clone()])?;
    v_line = rt::method(&v_line, "rstrip", &[rt::k(K + 13 /* .!, */).clone()], &[])?;
    'l22: for x21 in rt::iter(&rt::g(n::G_NOT_A_PLACE))? {
        v_shape = x21;
        v_found = rt::method(&v_shape, "match", &[v_line.clone()], &[])?;
        if !rt::truthy(&v_found) {
            continue 'l22;
        }
        v_place = self::_a_place_the_chat_knows(&[rt::method(&v_found, "group", &[rt::k(K + 14 /* place */).clone()], &[])?])?;
        if rt::truthy(&v_place) {
            return Ok(v_place.clone());
        }
    }
    return Ok(rt::k(K + 3 /*  */).clone());
}
static SIG_the_place_ruled_out: rt::Sig = rt::Sig { name: "the_place_ruled_out", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The reply to a line that only rules a place out, or None.
pub fn _the_place_ruled_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_gone = V::Undef;
    let mut v_stands = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_lines = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_said_lately = V::Undef;
    let mut v_fresh = V::Undef;
    v_gone = self::the_place_ruled_out(&[v_text.clone(), v_memory.clone()])?;
    if (!rt::truthy(&v_gone) || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(V::None);
    }
    v_stands = self::_the_place_the_chat_is_on(&[v_memory.clone(), v_gone.clone()])?;
    if (!rt::truthy(&v_stands) && !rt::truthy(&self::_a_place_in_play(&[v_memory.clone(), v_gone.clone()])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&v_stands) {
        v_pool = rt::g(n::G_STANDS);
    } else {
        if rt::truthy(&self::_asked_last(&[v_memory.clone()])?) {
            v_pool = rt::g(n::G_OUT_AFTER_A_QUESTION);
        } else {
            v_pool = rt::g(n::G_OUT);
        }
    }
    v_lines = V::list({ let mut l23: Vec<V> = Vec::new();
    for x24 in rt::iter(&v_pool)? {
    let v_shape = x24;
    l23.push(rt::method(&v_shape, "format", &[], &[("place", v_stands.clone()), ("gone", v_gone.clone())])?);
    }
l23 });
    v_turns = if rt::isa(&rt::get(&v_memory, rt::k(K + 6 /* turns */))?, &[B::list]) { rt::get(&v_memory, rt::k(K + 6 /* turns */))? } else { V::list(vec![]) };
    v_said_lately = V::set({ let mut t25 = rt::Set::default();
    for x26 in rt::iter(&rt::slice(&v_turns, &V::Int(-4), &V::None, &V::None)?)? {
    let v_turn = x26;
    if !(rt::isa(&v_turn, &[B::dict]) && rt::isa(&rt::get(&v_turn, rt::k(K + 8 /* bot */))?, &[B::str])) { continue; }
    let y25 = rt::get(&v_turn, rt::k(K + 8 /* bot */))?;
    rt::set_put(&mut t25, y25)?;
    }
t25 });
    v_fresh = { let o27 = V::list({ let mut l28: Vec<V> = Vec::new();
    for x29 in rt::iter(&v_lines)? {
    let v_line = x29;
    if !!rt::contains(&v_said_lately, &v_line)? { continue; }
    l28.push(v_line.clone());
    }
l28 }); if rt::truthy(&o27) { o27 } else { v_lines.clone() } };
    return Ok(crate::compose::pick(&[v_fresh.clone(), v_memory.clone(), rt::str(&{ let o30 = v_text.clone(); if rt::truthy(&o30) { o30 } else { rt::k(K + 3 /*  */).clone() } })])?);
}
static SIG__the_place_ruled_out: rt::Sig = rt::Sig { name: "_the_place_ruled_out", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The reply to a line that only rules a place out, or a thing said again with "still", or None.
///
/// Both readings are the store's before any card is opened, and the store asks this reader first,
/// so they are answered here in one call. The still reading is `bot.memory.tried`'s: it is a
/// follow-up on the chat's own thing, and the one word the line carries ("cold", "freezing")
/// must not open a card about something else.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_ruled_out = V::Undef;
    v_ruled_out = self::_the_place_ruled_out(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_ruled_out) {
        return Ok(v_ruled_out.clone());
    }
    let _ = rt::import_from(crate::memory::ID, "tried")?;
    return Ok(crate::memory::tried::reply_for(&[v_text.clone(), v_memory.clone()])?);
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_travel, rt::import_from(crate::knowledge::ID, "travel")?);
    rt::gset(n::G_facts, rt::import_from(crate::memory::ID, "facts")?);
    rt::gset(n::G_user, rt::import_from(crate::memory::ID, "user")?);
    rt::gset(n::G__AFTER_THE_NAME, rt::k(K + 15 /* (?:\\s*,?\\s*(?:then|though|after all|actually|really))? */).clone());
    rt::gset(n::G_NOT_A_PLACE, V::tuple(vec![rt::pattern(&rt::add(&rt::add(rt::k(K + 16), &rt::g_checked(n::G__AFTER_THE_NAME, "_AFTER_THE_NAME")?)?, rt::k(K + 17 /* $ */))?, &V::Int(0))?, rt::pattern(&rt::add(&rt::add(rt::k(K + 18), &rt::g_checked(n::G__AFTER_THE_NAME, "_AFTER_THE_NAME")?)?, rt::k(K + 17 /* $ */))?, &V::Int(0))?, rt::pattern(&rt::add(&rt::add(rt::k(K + 19), &rt::g_checked(n::G__AFTER_THE_NAME, "_AFTER_THE_NAME")?)?, rt::k(K + 17 /* $ */))?, &V::Int(0))?, rt::pattern(rt::k(K + 20), &V::Int(0))?, rt::pattern(&rt::add(&rt::add(rt::k(K + 21), &rt::g_checked(n::G__AFTER_THE_NAME, "_AFTER_THE_NAME")?)?, rt::k(K + 17 /* $ */))?, &V::Int(0))?]));
    rt::gset(n::G__BE_WILL, rt::k(K + 22 /* are|is|were|was|do|does|did|could|would|should|will|can|must */).clone());
    rt::gset(n::G__CONTRACTIONS, V::tuple(vec![V::tuple(vec![rt::pattern(rt::k(K + 23 /* \\b(we|i|they|he|she|it|you)(?:'re|re)\\b */), &V::Int(0))?, rt::k(K + 24 /* \\1 are */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 25 /* \\b(i)(?:'m|m)\\b */), &V::Int(0))?, rt::k(K + 26 /* \\1 am */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 27 /* \\b(we|i|they|he|she|it)(?:'s|s)\\b */), &V::Int(0))?, rt::k(K + 28 /* \\1 is */).clone()]), V::tuple(vec![rt::pattern(&rt::add(&rt::add(rt::k(K + 29 /* \\b( */), &rt::g_checked(n::G__BE_WILL, "_BE_WILL")?)?, rt::k(K + 30 /* )n'?t\\b */))?, &V::Int(0))?, rt::k(K + 31 /* \\1 not */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 32 /* \\baint\\b */), &V::Int(0))?, rt::k(K + 33 /* is not */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 34 /* \\bim\\b */), &V::Int(0))?, rt::k(K + 35 /* i am */).clone()])]));
    rt::gset(n::G_STANDS, rt::k(K + 36).clone());
    rt::gset(n::G_OUT, rt::k(K + 37).clone());
    rt::gset(n::G_OUT_AFTER_A_QUESTION, rt::k(K + 38).clone());
    rt::gset(n::G__the_place_the_chat_is_on, rt::def(&SIG__the_place_the_chat_is_on, vec![], self::_the_place_the_chat_is_on));
    rt::gset(n::G__the_name_in, rt::def(&SIG__the_name_in, vec![], self::_the_name_in));
    rt::gset(n::G__a_place_in_play, rt::def(&SIG__a_place_in_play, vec![], self::_a_place_in_play));
    rt::gset(n::G__asked_last, rt::def(&SIG__asked_last, vec![], self::_asked_last));
    rt::gset(n::G__a_place_the_chat_knows, rt::def(&SIG__a_place_the_chat_knows, vec![], self::_a_place_the_chat_knows));
    rt::gset(n::G__in_plain_words, rt::def(&SIG__in_plain_words, vec![], self::_in_plain_words));
    rt::gset(n::G_the_place_ruled_out, rt::def(&SIG_the_place_ruled_out, vec![], self::the_place_ruled_out));
    rt::gset(n::G__the_place_ruled_out, rt::def(&SIG__the_place_ruled_out, vec![], self::_the_place_ruled_out));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![], self::reply_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
