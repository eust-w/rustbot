//! Generated from `bot/compose/pace.py` by tools/py2rs.py.
//!
//! The pace of the plan the bot just gave: "how slowly should i build up", "how fast should i go".
//!
//! The person has a plan in hand - "run-walk to start, one minute of easy jogging to two of walking,
//! twenty minutes, three times a week, and add a minute of running a week" - and asks how fast or how
//! slowly to go at it. The rate is already in the answer they were given, so the reply hands it back
//! rather than looking the question up or saying it cannot be answered:
//!
//!     how slowly should i build up   "Slowly, a step at a time: add a minute of running a week for
//!                                     six weeks. The rest of the plan is the check on it: one minute
//!                                     of easy jogging to two of walking, three times a week."
//!
//! The same reading answers the length of it - "how long should i keep that up", "how long do i keep
//! going" - from the answer's own mark ("two or three weeks of doing it the same way"), because the
//! person is asking about the advice in front of them and not about the world.
//!
//! Only a line that names nothing of its own qualifies. "how fast should i run a 5k" names the 5k and
//! has an answer in the knowledge base, so it is left to that module; a bare "how fast should i be
//! going" has no subject and is asking about the answer in front of it, which is exactly what this
//! reads. And a line only gets this when the last answer really does say a pace: with no rate in it
//! there is nothing to hand back, and the composer answers as it did before.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 72;
const K: u32 = 6570;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 8166;
    pub const G_pick: u32 = 8167;
    pub const G_PACE_ASK: u32 = 8168;
    pub const G_KEEP_UP_ASK: u32 = 8169;
    pub const G__A_LENGTH: u32 = 8170;
    pub const G__A_RATE_LEAD: u32 = 8171;
    pub const G__ALLOWED: u32 = 8172;
    pub const G__KEEP_ALLOWED: u32 = 8173;
    pub const G__STEP: u32 = 8174;
    pub const G__PACE: u32 = 8175;
    pub const G__TEST: u32 = 8176;
    pub const G__LEADS: u32 = 8177;
    pub const G__REST: u32 = 8178;
    pub const G__NEXT: u32 = 8179;
    pub const G__TESTED: u32 = 8180;
    pub const G__clean: u32 = 8181;
    pub const G_asks_the_pace: u32 = 8182;
    pub const G__last_answer: u32 = 8183;
    pub const G__clauses: u32 = 8184;
    pub const G__trim: u32 = 8185;
    pub const G__parts: u32 = 8186;
    pub const G__CONTINUES: u32 = 8187;
    pub const G__the_next_step: u32 = 8188;
    pub const G__a_lead_in: u32 = 8189;
    pub const G__a_pace_reply: u32 = 8190;
    pub const G_asks_the_keep_up: u32 = 8191;
    pub const G__NOT_A_TAIL: u32 = 8192;
    pub const G__the_doing: u32 = 8193;
    pub const G__DANGLES: u32 = 8194;
    pub const G__A_PORTION: u32 = 8195;
    pub const G__the_length: u32 = 8196;
    pub const G__names_it: u32 = 8197;
    pub const G__stems: u32 = 8198;
    pub const G__STOPPED: u32 = 8199;
    pub const G__content: u32 = 8200;
    pub const G__about_the_same_thing: u32 = 8201;
    pub const G__the_advice_length: u32 = 8202;
    pub const G__asked_stems: u32 = 8203;
    pub const G__ASK_WORDS: u32 = 8204;
    pub const G__bot_turns: u32 = 8205;
    pub const G__KEEP_LEADS: u32 = 8206;
    pub const G__KEEP_MARK: u32 = 8207;
    pub const G__a_keep_reply: u32 = 8208;
    pub const G_the_keep_up_line: u32 = 8209;
    pub const G__keep_up_reply_for: u32 = 8210;
    pub const G_the_pace_line: u32 = 8211;
    pub const G_reply_for: u32 = 8212;
    pub const G__as_clause: u32 = 8213;
}


pub fn _clean(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?);
}
static SIG__clean: rt::Sig = rt::Sig { name: "_clean", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks how slowly or how fast and names no subject of its own.
///
/// A subject *the answer above already named* is not a subject of the line's own: "how slowly
/// should i add the stock" after a recipe that talks about the stock is asking about the answer
/// in hand. Anything else named - a 5k, a rowing machine, onions - has an entry of its own and is
/// left to the module that has it.
pub fn asks_the_pace(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_answer = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_words = V::Undef;
    let mut v_in_the_answer = V::Undef;
    v_said = rt::method(&self::_clean(&[v_text.clone()])?, "strip", &[rt::k(K + 2 /*  ?!.,;:'\" */).clone()], &[])?;
    v_found = rt::method(&rt::g(n::G_PACE_ASK), "search", &[v_said.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::Bool(false));
    }
    v_rest = rt::split(&rt::method(&rt::add(&rt::add(&rt::slice(&v_said, &V::None, &rt::method(&v_found, "start", &[], &[])?, &V::None)?, rt::k(K + 0 /*   */))?, &rt::slice(&v_said, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?)?, "replace", &[rt::k(K + 3 /* 's */).clone(), rt::k(K + 0 /*   */).clone()], &[])?)?;
    v_words = V::list({ let mut l2: Vec<V> = Vec::new();
    for x3 in rt::iter(&v_rest)? {
    let v_w = x3;
    l2.push(rt::b(B::re_sub, &[rt::k(K + 4 /* [^a-z0-9] */).clone(), rt::k(K + 1 /*  */).clone(), v_w.clone()], &[])?);
    }
l2 });
    v_words = V::list({ let mut l4: Vec<V> = Vec::new();
    for x5 in rt::iter(&v_words)? {
    let v_w = x5;
    if !rt::truthy(&v_w) { continue; }
    l4.push(v_w.clone());
    }
l4 });
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(true));
    }
    v_in_the_answer = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 5 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o6 = v_answer.clone(); if rt::truthy(&o6) { o6 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?], &[])?;
    return Ok(V::Bool({ let mut r7 = true;
    'g7: for x8 in rt::iter(&v_words)? {
    let v_w = x8;
    if !(rt::contains(&rt::g(n::G__ALLOWED), &v_w)? || rt::contains(&v_in_the_answer, &v_w)?) { r7 = false; break 'g7; }
    }
r7 }));
}
static SIG_asks_the_pace: rt::Sig = rt::Sig { name: "asks_the_pace", params: &["text", "answer"], positional: 2, vararg: false, kwarg: false };

