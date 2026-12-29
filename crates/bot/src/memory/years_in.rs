//! Generated from `bot/memory/years_in.py` by tools/py2rs.py.
//!
//! How long they have been doing the job they told me about, said back as a person would.
//!
//! Two turns of a chat:
//!
//!     im a teacher
//!     i have been doing it for 10 years
//!
//! The first turn is answered well ("Teacher - good to know. What do you like most about it?"). The
//! second is not: the whole bot says "Got it - you have been doing it for 10 years", which is the
//! line said back with a receipt on it. It answers nothing, asks nothing, and does not know that ten
//! years is a thing worth a word. The person is not filing a fact, they are telling me how long they
//! have stuck at something.
//!
//! So this reads the length, finds the job it is the length of - in the line ("i've been teaching")
//! or in the store, where the job was filed two turns ago - and says something about it. It is a
//! narrow reading on purpose:
//!
//! - the line has to be only the length statement: no question, no ask, nothing else in it. "i have
//!   been doing it for 10 years and i hate it" is a line about the last half, and the store's own
//!   readers keep it.
//! - there has to be a job: one filed in this chat, or one the line names with a job word. "i've been
//!   waiting for 10 years" is a length, and it is not a job, so it is left alone.
//! - the length has to be years or months. "i've been doing it for 10 minutes" is not a stint.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 402;
const K: u32 = 65903;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 32131;
    pub const G_pick: u32 = 32132;
    pub const G_facts: u32 = 32133;
    pub const G__A_LEAD_IN: u32 = 32134;
    pub const G__LISTEN: u32 = 32135;
    pub const G__A_LENGTH: u32 = 32136;
    pub const G__A_TAIL: u32 = 32137;
    pub const G_BEEN_AT_IT: u32 = 32138;
    pub const G_BEEN_AT_IT_BARE: u32 = 32139;
    pub const G_NOT_A_STINT: u32 = 32140;
    pub const G__A_GERUND: u32 = 32141;
    pub const G_THE_JOB_NOUNS: u32 = 32142;
    pub const G__a_job_word: u32 = 32143;
    pub const G__alike: u32 = 32144;
    pub const G__the_filed_job: u32 = 32145;
    pub const G__the_doing_and_the_length: u32 = 32146;
    pub const G__NUMBERS: u32 = 32147;
    pub const G__TENS: u32 = 32148;
    pub const G__the_count: u32 = 32149;
    pub const G__the_figure_in_words: u32 = 32150;
    pub const G_TENS_WORD: u32 = 32151;
    pub const G__with_an: u32 = 32152;
    pub const G__the_stint: u32 = 32153;
    pub const G__as_a: u32 = 32154;
    pub const G_the_years_in_the_doing: u32 = 32155;
    pub const G_THE_PRONOUN: u32 = 32156;
    pub const G_THEIR_LENGTH: u32 = 32157;
    pub const G__the_person_holding_a_job: u32 = 32158;
    pub const G__their_stint: u32 = 32159;
    pub const G_the_years_in_their_doing: u32 = 32160;
}


/// True when the doing is a job word or the gerund of one.
pub fn _a_job_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_doing = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_match = V::Undef;
    let mut v_stem = V::Undef;
    v_low = rt::lower(&rt::strip(&v_doing)?)?;
    if !rt::truthy(&v_low) {
        return Ok(V::Bool(false));
    }
    if rt::contains(&rt::g(n::G_THE_JOB_NOUNS), &v_low)? {
        return Ok(V::Bool(true));
    }
    v_match = rt::method(&rt::g(n::G__A_GERUND), "match", &[v_low.clone()], &[])?;
    if rt::truthy(&v_match) {
        v_stem = rt::method(&v_match, "group", &[rt::k(K + 0 /* stem */).clone()], &[])?;
        return Ok(V::Bool({ let mut r1 = false;
        'g1: for x2 in rt::iter(&rt::g(n::G_THE_JOB_NOUNS))? {
        let v_word = x2;
        if (rt::truthy(&v_stem) && rt::truthy(&rt::method(&v_word, "startswith", &[v_stem.clone()], &[])?)) { r1 = true; break 'g1; }
        }
r1 }));
    }
    return Ok(V::Bool(false));
}
static SIG__a_job_word: rt::Sig = rt::Sig { name: "_a_job_word", params: &["doing"], positional: 1, vararg: false, kwarg: false };

