//! Generated from `bot/memory/asleep.py` by tools/py2rs.py.
//!
//! The night the person described: two ends of it, and the hours between them.
//!
//! People give a night one end at a time. "i go to bed at about 11" is answered from the bedtime
//! arithmetic with a seven o'clock start assumed, and then "and wake at 6" - the other end of the
//! same night - was read on its own and answered as a night that went wrong:
//!
//! ```
//! i feel knackered all the time / i go to bed at about 11 / and wake at 6
//!   before: Waking at the same time every night is common and it passes. Don't watch the clock...
//! ```
//!
//! That is advice for somebody who cannot stay asleep, and the person had just said what their night
//! is. The two times are one night when the chat gives both, and the answer is the length between
//! them read against the seven to nine hours most adults need - which is the whole of what the
//! person is asking about when they say their bedtime and their alarm in the same breath.
//!
//! The rule is narrow on purpose:
//! * a line that gives both ends answers on its own; a line that gives only the wake time has to be
//!   the other end of the night the turn before described, so "wake at 6" after a bedtime is the
//!   night, and "wake at 6" after anything else is left to the module that reads it;
//! * a fragment is recognised by its opening ("and", "also", "then", "but", "plus") or by having no
//!   subject of its own ("wake at 6", "up at 6.30"), or by being nothing but the person's own wake
//!   marker and the hour in a line of six words or fewer ("i wake at 5", "i get up at 6"); a whole
//!   sentence about waking is a different thing, and "i wake at 6 every night and cant get back"
//!   stays the night-waking answer;
//! * nobody else's night is read: a child, a baby, a pet or a partner named in the line or in the
//!   line the time came from keeps its own answer;
//! * a wake time has to be a morning one (4am to 11am), so "i wake at 3" is the broken night it
//!   sounds like and not a six-hour night;
//! * a pair of times that gives less than two hours or more than fourteen is not a night's sleep,
//!   so nothing is said about the person's health off a pair of times that do not add up.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 295;
const K: u32 = 55927;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 24278;
    pub const G_pick: u32 = 24279;
    pub const G_SOMEONE_ELSE: u32 = 24280;
    pub const G_THEY_NOT_ME: u32 = 24281;
    pub const G_NIGHT_WAKING: u32 = 24282;
    pub const G_CARRIES_ON: u32 = 24283;
    pub const G_HAS_A_SUBJECT: u32 = 24284;
    pub const G_I_WAKE: u32 = 24285;
    pub const G__WORD_HOURS: u32 = 24286;
    pub const G__WORD: u32 = 24287;
    pub const G__ATOM: u32 = 24288;
    pub const G_BED_MARKER: u32 = 24289;
    pub const G_WAKE_MARKER: u32 = 24290;
    pub const G_ASKS_A_BEDTIME: u32 = 24291;
    pub const G__hour_from: u32 = 24292;
    pub const G__end: u32 = 24293;
    pub const G__ends: u32 = 24294;
    pub const G__last_night: u32 = 24295;
    pub const G__a_length: u32 = 24296;
    pub const G__a_word: u32 = 24297;
    pub const G_SHORT: u32 = 24298;
    pub const G_FINE: u32 = 24299;
    pub const G_LONG: u32 = 24300;
    pub const G__seen: u32 = 24301;
    pub const G_answer_for: u32 = 24302;
}