pub fn _last_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    v_turns = { let o9 = rt::get(&{ let o11 = v_memory.clone(); if rt::truthy(&o11) { o11 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* turns */))?; if rt::truthy(&o9) { o9 } else { V::list(vec![]) } };
    'l13: for x12 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_turn = x12;
        if rt::isa(&v_turn, &[B::dict]) {
            v_said = rt::strip(&rt::str(&{ let o14 = rt::get(&v_turn, rt::k(K + 7 /* bot */))?; if rt::truthy(&o14) { o14 } else { rt::k(K + 1 /*  */).clone() } }))?;
            if rt::truthy(&v_said) {
                return Ok(v_said.clone());
            }
        }
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__last_answer: rt::Sig = rt::Sig { name: "_last_answer", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The answer cut into the short pieces a pace is said in: on sentence ends and commas.
pub fn _clauses(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_pieces = V::Undef;
    let mut v_out = V::Undef;
    let mut v_piece = V::Undef;
    let mut v_text = V::Undef;
    v_pieces = rt::b(B::re_split, &[rt::k(K + 8 /* (?<=[.;!?])\\s+|;\\s*|,\\s*|:\\s+|\\s+-\\s+ */).clone(), rt::str(&{ let o15 = v_answer.clone(); if rt::truthy(&o15) { o15 } else { rt::k(K + 1 /*  */).clone() } })], &[])?;
    v_out = V::list(vec![]);
    'l17: for x16 in rt::iter(&v_pieces)? {
        v_piece = x16;
        v_text = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::method(&v_piece, "strip", &[rt::k(K + 9 /*  ,.; */).clone()], &[])?)?], &[])?;
        v_text = rt::b(B::re_sub, &[rt::k(K + 10 /* ^(?:and|but|then|so)\\s+ */).clone(), rt::k(K + 1 /*  */).clone(), v_text.clone()], &[("flags", V::Int(2))])?;
        if rt::truthy(&v_text) {
            let _ = rt::method(&v_out, "append", &[v_text.clone()], &[])?;
        }
    }
    return Ok(v_out.clone());
}
static SIG__clauses: rt::Sig = rt::Sig { name: "_clauses", params: &["answer"], positional: 1, vararg: false, kwarg: false };

/// A clause short enough to read out, cut at a comma rather than mid-phrase.
pub fn _trim(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_most = a[1].clone();
    let mut v_cut = V::Undef;
    let mut v_comma = V::Undef;
    let mut v_space = V::Undef;
    if rt::le(&V::int(rt::len(&v_text)?), &v_most)? {
        return Ok(v_text.clone());
    }
    v_cut = rt::slice(&v_text, &V::None, &v_most, &V::None)?;
    v_comma = rt::method(&v_cut, "rfind", &[rt::k(K + 11 /* , */).clone()], &[])?;
    if rt::gt(&v_comma, &rt::floor_div(&v_most, &V::Int(2))?)? {
        v_cut = rt::slice(&v_cut, &V::None, &v_comma, &V::None)?;
    } else {
        v_space = rt::method(&v_cut, "rfind", &[rt::k(K + 0 /*   */).clone()], &[])?;
        if rt::gt(&v_space, &rt::floor_div(&v_most, &V::Int(2))?)? {
            v_cut = rt::slice(&v_cut, &V::None, &v_space, &V::None)?;
        }
    }
    return Ok(rt::method(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&v_cut)?], &[])?, "rstrip", &[rt::k(K + 12 /* ,;: */).clone()], &[])?);
}
static SIG__trim: rt::Sig = rt::Sig { name: "_trim", params: &["text", "most"], positional: 2, vararg: false, kwarg: false };

