//! Generated from `bot/compose/the_turn_after.py` by tools/py2rs.py.
//!
//! The turn after an honest limit: the same question about another day, or "can you just check".
//!
//! The composer has a pool for the things it cannot see - today's opening hours, the prices in the
//! shops, the weather, the roads - and each line in those pools says what the bot cannot do and where
//! the answer is. Both readings here are the *next* line of that exchange, and both reach the search
//! hedge today:
//!
//!     is the library open today      "I can't check today's opening hours, sorry. The venue's own
//!                                     page or its map listing shows them, holidays included"
//!     and tomorrow                   "I'm not sure about that one, sorry - I'd rather not guess.
//!                                     A quick search online will get you a solid answer"
//!
//!     whats the weather like today   "I can't check the forecast from here, sorry. A weather app..."
//!     can you check for me           "That's beyond what I know well, sorry. Searching for it will
//!                                     turn up better sources than I can offer"
//!
//! The person has not changed the subject and has not asked anything new. "And tomorrow" is the same
//! question about another day, and "can you check for me" is the same request put straight back. A
//! friend says the same thing again - the times are on the venue's page, and tomorrow's are no
//! exception - and does not send somebody off to search when they were just told where to look.
//!
//! Three guards keep this from taking a turn that has an answer of its own:
//!
//!   - the reply just given has to be one of the composer's honest limits - a live pool's line, or one
//!     of the three plain ones (`CANNOT_ANYTHING`, `CANNOT_SEE_ANYTHING_LINES`, `CANNOT_YOUR_OWN`) -
//!     so a bare "and tomorrow" after a joke, a card or a piece of advice changes nothing at all;
//!   - a bare day has to be the hours limit that was just given, nothing else (`BARE_DAY`);
//!   - a request to check either names nothing at all ("can you just check") or names the thing the
//!     limit just refused, by the same words the composer's own pool uses for it ("can you check the
//!     price for me" after the price limit). A line naming anything else has a subject of its own and
//!     is answered before this reading is asked (`CHECK_REQUEST`, `COVERS`).
//!
//! Nothing here is a new fact and no pool is new: the reply is one of the composer's own lines,
//! chosen the way it chooses any other. `bot/modules/greeting.py` asks this only where it would
//! otherwise have replaced a hedge, so a line with a card of its own never reaches the reading.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 105;
const K: u32 = 8524;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 9642;
    pub const G_fallback: u32 = 9643;
    pub const G_fallback_data: u32 = 9644;
    pub const G_BARE_DAY: u32 = 9645;
    pub const G_CHECK_REQUEST: u32 = 9646;
    pub const G_CHECK_REQUEST_ALONE: u32 = 9647;
    pub const G_SHORT_WORDS: u32 = 9648;
    pub const G__the_limit_just_given: u32 = 9649;
    pub const G__the_hours_pool: u32 = 9650;
    pub const G__words_of: u32 = 9651;
    pub const G_the_day_after: u32 = 9652;
    pub const G_asked_to_check: u32 = 9653;
    pub const G_answer_for: u32 = 9654;
}


