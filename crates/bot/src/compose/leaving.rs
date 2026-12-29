//! Generated from `bot/compose/leaving.py` by tools/py2rs.py.
//!
//! A line that says the person is going: the last thing said in a chat.
//!
//! People end conversations all day, and they do it the way they start one - with a little
//! filler in front and a reason behind: "anyway i better go, hes crying", "ill let you go,
//! dinner is burning", "right im off to bed". No knowledge entry owns a goodbye, so before this
//! the answer was whatever the reason clause matched ("dinner is burning" got *"take it off the
//! heat"*), or the honest search shrug for a question nobody asked.
//!
//! Two things are needed for that, and both live here so they cannot drift apart:
//!
//! * `reads_as_leaving(clean)` - the reading. The leaving has to be the *clause*, not a word in
//!   it: "i better go" and "im off to bed" are leaves, "i better go to the chemist for a rash"
//!   is a plan and "should i let my son go on the trip" is a question. A reason after the
//!   leaving ("got to go, the kids are up") does not change what the line is.
//! * `pool(clean)` - the wording. A goodbye deserves a goodbye, in the bot's own voice, with a
//!   little variety so no two in a row are the same.
//!
//! The arbiter reads the kind (`fallback.reading` returns it) so a topic entry cannot take the
//! line back on a word of the reason clause.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 49;
const K: u32 = 5167;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 6872;
    pub const G_LEAVING: u32 = 6873;
    pub const G__A_SIGN_OFF: u32 = 6874;
    pub const G__A_LEAVE_TIME: u32 = 6875;
    pub const G__GOING_VERB: u32 = 6876;
    pub const G__LEAVE: u32 = 6877;
    pub const G__A_DAY_AHEAD: u32 = 6878;
    pub const G__WISH: u32 = 6879;
    pub const G__WISH_ALLOWED: u32 = 6880;
    pub const G__ALLOWED: u32 = 6881;
    pub const G__OPENS_QUESTION: u32 = 6882;
    pub const G__ASKS: u32 = 6883;
    pub const G__ASKS_ANYWHERE: u32 = 6884;
    pub const G__ASKS_OPENER: u32 = 6885;
    pub const G__KEEPS: u32 = 6886;
    pub const G__SPLIT: u32 = 6887;
    pub const G_POOL: u32 = 6888;
    pub const G_NIGHT_GOODBYE_POOL: u32 = 6889;
    pub const G__NOT_A_BEDTIME: u32 = 6890;
    pub const G__NITE: u32 = 6891;
    pub const G_REASON_POOL: u32 = 6892;
    pub const G__clauses: u32 = 6893;
    pub const G__THANKS_WORDS: u32 = 6894;
    pub const G__RUN_UP: u32 = 6895;
    pub const G__SIGN_OFF_WORDS: u32 = 6896;
    pub const G__SIGN_OFF_VOCATIVE: u32 = 6897;
    pub const G__is_sign_off: u32 = 6898;
    pub const G__END_SIGN_OFF: u32 = 6899;
    pub const G__END_SIGN_OFF_KEEP: u32 = 6900;
    pub const G__ends_in_a_sign_off: u32 = 6901;
    pub const G__is_thanks_clause: u32 = 6902;
    pub const G__UNWELL: u32 = 6903;
    pub const G__HURTING: u32 = 6904;
    pub const G__BODY: u32 = 6905;
    pub const G__reads_as_a_body_complaint: u32 = 6906;
    pub const G__reads_as_unwell: u32 = 6907;
    pub const G__CONTRAST: u32 = 6908;
    pub const G__COMES_BACK: u32 = 6909;
    pub const G__MIND: u32 = 6910;
    pub const G__OVERWHELM: u32 = 6911;
    pub const G__ADVERB: u32 = 6912;
    pub const G__FEELS_ROTTEN: u32 = 6913;
    pub const G__a_trouble_behind_a_contrast: u32 = 6914;
    pub const G__names_their_own_trouble: u32 = 6915;
    pub const G__SIGN_OFF: u32 = 6916;
    pub const G_reads_as_a_sign_off: u32 = 6917;
    pub const G__is_wish_clause: u32 = 6918;
    pub const G__LEAVE_SHORTHAND: u32 = 6919;
    pub const G__is_leave_clause: u32 = 6920;
    pub const G_reads_as_leaving: u32 = 6921;
    pub const G_reads_as_a_leave_with_a_body_in_it: u32 = 6922;
    pub const G_reads_as_a_leave_with_a_trouble_in_it: u32 = 6923;
    pub const G__reads_as_leaving: u32 = 6924;
    pub const G__AWAY_OUT: u32 = 6925;
    pub const G__AWAY_PLAN: u32 = 6926;
    pub const G__BED_LEAVE: u32 = 6927;
    pub const G__NEXT_DAY: u32 = 6928;
    pub const G__AWAY: u32 = 6929;
    pub const G__asks_something: u32 = 6930;
    pub const G__is_filler: u32 = 6931;
    pub const G_WISH_POOL: u32 = 6932;
    pub const G_WELL_POOL: u32 = 6933;
    pub const G_CRISIS_POOL: u32 = 6934;
    pub const G_KINDER_POOL: u32 = 6935;
    pub const G_NIGHT_POOL: u32 = 6936;
    pub const G_OWN_NEWS_POOL: u32 = 6937;
    pub const G__NIGHT: u32 = 6938;
    pub const G__WELL: u32 = 6939;
    pub const G__WISH_THING: u32 = 6940;
    pub const G__thread_is_an_emergency: u32 = 6941;
    pub const G__UNWELL_FEELING: u32 = 6942;
    pub const G__thread_is_unwell: u32 = 6943;
    pub const G__wish_pool: u32 = 6944;
    pub const G_pool: u32 = 6945;
    pub const G__OWN_STATE: u32 = 6946;
    pub const G__ANOTHER: u32 = 6947;
    pub const G__a_state_not_an_errand: u32 = 6948;
    pub const G__is_a_bedtime: u32 = 6949;
    pub const G_lines: u32 = 6950;
}