/// The line's doing and the filed job are the same work: "teaching" and "teacher".
pub fn _alike(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_doing = a[0].clone();
    let mut v_job = a[1].clone();
    let mut v_a = V::Undef;
    let mut v_b = V::Undef;
    v_a = rt::b(B::re_sub, &[rt::k(K + 1 /* [^a-z] */).clone(), rt::k(K + 2 /*  */).clone(), rt::lower(&v_doing)?], &[])?;
    v_b = rt::b(B::re_sub, &[rt::k(K + 1 /* [^a-z] */).clone(), rt::k(K + 2 /*  */).clone(), rt::lower(&v_job)?], &[])?;
    if (!rt::truthy(&v_a) || !rt::truthy(&v_b)) {
        return Ok(V::Bool(false));
    }
    if (rt::contains(&v_b, &v_a)? || rt::contains(&v_a, &v_b)?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::eq(&rt::slice(&v_a, &V::None, &V::Int(4), &V::None)?, &rt::slice(&v_b, &V::None, &V::Int(4), &V::None)?)));
}
static SIG__alike: rt::Sig = rt::Sig { name: "_alike", params: &["doing", "job"], positional: 2, vararg: false, kwarg: false };

/// The job this chat filed, or "".
pub fn _the_filed_job(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_user = V::Undef;
    let mut v_job = V::Undef;
    let mut v_log = V::Undef;
    let mut v_fact = V::Undef;
    let mut v_value = V::Undef;
    v_user = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 3 /* user */))? } else { V::None };
    if rt::isa(&v_user, &[B::dict]) {
        v_job = rt::get(&v_user, rt::k(K + 4 /* job */))?;
        if (rt::isa(&v_job, &[B::str]) && rt::truthy(&rt::strip(&v_job)?)) {
            return Ok(rt::strip(&v_job)?);
        }
    }
    v_log = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 5 /* facts_log */))? } else { V::None };
    'l5: for x3 in rt::iter(&rt::b(B::reversed, &[{ let o4 = v_log.clone(); if rt::truthy(&o4) { o4 } else { V::list(vec![]) } }], &[])?)? {
        v_fact = x3;
        if (rt::isa(&v_fact, &[B::dict]) && rt::eq_str(&rt::get(&v_fact, rt::k(K + 6 /* key */))?, "job")) {
            v_value = rt::get(&v_fact, rt::k(K + 7 /* value */))?;
            if (rt::isa(&v_value, &[B::str]) && rt::truthy(&rt::strip(&v_value)?)) {
                return Ok(rt::strip(&v_value)?);
            }
        }
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG__the_filed_job: rt::Sig = rt::Sig { name: "_the_filed_job", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The job and the length this line is the length of, or ("", 0, "years").
pub fn _the_doing_and_the_length(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_match = V::Undef;
    let mut v_doing = V::Undef;
    let mut v_filed = V::Undef;
    let mut v_named = V::Undef;
    let mut v_filing = V::Undef;
    let mut v_count = V::Undef;
    let mut v_unit = V::Undef;
    if !rt::isa(&v_text, &[B::str]) {
        return Ok(rt::k(K + 8).clone());
    }
    v_said = rt::strip(&v_text)?;
    if (!rt::truthy(&v_said) || rt::contains(&v_said, rt::k(K + 9 /* ? */))?) {
        return Ok(rt::k(K + 8).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_NOT_A_STINT), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 8).clone());
    }
    v_match = { let o6 = rt::method(&rt::g(n::G_BEEN_AT_IT), "fullmatch", &[v_said.clone()], &[])?; if rt::truthy(&o6) { o6 } else { rt::method(&rt::g(n::G_BEEN_AT_IT_BARE), "fullmatch", &[v_said.clone()], &[])? } };
    if !rt::truthy(&v_match) {
        return Ok(rt::k(K + 8).clone());
    }
    v_doing = rt::strip(&{ let o7 = rt::method(&v_match, "group", &[rt::k(K + 10 /* doing */).clone()], &[])?; if rt::truthy(&o7) { o7 } else { rt::k(K + 2 /*  */).clone() } })?;
    v_doing = rt::b(B::re_sub, &[rt::k(K + 11 /* ^(?:a|an|the)\\s+ */).clone(), rt::k(K + 2 /*  */).clone(), v_doing.clone()], &[("flags", V::Int(2))])?;
    v_filed = self::_the_filed_job(&[v_memory.clone()])?;
    if !rt::truthy(&v_filed) {
        return Ok(rt::k(K + 8).clone());
    }
    v_named = V::Bool(!rt::truthy(&rt::b(B::re_fullmatch, &[rt::k(K + 12 /* (?:doing\\s+)?(?:it|that|this|the\\s+job) */).clone(), { let o8 = v_doing.clone(); if rt::truthy(&o8) { o8 } else { rt::k(K + 2 /*  */).clone() } }, V::Int(2)], &[])?));
    if (rt::truthy(&v_named) && !rt::truthy(&self::_alike(&[v_doing.clone(), v_filed.clone()])?)) {
        return Ok(rt::k(K + 8).clone());
    }
    v_filing = v_filed.clone();
    v_count = self::_the_count(&[rt::method(&v_match, "group", &[rt::k(K + 13 /* count */).clone()], &[])?])?;
    v_unit = if rt::truthy(&rt::method(&rt::lower(&{ let o9 = rt::method(&v_match, "group", &[rt::k(K + 14 /* unit */).clone()], &[])?; if rt::truthy(&o9) { o9 } else { rt::k(K + 2 /*  */).clone() } })?, "startswith", &[rt::k(K + 15).clone()], &[])?) { rt::k(K + 16 /* months */).clone() } else { rt::k(K + 17 /* years */).clone() };
    return Ok(V::tuple(vec![v_filing.clone(), v_count.clone(), v_unit.clone()]));
}
static SIG__the_doing_and_the_length: rt::Sig = rt::Sig { name: "_the_doing_and_the_length", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The figure a person said, as a number.
pub fn _the_count(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_low = V::Undef;
    v_low = rt::lower(&rt::strip(&rt::str(&{ let o10 = v_word.clone(); if rt::truthy(&o10) { o10 } else { rt::k(K + 2 /*  */).clone() } }))?)?;
    if rt::truthy(&rt::method(&v_low, "isdigit", &[], &[])?) {
        return Ok(rt::b(B::int, &[v_low.clone()], &[])?);
    }
    if rt::contains(&rt::g(n::G__NUMBERS), &v_low)? {
        return Ok(rt::method(&rt::g(n::G__NUMBERS), "index", &[v_low.clone()], &[])?);
    }
    return Ok(rt::method(&{ let mut d11 = rt::Dict::default();
rt::dict_put(&mut d11, rt::k(K + 18 /* a */).clone(), V::Int(1))?;
rt::dict_put(&mut d11, rt::k(K + 19 /* an */).clone(), V::Int(1))?;
rt::dict_put(&mut d11, rt::k(K + 20 /* a few */).clone(), V::Int(3))?;
rt::dict_put(&mut d11, rt::k(K + 21 /* a couple of */).clone(), V::Int(2))?;
rt::dict_put(&mut d11, rt::k(K + 22 /* several */).clone(), V::Int(4))?;
rt::dict_put(&mut d11, rt::k(K + 23 /* many */).clone(), V::Int(8))?;
V::dict(d11) }, "get", &[v_low.clone(), V::Int(0)], &[])?);
}
static SIG__the_count: rt::Sig = rt::Sig { name: "_the_count", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// Ten, twelve, fifteen: a length as a person says it.
pub fn _the_figure_in_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_count = a[0].clone();
    let mut v_whole = V::Undef;
    let mut v_tens = V::Undef;
    let mut v_ones = V::Undef;
    v_whole = rt::b(B::int, &[rt::b(B::round, &[v_count.clone()], &[])?], &[])?;
    if { let c12_0 = V::Int(0); let c12_1 = v_whole.clone(); rt::le(&c12_0, &c12_1)? && { let c12_2 = V::int(rt::len(&rt::g(n::G__NUMBERS))?); rt::lt(&c12_1, &c12_2)? } } {
        return Ok(rt::method(&rt::index(&rt::g(n::G__NUMBERS), &v_whole)?, "capitalize", &[], &[])?);
    }
    if rt::lt(&v_whole, &V::Int(100))? {
        let w13 = rt::b(B::divmod, &[v_whole.clone(), V::Int(10)], &[])?;
        let u13 = rt::unpack(&w13, 2)?;
        v_tens = u13[0].clone();
        v_ones = u13[1].clone();
        return Ok(rt::method(&rt::add(&self::TENS_WORD(&[v_tens.clone()])?, &if rt::truthy(&v_ones) { rt::add(rt::k(K + 24 /* - */), &rt::index(&rt::g(n::G__NUMBERS), &v_ones)?)? } else { rt::k(K + 2 /*  */).clone() })?, "capitalize", &[], &[])?);
    }
    return Ok(rt::str(&v_whole));
}
static SIG__the_figure_in_words: rt::Sig = rt::Sig { name: "_the_figure_in_words", params: &["count"], positional: 1, vararg: false, kwarg: false };

/// The tens a figure is said in: 2 -> "twenty".
pub fn TENS_WORD(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_tens = a[0].clone();
    return Ok(if { let c14_0 = V::Int(0); let c14_1 = v_tens.clone(); rt::le(&c14_0, &c14_1)? && { let c14_2 = V::int(rt::len(&rt::g(n::G__TENS))?); rt::lt(&c14_1, &c14_2)? } } { rt::index(&rt::g(n::G__TENS), &v_tens)? } else { rt::str(&v_tens) });
}
static SIG_TENS_WORD: rt::Sig = rt::Sig { name: "TENS_WORD", params: &["tens"], positional: 1, vararg: false, kwarg: false };

/// "an engineer", "a teacher".
pub fn _with_an(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    return Ok(rt::add(&if rt::contains(rt::k(K + 25 /* aeiou */), &rt::lower(&rt::slice(&v_word, &V::None, &V::Int(1), &V::None)?)?)? { rt::k(K + 26 /* an  */).clone() } else { rt::k(K + 27 /* a  */).clone() }, &v_word)?);
}
static SIG__with_an: rt::Sig = rt::Sig { name: "_with_an", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The sentence the length deserves, in the words the job is said in.
pub fn _the_stint(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_job = a[0].clone();
    let mut v_count = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_said = a[3].clone();
    let mut v_unit = a[4].clone();
    let mut v_figure = V::Undef;
    let mut v_frames = V::Undef;
    if (rt::eq_str(&v_unit, "months") && rt::lt(&v_count, &V::Int(24))?) {
        v_figure = self::_the_figure_in_words(&[v_count.clone()])?;
        if rt::lt(&v_count, &V::Int(12))? {
            v_frames = rt::k(K + 28).clone();
        } else {
            v_frames = rt::k(K + 29).clone();
        }
        return Ok(crate::compose::pick(&[V::list({ let mut l15: Vec<V> = Vec::new();
        for x16 in rt::iter(&v_frames)? {
        let v_f = x16;
        l15.push(rt::method(&v_f, "format", &[], &[("figure", v_figure.clone()), ("at_it", self::_as_a(&[v_job.clone()])?)])?);
        }
l15 }), { let o18 = v_memory.clone(); if rt::truthy(&o18) { o18 } else { V::dict(rt::Dict::default()) } }, { let mut s19 = String::new(); rt::push_str(&mut s19, &v_said); s19.push_str(" "); rt::push_str(&mut s19, &v_job); V::from(s19) }])?);
    }
    if rt::eq_str(&v_unit, "months") {
        v_count = rt::floor_div(&v_count, &V::Int(12))?;
    }
    v_figure = self::_the_figure_in_words(&[v_count.clone()])?;
    if rt::lt(&v_count, &V::Float(1.5))? {
        v_frames = rt::k(K + 30).clone();
        return Ok(crate::compose::pick(&[V::list({ let mut l20: Vec<V> = Vec::new();
        for x21 in rt::iter(&v_frames)? {
        let v_f = x21;
        l20.push(rt::method(&v_f, "format", &[], &[("at_it", self::_as_a(&[v_job.clone()])?)])?);
        }
l20 }), { let o23 = v_memory.clone(); if rt::truthy(&o23) { o23 } else { V::dict(rt::Dict::default()) } }, { let mut s24 = String::new(); rt::push_str(&mut s24, &v_said); s24.push_str(" "); rt::push_str(&mut s24, &v_job); V::from(s24) }])?);
    }
    v_frames = rt::k(K + 31).clone();
    return Ok(crate::compose::pick(&[V::list({ let mut l25: Vec<V> = Vec::new();
    for x26 in rt::iter(&v_frames)? {
    let v_f = x26;
    l25.push(rt::method(&v_f, "format", &[], &[("figure", v_figure.clone()), ("at_it", self::_as_a(&[v_job.clone()])?)])?);
    }
l25 }), { let o28 = v_memory.clone(); if rt::truthy(&o28) { o28 } else { V::dict(rt::Dict::default()) } }, { let mut s29 = String::new(); rt::push_str(&mut s29, &v_said); s29.push_str(" "); rt::push_str(&mut s29, &v_job); V::from(s29) }])?);
}
static SIG__the_stint: rt::Sig = rt::Sig { name: "_the_stint", params: &["job", "count", "memory", "said", "unit"], positional: 5, vararg: false, kwarg: false };

/// "as a teacher", "as an engineer".
pub fn _as_a(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_job = a[0].clone();
    return Ok(rt::add(rt::k(K + 32 /* as  */), &self::_with_an(&[v_job.clone()])?)?);
}
static SIG__as_a: rt::Sig = rt::Sig { name: "_as_a", params: &["job"], positional: 1, vararg: false, kwarg: false };

/// The reply for a line that is only how long they have been at the job, or "".
pub fn the_years_in_the_doing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_job = V::Undef;
    let mut v_count = V::Undef;
    let mut v_unit = V::Undef;
    let w30 = self::_the_doing_and_the_length(&[v_text.clone(), v_memory.clone()])?;
    let u30 = rt::unpack(&w30, 3)?;
    v_job = u30[0].clone();
    v_count = u30[1].clone();
    v_unit = u30[2].clone();
    if (!rt::truthy(&v_job) || rt::le(&v_count, &V::Int(0))?) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    return Ok(self::_the_stint(&[v_job.clone(), v_count.clone(), v_memory.clone(), v_text.clone(), v_unit.clone()])?);
}
static SIG_the_years_in_the_doing: rt::Sig = rt::Sig { name: "the_years_in_the_doing", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The most recent person of theirs with a job filed, whose pronoun fits, or ("", "").
pub fn _the_person_holding_a_job(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_who = a[1].clone();
    let mut v_fits = V::Undef;
    let mut v_log = V::Undef;
    let mut v_fact = V::Undef;
    let mut v_value = V::Undef;
    let mut v_relation = V::Undef;
    let mut v_job = V::Undef;
    v_fits = rt::method(&{ let mut d31 = rt::Dict::default();
rt::dict_put(&mut d31, rt::k(K + 33 /* she */).clone(), rt::g(crate::memory::facts::n::G_SHE))?;
rt::dict_put(&mut d31, rt::k(K + 34 /* he */).clone(), rt::g(crate::memory::facts::n::G_HE))?;
V::dict(d31) }, "get", &[v_who.clone(), rt::bit_or(&rt::g(crate::memory::facts::n::G_SHE), &rt::g(crate::memory::facts::n::G_HE))?], &[])?;
    v_log = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 5 /* facts_log */))? } else { V::None };
    'l34: for x32 in rt::iter(&rt::b(B::reversed, &[{ let o33 = v_log.clone(); if rt::truthy(&o33) { o33 } else { V::list(vec![]) } }], &[])?)? {
        v_fact = x32;
        if (!rt::isa(&v_fact, &[B::dict]) || !rt::eq_str(&rt::get(&v_fact, rt::k(K + 6 /* key */))?, "other")) {
            continue 'l34;
        }
        v_value = rt::get(&v_fact, rt::k(K + 7 /* value */))?;
        if !rt::isa(&v_value, &[B::dict]) {
            continue 'l34;
        }
        v_relation = rt::lower(&rt::strip(&rt::str(&{ let o35 = rt::get(&v_value, rt::k(K + 36 /* who */))?; if rt::truthy(&o35) { o35 } else { rt::k(K + 2 /*  */).clone() } }))?)?;
        v_job = rt::strip(&rt::str(&{ let o36 = rt::get(&v_value, rt::k(K + 4 /* job */))?; if rt::truthy(&o36) { o36 } else { rt::k(K + 2 /*  */).clone() } }))?;
        if (!rt::truthy(&v_relation) || !rt::truthy(&v_job)) {
            continue 'l34;
        }
        if rt::contains(&v_fits, &v_relation)? {
            return Ok(V::tuple(vec![v_relation.clone(), v_job.clone()]));
        }
    }
    return Ok(rt::k(K + 37).clone());
}
static SIG__the_person_holding_a_job: rt::Sig = rt::Sig { name: "_the_person_holding_a_job", params: &["memory", "who"], positional: 2, vararg: false, kwarg: false };