/// The lines and phrases of the pool the reply just given came from, or (None, ()).
///
/// Only the pools that say what the bot cannot do: the live ones (times, prices, the roads, the
/// weather) and the three plain ones. Read from the composer's own data, so a pool that grows or
/// is reworded is followed here without a second list to keep in step.
pub fn _the_limit_just_given(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_phrases = V::Undef;
    let mut v_options = V::Undef;
    let mut v_line = V::Undef;
    let mut v_head = V::Undef;
    let mut v_pool = V::Undef;
    let r1: Result<(), rt::Exc> = 't1: {
        v_said = rt::tr!('t1, rt::strip(&rt::str(&{ let o2 = rt::tr!('t1, crate::memory::last_bot(&[v_memory.clone()])); if rt::truthy(&o2) { o2 } else { rt::k(K + 0 /*  */).clone() } })));
        Ok(())
    };
    if let Err(e1) = r1 {
        {
            return Ok(rt::k(K + 1).clone());
        }
    }
    if !rt::truthy(&v_said) {
        return Ok(rt::k(K + 1).clone());
    }
    'l4: for x3 in rt::iter(&rt::g(crate::compose::fallback_data::n::G_LIVE_KINDS))? {
        let w5 = x3;
        let u5 = rt::unpack(&w5, 3)?;
        v_kind = u5[0].clone();
        v_phrases = u5[1].clone();
        v_options = u5[2].clone();
        'l7: for x6 in rt::iter(&v_options)? {
            v_line = x6;
            v_head = rt::slice(&rt::str(&v_line), &V::None, &V::Int(40), &V::None)?;
            if (rt::truthy(&v_head) && rt::truthy(&rt::method(&v_said, "startswith", &[v_head.clone()], &[])?)) {
                return Ok(V::tuple(vec![v_options.clone(), V::tuple({ let mut l8: Vec<V> = Vec::new();
                for x9 in rt::iter(&v_phrases)? {
                let v_one = x9;
                l8.push(rt::str(&v_one));
                }
l8 })]));
            }
        }
    }
    'l11: for x10 in rt::iter(&V::tuple(vec![rt::g(crate::compose::fallback::n::G_CANNOT_ANYTHING), rt::g(crate::compose::fallback::n::G_CANNOT_SEE_ANYTHING_LINES), rt::g(crate::compose::fallback::n::G_CANNOT_YOUR_OWN)]))? {
        v_pool = x10;
        'l13: for x12 in rt::iter(&v_pool)? {
            v_line = x12;
            v_head = rt::slice(&rt::str(&v_line), &V::None, &V::Int(40), &V::None)?;
            if (rt::truthy(&v_head) && rt::truthy(&rt::method(&v_said, "startswith", &[v_head.clone()], &[])?)) {
                return Ok(V::tuple(vec![v_pool.clone(), rt::k(K + 2).clone()]));
            }
        }
    }
    return Ok(rt::k(K + 1).clone());
}
static SIG__the_limit_just_given: rt::Sig = rt::Sig { name: "_the_limit_just_given", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The composer's honest lines for a venue's opening hours, or ().
pub fn _the_hours_pool(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_kind = V::Undef;
    let mut v__phrases = V::Undef;
    let mut v_options = V::Undef;
    'l15: for x14 in rt::iter(&rt::g(crate::compose::fallback_data::n::G_LIVE_KINDS))? {
        let w16 = x14;
        let u16 = rt::unpack(&w16, 3)?;
        v_kind = u16[0].clone();
        v__phrases = u16[1].clone();
        v_options = u16[2].clone();
        if rt::eq_str(&v_kind, "hours") {
            return Ok(v_options.clone());
        }
    }
    return Ok(rt::k(K + 2).clone());
}
static SIG__the_hours_pool: rt::Sig = rt::Sig { name: "_the_hours_pool", params: &[], positional: 0, vararg: false, kwarg: false };

/// The words a pool names its subject with, four letters or more, and the short ones too.
pub fn _words_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrases = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_word = V::Undef;
    v_words = rt::b(B::set, &[], &[])?;
    'l18: for x17 in rt::iter(&v_phrases)? {
        v_phrase = x17;
        'l20: for x19 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 4 /* [a-z]+ */).clone(), rt::lower(&v_phrase)?], &[])?)? {
            v_word = x19;
            if (rt::ge(&V::int(rt::len(&v_word)?), &V::Int(4))? || rt::contains(&rt::g(n::G_SHORT_WORDS), &v_word)?) {
                let _ = rt::method(&v_words, "add", &[v_word.clone()], &[])?;
            }
        }
    }
    return Ok(v_words.clone());
}
static SIG__words_of: rt::Sig = rt::Sig { name: "_words_of", params: &["phrases"], positional: 1, vararg: false, kwarg: false };