pub fn _clauses(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    return Ok(V::list({ let mut l1: Vec<V> = Vec::new();
    for x2 in rt::iter(&rt::method(&rt::g(n::G__SPLIT), "split", &[v_clean.clone()], &[])?)? {
    let v_part = x2;
    if !rt::truthy(&rt::strip(&v_part)?) { continue; }
    l1.push(rt::strip(&v_part)?);
    }
l1 }));
}
static SIG__clauses: rt::Sig = rt::Sig { name: "_clauses", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when a clause is only a sign-off word or two, with who it is said to.
pub fn _is_sign_off(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l3: Vec<V> = Vec::new();
    for x4 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), v_clause.clone()], &[])?)? {
    let v_word = x4;
    if !!rt::contains(&rt::g(n::G__SIGN_OFF_VOCATIVE), &v_word)? { continue; }
    l3.push(v_word.clone());
    }
l3 });
    return Ok(V::Bool((rt::truthy(&v_words) && { let mut r7 = true;
    'g7: for x8 in rt::iter(&v_words)? {
    let v_word = x8;
    if !rt::contains(&rt::g(n::G__SIGN_OFF_WORDS), &v_word)? { r7 = false; break 'g7; }
    }
r7 })));
}
static SIG__is_sign_off: rt::Sig = rt::Sig { name: "_is_sign_off", params: &["clause"], positional: 1, vararg: false, kwarg: false };

/// True when the clause finishes on a sign-off word and nothing of its own before it.
pub fn _ends_in_a_sign_off(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_head = V::Undef;
    let mut v_words = V::Undef;
    v_match = rt::method(&rt::g(n::G__END_SIGN_OFF), "search", &[v_clause.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::Bool(false));
    }
    v_head = rt::strip(&rt::slice(&v_clause, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?)?;
    v_words = rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), v_head.clone()], &[])?;
    return Ok(V::Bool({ let mut r9 = true;
    'g9: for x10 in rt::iter(&v_words)? {
    let v_word = x10;
    if !rt::contains(&rt::g(n::G__END_SIGN_OFF_KEEP), &v_word)? { r9 = false; break 'g9; }
    }
r9 }));
}
static SIG__ends_in_a_sign_off: rt::Sig = rt::Sig { name: "_ends_in_a_sign_off", params: &["clause"], positional: 1, vararg: false, kwarg: false };

/// True when a clause is only a thank-you.
pub fn _is_thanks_clause(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), v_clause.clone()], &[])?;
    return Ok(V::Bool((rt::truthy(&v_words) && { let mut r13 = true;
    'g13: for x14 in rt::iter(&v_words)? {
    let v_word = x14;
    if !rt::contains(&rt::g(n::G__THANKS_WORDS), &v_word)? { r13 = false; break 'g13; }
    }
r13 })));
}
static SIG__is_thanks_clause: rt::Sig = rt::Sig { name: "_is_thanks_clause", params: &["clause"], positional: 1, vararg: false, kwarg: false };

/// True when a clause is a body said in trouble, in any of the ways people say it.
pub fn _reads_as_a_body_complaint(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__BODY), "search", &[v_clause.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__HURTING), "search", &[v_clause.clone()], &[])?))));
}
static SIG__reads_as_a_body_complaint: rt::Sig = rt::Sig { name: "_reads_as_a_body_complaint", params: &["clause"], positional: 1, vararg: false, kwarg: false };

/// True when a clause says that someone or their animal is unwell.
pub fn _reads_as_unwell(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    return Ok({ let o15 = V::Bool(rt::truthy(&rt::method(&rt::g(n::G__UNWELL), "search", &[v_clause.clone()], &[])?)); if rt::truthy(&o15) { o15 } else { self::_reads_as_a_body_complaint(&[v_clause.clone()])? } });
}
static SIG__reads_as_unwell: rt::Sig = rt::Sig { name: "_reads_as_unwell", params: &["clause"], positional: 1, vararg: false, kwarg: false };

/// True when a contrast sets the person's own trouble against the leaving.
///
/// "im going to bed but i cant switch off", "i should go to bed but i keep waking up", "got to go
/// but im overwhelmed" and "im off but i feel like rubbish" are about the second half, and that
/// half is the modules' to answer, so none of them is a goodbye. A thank-you, a wish or a
/// sign-off after the contrast is still a goodbye ("im off but nice talking to you"), and a
/// reason for going ("got to go but my kids are up", "im going to bed but im so tired") is the
/// leave's own and stays one.
pub fn _a_trouble_behind_a_contrast(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_tail = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G__CONTRAST), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_tail = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::index(&rt::method(&rt::g(n::G__CONTRAST), "split", &[v_clean.clone(), V::Int(1)], &[])?, &V::Int(1))?)?], &[])?;
    if !rt::truthy(&v_tail) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&self::_is_thanks_clause(&[v_tail.clone()])?) || rt::truthy(&self::_is_sign_off(&[v_tail.clone()])?) || rt::truthy(&self::_is_wish_clause(&[v_tail.clone()])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_names_their_own_trouble(&[v_tail.clone()])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__COMES_BACK), "search", &[v_tail.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__MIND), "search", &[v_tail.clone()], &[])?))));
}
static SIG__a_trouble_behind_a_contrast: rt::Sig = rt::Sig { name: "_a_trouble_behind_a_contrast", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when this part of the line is the person's own trouble and not a reason for going.
///
/// One reading for both shapes, because a "but" is only one way of joining the two halves:
/// "im off but i feel like rubbish" and "gotta go, i feel awful" are the same line with a comma
/// in it, and only the first was read. The sign-off answers the second with "Go on then - that
/// comes before me. Take care.", which is about the wrong half.
pub fn _names_their_own_trouble(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__OVERWHELM), "search", &[{ let o16 = v_text.clone(); if rt::truthy(&o16) { o16 } else { rt::k(K + 2 /*  */).clone() } }], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__FEELS_ROTTEN), "search", &[{ let o17 = v_text.clone(); if rt::truthy(&o17) { o17 } else { rt::k(K + 2 /*  */).clone() } }], &[])?))));
}
static SIG__names_their_own_trouble: rt::Sig = rt::Sig { name: "_names_their_own_trouble", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when a reply lets the person go rather than answering the reason they gave.
///
/// The arbiter asks this of a small-talk candidate on a line that says the person is leaving
/// (`bot/modules/arbiter.py`, `_leaving_reply`): the module that read the line as a goodbye keeps
/// the turn, and one that read the reason clause keeps nothing.
pub fn reads_as_a_sign_off(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__SIGN_OFF), "search", &[rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o18 = v_reply.clone(); if rt::truthy(&o18) { o18 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?], &[])?)));
}
static SIG_reads_as_a_sign_off: rt::Sig = rt::Sig { name: "reads_as_a_sign_off", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// True when this clause is a goodbye said as a wish and nothing else.
pub fn _is_wish_clause(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_rest = V::Undef;
    v_match = rt::method(&rt::g(n::G__WISH), "search", &[v_clause.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::Bool(false));
    }
    v_rest = rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), rt::slice(&v_clause, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?], &[])?;
    return Ok(V::Bool({ let mut r19 = true;
    'g19: for x20 in rt::iter(&v_rest)? {
    let v_word = x20;
    if !rt::contains(&rt::g(n::G__WISH_ALLOWED), &v_word)? { r19 = false; break 'g19; }
    }
r19 }));
}
static SIG__is_wish_clause: rt::Sig = rt::Sig { name: "_is_wish_clause", params: &["clause"], positional: 1, vararg: false, kwarg: false };