/// The hour an atom names, or None when the atom cannot be read on its own.
pub fn _hour_from(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_atom = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_hour = V::Undef;
    let mut v_when = V::Undef;
    if rt::is_none(&v_atom) {
        return Ok(V::None);
    }
    v_said = rt::lower(&rt::strip(&rt::method(&v_atom, "group", &[rt::k(K + 0 /* atom */).clone()], &[])?)?)?;
    if rt::truthy(&rt::method(&v_said, "startswith", &[rt::k(K + 1 /* midnight */).clone()], &[])?) {
        return Ok(V::Int(0));
    }
    if rt::truthy(&rt::method(&v_said, "startswith", &[rt::k(K + 2 /* noon */).clone()], &[])?) {
        return Ok(V::Int(12));
    }
    if rt::truthy(&rt::method(&v_atom, "group", &[rt::k(K + 3 /* half */).clone()], &[])?) {
        v_hour = rt::get(&rt::g(n::G__WORD_HOURS), &rt::lower(&rt::method(&v_atom, "group", &[rt::k(K + 3 /* half */).clone()], &[])?)?)?;
        if rt::is_none(&v_hour) {
            return Ok(V::None);
        }
        return Ok(if { let c1_0 = V::Int(12); let c1_1 = v_hour.clone(); rt::le(&c1_0, &c1_1)? && { let c1_2 = V::Int(23); rt::le(&c1_1, &c1_2)? } } { rt::add(&rt::b(B::float, &[v_hour.clone()], &[])?, &V::Float(0.5))? } else { rt::add(&rt::b(B::float, &[v_hour.clone()], &[])?, &V::Float(12.5))? });
    }
    if rt::truthy(&rt::method(&v_atom, "group", &[rt::k(K + 4 /* word */).clone()], &[])?) {
        return Ok(rt::get(&rt::g(n::G__WORD_HOURS), &rt::lower(&rt::method(&v_atom, "group", &[rt::k(K + 4 /* word */).clone()], &[])?)?)?);
    }
    v_hour = rt::b(B::int, &[rt::method(&v_atom, "group", &[rt::k(K + 5 /* clock */).clone()], &[])?], &[])?;
    v_when = rt::method(&rt::lower(&{ let o2 = rt::method(&v_atom, "group", &[rt::k(K + 7 /* when */).clone()], &[])?; if rt::truthy(&o2) { o2 } else { rt::k(K + 6 /*  */).clone() } })?, "replace", &[rt::k(K + 8 /* . */).clone(), rt::k(K + 6 /*  */).clone()], &[])?;
    if rt::truthy(&rt::method(&v_when, "startswith", &[rt::k(K + 9 /* p */).clone()], &[])?) {
        return Ok(if rt::lt(&v_hour, &V::Int(12))? { rt::add(&v_hour, &V::Int(12))? } else { v_hour.clone() });
    }
    if rt::truthy(&rt::method(&v_when, "startswith", &[rt::k(K + 10 /* a */).clone()], &[])?) {
        return Ok(if rt::eq(&v_hour, &V::Int(12)) { V::Int(0) } else { v_hour.clone() });
    }
    return Ok(v_hour.clone());
}
static SIG__hour_from: rt::Sig = rt::Sig { name: "_hour_from", params: &["atom"], positional: 1, vararg: false, kwarg: false };