/// "And tomorrow" straight after the honest hours line is the same question, another day.
pub fn the_day_after(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_hours = V::Undef;
    let mut v_just = V::Undef;
    let mut v__phrases = V::Undef;
    v_clean = rt::lower(&rt::strip(&rt::str(&{ let o21 = v_text.clone(); if rt::truthy(&o21) { o21 } else { rt::k(K + 0 /*  */).clone() } }))?)?;
    if !rt::truthy(&rt::method(&rt::g(n::G_BARE_DAY), "match", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    v_hours = self::_the_hours_pool(&[])?;
    if !rt::truthy(&v_hours) {
        return Ok(V::None);
    }
    let w22 = self::_the_limit_just_given(&[v_memory.clone()])?;
    let u22 = rt::unpack(&w22, 2)?;
    v_just = u22[0].clone();
    v__phrases = u22[1].clone();
    if (!rt::truthy(&v_just) || !rt::eq(&v_just, &v_hours)) {
        return Ok(V::None);
    }
    return Ok(crate::compose::fallback_chain::_choose(&[v_hours.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
}
static SIG_the_day_after: rt::Sig = rt::Sig { name: "the_day_after", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// "Can you just check" straight after the limit is the same limit, said in other words.
pub fn asked_to_check(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_just = V::Undef;
    let mut v_phrases = V::Undef;
    let mut v_covered = V::Undef;
    v_clean = rt::lower(&rt::strip(&rt::str(&{ let o23 = v_text.clone(); if rt::truthy(&o23) { o23 } else { rt::k(K + 0 /*  */).clone() } }))?)?;
    if !rt::truthy(&rt::method(&rt::g(n::G_CHECK_REQUEST), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    let w24 = self::_the_limit_just_given(&[v_memory.clone()])?;
    let u24 = rt::unpack(&w24, 2)?;
    v_just = u24[0].clone();
    v_phrases = u24[1].clone();
    if !rt::truthy(&v_just) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_CHECK_REQUEST_ALONE), "match", &[v_clean.clone()], &[])?) {
        v_covered = self::_words_of(&[v_phrases.clone()])?;
        if !rt::truthy(&v_covered) {
            return Ok(V::None);
        }
        if !{ let mut r25 = false;
        'g25: for x26 in rt::iter(&v_covered)? {
        let v_word = x26;
        if rt::contains(&rt::b(B::re_findall, &[rt::k(K + 4 /* [a-z]+ */).clone(), v_clean.clone()], &[])?, &v_word)? { r25 = true; break 'g25; }
        }
r25 } {
            return Ok(V::None);
        }
    }
    return Ok(crate::compose::fallback_chain::_choose(&[v_just.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
}
static SIG_asked_to_check: rt::Sig = rt::Sig { name: "asked_to_check", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The turn after an honest limit, or None when this is not that turn.
pub fn answer_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    return Ok({ let o27 = self::the_day_after(&[v_text.clone(), v_memory.clone()])?; if rt::truthy(&o27) { o27 } else { self::asked_to_check(&[v_text.clone(), v_memory.clone()])? } });
}
static SIG_answer_for: rt::Sig = rt::Sig { name: "answer_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_fallback, rt::import_from(crate::compose::ID, "fallback")?);
    rt::gset(n::G_fallback_data, rt::import_from(crate::compose::ID, "fallback_data")?);
    rt::gset(n::G_BARE_DAY, rt::pattern(rt::k(K + 5), &V::Int(0))?);
    rt::gset(n::G_CHECK_REQUEST, rt::pattern(rt::k(K + 6), &V::Int(0))?);
    rt::gset(n::G_CHECK_REQUEST_ALONE, rt::pattern(rt::k(K + 7), &V::Int(0))?);
    rt::gset(n::G_SHORT_WORDS, rt::k(K + 8).clone());
    rt::gset(n::G__the_limit_just_given, rt::def(&SIG__the_limit_just_given, vec![], self::_the_limit_just_given));
    rt::gset(n::G__the_hours_pool, rt::def(&SIG__the_hours_pool, vec![], self::_the_hours_pool));
    rt::gset(n::G__words_of, rt::def(&SIG__words_of, vec![], self::_words_of));
    rt::gset(n::G_the_day_after, rt::def(&SIG_the_day_after, vec![], self::the_day_after));
    rt::gset(n::G_asked_to_check, rt::def(&SIG_asked_to_check, vec![], self::asked_to_check));
    rt::gset(n::G_answer_for, rt::def(&SIG_answer_for, vec![], self::answer_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