/// The answer's own pace, best first, its own test, and the step that comes after it.
pub fn _parts(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_clauses = V::Undef;
    let mut v_stepped = V::Undef;
    let mut v_timed = V::Undef;
    let mut v_test = V::Undef;
    let mut v_after = V::Undef;
    let mut v_index = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_pace = V::Undef;
    v_clauses = self::_clauses(&[v_answer.clone()])?;
    let p18_0 = V::list(vec![]);
    let p18_1 = V::list(vec![]);
    let p18_2 = rt::k(K + 1 /*  */).clone();
    let p18_3 = rt::k(K + 1 /*  */).clone();
    v_stepped = p18_0;
    v_timed = p18_1;
    v_test = p18_2;
    v_after = p18_3;
    'l20: for x19 in rt::iter(&rt::b(B::enumerate, &[v_clauses.clone()], &[])?)? {
        let w21 = x19;
        let u21 = rt::unpack(&w21, 2)?;
        v_index = u21[0].clone();
        v_clause = u21[1].clone();
        if (rt::truthy(&rt::method(&rt::g(n::G__STEP), "search", &[v_clause.clone()], &[])?) && rt::lt(&V::int(rt::len(&v_stepped)?), &V::Int(2))?) {
            let _ = rt::method(&v_stepped, "append", &[self::_trim(&[v_clause.clone(), V::Int(96)])?], &[])?;
        } else {
            if (rt::truthy(&rt::method(&rt::g(n::G__PACE), "search", &[v_clause.clone()], &[])?) && rt::lt(&V::int(rt::len(&v_timed)?), &V::Int(2))?) {
                let _ = rt::method(&v_timed, "append", &[self::_trim(&[v_clause.clone(), V::Int(96)])?], &[])?;
            } else {
                if (!rt::truthy(&v_test) && rt::truthy(&rt::method(&rt::g(n::G__TEST), "search", &[v_clause.clone()], &[])?)) {
                    v_test = self::_trim(&[rt::strip(&rt::method(&rt::method(&rt::g(n::G__TEST), "search", &[v_clause.clone()], &[])?, "group", &[V::Int(0)], &[])?)?, V::Int(96)])?;
                }
            }
        }
        if ((rt::truthy(&v_stepped) || rt::truthy(&v_timed)) && !rt::truthy(&v_after) && !rt::truthy(&self::_a_lead_in(&[v_clause.clone()])?)) {
            v_after = self::_the_next_step(&[rt::slice(&v_clauses, &rt::add(&v_index, &V::Int(1))?, &V::None, &V::None)?])?;
        }
    }
    v_pace = rt::add(&v_stepped, &v_timed)?;
    if rt::contains(&v_pace, &v_after)? {
        v_after = rt::k(K + 1 /*  */).clone();
    }
    return Ok(V::tuple(vec![v_pace.clone(), v_test.clone(), v_after.clone()]));
}
static SIG__parts: rt::Sig = rt::Sig { name: "_parts", params: &["answer"], positional: 1, vararg: false, kwarg: false };

/// The first clause after the pace that names something to do, rather than carrying on.
pub fn _the_next_step(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clauses = a[0].clone();
    let mut v_clause = V::Undef;
    'l23: for x22 in rt::iter(&v_clauses)? {
        v_clause = x22;
        v_clause = self::_trim(&[v_clause.clone(), V::Int(96)])?;
        if (!rt::truthy(&v_clause) || rt::truthy(&self::_a_lead_in(&[v_clause.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G__CONTINUES), "match", &[v_clause.clone()], &[])?)) {
            continue 'l23;
        }
        if (rt::truthy(&rt::method(&rt::g(n::G__PACE), "search", &[v_clause.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__STEP), "search", &[v_clause.clone()], &[])?)) {
            continue 'l23;
        }
        return Ok(v_clause.clone());
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__the_next_step: rt::Sig = rt::Sig { name: "_the_next_step", params: &["clauses"], positional: 1, vararg: false, kwarg: false };

/// A clause that only introduces the one after it ("to start with", "first of all").
pub fn _a_lead_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_match, &[rt::k(K + 13 /* ^(?:to start with|first|first of all|for a start)\\b */).clone(), v_clause.clone(), V::Int(2)], &[])?)));
}
static SIG__a_lead_in: rt::Sig = rt::Sig { name: "_a_lead_in", params: &["clause"], positional: 1, vararg: false, kwarg: false };

