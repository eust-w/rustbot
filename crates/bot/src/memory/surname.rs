//! Generated from `bot/memory/surname.py` by tools/py2rs.py.
//!
//! The family name a person gives, and the ask that wants it back.
//!
//! The store keeps one name for a person, and it is the name they want to be called: "my name is
//! sam" and "call me sam" both file `Sam`. A family name is a second name and not that one, so it is
//! kept on its own. Without it, "my last name is okafor" was filed as nothing at all and the ask a
//! turn later, "whats my surname", came back "What's your surname? You've not said, so only you know"
//!
//! - a fact the chat had just been given, said back as a fact it never had.
//!
//! Two rules hold the reading together:
//!
//! * a surname is filed only when the line says the word is one - "my last name is okafor",
//!   "surname: okafor", "our family name is nguyen". A bare word after "i am" is a first name, and
//!   the store already reads those; guessing here would move a first name into the wrong slot.
//! * the ask is answered only when the line asks for their own family name and is not a how-to.
//!   "how do i change my surname" is a question about the world (a deed poll, a marriage, a form)
//!   and belongs to whoever answers those, so a verb of that kind takes the line away from here.
//!
//! Everything else returns None and leaves the line exactly as it was.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 381;
const K: u32 = 63826;

/// Where this module keeps its names.
pub mod n {
    pub const G_random: u32 = 30375;
    pub const G_re: u32 = 30376;
    pub const G_A_SURNAME_WORD: u32 = 30377;
    pub const G_SAYS_A_SURNAME: u32 = 30378;
    pub const G_NAME_PARTS: u32 = 30379;
    pub const G_DESCRIBES_A_NAME: u32 = 30380;
    pub const G_NEVER_A_NAME: u32 = 30381;
    pub const G_LOWER_PARTS: u32 = 30382;
    pub const G_THE_NAME_WORD: u32 = 30383;
    pub const G_ASKS_THE_SURNAME: u32 = 30384;
    pub const G_NOT_THE_ASK: u32 = 30385;
    pub const G_THEIR_OWN: u32 = 30386;
    pub const G__vary: u32 = 30387;
    pub const G__the_name_they_said: u32 = 30388;
    pub const G_the_surname: u32 = 30389;
    pub const G__given_one: u32 = 30390;
    pub const G_observe: u32 = 30391;
    pub const G__asks_for_it: u32 = 30392;
    pub const G_ASKS_THE_FIRST: u32 = 30393;
    pub const G_ASKS_THE_FULL: u32 = 30394;
    pub const G__the_first_name: u32 = 30395;
    pub const G_a_note: u32 = 30396;
    pub const G_ASKS_AGAIN: u32 = 30397;
    pub const G_POINTS_BACK: u32 = 30398;
    pub const G__the_lines_before: u32 = 30399;
    pub const G_a_follow_up: u32 = 30400;
    pub const G_there_is_a_chat: u32 = 30401;
    pub const G_reply_for: u32 = 30402;
    pub const G__plain: u32 = 30403;
    pub const G__the_full_name: u32 = 30404;
    pub const G__the_first_name_reply: u32 = 30405;
}


/// A choice that does not repeat the last thing the bot said.
pub fn _vary(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_options = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_recent = V::Undef;
    let mut v_fresh = V::Undef;
    v_turns = { let o1 = rt::get(&v_memory, rt::k(K + 0 /* turns */))?; if rt::truthy(&o1) { o1 } else { V::list(vec![]) } };
    v_recent = V::set({ let mut t2 = rt::Set::default();
    for x3 in rt::iter(&rt::slice(&v_turns, &V::Int(-5), &V::None, &V::None)?)? {
    let v_turn = x3;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    let y2 = rt::get(&v_turn, rt::k(K + 1 /* bot */))?;
    rt::set_put(&mut t2, y2)?;
    }
t2 });
    v_fresh = { let o4 = V::list({ let mut l5: Vec<V> = Vec::new();
    for x6 in rt::iter(&v_options)? {
    let v_option = x6;
    if !!rt::contains(&v_recent, &v_option)? { continue; }
    l5.push(v_option.clone());
    }
l5 }); if rt::truthy(&o4) { o4 } else { rt::b(B::list, &[v_options.clone()], &[])? } };
    return Ok(rt::method(&rt::b(B::random_Random, &[V::int(rt::len(&v_turns)?)], &[])?, "choice", &[v_fresh.clone()], &[])?);
}
static SIG__vary: rt::Sig = rt::Sig { name: "_vary", params: &["options", "memory"], positional: 2, vararg: false, kwarg: false };