/// The time said just after the word that names one end of the night, or None.
pub fn _end(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_marker = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_after_bed = a[2].clone();
    let mut v_limit = a[3].clone();
    let mut v_found = V::Undef;
    let mut v_window = V::Undef;
    let mut v_atom = V::Undef;
    let mut v_hour = V::Undef;
    let mut v_minutes = V::Undef;
    'l4: for x3 in rt::iter(&rt::method(&v_marker, "finditer", &[v_text.clone()], &[])?)? {
        v_found = x3;
        v_window = rt::slice(&v_text, &rt::method(&v_found, "end", &[], &[])?, &rt::add(&rt::method(&v_found, "end", &[], &[])?, &v_limit)?, &V::None)?;
        v_atom = rt::b(B::re_search, &[rt::g(n::G__ATOM), v_window.clone(), V::Int(2)], &[])?;
        if rt::is_none(&v_atom) {
            continue 'l4;
        }
        if (rt::truthy(&v_after_bed) && rt::truthy(&rt::method(&rt::g(n::G_WAKE_MARKER), "search", &[rt::slice(&v_window, &V::None, &rt::method(&v_atom, "start", &[], &[])?, &V::None)?], &[])?)) {
            continue 'l4;
        }
        v_hour = self::_hour_from(&[v_atom.clone()])?;
        if rt::is_none(&v_hour) {
            continue 'l4;
        }
        if rt::truthy(&rt::method(&v_atom, "group", &[rt::k(K + 7 /* when */).clone()], &[])?) {
            return Ok(v_hour.clone());
        }
        if rt::truthy(&rt::method(&v_atom, "group", &[rt::k(K + 5 /* clock */).clone()], &[])?) {
            v_minutes = rt::div(&rt::b(B::float, &[{ let o5 = rt::method(&v_atom, "group", &[rt::k(K + 11 /* minutes */).clone()], &[])?; if rt::truthy(&o5) { o5 } else { V::Int(0) } }], &[])?, &V::Float(60.0))?;
            if (rt::truthy(&v_after_bed) && !rt::truthy(&rt::method(&v_atom, "group", &[rt::k(K + 7 /* when */).clone()], &[])?)) {
                if rt::eq(&v_hour, &V::Int(12)) {
                    return Ok(v_minutes.clone());
                }
                return Ok(if { let c6_0 = V::Int(6); let c6_1 = v_hour.clone(); rt::le(&c6_0, &c6_1)? && { let c6_2 = V::Int(11); rt::le(&c6_1, &c6_2)? } } { rt::add(&rt::add(&v_hour, &V::Int(12))?, &v_minutes)? } else { V::None });
            }
            if (!rt::truthy(&v_after_bed) && !rt::truthy(&rt::method(&v_atom, "group", &[rt::k(K + 7 /* when */).clone()], &[])?)) {
                return Ok(if { let c7_0 = V::Int(4); let c7_1 = v_hour.clone(); rt::le(&c7_0, &c7_1)? && { let c7_2 = V::Int(11); rt::le(&c7_1, &c7_2)? } } { rt::add(&v_hour, &v_minutes)? } else { V::None });
            }
            return Ok(rt::add(&v_hour, &v_minutes)?);
        }
        if rt::truthy(&v_after_bed) {
            return Ok(if { let c8_0 = V::Int(6); let c8_1 = v_hour.clone(); rt::le(&c8_0, &c8_1)? && { let c8_2 = V::Int(11); rt::le(&c8_1, &c8_2)? } } { rt::add(&v_hour, &V::Int(12))? } else { v_hour.clone() });
        }
        return Ok(if { let c9_0 = V::Int(4); let c9_1 = v_hour.clone(); rt::le(&c9_0, &c9_1)? && { let c9_2 = V::Int(11); rt::le(&c9_1, &c9_2)? } } { v_hour.clone() } else { V::None });
    }
    return Ok(V::None);
}
static SIG__end: rt::Sig = rt::Sig { name: "_end", params: &["marker", "text", "after_bed", "limit"], positional: 4, vararg: false, kwarg: false };

/// The bedtime and the wake time a line names, as (bed, wake), either one possibly None.
pub fn _ends(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_wake_only = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_bed = V::Undef;
    let mut v_wake = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 12 /*   */), &rt::lower(&rt::str(&{ let o10 = v_line.clone(); if rt::truthy(&o10) { o10 } else { rt::k(K + 6 /*  */).clone() } }))?)?, rt::k(K + 12 /*   */))?;
    v_bed = if rt::truthy(&v_wake_only) { V::None } else { self::_end(&[rt::g(n::G_BED_MARKER), v_text.clone(), V::Bool(true), V::Int(26)])? };
    v_wake = self::_end(&[rt::g(n::G_WAKE_MARKER), v_text.clone(), V::Bool(false), V::Int(26)])?;
    return Ok(V::tuple(vec![v_bed.clone(), v_wake.clone()]));
}
static SIG__ends: rt::Sig = rt::Sig { name: "_ends", params: &["line", "wake_only"], positional: 2, vararg: false, kwarg: false };