/// True when the answer above is this file's own reply, so the rate has been given once.
pub fn _a_pace_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_opening = V::Undef;
    let mut v_leads = V::Undef;
    let mut v_lead = V::Undef;
    v_opening = rt::lower(&rt::slice(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o24 = v_answer.clone(); if rt::truthy(&o24) { o24 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?, &V::None, &V::Int(80), &V::None)?)?;
    'l26: for x25 in rt::iter(&rt::method(&rt::g(n::G__LEADS), "values", &[], &[])?)? {
        v_leads = x25;
        'l28: for x27 in rt::iter(&v_leads)? {
            v_lead = x27;
            if rt::truthy(&rt::method(&v_opening, "startswith", &[rt::slice(&rt::lower(&v_lead)?, &V::None, &V::Int(24), &V::None)?], &[])?) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_pace_reply: rt::Sig = rt::Sig { name: "_a_pace_reply", params: &["answer"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks how long to keep going and names no subject of its own.
pub fn asks_the_keep_up(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_answer = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_words = V::Undef;
    let mut v_in_the_answer = V::Undef;
    v_said = rt::method(&self::_clean(&[v_text.clone()])?, "strip", &[rt::k(K + 2 /*  ?!.,;:'\" */).clone()], &[])?;
    v_found = rt::method(&rt::g(n::G_KEEP_UP_ASK), "search", &[v_said.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::Bool(false));
    }
    v_rest = rt::split(&rt::method(&rt::add(&rt::add(&rt::slice(&v_said, &V::None, &rt::method(&v_found, "start", &[], &[])?, &V::None)?, rt::k(K + 0 /*   */))?, &rt::slice(&v_said, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?)?, "replace", &[rt::k(K + 3 /* 's */).clone(), rt::k(K + 0 /*   */).clone()], &[])?)?;
    v_words = V::list({ let mut l29: Vec<V> = Vec::new();
    for x30 in rt::iter(&v_rest)? {
    let v_w = x30;
    l29.push(rt::b(B::re_sub, &[rt::k(K + 4 /* [^a-z0-9] */).clone(), rt::k(K + 1 /*  */).clone(), v_w.clone()], &[])?);
    }
l29 });
    v_words = V::list({ let mut l31: Vec<V> = Vec::new();
    for x32 in rt::iter(&v_words)? {
    let v_w = x32;
    if !rt::truthy(&v_w) { continue; }
    l31.push(v_w.clone());
    }
l31 });
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(true));
    }
    v_in_the_answer = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 5 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o33 = v_answer.clone(); if rt::truthy(&o33) { o33 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?], &[])?;
    return Ok(V::Bool({ let mut r34 = true;
    'g34: for x35 in rt::iter(&v_words)? {
    let v_w = x35;
    if !(rt::contains(&rt::g(n::G__ALLOWED), &v_w)? || rt::contains(&rt::g(n::G__KEEP_ALLOWED), &v_w)? || rt::contains(&v_in_the_answer, &v_w)?) { r34 = false; break 'g34; }
    }
r34 }));
}
static SIG_asks_the_keep_up: rt::Sig = rt::Sig { name: "asks_the_keep_up", params: &["text", "answer"], positional: 2, vararg: false, kwarg: false };

/// The words the answer puts after its length: "of doing it the same way every single time".
pub fn _the_doing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_after = a[0].clone();
    let mut v_cut = V::Undef;
    v_after = rt::b(B::re_sub, &[rt::k(K + 14 /* ^(?:of|in|on|for|at)\\s+ */).clone(), rt::k(K + 1 /*  */).clone(), rt::method(&v_after, "strip", &[rt::k(K + 9 /*  ,.; */).clone()], &[])?], &[])?;
    v_cut = rt::index(&rt::b(B::re_split, &[rt::k(K + 15).clone(), v_after.clone()], &[("maxsplit", V::Int(1))])?, &V::Int(0))?;
    v_cut = rt::method(&rt::g(n::G__DANGLES), "sub", &[rt::k(K + 1 /*  */).clone(), v_cut.clone()], &[])?;
    if rt::gt(&rt::method(&v_cut, "count", &[rt::k(K + 17 /* ( */).clone()], &[])?, &rt::method(&v_cut, "count", &[rt::k(K + 16 /* ) */).clone()], &[])?)? {
        v_cut = rt::slice(&v_cut, &V::None, &rt::method(&v_cut, "rfind", &[rt::k(K + 17 /* ( */).clone()], &[])?, &V::None)?;
    }
    v_cut = self::_trim(&[rt::method(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&v_cut)?], &[])?, "strip", &[rt::k(K + 18 /*  ,.;- */).clone()], &[])?, V::Int(80)])?;
    if (rt::lt(&V::int(rt::len(&rt::split(&v_cut)?)?), &V::Int(2))? || rt::truthy(&rt::method(&rt::g(n::G__NOT_A_TAIL), "match", &[v_cut.clone()], &[])?)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(v_cut.clone());
}
static SIG__the_doing: rt::Sig = rt::Sig { name: "_the_doing", params: &["after"], positional: 1, vararg: false, kwarg: false };

/// The answer's own length of time, and what it says to do over it.
///
/// An answer can hold more than one length ("4 to 6 hours with a fold every hour" and "a week of
/// feeding" in the sourdough card), and the one the person asked about is the one in the clause
/// that names what they said: "how long should i keep feeding it" wants the week of feeding, not
/// the bulk rise. When no clause names it, the first length in the answer is the answer's own.
pub fn _the_length(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_asked = a[1].clone();
    let mut v_first = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_found = V::Undef;
    let mut v_length = V::Undef;
    let mut v_doing = V::Undef;
    v_first = rt::k(K + 19).clone();
    'l37: for x36 in rt::iter(&self::_clauses(&[v_answer.clone()])?)? {
        v_clause = x36;
        v_found = rt::method(&rt::g(n::G__A_LENGTH), "search", &[v_clause.clone()], &[])?;
        if !rt::truthy(&v_found) {
            continue 'l37;
        }
        if (rt::truthy(&rt::method(&rt::g(n::G__A_PORTION), "search", &[v_clause.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_RATE_LEAD), "search", &[rt::slice(&v_clause, &V::None, &rt::method(&v_found, "start", &[], &[])?, &V::None)?], &[])?)) {
            continue 'l37;
        }
        let p38_0 = rt::strip(&rt::method(&v_found, "group", &[V::Int(0)], &[])?)?;
        let p38_1 = self::_the_doing(&[rt::slice(&v_clause, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?])?;
        v_length = p38_0;
        v_doing = p38_1;
        if (rt::truthy(&v_asked) && rt::truthy(&self::_names_it(&[v_clause.clone(), v_asked.clone()])?)) {
            return Ok(V::tuple(vec![v_length.clone(), v_doing.clone()]));
        }
        if !rt::truthy(&rt::index(&v_first, &V::Int(0))?) {
            v_first = V::tuple(vec![v_length.clone(), v_doing.clone()]);
        }
    }
    return Ok(v_first.clone());
}
static SIG__the_length: rt::Sig = rt::Sig { name: "_the_length", params: &["answer", "asked"], positional: 2, vararg: false, kwarg: false };

/// Whether the clause says the thing the person asked about, near enough by its stem.
pub fn _names_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    let mut v_asked = a[1].clone();
    let mut v_words = V::Undef;
    v_words = self::_stems(&[v_clause.clone()])?;
    return Ok(V::Bool(rt::meets(&v_words, &v_asked)?));
}
static SIG__names_it: rt::Sig = rt::Sig { name: "_names_it", params: &["clause", "asked"], positional: 2, vararg: false, kwarg: false };