/// The sentence their length of service deserves.
pub fn _their_stint(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_relation = a[0].clone();
    let mut v_job = a[1].clone();
    let mut v_count = a[2].clone();
    let mut v_memory = a[3].clone();
    let mut v_said = a[4].clone();
    let mut v_unit = a[5].clone();
    let mut v_theirs = V::Undef;
    let mut v_frames = V::Undef;
    let mut v_span = V::Undef;
    let mut v_figure = V::Undef;
    let mut v_low = V::Undef;
    v_theirs = rt::add(rt::k(K + 38 /* Your  */), &v_relation)?;
    if !rt::truthy(&v_count) {
        v_frames = rt::k(K + 39).clone();
        return Ok(crate::compose::pick(&[V::list({ let mut l37: Vec<V> = Vec::new();
        for x38 in rt::iter(&v_frames)? {
        let v_f = x38;
        l37.push(rt::method(&v_f, "format", &[], &[("theirs", v_theirs.clone())])?);
        }
l37 }), { let o40 = v_memory.clone(); if rt::truthy(&o40) { o40 } else { V::dict(rt::Dict::default()) } }, { let mut s41 = String::new(); rt::push_str(&mut s41, &v_said); s41.push_str(" "); rt::push_str(&mut s41, &v_job); V::from(s41) }])?);
    }
    v_span = if (rt::eq_str(&v_unit, "months") && rt::lt(&v_count, &V::Int(24))?) { rt::k(K + 16 /* months */).clone() } else { rt::k(K + 17 /* years */).clone() };
    if (rt::eq_str(&v_span, "years") && rt::eq_str(&v_unit, "months")) {
        v_count = rt::floor_div(&v_count, &V::Int(12))?;
    }
    v_figure = self::_the_figure_in_words(&[v_count.clone()])?;
    v_low = rt::lower(&v_figure)?;
    if (rt::eq_str(&v_span, "months") && rt::lt(&v_count, &V::Int(12))?) {
        v_frames = rt::k(K + 40).clone();
    } else {
        v_frames = V::tuple(vec![rt::add(&rt::add(rt::k(K + 41 /* {theirs} has been {a_job} for {low}  */), &v_span)?, rt::k(K + 42 /*  - that's a long stretch. */))?, rt::add(&rt::add(rt::k(K + 43 /* {figure}  */), &v_span)?, rt::k(K + 44 /*  is a long time for {theirs_lower} to stay in one job. */))?, rt::add(&rt::add(rt::k(K + 41 /* {theirs} has been {a_job} for {low}  */), &v_span)?, rt::k(K + 45 /* . That is a lot of years behind them. */))?]);
    }
    return Ok(crate::compose::pick(&[V::list({ let mut l42: Vec<V> = Vec::new();
    for x43 in rt::iter(&v_frames)? {
    let v_f = x43;
    l42.push(rt::method(&v_f, "format", &[], &[("theirs", v_theirs.clone()), ("theirs_lower", rt::lower(&v_theirs)?), ("figure", v_figure.clone()), ("low", v_low.clone()), ("a_job", self::_with_an(&[v_job.clone()])?)])?);
    }
l42 }), { let o45 = v_memory.clone(); if rt::truthy(&o45) { o45 } else { V::dict(rt::Dict::default()) } }, { let mut s46 = String::new(); rt::push_str(&mut s46, &v_said); s46.push_str(" "); rt::push_str(&mut s46, &v_job); V::from(s46) }])?);
}
static SIG__their_stint: rt::Sig = rt::Sig { name: "_their_stint", params: &["relation", "job", "count", "memory", "said", "unit"], positional: 6, vararg: false, kwarg: false };

