//! Generated from `bot/memory/holds.py` by tools/py2rs.py.
//!
//! The earlier turns: one check for "was this said before the line I am answering?".
//!
//! A loan, not a home. `bot/memory/prior.py` (#12130) is where this check is going for the whole
//! swarm, and this reading folds onto it the day it lands - so this file keeps the smallest set of
//! names that reading needs, and it is deliberately called `holds` rather than `earlier` so it does
//! not take the path another branch is landing the same idea on.
//!
//! Every memory-based reply asks the same question first - did the chat already hold this, or is
//! this the first line? - and until now each module answered it for itself, with its own walk over
//! `memory["turns"]`. The walks drifted: one took `turns[-1]`, another `turns[-3:]`, a third forgot
//! that a turn may not be a dict, and a fourth read a name out of the store without knowing whether
//! the line it came from was the one being answered or one from earlier.
//!
//! So the question has one home. A reply that recalls something asks this module:
//!
//!     from bot.memory import holds as earlier
//!
//!     if not earlier.there_is_one(memory):
//!         return None            # nothing has been said yet: there is nothing to recall
//!     line = earlier.the_line(memory, MY_PATTERN)     # the earlier line that says it, or ""
//!     if earlier.says(memory, name):
//!         ...                    # the name came from the chat, not from this line
//!
//! The turns here are the turns that came *before* the line being answered: the runtime appends the
//! current turn after the modules have replied, so `memory["turns"]` is already only the earlier
//! ones - and this module is the one place that says so, so a module that recalls can stop worrying
//! about where the current line sits.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 324;
const K: u32 = 58605;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 26341;
    pub const G_turns: u32 = 26342;
    pub const G_there_is_one: u32 = 26343;
    pub const G_lines: u32 = 26344;
    pub const G_the_bot_lines: u32 = 26345;
    pub const G_last_reply: u32 = 26346;
    pub const G_last_module: u32 = 26347;
    pub const G_recent: u32 = 26348;
    pub const G_says: u32 = 26349;
    pub const G_the_line: u32 = 26350;
    pub const G_the_last_line: u32 = 26351;
}