/// The content words of a line, cut back so "feeding", "feeds" and "feed" are one word.
pub fn _stems(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_word = V::Undef;
    let mut v_ending = V::Undef;
    v_out = rt::b(B::set, &[], &[])?;
    'l41: for x39 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 20 /* [a-z]{4,} */).clone(), rt::lower(&rt::str(&{ let o40 = v_text.clone(); if rt::truthy(&o40) { o40 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)? {
        v_word = x39;
        if rt::contains(&rt::g(n::G__STOPPED), &v_word)? {
            continue 'l41;
        }
        'l43: for x42 in rt::iter(rt::k(K + 21))? {
            v_ending = x42;
            if (rt::gt(&V::int(rt::len(&v_word)?), &rt::add(&V::int(rt::len(&v_ending)?), &V::Int(3))?)? && rt::truthy(&rt::method(&v_word, "endswith", &[v_ending.clone()], &[])?)) {
                v_word = rt::slice(&v_word, &V::None, &rt::neg(&V::int(rt::len(&v_ending)?))?, &V::None)?;
                break 'l43;
            }
        }
        let _ = rt::method(&v_out, "add", &[v_word.clone()], &[])?;
    }
    return Ok(v_out.clone());
}
static SIG__stems: rt::Sig = rt::Sig { name: "_stems", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _content(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    return Ok(V::set({ let mut t44 = rt::Set::default();
    for x45 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 20 /* [a-z]{4,} */).clone(), rt::lower(&rt::str(&{ let o46 = v_answer.clone(); if rt::truthy(&o46) { o46 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)? {
    let v_w = x45;
    if !!rt::contains(&rt::g(n::G__STOPPED), &v_w)? { continue; }
    let y44 = v_w.clone();
    rt::set_put(&mut t44, y44)?;
    }
t44 }));
}
static SIG__content: rt::Sig = rt::Sig { name: "_content", params: &["answer"], positional: 1, vararg: false, kwarg: false };

/// Two bot answers on one subject share the words the subject is made of.
pub fn _about_the_same_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_one = a[0].clone();
    let mut v_other = a[1].clone();
    return Ok(V::Bool(rt::ge(&V::int(rt::len(&rt::bit_and(&self::_content(&[v_one.clone()])?, &self::_content(&[v_other.clone()])?)?)?), &V::Int(2))?));
}
static SIG__about_the_same_thing: rt::Sig = rt::Sig { name: "_about_the_same_thing", params: &["one", "other"], positional: 2, vararg: false, kwarg: false };

/// The length of time in the advice in hand - the newest answer, or the one before it.
///
/// "how long should i keep going in" comes after the light-on answer, while the length ("two or
/// three weeks of doing it the same way") was said in the answer before that; both are about the
/// same bedtime. A length from an older turn is only taken when the two answers are about the
/// same thing, so a figure from an answer on another subject is never handed back here.
pub fn _the_advice_length(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_answers = a[1].clone();
    let mut v_asked = a[2].clone();
    let mut v_said = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_length = V::Undef;
    let mut v_action = V::Undef;
    let mut v_older = V::Undef;
    v_said = V::list(vec![]);
    'l48: for x47 in rt::iter(&rt::b(B::reversed, &[self::_bot_turns(&[v_memory.clone()])?], &[])?)? {
        v_turn = x47;
        let _ = rt::method(&v_said, "append", &[v_turn.clone()], &[])?;
        if rt::ge(&V::int(rt::len(&v_said)?), &v_answers)? {
            break 'l48;
        }
    }
    if !rt::truthy(&v_said) {
        return Ok(rt::k(K + 19).clone());
    }
    let w49 = self::_the_length(&[rt::index(&v_said, &V::Int(0))?, v_asked.clone()])?;
    let u49 = rt::unpack(&w49, 2)?;
    v_length = u49[0].clone();
    v_action = u49[1].clone();
    if rt::truthy(&v_length) {
        return Ok(V::tuple(vec![v_length.clone(), v_action.clone()]));
    }
    'l51: for x50 in rt::iter(&rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)? {
        v_older = x50;
        let w52 = self::_the_length(&[v_older.clone(), v_asked.clone()])?;
        let u52 = rt::unpack(&w52, 2)?;
        v_length = u52[0].clone();
        v_action = u52[1].clone();
        if (rt::truthy(&v_length) && rt::truthy(&self::_about_the_same_thing(&[v_older.clone(), rt::index(&v_said, &V::Int(0))?])?)) {
            return Ok(V::tuple(vec![v_length.clone(), v_action.clone()]));
        }
    }
    return Ok(rt::k(K + 19).clone());
}
static SIG__the_advice_length: rt::Sig = rt::Sig { name: "_the_advice_length", params: &["memory", "answers", "asked"], positional: 3, vararg: false, kwarg: false };