/// The name the way it is written: "okafor" -> "Okafor", "van der berg" -> "van der Berg",
/// "o'brien" -> "O'Brien". A particle stays in lower case unless it is the first word, and the
/// letter after an apostrophe is a name's own capital.
pub fn _the_name_they_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_parts = V::Undef;
    let mut v_written = V::Undef;
    let mut v_index = V::Undef;
    let mut v_part = V::Undef;
    let mut v_said = V::Undef;
    v_parts = rt::split(&rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::str(&{ let o7 = v_word.clone(); if rt::truthy(&o7) { o7 } else { rt::k(K + 3 /*  */).clone() } }))?], &[])?)?;
    if !rt::truthy(&v_parts) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_written = V::list(vec![]);
    'l9: for x8 in rt::iter(&rt::b(B::enumerate, &[v_parts.clone()], &[])?)? {
        let w10 = x8;
        let u10 = rt::unpack(&w10, 2)?;
        v_index = u10[0].clone();
        v_part = u10[1].clone();
        if (rt::contains(&rt::g(n::G_LOWER_PARTS), &rt::lower(&v_part)?)? && rt::lt(&v_index, &rt::sub(&V::int(rt::len(&v_parts)?), &V::Int(1))?)?) {
            let _ = rt::method(&v_written, "append", &[rt::lower(&v_part)?], &[])?;
        } else {
            let _ = rt::method(&v_written, "append", &[rt::add(&rt::method(&rt::slice(&v_part, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_part, &V::Int(1), &V::None, &V::None)?)?], &[])?;
        }
    }
    v_said = rt::method(rt::k(K + 2 /*   */), "join", &[v_written.clone()], &[])?;
    return Ok(rt::b(B::re_sub, &[rt::k(K + 4 /* (['\\u2019])([a-z]) */).clone(), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["m"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_m = a[0].clone();
    Ok(rt::add(&rt::method(&v_m, "group", &[V::Int(1)], &[])?, &rt::method(&rt::method(&v_m, "group", &[V::Int(2)], &[])?, "upper", &[], &[])?)?)
}) }, v_said.clone()], &[])?);
}
static SIG__the_name_they_said: rt::Sig = rt::Sig { name: "_the_name_they_said", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The family name this chat was told, or "".
pub fn the_surname(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_held = V::Undef;
    let mut v_said = V::Undef;
    v_held = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 5 /* user */))? } else { V::None };
    if !rt::isa(&v_held, &[B::dict]) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_said = rt::get(&v_held, rt::k(K + 6 /* surname */))?;
    return Ok(if rt::isa(&v_said, &[B::str]) { rt::strip(&v_said)? } else { rt::k(K + 3 /*  */).clone() });
}
static SIG_the_surname: rt::Sig = rt::Sig { name: "the_surname", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The family name the line gives, or "" when the line gives none.
pub fn _given_one(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_name = V::Undef;
    let mut v_first = V::Undef;
    let mut v_low = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_word = V::Undef;
    'l13: for x11 in rt::iter(&rt::method(&rt::g(n::G_SAYS_A_SURNAME), "finditer", &[rt::str(&{ let o12 = v_text.clone(); if rt::truthy(&o12) { o12 } else { rt::k(K + 3 /*  */).clone() } })], &[])?)? {
        v_match = x11;
        v_name = rt::method(&v_match, "group", &[rt::k(K + 7 /* name */).clone()], &[])?;
        v_first = rt::index(&rt::split(&v_name)?, &V::Int(0))?;
        v_low = rt::lower(&rt::strip(&v_first)?)?;
        if (!rt::truthy(&v_low) || rt::contains(&rt::g(n::G_DESCRIBES_A_NAME), &v_low)? || rt::contains(&rt::g(n::G_NEVER_A_NAME), &v_low)? || rt::lt(&V::int(rt::len(&v_low)?), &V::Int(2))?) {
            continue 'l13;
        }
        v_parts = V::list(vec![v_first.clone()]);
        'l15: for x14 in rt::iter(&rt::slice(&rt::split(&v_name)?, &V::Int(1), &V::None, &V::None)?)? {
            v_word = x14;
            if (rt::contains(&rt::g(n::G_NAME_PARTS), &rt::lower(&v_word)?)? || rt::truthy(&rt::method(&rt::slice(&v_word, &V::None, &V::Int(1), &V::None)?, "isupper", &[], &[])?) || (rt::contains(&rt::g(n::G_NAME_PARTS), &rt::lower(&rt::index(&v_parts, &V::Int(-1))?)?)? && rt::truthy(&rt::method(&v_word, "isalpha", &[], &[])?))) {
                let _ = rt::method(&v_parts, "append", &[v_word.clone()], &[])?;
                continue 'l15;
            }
            break 'l15;
        }
        return Ok(self::_the_name_they_said(&[rt::method(rt::k(K + 2 /*   */), "join", &[v_parts.clone()], &[])?])?);
    }
    return Ok(rt::k(K + 3 /*  */).clone());
}
static SIG__given_one: rt::Sig = rt::Sig { name: "_given_one", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// File a family name the line gives. True when one was kept.
pub fn observe(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_held = V::Undef;
    if (!rt::isa(&v_memory, &[B::dict]) || !rt::isa(&v_text, &[B::str])) {
        return Ok(V::Bool(false));
    }
    v_said = self::_given_one(&[v_text.clone()])?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    v_held = rt::method(&v_memory, "setdefault", &[rt::k(K + 5 /* user */).clone(), V::dict(rt::Dict::default())], &[])?;
    if !rt::isa(&v_held, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    let w17 = v_said.clone();
    rt::set_index(&v_held, rt::k(K + 6 /* surname */), w17)?;
    return Ok(V::Bool(true));
}
static SIG_observe: rt::Sig = rt::Sig { name: "observe", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the line is the person asking for their own family name.
pub fn _asks_for_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::str(&{ let o18 = v_text.clone(); if rt::truthy(&o18) { o18 } else { rt::k(K + 3 /*  */).clone() } }))?], &[])?;
    if (!rt::truthy(&v_said) || !rt::truthy(&rt::method(&rt::g(n::G_A_SURNAME_WORD), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::gt(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(12))? {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_NOT_THE_ASK), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r19 = false;
    'g19: for x20 in rt::iter(&rt::g(n::G_ASKS_THE_SURNAME))? {
    let v_pattern = x20;
    if rt::truthy(&rt::method(&v_pattern, "search", &[v_said.clone()], &[])?) { r19 = true; break 'g19; }
    }
r19 }));
}
static SIG__asks_for_it: rt::Sig = rt::Sig { name: "_asks_for_it", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _the_first_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let _ = rt::import_from(crate::memory::ID, "name")?;
    return Ok({ let o21 = crate::memory::name(&[v_memory.clone()])?; if rt::truthy(&o21) { o21 } else { rt::k(K + 3 /*  */).clone() } });
}
static SIG__the_first_name: rt::Sig = rt::Sig { name: "_the_first_name", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// A short word back when the whole line is the family name and nothing else.
///
/// A line that only gives it was left to the greeting ("Got it. Is there anything you'd like a
/// hand with?"), which says nothing about what was heard. Only a whole line: a surname inside a
/// longer sentence ("my last name is okafor and im moving to spain") is filed and the rest of the
/// line is still the thing to answer.
pub fn a_note(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_match = V::Undef;
    let mut v_held = V::Undef;
    v_said = rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::str(&{ let o22 = v_text.clone(); if rt::truthy(&o22) { o22 } else { rt::k(K + 3 /*  */).clone() } }))?], &[])?;
    if (!rt::truthy(&v_said) || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(V::None);
    }
    v_match = rt::method(&rt::g(n::G_SAYS_A_SURNAME), "match", &[v_said.clone()], &[])?;
    if (!rt::truthy(&v_match) || rt::truthy(&rt::method(&rt::slice(&v_said, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?, "strip", &[rt::k(K + 8 /*  .!?,;- */).clone()], &[])?)) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_given_one(&[v_said.clone()])?) {
        return Ok(V::None);
    }
    v_held = self::the_surname(&[v_memory.clone()])?;
    if !rt::truthy(&v_held) {
        return Ok(V::None);
    }
    return Ok(self::_vary(&[V::list(vec![rt::add(&v_held, rt::k(K + 9 /*  — noted. */))?, rt::add(&rt::add(rt::k(K + 10 /* Got it —  */), &v_held)?, rt::k(K + 11 /* . */))?, rt::add(&v_held, rt::k(K + 12 /* , I'll remember that. */))?]), v_memory.clone()])?);
}
static SIG_a_note: rt::Sig = rt::Sig { name: "a_note", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// What the last few turns said, to see whether the chat is still on the surname.
pub fn _the_lines_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_back = a[1].clone();
    let mut v_turns = V::Undef;
    v_turns = V::list({ let mut l23: Vec<V> = Vec::new();
    for x24 in rt::iter(&{ let o25 = rt::get(&v_memory, rt::k(K + 0 /* turns */))?; if rt::truthy(&o25) { o25 } else { V::list(vec![]) } })? {
    let v_turn = x24;
    if !(rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::strip(&rt::str(&{ let o26 = rt::get(&v_turn, rt::k(K + 5 /* user */))?; if rt::truthy(&o26) { o26 } else { rt::k(K + 3 /*  */).clone() } }))?)) { continue; }
    l23.push(v_turn.clone());
    }
l23 });
    return Ok(rt::lower(&rt::join(rt::k(K + 2 /*   */), { let mut l27: Vec<V> = Vec::new();
    for x28 in rt::iter(&rt::slice(&v_turns, &rt::neg(&v_back)?, &V::None, &V::None)?)? {
    let v_turn = x28;
    l27.push(rt::add(&rt::add(&rt::str(&{ let o29 = rt::get(&v_turn, rt::k(K + 5 /* user */))?; if rt::truthy(&o29) { o29 } else { rt::k(K + 3 /*  */).clone() } }), rt::k(K + 2 /*   */))?, &rt::str(&{ let o30 = rt::get(&v_turn, rt::k(K + 1 /* bot */))?; if rt::truthy(&o30) { o30 } else { rt::k(K + 3 /*  */).clone() } }))?);
    }
l27 })?)?);
}
static SIG__the_lines_before: rt::Sig = rt::Sig { name: "_the_lines_before", params: &["memory", "back"], positional: 2, vararg: false, kwarg: false };