/// The bedtime and the wake time the chat has given, newest line first.
pub fn _last_night(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_bed = V::Undef;
    let mut v_wake = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_low = V::Undef;
    let mut v_one_bed = V::Undef;
    let mut v_one_wake = V::Undef;
    let p11_0 = V::None;
    let p11_1 = V::None;
    v_bed = p11_0;
    v_wake = p11_1;
    v_turns = { let o12 = rt::get(&{ let o14 = v_memory.clone(); if rt::truthy(&o14) { o14 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 13 /* turns */))?; if rt::truthy(&o12) { o12 } else { V::list(vec![]) } };
    'l16: for x15 in rt::iter(&rt::b(B::reversed, &[rt::slice(&rt::b(B::list, &[v_turns.clone()], &[])?, &V::Int(-6), &V::None, &V::None)?], &[])?)? {
        v_turn = x15;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l16;
        }
        v_said = rt::str(&{ let o17 = rt::get(&v_turn, rt::k(K + 14 /* user */))?; if rt::truthy(&o17) { o17 } else { rt::k(K + 6 /*  */).clone() } });
        if !rt::truthy(&rt::strip(&v_said)?) {
            continue 'l16;
        }
        v_low = rt::lower(&v_said)?;
        if (rt::truthy(&rt::method(&rt::g(n::G_SOMEONE_ELSE), "search", &[v_low.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_THEY_NOT_ME), "search", &[v_low.clone()], &[])?)) {
            return Ok(rt::k(K + 15).clone());
        }
        let w18 = self::_ends(&[v_said.clone(), V::Bool(false)])?;
        let u18 = rt::unpack(&w18, 2)?;
        v_one_bed = u18[0].clone();
        v_one_wake = u18[1].clone();
        if (rt::is_none(&v_bed) && !rt::is_none(&v_one_bed)) {
            v_bed = v_one_bed.clone();
        }
        if (rt::is_none(&v_wake) && !rt::is_none(&v_one_wake)) {
            v_wake = v_one_wake.clone();
        }
        if (!rt::is_none(&v_bed) && !rt::is_none(&v_wake)) {
            break 'l16;
        }
    }
    return Ok(V::tuple(vec![v_bed.clone(), v_wake.clone()]));
}
static SIG__last_night: rt::Sig = rt::Sig { name: "_last_night", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// A length of a night the way a person says it: seven hours, seven and a half hours.
pub fn _a_length(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_hours = a[0].clone();
    let mut v_whole = V::Undef;
    let mut v_half = V::Undef;
    v_whole = rt::b(B::int, &[v_hours.clone()], &[])?;
    v_half = rt::b(B::int, &[rt::b(B::round, &[rt::mul(&rt::sub(&v_hours, &v_whole)?, &V::Int(60))?], &[])?], &[])?;
    if rt::eq(&v_half, &V::Int(30)) {
        return Ok(rt::rem(rt::k(K + 16 /* %s and a half hours */), &self::_a_word(&[v_whole.clone()])?)?);
    }
    if rt::truthy(&v_half) {
        return Ok(rt::rem(rt::k(K + 17 /* %s hours and %d minutes */), &V::tuple(vec![self::_a_word(&[v_whole.clone()])?, v_half.clone()]))?);
    }
    return Ok(rt::rem(rt::k(K + 18 /* %s hours */), &self::_a_word(&[v_whole.clone()])?)?);
}
static SIG__a_length: rt::Sig = rt::Sig { name: "_a_length", params: &["hours"], positional: 1, vararg: false, kwarg: false };

pub fn _a_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_number = a[0].clone();
    let mut v_words = V::Undef;
    v_words = { let mut d19 = rt::Dict::default();
rt::dict_put(&mut d19, V::Int(2), rt::k(K + 19 /* two */).clone())?;
rt::dict_put(&mut d19, V::Int(3), rt::k(K + 20 /* three */).clone())?;
rt::dict_put(&mut d19, V::Int(4), rt::k(K + 21 /* four */).clone())?;
rt::dict_put(&mut d19, V::Int(5), rt::k(K + 22 /* five */).clone())?;
rt::dict_put(&mut d19, V::Int(6), rt::k(K + 23 /* six */).clone())?;
rt::dict_put(&mut d19, V::Int(7), rt::k(K + 24 /* seven */).clone())?;
rt::dict_put(&mut d19, V::Int(8), rt::k(K + 25 /* eight */).clone())?;
rt::dict_put(&mut d19, V::Int(9), rt::k(K + 26 /* nine */).clone())?;
rt::dict_put(&mut d19, V::Int(10), rt::k(K + 27 /* ten */).clone())?;
rt::dict_put(&mut d19, V::Int(11), rt::k(K + 28 /* eleven */).clone())?;
rt::dict_put(&mut d19, V::Int(12), rt::k(K + 29 /* twelve */).clone())?;
rt::dict_put(&mut d19, V::Int(13), rt::k(K + 30 /* thirteen */).clone())?;
rt::dict_put(&mut d19, V::Int(14), rt::k(K + 31 /* fourteen */).clone())?;
V::dict(d19) };
    return Ok(rt::method(&v_words, "get", &[v_number.clone(), rt::str(&v_number)], &[])?);
}
static SIG__a_word: rt::Sig = rt::Sig { name: "_a_word", params: &["number"], positional: 1, vararg: false, kwarg: false };