/// The turns before this one, oldest first, every one a dict.
pub fn turns(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_held = V::Undef;
    v_held = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 0 /* turns */))? } else { V::None };
    if !rt::isa(&v_held, &[B::list]) {
        return Ok(V::list(vec![]));
    }
    return Ok(V::list({ let mut l1: Vec<V> = Vec::new();
    for x2 in rt::iter(&v_held)? {
    let v_one = x2;
    if !rt::isa(&v_one, &[B::dict]) { continue; }
    l1.push(v_one.clone());
    }
l1 }));
}
static SIG_turns: rt::Sig = rt::Sig { name: "turns", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Whether the chat has an earlier turn at all.
///
/// A reply that says it remembers something, or says back what the person told it, cannot be
/// right on the first line: there is nothing before it to remember.
pub fn there_is_one(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    return Ok(V::Bool(rt::truthy(&self::turns(&[v_memory.clone()])?)));
}
static SIG_there_is_one: rt::Sig = rt::Sig { name: "there_is_one", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// What the person said, before this line, oldest first, each one tidied to one line.
pub fn lines(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    v_said = V::list(vec![]);
    'l4: for x3 in rt::iter(&self::turns(&[v_memory.clone()])?)? {
        v_turn = x3;
        v_line = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::str(&{ let o5 = rt::get(&v_turn, rt::k(K + 3 /* user */))?; if rt::truthy(&o5) { o5 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?;
        if rt::truthy(&v_line) {
            let _ = rt::method(&v_said, "append", &[v_line.clone()], &[])?;
        }
    }
    return Ok(v_said.clone());
}
static SIG_lines: rt::Sig = rt::Sig { name: "lines", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// What the bot said before this line, oldest first.
pub fn the_bot_lines(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    v_said = V::list(vec![]);
    'l7: for x6 in rt::iter(&self::turns(&[v_memory.clone()])?)? {
        v_turn = x6;
        v_line = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::str(&{ let o8 = rt::get(&v_turn, rt::k(K + 4 /* bot */))?; if rt::truthy(&o8) { o8 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?;
        if rt::truthy(&v_line) {
            let _ = rt::method(&v_said, "append", &[v_line.clone()], &[])?;
        }
    }
    return Ok(v_said.clone());
}
static SIG_the_bot_lines: rt::Sig = rt::Sig { name: "the_bot_lines", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The bot's last line, or "" at the start of a chat.
pub fn last_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_held = V::Undef;
    v_held = self::the_bot_lines(&[v_memory.clone()])?;
    return Ok(if rt::truthy(&v_held) { rt::index(&v_held, &V::Int(-1))? } else { rt::k(K + 2 /*  */).clone() });
}
static SIG_last_reply: rt::Sig = rt::Sig { name: "last_reply", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The module that answered the last line, or "" at the start of a chat.
pub fn last_module(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_held = V::Undef;
    v_held = self::turns(&[v_memory.clone()])?;
    return Ok(if rt::truthy(&v_held) { rt::str(&{ let o9 = rt::get(&rt::index(&v_held, &V::Int(-1))?, rt::k(K + 5 /* module */))?; if rt::truthy(&o9) { o9 } else { rt::k(K + 2 /*  */).clone() } }) } else { rt::k(K + 2 /*  */).clone() });
}
static SIG_last_module: rt::Sig = rt::Sig { name: "last_module", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The last `n` turns as text, the person's line and the bot's answer, in order.
pub fn recent(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_n = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_key = V::Undef;
    let mut v_part = V::Undef;
    v_said = V::list(vec![]);
    'l11: for x10 in rt::iter(&rt::slice(&self::turns(&[v_memory.clone()])?, &rt::neg(&v_n)?, &V::None, &V::None)?)? {
        v_turn = x10;
        'l13: for x12 in rt::iter(rt::k(K + 6))? {
            v_key = x12;
            v_part = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::str(&{ let o14 = rt::get(&v_turn, &v_key)?; if rt::truthy(&o14) { o14 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?;
            if rt::truthy(&v_part) {
                let _ = rt::method(&v_said, "append", &[v_part.clone()], &[])?;
            }
        }
    }
    return Ok(rt::method(rt::k(K + 1 /*   */), "join", &[v_said.clone()], &[])?);
}
static SIG_recent: rt::Sig = rt::Sig { name: "recent", params: &["memory", "n"], positional: 2, vararg: false, kwarg: false };

/// Whether an earlier line of theirs names this word, as a word.
pub fn says(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_word = a[1].clone();
    let mut v_pattern = V::Undef;
    v_word = rt::lower(&rt::strip(&rt::str(&{ let o15 = v_word.clone(); if rt::truthy(&o15) { o15 } else { rt::k(K + 2 /*  */).clone() } }))?)?;
    if !rt::truthy(&v_word) {
        return Ok(V::Bool(false));
    }
    v_pattern = rt::b(B::re_compile, &[rt::add(&rt::add(rt::k(K + 7 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 7 /* \\b */))?, V::Int(2)], &[])?;
    return Ok(V::Bool({ let mut r16 = false;
    'g16: for x17 in rt::iter(&self::lines(&[v_memory.clone()])?)? {
    let v_line = x17;
    if rt::truthy(&rt::method(&v_pattern, "search", &[v_line.clone()], &[])?) { r16 = true; break 'g16; }
    }
r16 }));
}
static SIG_says: rt::Sig = rt::Sig { name: "says", params: &["memory", "word"], positional: 2, vararg: false, kwarg: false };

/// The first earlier line of theirs that matches `pattern`, or "" when none does.
pub fn the_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_pattern = a[1].clone();
    let mut v_line = V::Undef;
    'l19: for x18 in rt::iter(&self::lines(&[v_memory.clone()])?)? {
        v_line = x18;
        if rt::truthy(&rt::method(&v_pattern, "search", &[v_line.clone()], &[])?) {
            return Ok(v_line.clone());
        }
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG_the_line: rt::Sig = rt::Sig { name: "the_line", params: &["memory", "pattern"], positional: 2, vararg: false, kwarg: false };

/// The most recent earlier line of theirs that matches `pattern`, or "".
pub fn the_last_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_pattern = a[1].clone();
    let mut v_line = V::Undef;
    'l21: for x20 in rt::iter(&rt::b(B::reversed, &[self::lines(&[v_memory.clone()])?], &[])?)? {
        v_line = x20;
        if rt::truthy(&rt::method(&v_pattern, "search", &[v_line.clone()], &[])?) {
            return Ok(v_line.clone());
        }
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG_the_last_line: rt::Sig = rt::Sig { name: "the_last_line", params: &["memory", "pattern"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_turns, rt::def(&SIG_turns, vec![], self::turns));
    rt::gset(n::G_there_is_one, rt::def(&SIG_there_is_one, vec![], self::there_is_one));
    rt::gset(n::G_lines, rt::def(&SIG_lines, vec![], self::lines));
    rt::gset(n::G_the_bot_lines, rt::def(&SIG_the_bot_lines, vec![], self::the_bot_lines));
    rt::gset(n::G_last_reply, rt::def(&SIG_last_reply, vec![], self::last_reply));
    rt::gset(n::G_last_module, rt::def(&SIG_last_module, vec![], self::last_module));
    rt::gset(n::G_recent, rt::def(&SIG_recent, vec![V::Undef, V::Int(3)], self::recent));
    rt::gset(n::G_says, rt::def(&SIG_says, vec![], self::says));
    rt::gset(n::G_the_line, rt::def(&SIG_the_line, vec![], self::the_line));
    rt::gset(n::G_the_last_line, rt::def(&SIG_the_last_line, vec![], self::the_last_line));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