/// The family name for a follow-up that points back at it, or None.
pub fn a_follow_up(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_held = V::Undef;
    v_said = rt::lower(&self::_plain(&[v_text.clone()])?)?;
    if (!rt::truthy(&v_said) || !rt::truthy(&self::the_surname(&[v_memory.clone()])?) || rt::gt(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(7))?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_NOT_THE_ASK), "search", &[v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_SURNAME_WORD), "search", &[v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G_ASKS_AGAIN), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_POINTS_BACK), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_A_SURNAME_WORD), "search", &[self::_the_lines_before(&[v_memory.clone(), V::Int(3)])?], &[])?) {
        return Ok(V::None);
    }
    v_held = self::the_surname(&[v_memory.clone()])?;
    return Ok(self::_vary(&[V::list(vec![rt::add(&rt::add(rt::k(K + 13 /* It's  */), &v_held)?, rt::k(K + 11 /* . */))?, rt::add(&v_held, rt::k(K + 14 /*  — as you told me. */))?, rt::add(&rt::add(rt::k(K + 15 /* Still  */), &v_held)?, rt::k(K + 11 /* . */))?]), v_memory.clone()])?);
}
static SIG_a_follow_up: rt::Sig = rt::Sig { name: "a_follow_up", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True once a turn has been had, which is when the store has anything to read back.
pub fn there_is_a_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let _ = rt::import_from(crate::memory::ID, "there_is_a_chat")?;
    return Ok(crate::memory::there_is_a_chat(&[v_memory.clone()])?);
}
static SIG_there_is_a_chat: rt::Sig = rt::Sig { name: "there_is_a_chat", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The family name said back, or an honest line when the chat never gave one.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_note = V::Undef;
    let mut v_held = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_note = self::a_note(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_note) {
        return Ok(v_note.clone());
    }
    if !rt::truthy(&self::there_is_a_chat(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ASKS_THE_FULL), "search", &[self::_plain(&[v_text.clone()])?], &[])?) {
        return Ok(self::_the_full_name(&[v_memory.clone()])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ASKS_THE_FIRST), "search", &[self::_plain(&[v_text.clone()])?], &[])?) {
        return Ok(self::_the_first_name_reply(&[v_memory.clone()])?);
    }
    if !rt::truthy(&self::_asks_for_it(&[v_text.clone()])?) {
        return Ok(self::a_follow_up(&[v_text.clone(), v_memory.clone()])?);
    }
    if rt::truthy(&self::_given_one(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    v_held = self::the_surname(&[v_memory.clone()])?;
    if !rt::truthy(&v_held) {
        let w31 = rt::k(K + 6 /* surname */).clone();
        rt::set_index(&v_memory, rt::k(K + 16 /* asked_for */), w31)?;
        return Ok(self::_vary(&[V::list(vec![rt::k(K + 17 /* You haven't told me your surname yet. */).clone(), rt::k(K + 18 /* I don't have it — you've not said your surname. */).clone(), rt::k(K + 19 /* You haven't given me a surname, so I'd only be guessing. */).clone()]), v_memory.clone()])?);
    }
    return Ok(self::_vary(&[V::list(vec![rt::add(&rt::add(rt::k(K + 13 /* It's  */), &v_held)?, rt::k(K + 11 /* . */))?, rt::add(&v_held, rt::k(K + 20 /*  — that's the one you gave me. */))?, rt::add(&rt::add(rt::k(K + 21 /* Your surname's  */), &v_held)?, rt::k(K + 11 /* . */))?]), v_memory.clone()])?);
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

pub fn _plain(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::str(&{ let o32 = v_text.clone(); if rt::truthy(&o32) { o32 } else { rt::k(K + 3 /*  */).clone() } }))?], &[])?);
}
static SIG__plain: rt::Sig = rt::Sig { name: "_plain", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Both names, when the chat holds them: "Sam Okafor".
pub fn _the_full_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_first = V::Undef;
    let mut v_family = V::Undef;
    let p33_0 = self::_the_first_name(&[v_memory.clone()])?;
    let p33_1 = self::the_surname(&[v_memory.clone()])?;
    v_first = p33_0;
    v_family = p33_1;
    if (rt::truthy(&v_first) && rt::truthy(&v_family)) {
        return Ok(self::_vary(&[V::list(vec![rt::add(&rt::add(&rt::add(&v_first, rt::k(K + 2 /*   */))?, &v_family)?, rt::k(K + 11 /* . */))?, rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 22 /* You're  */), &v_first)?, rt::k(K + 2 /*   */))?, &v_family)?, rt::k(K + 11 /* . */))?, rt::add(&rt::add(&rt::add(&v_first, rt::k(K + 2 /*   */))?, &v_family)?, rt::k(K + 23 /*  — that's both of the names you gave. */))?]), v_memory.clone()])?);
    }
    if rt::truthy(&v_first) {
        return Ok(rt::add(&rt::add(rt::k(K + 24 /* I have your first name,  */), &v_first)?, rt::k(K + 25 /* , but you haven't given me a surname. */))?);
    }
    if rt::truthy(&v_family) {
        return Ok(rt::add(&rt::add(rt::k(K + 26 /* I have your surname,  */), &v_family)?, rt::k(K + 27 /* , but you've not told me your first name. */))?);
    }
    let w34 = rt::k(K + 7 /* name */).clone();
    rt::set_index(&v_memory, rt::k(K + 16 /* asked_for */), w34)?;
    return Ok(self::_vary(&[V::list(vec![rt::k(K + 28 /* You haven't told me your name yet. */).clone(), rt::k(K + 29 /* I don't have a name from you — you've not said. */).clone()]), v_memory.clone()])?);
}
static SIG__the_full_name: rt::Sig = rt::Sig { name: "_the_full_name", params: &["memory"], positional: 1, vararg: false, kwarg: false };