/// True when this clause is a leave and nothing else.
pub fn _is_leave_clause(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    let mut v_rest = V::Undef;
    let mut v_downs = V::Undef;
    let mut v_trimmed = V::Undef;
    if rt::truthy(&self::_is_wish_clause(&[v_clause.clone()])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&self::_ends_in_a_sign_off(&[v_clause.clone()])?) {
        return Ok(V::Bool(true));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G__LEAVE), "search", &[v_clause.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__AWAY_OUT), "search", &[v_clause.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__AWAY_PLAN), "search", &[v_clause.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__BED_LEAVE), "search", &[v_clause.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__NEXT_DAY), "search", &[v_clause.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    v_rest = rt::method(&rt::g(n::G__LEAVE), "sub", &[rt::k(K + 1 /*   */).clone(), v_clause.clone()], &[])?;
    v_downs = rt::bit_or(&rt::bit_or(&rt::bit_or(&rt::g(n::G__ALLOWED), &rt::g(n::G__SIGN_OFF_WORDS))?, &rt::g(n::G__LEAVE_SHORTHAND))?, &rt::g(n::G__SIGN_OFF_VOCATIVE))?;
    if { let mut r21 = true;
    'g21: for x22 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), v_rest.clone()], &[])?)? {
    let v_word = x22;
    if !rt::contains(&v_downs, &v_word)? { r21 = false; break 'g21; }
    }
r21 } {
        return Ok(V::Bool(true));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G__A_SIGN_OFF), "search", &[v_clause.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_trimmed = rt::method(&rt::g(n::G__A_LEAVE_TIME), "sub", &[rt::k(K + 1 /*   */).clone(), v_rest.clone()], &[])?;
    return Ok(V::Bool((!rt::eq(&v_trimmed, &v_rest) && { let mut r25 = true;
    'g25: for x26 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), v_trimmed.clone()], &[])?)? {
    let v_word = x26;
    if !rt::contains(&v_downs, &v_word)? { r25 = false; break 'g25; }
    }
r25 })));
}
static SIG__is_leave_clause: rt::Sig = rt::Sig { name: "_is_leave_clause", params: &["clause"], positional: 1, vararg: false, kwarg: false };

/// True when the person is saying goodbye, with or without a reason around it.
///
/// The leave has to be a whole clause: the first clause with the reason after it
/// ("ill let you go, dinner is burning"), the last clause with the reason before it ("the
/// kids are up, got to go"), or the whole line. A question keeps its answer, and a leave
/// anyone is being talked out of ("dont go") is not a leave.
pub fn reads_as_leaving(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_words = a[1].clone();
    return Ok(self::_reads_as_leaving(&[v_clean.clone(), v_words.clone(), V::Bool(true), V::Bool(true)])?);
}
static SIG_reads_as_leaving: rt::Sig = rt::Sig { name: "reads_as_leaving", params: &["clean", "words"], positional: 2, vararg: false, kwarg: false };

/// True when a goodbye stops being one only because the reason names a body in trouble.
///
/// "right, im off to bed, my tooth is agony" is a goodbye whose reason is a symptom, so the
/// body is the turn and this module stands out of the way (see `reads_as_leaving`). That is
/// right while something answers the body. When nothing does, the person is left with their
/// own line said back to them, which is worse than the goodbye: the fallback asks this before
/// it files the line, and says the goodbye instead.
pub fn reads_as_a_leave_with_a_body_in_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_words = a[1].clone();
    return Ok({ let o27 = V::Bool(!rt::truthy(&self::reads_as_leaving(&[v_clean.clone(), v_words.clone()])?)); if !rt::truthy(&o27) { o27 } else { self::_reads_as_leaving(&[v_clean.clone(), v_words.clone(), V::Bool(false), V::Bool(true)])? } });
}
static SIG_reads_as_a_leave_with_a_body_in_it: rt::Sig = rt::Sig { name: "reads_as_a_leave_with_a_body_in_it", params: &["clean", "words"], positional: 2, vararg: false, kwarg: false };

/// True when a goodbye stops being one only because a contrast sets a trouble against it.
///
/// "im off but i feel rough" is not a goodbye while something answers the feeling, and the
/// reading stands down for it (see `_a_trouble_behind_a_contrast`). The turn then belongs to the
/// modules that answer a trouble - but a tail nobody answers leaves the person with the fallback's
/// intake form ("Got it. Is there anything you'd like a hand with?"), which is a worse reply than
/// letting them go. This is the same shape as `reads_as_a_leave_with_a_body_in_it`: the fallback
/// asks it before it files the line, and says the goodbye when nothing else would.
pub fn reads_as_a_leave_with_a_trouble_in_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_words = a[1].clone();
    return Ok({ let o28 = V::Bool(!rt::truthy(&self::reads_as_leaving(&[v_clean.clone(), v_words.clone()])?)); if !rt::truthy(&o28) { o28 } else { self::_reads_as_leaving(&[v_clean.clone(), v_words.clone(), V::Bool(true), V::Bool(false)])? } });
}
static SIG_reads_as_a_leave_with_a_trouble_in_it: rt::Sig = rt::Sig { name: "reads_as_a_leave_with_a_trouble_in_it", params: &["clean", "words"], positional: 2, vararg: false, kwarg: false };