/// The reply for a line that is only how long a person of theirs has been at their job, or "".
pub fn the_years_in_their_doing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_match = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_relation = V::Undef;
    let mut v_job = V::Undef;
    let mut v_doing = V::Undef;
    let mut v_named = V::Undef;
    let mut v_count = V::Undef;
    let mut v_months = V::Undef;
    if (!rt::isa(&v_text, &[B::str]) || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    v_said = rt::strip(&v_text)?;
    if (!rt::truthy(&v_said) || rt::contains(&v_said, rt::k(K + 9 /* ? */))?) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    v_match = rt::method(&rt::g(n::G_THEIR_LENGTH), "fullmatch", &[v_said.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    v_unit = rt::lower(&{ let o47 = rt::method(&v_match, "group", &[rt::k(K + 14 /* unit */).clone()], &[])?; if rt::truthy(&o47) { o47 } else { rt::k(K + 17 /* years */).clone() } })?;
    let w48 = self::_the_person_holding_a_job(&[v_memory.clone(), rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 36 /* who */).clone()], &[])?)?])?;
    let u48 = rt::unpack(&w48, 2)?;
    v_relation = u48[0].clone();
    v_job = u48[1].clone();
    if !rt::truthy(&v_relation) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    v_doing = rt::strip(&{ let o49 = rt::method(&v_match, "group", &[rt::k(K + 10 /* doing */).clone()], &[])?; if rt::truthy(&o49) { o49 } else { rt::k(K + 2 /*  */).clone() } })?;
    v_doing = rt::b(B::re_sub, &[rt::k(K + 11 /* ^(?:a|an|the)\\s+ */).clone(), rt::k(K + 2 /*  */).clone(), v_doing.clone()], &[("flags", V::Int(2))])?;
    v_named = V::Bool(!rt::truthy(&rt::b(B::re_fullmatch, &[rt::k(K + 12 /* (?:doing\\s+)?(?:it|that|this|the\\s+job) */).clone(), { let o50 = v_doing.clone(); if rt::truthy(&o50) { o50 } else { rt::k(K + 2 /*  */).clone() } }, V::Int(2)], &[])?));
    if (rt::truthy(&v_named) && !rt::truthy(&self::_alike(&[v_doing.clone(), v_job.clone()])?)) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    v_count = self::_the_count(&[rt::method(&v_match, "group", &[rt::k(K + 13 /* count */).clone()], &[])?])?;
    v_months = rt::method(&v_unit, "startswith", &[rt::k(K + 15).clone()], &[])?;
    if (!rt::truthy(&v_count) && !rt::contains(rt::k(K + 46), &rt::lower(&{ let o51 = rt::method(&v_match, "group", &[rt::k(K + 13 /* count */).clone()], &[])?; if rt::truthy(&o51) { o51 } else { rt::k(K + 2 /*  */).clone() } })?)?) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    return Ok(self::_their_stint(&[v_relation.clone(), v_job.clone(), v_count.clone(), v_memory.clone(), v_said.clone(), if rt::truthy(&v_months) { rt::k(K + 16 /* months */).clone() } else { rt::k(K + 17 /* years */).clone() }])?);
}
static SIG_the_years_in_their_doing: rt::Sig = rt::Sig { name: "the_years_in_their_doing", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_facts, rt::import_from(crate::memory::ID, "facts")?);
    rt::gset(n::G__A_LEAD_IN, rt::k(K + 47).clone());
    rt::gset(n::G__LISTEN, rt::k(K + 48 /* listen\\s*,\\s* */).clone());
    rt::gset(n::G__A_LENGTH, rt::k(K + 49).clone());
    rt::gset(n::G__A_TAIL, rt::k(K + 50).clone());
    rt::gset(n::G_BEEN_AT_IT, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G__A_LEAD_IN, "_A_LEAD_IN")?, rt::k(K + 51))?, &rt::g_checked(n::G__A_LENGTH, "_A_LENGTH")?)?, &rt::g_checked(n::G__A_TAIL, "_A_TAIL")?)?, &V::Int(2))?);
    rt::gset(n::G_BEEN_AT_IT_BARE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G__A_LEAD_IN, "_A_LEAD_IN")?, rt::k(K + 52 /* (?:been\\s+|doing\\s+it\\s+)(?P<doing>[a-z][a-z' ]{0,20}?)?\\s* */))?, &rt::g_checked(n::G__A_LENGTH, "_A_LENGTH")?)?, &rt::g_checked(n::G__A_TAIL, "_A_TAIL")?)?, &V::Int(2))?);
    rt::gset(n::G_NOT_A_STINT, rt::pattern(rt::k(K + 53 /* \\b(?:minutes?|mins?|hours?|hrs?|days?|weeks?)\\b */), &V::Int(2))?);
    rt::gset(n::G__A_GERUND, rt::pattern(rt::k(K + 54 /* ^(?P<stem>[a-z]{3,}?)(?:ing|in)$ */), &V::Int(2))?);
    rt::gset(n::G_THE_JOB_NOUNS, rt::b(B::frozenset, &[rt::g_checked(crate::memory::facts::n::G_JOB_WORDS, "JOB_WORDS")?], &[])?);
    rt::gset(n::G__a_job_word, rt::def(&SIG__a_job_word, vec![], self::_a_job_word));
    rt::gset(n::G__alike, rt::def(&SIG__alike, vec![], self::_alike));
    rt::gset(n::G__the_filed_job, rt::def(&SIG__the_filed_job, vec![], self::_the_filed_job));
    rt::gset(n::G__the_doing_and_the_length, rt::def(&SIG__the_doing_and_the_length, vec![], self::_the_doing_and_the_length));
    rt::gset(n::G__NUMBERS, rt::k(K + 55).clone());
    rt::gset(n::G__TENS, rt::k(K + 56).clone());
    rt::gset(n::G__the_count, rt::def(&SIG__the_count, vec![], self::_the_count));
    rt::gset(n::G__the_figure_in_words, rt::def(&SIG__the_figure_in_words, vec![], self::_the_figure_in_words));
    rt::gset(n::G_TENS_WORD, rt::def(&SIG_TENS_WORD, vec![], self::TENS_WORD));
    rt::gset(n::G__with_an, rt::def(&SIG__with_an, vec![], self::_with_an));
    rt::gset(n::G__the_stint, rt::def(&SIG__the_stint, vec![V::Undef, V::Undef, V::None, rt::k(K + 2 /*  */).clone(), rt::k(K + 17 /* years */).clone()], self::_the_stint));
    rt::gset(n::G__as_a, rt::def(&SIG__as_a, vec![], self::_as_a));
    rt::gset(n::G_the_years_in_the_doing, rt::def(&SIG_the_years_in_the_doing, vec![], self::the_years_in_the_doing));
    rt::gset(n::G_THE_PRONOUN, rt::pattern(rt::k(K + 57), &V::Int(2))?);
    rt::gset(n::G_THEIR_LENGTH, rt::pattern(rt::k(K + 58), &V::Int(2))?);
    rt::gset(n::G__the_person_holding_a_job, rt::def(&SIG__the_person_holding_a_job, vec![], self::_the_person_holding_a_job));
    rt::gset(n::G__their_stint, rt::def(&SIG__their_stint, vec![V::Undef, V::Undef, V::Undef, V::None, rt::k(K + 2 /*  */).clone(), rt::k(K + 17 /* years */).clone()], self::_their_stint));
    rt::gset(n::G_the_years_in_their_doing, rt::def(&SIG_the_years_in_their_doing, vec![], self::the_years_in_their_doing));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