/// What the person asked about, from the line itself, as stems.
pub fn _asked_stems(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::b(B::frozenset, &[rt::sub(&self::_stems(&[v_text.clone()])?, &rt::g(n::G__ASK_WORDS))?], &[])?);
}
static SIG__asked_stems: rt::Sig = rt::Sig { name: "_asked_stems", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Every answer the bot has given, oldest first, that is not one of this file's own.
pub fn _bot_turns(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    v_out = V::list(vec![]);
    'l57: for x53 in rt::iter(&{ let o54 = rt::get(&{ let o56 = v_memory.clone(); if rt::truthy(&o56) { o56 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* turns */))?; if rt::truthy(&o54) { o54 } else { V::list(vec![]) } })? {
        v_turn = x53;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l57;
        }
        v_said = rt::strip(&rt::str(&{ let o58 = rt::get(&v_turn, rt::k(K + 7 /* bot */))?; if rt::truthy(&o58) { o58 } else { rt::k(K + 1 /*  */).clone() } }))?;
        if (rt::truthy(&v_said) && !rt::truthy(&self::_a_pace_reply(&[v_said.clone()])?) && !rt::truthy(&self::_a_keep_reply(&[v_said.clone()])?)) {
            let _ = rt::method(&v_out, "append", &[v_said.clone()], &[])?;
        }
    }
    return Ok(v_out.clone());
}
static SIG__bot_turns: rt::Sig = rt::Sig { name: "_bot_turns", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the answer above is this file's own length reply.
pub fn _a_keep_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_opening = V::Undef;
    v_opening = rt::lower(&rt::slice(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o59 = v_answer.clone(); if rt::truthy(&o59) { o59 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?, &V::None, &V::Int(60), &V::None)?)?;
    return Ok(V::Bool({ let mut r60 = false;
    'g60: for x61 in rt::iter(&rt::g(n::G__KEEP_LEADS))? {
    let v_lead = x61;
    if rt::truthy(&rt::method(&v_opening, "startswith", &[rt::lower(&rt::strip(&rt::index(&rt::method(&v_lead, "split", &[rt::k(K + 22 /* {length} */).clone()], &[])?, &V::Int(0))?)?)?], &[])?) { r60 = true; break 'g60; }
    }
r60 }));
}
static SIG__a_keep_reply: rt::Sig = rt::Sig { name: "_a_keep_reply", params: &["answer"], positional: 1, vararg: false, kwarg: false };

/// True only when this line is the one the length reply answers.
pub fn the_keep_up_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_answer = V::Undef;
    let mut v_length = V::Undef;
    let mut v__action = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G_KEEP_UP_ASK), "search", &[self::_clean(&[v_text.clone()])?], &[])?) {
        return Ok(V::Bool(false));
    }
    v_answer = self::_last_answer(&[v_memory.clone()])?;
    if (!rt::truthy(&v_answer) || rt::truthy(&self::_a_pace_reply(&[v_answer.clone()])?) || rt::truthy(&self::_a_keep_reply(&[v_answer.clone()])?)) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&self::asks_the_keep_up(&[v_text.clone(), v_answer.clone()])?) {
        return Ok(V::Bool(false));
    }
    let w62 = self::_the_advice_length(&[v_memory.clone(), V::Int(3), self::_asked_stems(&[v_text.clone()])?])?;
    let u62 = rt::unpack(&w62, 2)?;
    v_length = u62[0].clone();
    v__action = u62[1].clone();
    return Ok(V::Bool(rt::truthy(&v_length)));
}
static SIG_the_keep_up_line: rt::Sig = rt::Sig { name: "the_keep_up_line", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

pub fn _keep_up_reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_length = V::Undef;
    let mut v_action = V::Undef;
    let mut v_first = V::Undef;
    if !rt::truthy(&self::the_keep_up_line(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    let w63 = self::_the_advice_length(&[v_memory.clone(), V::Int(3), self::_asked_stems(&[v_text.clone()])?])?;
    let u63 = rt::unpack(&w63, 2)?;
    v_length = u63[0].clone();
    v_action = u63[1].clone();
    if !rt::truthy(&v_length) {
        return Ok(V::None);
    }
    v_first = rt::rem(rt::k(K + 23 /* %s - %s */), &V::tuple(vec![rt::method(&crate::compose::pick(&[rt::g(n::G__KEEP_LEADS), v_memory.clone(), v_text.clone()])?, "format", &[], &[("length", self::_as_clause(&[v_length.clone()])?)])?, crate::compose::pick(&[rt::g(n::G__KEEP_MARK), v_memory.clone(), v_text.clone()])?]))?;
    if rt::truthy(&v_action) {
        return Ok(rt::rem(rt::k(K + 24 /* %s, %s. */), &V::tuple(vec![v_first.clone(), self::_as_clause(&[v_action.clone()])?]))?);
    }
    return Ok(rt::add(&v_first, rt::k(K + 25 /* . */))?);
}
static SIG__keep_up_reply_for: rt::Sig = rt::Sig { name: "_keep_up_reply_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True only when this line is the one `reply_for` answers: a rate, and a pace above it.
pub fn the_pace_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_answer = V::Undef;
    let mut v_pace = V::Undef;
    let mut v_test = V::Undef;
    let mut v_after = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G_PACE_ASK), "search", &[self::_clean(&[v_text.clone()])?], &[])?) {
        return Ok(V::Bool(false));
    }
    v_answer = self::_last_answer(&[v_memory.clone()])?;
    if (rt::truthy(&self::_a_pace_reply(&[v_answer.clone()])?) || !rt::truthy(&self::asks_the_pace(&[v_text.clone(), v_answer.clone()])?)) {
        return Ok(V::Bool(false));
    }
    let w64 = self::_parts(&[v_answer.clone()])?;
    let u64 = rt::unpack(&w64, 3)?;
    v_pace = u64[0].clone();
    v_test = u64[1].clone();
    v_after = u64[2].clone();
    return Ok(V::Bool((rt::truthy(&v_pace) && (rt::truthy(&v_test) || rt::gt(&V::int(rt::len(&v_pace)?), &V::Int(1))? || rt::truthy(&v_after)))));
}
static SIG_the_pace_line: rt::Sig = rt::Sig { name: "the_pace_line", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The pace or the length of the answer just given, or None when this is not that line.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_answer = V::Undef;
    let mut v_pace = V::Undef;
    let mut v_test = V::Undef;
    let mut v_after = V::Undef;
    let mut v_said = V::Undef;
    let mut v_word = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_first = V::Undef;
    let mut v_opening = V::Undef;
    let mut v_frames = V::Undef;
    let mut v_second = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G_KEEP_UP_ASK), "search", &[self::_clean(&[v_text.clone()])?], &[])?) {
        return Ok(self::_keep_up_reply_for(&[v_text.clone(), v_memory.clone()])?);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_PACE_ASK), "search", &[self::_clean(&[v_text.clone()])?], &[])?) {
        return Ok(V::None);
    }
    v_answer = self::_last_answer(&[v_memory.clone()])?;
    if (!rt::truthy(&v_answer) || rt::truthy(&self::_a_pace_reply(&[v_answer.clone()])?) || !rt::truthy(&self::asks_the_pace(&[v_text.clone(), v_answer.clone()])?)) {
        return Ok(V::None);
    }
    let w65 = self::_parts(&[v_answer.clone()])?;
    let u65 = rt::unpack(&w65, 3)?;
    v_pace = u65[0].clone();
    v_test = u65[1].clone();
    v_after = u65[2].clone();
    if !rt::truthy(&v_pace) {
        return Ok(V::None);
    }
    v_said = self::_clean(&[v_text.clone()])?;
    v_word = if rt::contains(&v_said, rt::k(K + 26 /* slowly */))? { rt::k(K + 26 /* slowly */).clone() } else { if rt::contains(&v_said, rt::k(K + 27 /* fast */))? { rt::k(K + 27 /* fast */).clone() } else { if rt::contains(&v_said, rt::k(K + 28 /* soon */))? { rt::k(K + 28 /* soon */).clone() } else { rt::k(K + 29 /* quickly */).clone() } } };
    v_lead = crate::compose::pick(&[rt::index(&rt::g(n::G__LEADS), &v_word)?, v_memory.clone(), v_text.clone()])?;
    v_first = rt::rem(rt::k(K + 30 /* %s: %s. */), &V::tuple(vec![v_lead.clone(), self::_as_clause(&[rt::index(&v_pace, &V::Int(0))?])?]))?;
    if rt::truthy(&v_test) {
        v_opening = rt::slice(&rt::split(&self::_as_clause(&[v_test.clone()])?)?, &V::None, &V::Int(1), &V::None)?;
        v_opening = if rt::truthy(&v_opening) { rt::method(&rt::lower(&rt::index(&v_opening, &V::Int(0))?)?, "strip", &[rt::k(K + 31 /* ,.;: */).clone()], &[])? } else { rt::k(K + 1 /*  */).clone() };
        v_frames = V::list({ let mut l66: Vec<V> = Vec::new();
        for x67 in rt::iter(&rt::g(n::G__TESTED))? {
        let v_f = x67;
        if !!rt::contains(&V::list({ let mut l68: Vec<V> = Vec::new();
        for x69 in rt::iter(&rt::split(&rt::index(&rt::method(&v_f, "split", &[rt::k(K + 32 /* {test} */).clone()], &[])?, &V::Int(0))?)?)? {
        let v_w = x69;
        l68.push(rt::method(&rt::lower(&v_w)?, "strip", &[rt::k(K + 31 /* ,.;: */).clone()], &[])?);
        }
l68 }), &v_opening)? { continue; }
        l66.push(v_f.clone());
        }
l66 });
        v_second = rt::method(&crate::compose::pick(&[{ let o70 = v_frames.clone(); if rt::truthy(&o70) { o70 } else { rt::b(B::list, &[rt::g(n::G__TESTED)], &[])? } }, v_memory.clone(), v_text.clone()])?, "format", &[], &[("test", self::_as_clause(&[v_test.clone()])?)])?;
    } else {
        if rt::gt(&V::int(rt::len(&v_pace)?), &V::Int(1))? {
            v_second = rt::method(&crate::compose::pick(&[rt::g(n::G__REST), v_memory.clone(), v_text.clone()])?, "format", &[], &[("rest", self::_as_clause(&[rt::index(&v_pace, &V::Int(1))?])?)])?;
        } else {
            if rt::truthy(&v_after) {
                v_second = rt::method(&crate::compose::pick(&[rt::g(n::G__NEXT), v_memory.clone(), v_text.clone()])?, "format", &[], &[("next", self::_as_clause(&[v_after.clone()])?)])?;
            } else {
                return Ok(V::None);
            }
        }
    }
    return Ok(rt::add(&rt::add(&v_first, rt::k(K + 0 /*   */))?, &v_second)?);
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// A piece of the answer with its final stop taken off, so it can sit inside a sentence.
pub fn _as_clause(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::strip(&rt::method(&rt::strip(&rt::str(&v_text))?, "rstrip", &[rt::k(K + 25 /* . */).clone()], &[])?)?;
    if (!rt::eq_str(&rt::slice(&v_said, &V::None, &V::Int(2), &V::None)?, "I ") && !rt::eq_str(&rt::slice(&v_said, &V::None, &V::Int(2), &V::None)?, "I'")) {
        v_said = rt::add(&rt::lower(&rt::slice(&v_said, &V::None, &V::Int(1), &V::None)?)?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?;
    }
    return Ok(v_said.clone());
}
static SIG__as_clause: rt::Sig = rt::Sig { name: "_as_clause", params: &["text"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_PACE_ASK, rt::pattern(rt::k(K + 35 /* \\bhow (?:slowly|fast|quickly|soon)\\b */), &V::Int(2))?);
    rt::gset(n::G_KEEP_UP_ASK, rt::pattern(rt::k(K + 36), &V::Int(2))?);
    rt::gset(n::G__A_LENGTH, rt::pattern(rt::k(K + 37), &V::Int(2))?);
    rt::gset(n::G__A_RATE_LEAD, rt::pattern(rt::k(K + 38), &V::Int(2))?);
    rt::gset(n::G__ALLOWED, rt::b(B::frozenset, &[rt::split(rt::k(K + 39))?], &[])?);
    rt::gset(n::G__KEEP_ALLOWED, rt::b(B::frozenset, &[rt::split(rt::k(K + 40))?], &[])?);
    rt::gset(n::G__STEP, rt::pattern(rt::k(K + 41), &V::Int(2))?);
    rt::gset(n::G__PACE, rt::pattern(rt::k(K + 42), &V::Int(2))?);
    rt::gset(n::G__TEST, rt::pattern(rt::k(K + 43), &V::Int(2))?);
    rt::gset(n::G__LEADS, rt::k(K + 44).clone());
    rt::gset(n::G__REST, rt::k(K + 45).clone());
    rt::gset(n::G__NEXT, rt::k(K + 46).clone());
    rt::gset(n::G__TESTED, rt::k(K + 47).clone());
    rt::gset(n::G__clean, rt::def(&SIG__clean, vec![], self::_clean));
    rt::gset(n::G_asks_the_pace, rt::def(&SIG_asks_the_pace, vec![V::Undef, rt::k(K + 1 /*  */).clone()], self::asks_the_pace));
    rt::gset(n::G__last_answer, rt::def(&SIG__last_answer, vec![], self::_last_answer));
    rt::gset(n::G__clauses, rt::def(&SIG__clauses, vec![], self::_clauses));
    rt::gset(n::G__trim, rt::def(&SIG__trim, vec![V::Undef, V::Int(96)], self::_trim));
    rt::gset(n::G__parts, rt::def(&SIG__parts, vec![], self::_parts));
    rt::gset(n::G__CONTINUES, rt::pattern(rt::k(K + 48), &V::Int(2))?);
    rt::gset(n::G__the_next_step, rt::def(&SIG__the_next_step, vec![], self::_the_next_step));
    rt::gset(n::G__a_lead_in, rt::def(&SIG__a_lead_in, vec![], self::_a_lead_in));
    rt::gset(n::G__a_pace_reply, rt::def(&SIG__a_pace_reply, vec![], self::_a_pace_reply));
    rt::gset(n::G_asks_the_keep_up, rt::def(&SIG_asks_the_keep_up, vec![V::Undef, rt::k(K + 1 /*  */).clone()], self::asks_the_keep_up));
    rt::gset(n::G__NOT_A_TAIL, rt::pattern(rt::k(K + 49), &V::Int(2))?);
    rt::gset(n::G__the_doing, rt::def(&SIG__the_doing, vec![], self::_the_doing));
    rt::gset(n::G__DANGLES, rt::pattern(rt::k(K + 50), &V::Int(2))?);
    rt::gset(n::G__A_PORTION, rt::pattern(rt::k(K + 51 /* \\b(?:for each|for every|a time|per|twice|once a|\\d+ times)\\b */), &V::Int(2))?);
    rt::gset(n::G__the_length, rt::def(&SIG__the_length, vec![V::Undef, rt::b(B::frozenset, &[], &[])?], self::_the_length));
    rt::gset(n::G__names_it, rt::def(&SIG__names_it, vec![], self::_names_it));
    rt::gset(n::G__stems, rt::def(&SIG__stems, vec![], self::_stems));
    rt::gset(n::G__STOPPED, rt::b(B::frozenset, &[rt::split(rt::k(K + 52))?], &[])?);
    rt::gset(n::G__content, rt::def(&SIG__content, vec![], self::_content));
    rt::gset(n::G__about_the_same_thing, rt::def(&SIG__about_the_same_thing, vec![], self::_about_the_same_thing));
    rt::gset(n::G__the_advice_length, rt::def(&SIG__the_advice_length, vec![V::Undef, V::Int(3), rt::b(B::frozenset, &[], &[])?], self::_the_advice_length));
    rt::gset(n::G__asked_stems, rt::def(&SIG__asked_stems, vec![], self::_asked_stems));
    rt::gset(n::G__ASK_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 53))?], &[])?);
    rt::gset(n::G__bot_turns, rt::def(&SIG__bot_turns, vec![], self::_bot_turns));
    rt::gset(n::G__KEEP_LEADS, rt::k(K + 54).clone());
    rt::gset(n::G__KEEP_MARK, rt::k(K + 55).clone());
    rt::gset(n::G__a_keep_reply, rt::def(&SIG__a_keep_reply, vec![], self::_a_keep_reply));
    rt::gset(n::G_the_keep_up_line, rt::def(&SIG_the_keep_up_line, vec![], self::the_keep_up_line));
    rt::gset(n::G__keep_up_reply_for, rt::def(&SIG__keep_up_reply_for, vec![], self::_keep_up_reply_for));
    rt::gset(n::G_the_pace_line, rt::def(&SIG_the_pace_line, vec![], self::the_pace_line));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![], self::reply_for));
    rt::gset(n::G__as_clause, rt::def(&SIG__as_clause, vec![], self::_as_clause));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