/// `reads_as_leaving`, with the body reason and the trouble behind a contrast blockers or not.
pub fn _reads_as_leaving(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_unwell_blocks = a[2].clone();
    let mut v_trouble_blocks = a[3].clone();
    let mut v_clauses = V::Undef;
    let mut v_first = V::Undef;
    let mut v_last = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_index = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_before = V::Undef;
    let mut v_after = V::Undef;
    v_clean = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o29 = v_clean.clone(); if rt::truthy(&o29) { o29 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_clean) || rt::contains(&v_clean, rt::k(K + 3 /* ? */))?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__OPENS_QUESTION), "match", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__KEEPS), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&v_trouble_blocks) && rt::truthy(&self::_a_trouble_behind_a_contrast(&[v_clean.clone()])?)) {
        return Ok(V::Bool(false));
    }
    v_clauses = self::_clauses(&[v_clean.clone()])?;
    if !rt::truthy(&v_clauses) {
        return Ok(V::Bool(false));
    }
    if rt::eq(&V::int(rt::len(&v_clauses)?), &V::Int(1)) {
        return Ok(self::_is_leave_clause(&[rt::index(&v_clauses, &V::Int(0))?])?);
    }
    if { let mut r30 = false;
    'g30: for x31 in rt::iter(&v_clauses)? {
    let v_clause = x31;
    if rt::truthy(&self::_asks_something(&[v_clause.clone()])?) { r30 = true; break 'g30; }
    }
r30 } {
        return Ok(V::Bool(false));
    }
    let p32_0 = rt::index(&v_clauses, &V::Int(0))?;
    let p32_1 = rt::index(&v_clauses, &V::Int(-1))?;
    v_first = p32_0;
    v_last = p32_1;
    if rt::truthy(&self::_is_leave_clause(&[v_first.clone()])?) {
        v_rest = rt::method(rt::k(K + 1 /*   */), "join", &[rt::slice(&v_clauses, &V::Int(1), &V::None, &V::None)?], &[])?;
        return Ok(V::Bool((!rt::truthy(&rt::method(&rt::g(n::G__ASKS), "search", &[v_rest.clone()], &[])?) && !(rt::truthy(&v_unwell_blocks) && rt::truthy(&self::_reads_as_unwell(&[v_rest.clone()])?)) && !(rt::truthy(&v_trouble_blocks) && rt::truthy(&self::_names_their_own_trouble(&[v_rest.clone()])?)))));
    }
    if rt::truthy(&self::_is_leave_clause(&[v_last.clone()])?) {
        return Ok(V::Bool(true));
    }
    'l34: for x33 in rt::iter(&rt::b(B::enumerate, &[rt::slice(&v_clauses, &V::Int(1), &V::Int(-1), &V::None)?], &[("start", V::Int(1))])?)? {
        let w35 = x33;
        let u35 = rt::unpack(&w35, 2)?;
        v_index = u35[0].clone();
        v_clause = u35[1].clone();
        if !rt::truthy(&self::_is_leave_clause(&[v_clause.clone()])?) {
            continue 'l34;
        }
        v_before = rt::method(rt::k(K + 1 /*   */), "join", &[rt::slice(&v_clauses, &V::None, &v_index, &V::None)?], &[])?;
        v_after = rt::method(rt::k(K + 1 /*   */), "join", &[rt::slice(&v_clauses, &rt::add(&v_index, &V::Int(1))?, &V::None, &V::None)?], &[])?;
        if (rt::truthy(&rt::method(&rt::g(n::G__ASKS), "search", &[v_after.clone()], &[])?) || (rt::truthy(&v_unwell_blocks) && rt::truthy(&self::_reads_as_unwell(&[v_after.clone()])?))) {
            continue 'l34;
        }
        if (rt::truthy(&v_before) && !(rt::truthy(&self::_is_filler(&[v_before.clone()])?) || rt::truthy(&self::_is_thanks_clause(&[v_before.clone()])?))) {
            continue 'l34;
        }
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG__reads_as_leaving: rt::Sig = rt::Sig { name: "_reads_as_leaving", params: &["clean", "words", "unwell_blocks", "trouble_blocks"], positional: 4, vararg: false, kwarg: false };

/// True when a clause is itself a question, with or without the question mark.
///
/// Read on its own clause and not on the whole line, because the leave and the ask are usually
/// two clauses: the wish is the first and the question is the second, and the question is what
/// the person wants answered.
pub fn _asks_something(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    v_clause = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o36 = v_clause.clone(); if rt::truthy(&o36) { o36 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_clause) {
        return Ok(V::Bool(false));
    }
    if rt::contains(&v_clause, rt::k(K + 3 /* ? */))? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__ASKS_OPENER), "match", &[v_clause.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__ASKS_ANYWHERE), "search", &[v_clause.clone()], &[])?))));
}
static SIG__asks_something: rt::Sig = rt::Sig { name: "_asks_something", params: &["clause"], positional: 1, vararg: false, kwarg: false };

/// True when a clause is only the run-up to a goodbye: "ok", "right then", "ok thanks".
///
/// A thank-you is the commonest run-up there is, with the little words it carries: "ok thanks
/// for all your help, i need to go, the bus is here" is a goodbye and not a thanks.
pub fn _is_filler(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), v_clause.clone()], &[])?;
    return Ok(V::Bool((rt::truthy(&v_words) && { let mut r39 = true;
    'g39: for x40 in rt::iter(&v_words)? {
    let v_word = x40;
    if !rt::contains(&rt::g(n::G__RUN_UP), &v_word)? { r39 = false; break 'g39; }
    }
r39 })));
}
static SIG__is_filler: rt::Sig = rt::Sig { name: "_is_filler", params: &["clause"], positional: 1, vararg: false, kwarg: false };