pub fn _the_first_name_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_first = V::Undef;
    v_first = self::_the_first_name(&[v_memory.clone()])?;
    if rt::truthy(&v_first) {
        return Ok(self::_vary(&[V::list(vec![rt::add(&v_first, rt::k(K + 30 /*  — you told me. */))?, rt::add(&rt::add(rt::k(K + 13 /* It's  */), &v_first)?, rt::k(K + 11 /* . */))?, rt::add(&rt::add(rt::k(K + 31 /* Your first name's  */), &v_first)?, rt::k(K + 11 /* . */))?]), v_memory.clone()])?);
    }
    let w35 = rt::k(K + 7 /* name */).clone();
    rt::set_index(&v_memory, rt::k(K + 16 /* asked_for */), w35)?;
    return Ok(self::_vary(&[V::list(vec![rt::k(K + 32 /* You haven't told me your first name yet. */).clone(), rt::k(K + 33 /* I don't have it — you've not said your first name. */).clone()]), v_memory.clone()])?);
}
static SIG__the_first_name_reply: rt::Sig = rt::Sig { name: "_the_first_name_reply", params: &["memory"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_A_SURNAME_WORD, rt::pattern(rt::k(K + 34), &V::Int(2))?);
    rt::gset(n::G_SAYS_A_SURNAME, rt::pattern(rt::k(K + 35), &V::Int(2))?);
    rt::gset(n::G_NAME_PARTS, rt::b(B::frozenset, &[rt::split(rt::k(K + 36))?], &[])?);
    rt::gset(n::G_DESCRIBES_A_NAME, rt::b(B::frozenset, &[rt::split(rt::k(K + 37))?], &[])?);
    rt::gset(n::G_NEVER_A_NAME, rt::b(B::frozenset, &[rt::split(rt::k(K + 38))?], &[])?);
    rt::gset(n::G_LOWER_PARTS, rt::b(B::frozenset, &[rt::split(rt::k(K + 39))?], &[])?);
    rt::gset(n::G_THE_NAME_WORD, rt::k(K + 40).clone());
    rt::gset(n::G_ASKS_THE_SURNAME, V::tuple({ let mut l36: Vec<V> = Vec::new();
    for x37 in rt::iter(&V::tuple(vec![rt::add(&rt::add(rt::k(K + 41), &rt::g_checked(n::G_THE_NAME_WORD, "THE_NAME_WORD")?)?, rt::k(K + 42 /* \\b */))?, rt::add(&rt::add(rt::k(K + 43 /* \\b(?:which|what)\\s+ */), &rt::g_checked(n::G_THE_NAME_WORD, "THE_NAME_WORD")?)?, rt::k(K + 44 /* \\s+(?:is|was)\\s+(?:mine|ours)\\b */))?, rt::add(&rt::add(rt::k(K + 45), &rt::g_checked(n::G_THE_NAME_WORD, "THE_NAME_WORD")?)?, rt::k(K + 42 /* \\b */))?, rt::add(&rt::add(rt::k(K + 46 /* \\b(?:tell|remind)\\s+(?:me|us)\\s+(?:what\\s+)?(?:my|our)\\s+ */), &rt::g_checked(n::G_THE_NAME_WORD, "THE_NAME_WORD")?)?, rt::k(K + 42 /* \\b */))?, rt::add(&rt::add(rt::k(K + 47 /* \\b(?:my|our)\\s+ */), &rt::g_checked(n::G_THE_NAME_WORD, "THE_NAME_WORD")?)?, rt::k(K + 48 /* \\s+again\\b */))?, rt::add(&rt::add(rt::k(K + 49 /* \\bwhat\\s+(?:did|do)\\s+i\\s+(?:say|tell\\s+you)\\s+(?:my|our)\\s+ */), &rt::g_checked(n::G_THE_NAME_WORD, "THE_NAME_WORD")?)?, rt::k(K + 42 /* \\b */))?, rt::add(&rt::add(rt::k(K + 50 /* ^(?:and\\s+|so\\s+)?(?:my|our)?\\s* */), &rt::g_checked(n::G_THE_NAME_WORD, "THE_NAME_WORD")?)?, rt::k(K + 51 /* \\s*\\??$ */))?]))? {
    let v_pattern = x37;
    l36.push(rt::pattern(&v_pattern, &V::Int(2))?);
    }
l36 }));
    rt::gset(n::G_NOT_THE_ASK, rt::pattern(rt::k(K + 52), &V::Int(2))?);
    rt::gset(n::G_THEIR_OWN, rt::pattern(rt::k(K + 53 /* \\b(?:my|our|mine|ours|i|we|me)\\b */), &V::Int(2))?);
    rt::gset(n::G__vary, rt::def(&SIG__vary, vec![], self::_vary));
    rt::gset(n::G__the_name_they_said, rt::def(&SIG__the_name_they_said, vec![], self::_the_name_they_said));
    rt::gset(n::G_the_surname, rt::def(&SIG_the_surname, vec![], self::the_surname));
    rt::gset(n::G__given_one, rt::def(&SIG__given_one, vec![], self::_given_one));
    rt::gset(n::G_observe, rt::def(&SIG_observe, vec![], self::observe));
    rt::gset(n::G__asks_for_it, rt::def(&SIG__asks_for_it, vec![], self::_asks_for_it));
    rt::gset(n::G_ASKS_THE_FIRST, rt::pattern(rt::k(K + 54), &V::Int(2))?);
    rt::gset(n::G_ASKS_THE_FULL, rt::pattern(rt::k(K + 55), &V::Int(2))?);
    rt::gset(n::G__the_first_name, rt::def(&SIG__the_first_name, vec![], self::_the_first_name));
    rt::gset(n::G_a_note, rt::def(&SIG_a_note, vec![], self::a_note));
    rt::gset(n::G_ASKS_AGAIN, rt::pattern(rt::k(K + 56 /* \\b(?:what|whats|what's|which|tell|remind|again|said)\\b */), &V::Int(2))?);
    rt::gset(n::G_POINTS_BACK, rt::pattern(rt::k(K + 57 /* \\b(?:it|that|them|those)\\b */), &V::Int(2))?);
    rt::gset(n::G__the_lines_before, rt::def(&SIG__the_lines_before, vec![V::Undef, V::Int(3)], self::_the_lines_before));
    rt::gset(n::G_a_follow_up, rt::def(&SIG_a_follow_up, vec![], self::a_follow_up));
    rt::gset(n::G_there_is_a_chat, rt::def(&SIG_there_is_a_chat, vec![], self::there_is_a_chat));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![], self::reply_for));
    rt::gset(n::G__plain, rt::def(&SIG__plain, vec![], self::_plain));
    rt::gset(n::G__the_full_name, rt::def(&SIG__the_full_name, vec![], self::_the_full_name));
    rt::gset(n::G__the_first_name_reply, rt::def(&SIG__the_first_name_reply, vec![], self::_the_first_name_reply));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