/// The reply, remembered, so the next turn can add to it rather than say it again.
pub fn _seen(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reply = a[1].clone();
    if rt::isa(&v_memory, &[B::dict]) {
        let w20 = rt::slice(&rt::str(&v_reply), &V::None, &V::Int(120), &V::None)?;
        rt::set_index(&v_memory, rt::k(K + 32 /* asleep_said */), w20)?;
    }
    return Ok(v_reply.clone());
}
static SIG__seen: rt::Sig = rt::Sig { name: "_seen", params: &["memory", "reply"], positional: 2, vararg: false, kwarg: false };

/// The hours between the two ends of the night they described, or None.
pub fn answer_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_low = V::Undef;
    let mut v_bed = V::Undef;
    let mut v_wake = V::Undef;
    let mut v_mine_and_short = V::Undef;
    let mut v_carries_on = V::Undef;
    let mut v_was_bed = V::Undef;
    let mut v__was_wake = V::Undef;
    let mut v_hours = V::Undef;
    let mut v_shapes = V::Undef;
    let mut v_reply = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_said = rt::method(rt::k(K + 12 /*   */), "join", &[rt::split(&rt::str(&{ let o21 = v_text.clone(); if rt::truthy(&o21) { o21 } else { rt::k(K + 6 /*  */).clone() } }))?], &[])?;
    if (!rt::truthy(&v_said) || rt::gt(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(14))?) {
        return Ok(V::None);
    }
    v_low = rt::lower(&v_said)?;
    if rt::truthy(&rt::method(&rt::g(n::G_ASKS_A_BEDTIME), "search", &[v_low.clone()], &[])?) {
        return Ok(V::None);
    }
    let w22 = self::_ends(&[v_said.clone(), V::Bool(false)])?;
    let u22 = rt::unpack(&w22, 2)?;
    v_bed = u22[0].clone();
    v_wake = u22[1].clone();
    if (rt::is_none(&v_bed) && !rt::is_none(&v_wake)) {
        if (rt::truthy(&rt::method(&rt::g(n::G_SOMEONE_ELSE), "search", &[v_low.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_THEY_NOT_ME), "search", &[v_low.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NIGHT_WAKING), "search", &[v_low.clone()], &[])?)) {
            return Ok(V::None);
        }
        v_mine_and_short = V::Bool((rt::truthy(&rt::method(&rt::g(n::G_I_WAKE), "match", &[v_low.clone()], &[])?) && rt::le(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(6))?));
        v_carries_on = { let o24 = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_CARRIES_ON), "match", &[v_low.clone()], &[])?)); if rt::truthy(&o24) { o24 } else { { let o23 = V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_HAS_A_SUBJECT), "search", &[v_low.clone()], &[])?)); if rt::truthy(&o23) { o23 } else { v_mine_and_short.clone() } } } };
        if !rt::truthy(&v_carries_on) {
            return Ok(V::None);
        }
        let w25 = self::_last_night(&[v_memory.clone()])?;
        let u25 = rt::unpack(&w25, 2)?;
        v_was_bed = u25[0].clone();
        v__was_wake = u25[1].clone();
        v_bed = v_was_bed.clone();
    }
    if (rt::is_none(&v_bed) || rt::is_none(&v_wake)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_SOMEONE_ELSE), "search", &[v_low.clone()], &[])?) {
        return Ok(V::None);
    }
    v_hours = rt::rem(&rt::sub(&v_wake, &v_bed)?, &V::Int(24))?;
    if (rt::lt(&v_hours, &V::Int(2))? || rt::gt(&v_hours, &V::Int(14))?) {
        return Ok(V::None);
    }
    if rt::lt(&v_hours, &V::Int(7))? {
        v_shapes = rt::g(n::G_SHORT);
    } else {
        if rt::le(&v_hours, &V::Int(9))? {
            v_shapes = rt::g(n::G_FINE);
        } else {
            v_shapes = rt::g(n::G_LONG);
        }
    }
    v_reply = rt::method(&crate::compose::pick(&[v_shapes.clone(), v_memory.clone(), v_said.clone()])?, "format", &[], &[("length", self::_a_length(&[v_hours.clone()])?)])?;
    return Ok(self::_seen(&[v_memory.clone(), rt::add(&rt::method(&rt::slice(&v_reply, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_reply, &V::Int(1), &V::None, &V::None)?)?])?);
}
static SIG_answer_for: rt::Sig = rt::Sig { name: "answer_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_SOMEONE_ELSE, rt::pattern(rt::k(K + 33), &V::Int(2))?);
    rt::gset(n::G_THEY_NOT_ME, rt::pattern(rt::k(K + 34 /* ^\\s*(?:he|she|they|it)\\b */), &V::Int(2))?);
    rt::gset(n::G_NIGHT_WAKING, rt::pattern(rt::k(K + 35), &V::Int(2))?);
    rt::gset(n::G_CARRIES_ON, rt::pattern(rt::k(K + 36 /* ^\\s*(?:and|also|then|but|plus|oh and|,\\s*and)\\b */), &V::Int(2))?);
    rt::gset(n::G_HAS_A_SUBJECT, rt::pattern(rt::k(K + 37 /* \\b(?:i|we|you|he|she|they|it)\\b|'m\\b|\\bim\\b|\\bmy\\b|\\bour\\b */), &V::Int(2))?);
    rt::gset(n::G_I_WAKE, rt::pattern(rt::k(K + 38), &V::Int(2))?);
    rt::gset(n::G__WORD_HOURS, rt::k(K + 39).clone());
    rt::gset(n::G__WORD, rt::method(rt::k(K + 40 /* | */), "join", &[rt::g_checked(n::G__WORD_HOURS, "_WORD_HOURS")?], &[])?);
    rt::gset(n::G__ATOM, rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 41), &rt::g_checked(n::G__WORD, "_WORD")?)?, rt::k(K + 42))?, &rt::g_checked(n::G__WORD, "_WORD")?)?, rt::k(K + 43 /* )(?=\\b)) */))?);
    rt::gset(n::G_BED_MARKER, rt::pattern(rt::k(K + 44), &V::Int(2))?);
    rt::gset(n::G_WAKE_MARKER, rt::pattern(rt::k(K + 45), &V::Int(2))?);
    rt::gset(n::G_ASKS_A_BEDTIME, rt::pattern(rt::k(K + 46), &V::Int(2))?);
    rt::gset(n::G__hour_from, rt::def(&SIG__hour_from, vec![], self::_hour_from));
    rt::gset(n::G__end, rt::def(&SIG__end, vec![V::Undef, V::Undef, V::Undef, V::Int(26)], self::_end));
    rt::gset(n::G__ends, rt::def(&SIG__ends, vec![V::Undef, V::Bool(false)], self::_ends));
    rt::gset(n::G__last_night, rt::def(&SIG__last_night, vec![], self::_last_night));
    rt::gset(n::G__a_length, rt::def(&SIG__a_length, vec![], self::_a_length));
    rt::gset(n::G__a_word, rt::def(&SIG__a_word, vec![], self::_a_word));
    rt::gset(n::G_SHORT, rt::k(K + 47).clone());
    rt::gset(n::G_FINE, rt::k(K + 48).clone());
    rt::gset(n::G_LONG, rt::k(K + 49).clone());
    rt::gset(n::G__seen, rt::def(&SIG__seen, vec![], self::_seen));
    rt::gset(n::G_answer_for, rt::def(&SIG_answer_for, vec![V::Undef, V::None], self::answer_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