/// True when the last thing said was an emergency reply, not an ordinary one.
///
/// The safety module records the case it answered (`safety_case`) and the runtime records which
/// module answered each turn, so this reads the two facts rather than guessing at words. A minor
/// injury is answered by the same module and records no case, so a cut finger keeps the ordinary
/// wish back: it is a wish, not a crisis with a plaster on it.
pub fn _thread_is_an_emergency(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    if (!rt::isa(&v_memory, &[B::dict]) || !rt::truthy(&rt::get(&v_memory, rt::k(K + 4 /* safety_case */))?)) {
        return Ok(V::Bool(false));
    }
    v_turns = V::list({ let mut l41: Vec<V> = Vec::new();
    for x42 in rt::iter(&{ let o43 = rt::get(&v_memory, rt::k(K + 5 /* turns */))?; if rt::truthy(&o43) { o43 } else { V::list(vec![]) } })? {
    let v_turn = x42;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l41.push(v_turn.clone());
    }
l41 });
    return Ok(V::Bool((rt::truthy(&v_turns) && rt::eq_str(&rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 7 /* module */))?, "safety"))));
}
static SIG__thread_is_an_emergency: rt::Sig = rt::Sig { name: "_thread_is_an_emergency", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the last thing the person said was that they (or their animal) are unwell.
///
/// Read off the memory rather than the line, because the wish is the second turn: "i feel awful"
/// then "get well soon" is a wish for the person, and the bot answering with its own health is
/// the wrong half of the exchange.
pub fn _thread_is_unwell(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    v_turns = V::list({ let mut l44: Vec<V> = Vec::new();
    for x45 in rt::iter(&{ let o46 = rt::get(&{ let o48 = v_memory.clone(); if rt::truthy(&o48) { o48 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* turns */))?; if rt::truthy(&o46) { o46 } else { V::list(vec![]) } })? {
    let v_turn = x45;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l44.push(v_turn.clone());
    }
l44 });
    'l50: for x49 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &V::Int(-2), &V::None, &V::None)?], &[])?)? {
        v_turn = x49;
        v_line = rt::str(&{ let o51 = rt::get(&v_turn, rt::k(K + 8 /* user */))?; if rt::truthy(&o51) { o51 } else { rt::k(K + 2 /*  */).clone() } });
        if (rt::truthy(&self::_reads_as_unwell(&[v_line.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G__UNWELL_FEELING), "search", &[rt::lower(&v_line)?], &[])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__thread_is_unwell: rt::Sig = rt::Sig { name: "_thread_is_unwell", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The wish-back lines for a goodbye said as a wish, or the leaving pool's own.
pub fn _wish_pool(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    v_line = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o52 = v_clean.clone(); if rt::truthy(&o52) { o52 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?;
    if rt::truthy(&self::_thread_is_an_emergency(&[v_memory.clone()])?) {
        return Ok(rt::g(n::G_CRISIS_POOL));
    }
    if rt::truthy(&self::_thread_is_unwell(&[v_memory.clone()])?) {
        return Ok(rt::g(n::G_KINDER_POOL));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__WELL), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::g(n::G_WELL_POOL));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__NIGHT), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::g(n::G_NIGHT_POOL));
    }
    return Ok(rt::g(n::G_WISH_POOL));
}
static SIG__wish_pool: rt::Sig = rt::Sig { name: "_wish_pool", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// The goodbye lines for this leave, or None when the line is not one.
pub fn pool(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_unwell_blocks = a[2].clone();
    let mut v_memory = a[3].clone();
    let mut v_trouble_blocks = a[4].clone();
    let mut v_clauses = V::Undef;
    let mut v_wishes = V::Undef;
    let mut v_leaving_too = V::Undef;
    let mut v_own_news = V::Undef;
    let mut v_opens_with_a_wish = V::Undef;
    let mut v_going_away = V::Undef;
    let mut v_index = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_leave_pool = V::Undef;
    let mut v_after = V::Undef;
    let mut v_rest = V::Undef;
    if !rt::truthy(&self::_reads_as_leaving(&[v_clean.clone(), v_words.clone(), v_unwell_blocks.clone(), v_trouble_blocks.clone()])?) {
        return Ok(V::None);
    }
    v_clauses = self::_clauses(&[rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o53 = v_clean.clone(); if rt::truthy(&o53) { o53 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?])?;
    v_wishes = V::list({ let mut l54: Vec<V> = Vec::new();
    for x55 in rt::iter(&v_clauses)? {
    let v_clause = x55;
    if !rt::truthy(&self::_is_wish_clause(&[v_clause.clone()])?) { continue; }
    l54.push(v_clause.clone());
    }
l54 });
    if (rt::truthy(&v_wishes) && !rt::truthy(&rt::method(&rt::g(n::G__WISH_THING), "search", &[rt::method(rt::k(K + 1 /*   */), "join", &[v_wishes.clone()], &[])?], &[])?)) {
        v_wishes = V::list(vec![]);
    }
    v_leaving_too = V::Bool({ let mut r56 = false;
    'g56: for x57 in rt::iter(&v_clauses)? {
    let v_clause = x57;
    if (rt::truthy(&self::_is_leave_clause(&[v_clause.clone()])?) && !rt::truthy(&self::_is_wish_clause(&[v_clause.clone()])?)) { r56 = true; break 'g56; }
    }
r56 });
    v_own_news = V::list({ let mut l58: Vec<V> = Vec::new();
    for x59 in rt::iter(&v_clauses)? {
    let v_clause = x59;
    if !(!rt::truthy(&self::_is_wish_clause(&[v_clause.clone()])?) && !rt::truthy(&self::_is_leave_clause(&[v_clause.clone()])?) && !rt::truthy(&self::_is_filler(&[v_clause.clone()])?) && !rt::truthy(&self::_is_thanks_clause(&[v_clause.clone()])?) && !rt::truthy(&self::_is_sign_off(&[v_clause.clone()])?)) { continue; }
    l58.push(v_clause.clone());
    }
l58 });
    v_opens_with_a_wish = { let o62 = V::Bool(rt::truthy(&v_clauses)); if !rt::truthy(&o62) { o62 } else { { let o61 = V::Bool(rt::truthy(&v_wishes)); if !rt::truthy(&o61) { o61 } else { { let o60 = self::_is_wish_clause(&[rt::index(&v_clauses, &V::Int(0))?])?; if !rt::truthy(&o60) { o60 } else { V::Bool(rt::truthy(&rt::method(&rt::g(n::G__WISH_THING), "search", &[rt::index(&v_clauses, &V::Int(0))?], &[])?)) } } } } } };
    v_going_away = V::Bool({ let mut r63 = false;
    'g63: for x64 in rt::iter(&v_own_news)? {
    let v_clause = x64;
    if rt::truthy(&rt::method(&rt::g(n::G__AWAY), "search", &[v_clause.clone()], &[])?) { r63 = true; break 'g63; }
    }
r63 });
    if (rt::truthy(&v_wishes) && !rt::truthy(&v_leaving_too) && !rt::truthy(&v_going_away)) {
        if (rt::truthy(&v_own_news) && rt::truthy(&v_opens_with_a_wish)) {
            return Ok(rt::g(n::G_OWN_NEWS_POOL));
        }
        if rt::truthy(&v_own_news) {
            return Ok(V::None);
        }
        return Ok(self::_wish_pool(&[rt::method(rt::k(K + 1 /*   */), "join", &[v_wishes.clone()], &[])?, v_memory.clone()])?);
    }
    'l66: for x65 in rt::iter(&rt::b(B::enumerate, &[v_clauses.clone()], &[])?)? {
        let w67 = x65;
        let u67 = rt::unpack(&w67, 2)?;
        v_index = u67[0].clone();
        v_clause = u67[1].clone();
        if !rt::truthy(&self::_is_leave_clause(&[v_clause.clone()])?) {
            continue 'l66;
        }
        v_leave_pool = if rt::truthy(&self::_is_a_bedtime(&[v_clause.clone()])?) { rt::g(n::G_NIGHT_GOODBYE_POOL) } else { rt::g(n::G_POOL) };
        v_after = rt::method(rt::k(K + 1 /*   */), "join", &[rt::slice(&v_clauses, &rt::add(&v_index, &V::Int(1))?, &V::None, &V::None)?], &[])?;
        v_rest = rt::slice(&v_clauses, &rt::add(&v_index, &V::Int(1))?, &V::None, &V::None)?;
        if (rt::truthy(&v_rest) && { let mut r68 = false;
        'g68: for x69 in rt::iter(&v_rest)? {
        let v_part = x69;
        if !(rt::truthy(&self::_is_thanks_clause(&[v_part.clone()])?) || rt::truthy(&self::_is_sign_off(&[v_part.clone()])?) || rt::truthy(&self::_is_wish_clause(&[v_part.clone()])?) || rt::truthy(&self::_is_leave_clause(&[v_part.clone()])?)) { r68 = true; break 'g68; }
        }
r68 }) {
            if rt::truthy(&rt::method(&rt::g(n::G__A_DAY_AHEAD), "search", &[v_clause.clone()], &[])?) {
                return Ok(v_leave_pool.clone());
            }
            if rt::truthy(&self::_a_state_not_an_errand(&[v_rest.clone()])?) {
                return Ok(v_leave_pool.clone());
            }
            return Ok(rt::g(n::G_REASON_POOL));
        }
        return Ok(v_leave_pool.clone());
    }
    return Ok(if rt::truthy(&self::_is_a_bedtime(&[rt::method(rt::k(K + 1 /*   */), "join", &[v_clauses.clone()], &[])?])?) { rt::g(n::G_NIGHT_GOODBYE_POOL) } else { rt::g(n::G_POOL) });
}
static SIG_pool: rt::Sig = rt::Sig { name: "pool", params: &["clean", "words", "unwell_blocks", "memory", "trouble_blocks"], positional: 5, vararg: false, kwarg: false };

/// True when the reasons after the leave are the person's own state or their own day.
///
/// "goodnight, im shattered", "im off to bed, im worn out", "night, im up early", "im off, ive
/// got work in the morning" are the leave with the state behind it, not a job waiting: the
/// reason pool answered them "Of course. Go and see to it, and mind yourself." and there is
/// nothing to see to.
pub fn _a_state_not_an_errand(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clauses = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_clause = V::Undef;
    v_said = V::list({ let mut l70: Vec<V> = Vec::new();
    for x71 in rt::iter(&v_clauses)? {
    let v_clause = x71;
    if !!(rt::truthy(&self::_is_thanks_clause(&[v_clause.clone()])?) || rt::truthy(&self::_is_sign_off(&[v_clause.clone()])?) || rt::truthy(&self::_is_wish_clause(&[v_clause.clone()])?) || rt::truthy(&self::_is_leave_clause(&[v_clause.clone()])?)) { continue; }
    l70.push(v_clause.clone());
    }
l70 });
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    'l73: for x72 in rt::iter(&v_said)? {
        v_clause = x72;
        if (!rt::truthy(&rt::method(&rt::g(n::G__OWN_STATE), "search", &[v_clause.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__ANOTHER), "search", &[v_clause.clone()], &[])?)) {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(true));
}
static SIG__a_state_not_an_errand: rt::Sig = rt::Sig { name: "_a_state_not_an_errand", params: &["clauses"], positional: 1, vararg: false, kwarg: false };

/// True when the leave itself is a bedtime: the bed or the night is what they are going to.
pub fn _is_a_bedtime(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    if (!rt::truthy(&v_clause) || rt::truthy(&rt::method(&rt::g(n::G__NOT_A_BEDTIME), "search", &[v_clause.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__NITE), "search", &[v_clause.clone()], &[])?)));
}
static SIG__is_a_bedtime: rt::Sig = rt::Sig { name: "_is_a_bedtime", params: &["clause"], positional: 1, vararg: false, kwarg: false };

/// Every goodbye this module can say, for the arbiter's "is this the sign-off" test.
pub fn lines(a: &[V]) -> R {
    let _depth = rt::enter()?;
    return Ok(rt::bit_or(&rt::bit_or(&rt::bit_or(&rt::bit_or(&rt::bit_or(&rt::bit_or(&rt::bit_or(&rt::bit_or(&rt::b(B::frozenset, &[rt::g(n::G_POOL)], &[])?, &rt::b(B::frozenset, &[rt::g(n::G_NIGHT_GOODBYE_POOL)], &[])?)?, &rt::b(B::frozenset, &[rt::g(n::G_REASON_POOL)], &[])?)?, &rt::b(B::frozenset, &[rt::g(n::G_WISH_POOL)], &[])?)?, &rt::b(B::frozenset, &[rt::g(n::G_WELL_POOL)], &[])?)?, &rt::b(B::frozenset, &[rt::g(n::G_KINDER_POOL)], &[])?)?, &rt::b(B::frozenset, &[rt::g(n::G_NIGHT_POOL)], &[])?)?, &rt::b(B::frozenset, &[rt::g(n::G_CRISIS_POOL)], &[])?)?, &rt::b(B::frozenset, &[rt::g(n::G_OWN_NEWS_POOL)], &[])?)?);
}
static SIG_lines: rt::Sig = rt::Sig { name: "lines", params: &[], positional: 0, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_LEAVING, rt::k(K + 9 /* leaving */).clone());
    rt::gset(n::G__A_SIGN_OFF, rt::pattern(rt::k(K + 10), &V::Int(0))?);
    rt::gset(n::G__A_LEAVE_TIME, rt::pattern(rt::k(K + 11), &V::Int(0))?);
    rt::gset(n::G__GOING_VERB, rt::k(K + 12).clone());
    rt::gset(n::G__LEAVE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 13), &rt::g_checked(n::G__GOING_VERB, "_GOING_VERB")?)?, rt::k(K + 14))?, &rt::getattr(&rt::g_checked(n::G__A_LEAVE_TIME, "_A_LEAVE_TIME")?, "pattern")?)?, rt::k(K + 15))?, &V::Int(0))?);
    rt::gset(n::G__A_DAY_AHEAD, rt::pattern(rt::k(K + 16), &V::Int(0))?);
    rt::gset(n::G__WISH, rt::pattern(rt::k(K + 17), &V::Int(0))?);
    rt::gset(n::G__WISH_ALLOWED, rt::b(B::frozenset, &[rt::k(K + 18).clone()], &[])?);
    rt::gset(n::G__ALLOWED, rt::b(B::frozenset, &[rt::k(K + 19).clone()], &[])?);
    rt::gset(n::G__OPENS_QUESTION, rt::pattern(rt::k(K + 20), &V::Int(0))?);
    rt::gset(n::G__ASKS, rt::pattern(rt::k(K + 21), &V::Int(0))?);
    rt::gset(n::G__ASKS_ANYWHERE, rt::pattern(rt::k(K + 22), &V::Int(0))?);
    rt::gset(n::G__ASKS_OPENER, rt::pattern(rt::k(K + 23), &V::Int(0))?);
    rt::gset(n::G__KEEPS, rt::pattern(rt::k(K + 24), &V::Int(0))?);
    rt::gset(n::G__SPLIT, rt::pattern(rt::k(K + 25 /* \\s*(?:[,;!?]|(?<!\\d)\\.|\\.(?!\\d)| - | -- |\\bbut\\b)\\s* */), &V::Int(0))?);
    rt::gset(n::G_POOL, rt::k(K + 26).clone());
    rt::gset(n::G_NIGHT_GOODBYE_POOL, rt::k(K + 27).clone());
    rt::gset(n::G__NOT_A_BEDTIME, rt::pattern(rt::k(K + 28), &V::Int(0))?);
    rt::gset(n::G__NITE, rt::pattern(rt::k(K + 29), &V::Int(0))?);
    rt::gset(n::G_REASON_POOL, rt::k(K + 30).clone());
    rt::gset(n::G__clauses, rt::def(&SIG__clauses, vec![], self::_clauses));
    rt::gset(n::G__THANKS_WORDS, rt::b(B::frozenset, &[rt::k(K + 31).clone()], &[])?);
    rt::gset(n::G__RUN_UP, rt::bit_or(&rt::bit_or(&rt::g_checked(n::G__ALLOWED, "_ALLOWED")?, &rt::g_checked(n::G__THANKS_WORDS, "_THANKS_WORDS")?)?, &rt::b(B::frozenset, &[rt::k(K + 32).clone()], &[])?)?);
    rt::gset(n::G__SIGN_OFF_WORDS, rt::b(B::frozenset, &[rt::k(K + 33).clone()], &[])?);
    rt::gset(n::G__SIGN_OFF_VOCATIVE, rt::b(B::frozenset, &[rt::k(K + 34).clone()], &[])?);
    rt::gset(n::G__is_sign_off, rt::def(&SIG__is_sign_off, vec![], self::_is_sign_off));
    rt::gset(n::G__END_SIGN_OFF, rt::pattern(rt::k(K + 35), &V::Int(0))?);
    rt::gset(n::G__END_SIGN_OFF_KEEP, rt::b(B::frozenset, &[rt::k(K + 36).clone()], &[])?);
    rt::gset(n::G__ends_in_a_sign_off, rt::def(&SIG__ends_in_a_sign_off, vec![], self::_ends_in_a_sign_off));
    rt::gset(n::G__is_thanks_clause, rt::def(&SIG__is_thanks_clause, vec![], self::_is_thanks_clause));
    rt::gset(n::G__UNWELL, rt::pattern(rt::k(K + 37), &V::Int(0))?);
    rt::gset(n::G__HURTING, rt::pattern(rt::k(K + 38), &V::Int(0))?);
    rt::gset(n::G__BODY, rt::pattern(rt::k(K + 39), &V::Int(0))?);
    rt::gset(n::G__reads_as_a_body_complaint, rt::def(&SIG__reads_as_a_body_complaint, vec![], self::_reads_as_a_body_complaint));
    rt::gset(n::G__reads_as_unwell, rt::def(&SIG__reads_as_unwell, vec![], self::_reads_as_unwell));
    rt::gset(n::G__CONTRAST, rt::pattern(rt::k(K + 40 /* \\b(?:but|though|although)\\b */), &V::Int(0))?);
    rt::gset(n::G__COMES_BACK, rt::pattern(rt::k(K + 41), &V::Int(0))?);
    rt::gset(n::G__MIND, rt::pattern(rt::k(K + 42), &V::Int(0))?);
    rt::gset(n::G__OVERWHELM, rt::pattern(rt::k(K + 43), &V::Int(0))?);
    rt::gset(n::G__ADVERB, rt::k(K + 44).clone());
    rt::gset(n::G__FEELS_ROTTEN, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 45 /* \\b(?:i|we)\\s+(?: */), &rt::g_checked(n::G__ADVERB, "_ADVERB")?)?, rt::k(K + 46 /* \\s+)*feel(?:ing)?\\s+(?: */))?, &rt::g_checked(n::G__ADVERB, "_ADVERB")?)?, rt::k(K + 47))?, &V::Int(0))?);
    rt::gset(n::G__a_trouble_behind_a_contrast, rt::def(&SIG__a_trouble_behind_a_contrast, vec![], self::_a_trouble_behind_a_contrast));
    rt::gset(n::G__names_their_own_trouble, rt::def(&SIG__names_their_own_trouble, vec![], self::_names_their_own_trouble));
    rt::gset(n::G__SIGN_OFF, rt::pattern(rt::k(K + 48), &V::Int(64))?);
    rt::gset(n::G_reads_as_a_sign_off, rt::def(&SIG_reads_as_a_sign_off, vec![], self::reads_as_a_sign_off));
    rt::gset(n::G__is_wish_clause, rt::def(&SIG__is_wish_clause, vec![], self::_is_wish_clause));
    rt::gset(n::G__LEAVE_SHORTHAND, rt::b(B::frozenset, &[rt::k(K + 49).clone()], &[])?);
    rt::gset(n::G__is_leave_clause, rt::def(&SIG__is_leave_clause, vec![], self::_is_leave_clause));
    rt::gset(n::G_reads_as_leaving, rt::def(&SIG_reads_as_leaving, vec![V::Undef, V::None], self::reads_as_leaving));
    rt::gset(n::G_reads_as_a_leave_with_a_body_in_it, rt::def(&SIG_reads_as_a_leave_with_a_body_in_it, vec![V::Undef, V::None], self::reads_as_a_leave_with_a_body_in_it));
    rt::gset(n::G_reads_as_a_leave_with_a_trouble_in_it, rt::def(&SIG_reads_as_a_leave_with_a_trouble_in_it, vec![V::Undef, V::None], self::reads_as_a_leave_with_a_trouble_in_it));
    rt::gset(n::G__reads_as_leaving, rt::def(&SIG__reads_as_leaving, vec![V::Undef, V::None, V::Bool(true), V::Bool(true)], self::_reads_as_leaving));
    rt::gset(n::G__AWAY_OUT, rt::pattern(rt::k(K + 50 /* \\b(?:i'?m|im|i\\s+am|we'?re|we\\s+are)\\s+(?:off|away|out)\\b */), &V::Int(0))?);
    rt::gset(n::G__AWAY_PLAN, rt::pattern(rt::k(K + 51), &V::Int(0))?);
    rt::gset(n::G__BED_LEAVE, rt::pattern(rt::k(K + 52), &V::Int(0))?);
    rt::gset(n::G__NEXT_DAY, rt::pattern(rt::k(K + 53), &V::Int(0))?);
    rt::gset(n::G__AWAY, rt::pattern(rt::k(K + 54), &V::Int(0))?);
    rt::gset(n::G__asks_something, rt::def(&SIG__asks_something, vec![], self::_asks_something));
    rt::gset(n::G__is_filler, rt::def(&SIG__is_filler, vec![], self::_is_filler));
    rt::gset(n::G_WISH_POOL, rt::k(K + 55).clone());
    rt::gset(n::G_WELL_POOL, rt::k(K + 56).clone());
    rt::gset(n::G_CRISIS_POOL, rt::k(K + 57).clone());
    rt::gset(n::G_KINDER_POOL, rt::k(K + 58).clone());
    rt::gset(n::G_NIGHT_POOL, rt::k(K + 59).clone());
    rt::gset(n::G_OWN_NEWS_POOL, rt::k(K + 60).clone());
    rt::gset(n::G__NIGHT, rt::pattern(rt::k(K + 61), &V::Int(0))?);
    rt::gset(n::G__WELL, rt::pattern(rt::k(K + 62 /* \\b(?:get well|feel better|well soon)\\b */), &V::Int(0))?);
    rt::gset(n::G__WISH_THING, rt::pattern(rt::k(K + 63), &V::Int(0))?);
    rt::gset(n::G__thread_is_an_emergency, rt::def(&SIG__thread_is_an_emergency, vec![], self::_thread_is_an_emergency));
    rt::gset(n::G__UNWELL_FEELING, rt::pattern(rt::k(K + 64), &V::Int(0))?);
    rt::gset(n::G__thread_is_unwell, rt::def(&SIG__thread_is_unwell, vec![], self::_thread_is_unwell));
    rt::gset(n::G__wish_pool, rt::def(&SIG__wish_pool, vec![V::Undef, V::None], self::_wish_pool));
    rt::gset(n::G_pool, rt::def(&SIG_pool, vec![V::Undef, V::None, V::Bool(true), V::None, V::Bool(true)], self::pool));
    rt::gset(n::G__OWN_STATE, rt::pattern(rt::k(K + 65), &V::Int(0))?);
    rt::gset(n::G__ANOTHER, rt::pattern(rt::k(K + 66), &V::Int(0))?);
    rt::gset(n::G__a_state_not_an_errand, rt::def(&SIG__a_state_not_an_errand, vec![], self::_a_state_not_an_errand));
    rt::gset(n::G__is_a_bedtime, rt::def(&SIG__is_a_bedtime, vec![], self::_is_a_bedtime));
    rt::gset(n::G_lines, rt::def(&SIG_lines, vec![], self::lines));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
