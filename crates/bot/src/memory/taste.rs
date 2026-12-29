//! Generated from `bot/memory/taste.py` by tools/py2rs.py.
//!
//! A taste they have told the bot about: "i love dogs", "not keen on fish", "not sure if i like curry".
//!
//! A taste is a fact about the person, so it is said back like any other ("You love dogs - noted"),
//! but it is not a pet. Before this, "i love dogs", "i hate cats" and "not keen on rabbit" each put a
//! nameless animal in the store, and the recall answered "what pets do i have?" with "You've got a
//! cat" to someone who had just said they hated them. An animal is only theirs when a possessive says
//! so ("we love our dog", "i adore my cat"), which is what `LIKING_BEFORE` and `OWNED_BEFORE` are for:
//! the first reads the taste, the second keeps the pet in the line that really has one.
//!
//! `read()` is the taste itself, for the echo in `bot/memory/ack.py`: the thing, and whether they
//! like it, do not, or are not sure. "not sure if i like curry" is not the same fact as "i don't like
//! curry", and a bot that stores the first as the second will leave curry out of every suggestion
//! after one hedge.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 384;
const K: u32 = 63959;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 30490;
    pub const G_TAIL: u32 = 30491;
    pub const G_THING_STOP: u32 = 30492;
    pub const G_THING: u32 = 30493;
    pub const G_UNSURE: u32 = 30494;
    pub const G_NO: u32 = 30495;
    pub const G_NOT_KEEN: u32 = 30496;
    pub const G_HATE: u32 = 30497;
    pub const G_MY_THING: u32 = 30498;
    pub const G_YES: u32 = 30499;
    pub const G_NOT_A_THING: u32 = 30500;
    pub const G_DISLIKE_IN: u32 = 30501;
    pub const G_LIKING_BEFORE: u32 = 30502;
    pub const G_OWNED_BEFORE: u32 = 30503;
    pub const G__kept: u32 = 30504;
    pub const G__clean: u32 = 30505;
    pub const G__thing_end: u32 = 30506;
    pub const G__QUANTITY: u32 = 30507;
    pub const G__SHORTFALL_TAIL: u32 = 30508;
    pub const G__SHORTFALL_VERB: u32 = 30509;
    pub const G__read_clause: u32 = 30510;
    pub const G_read: u32 = 30511;
    pub const G__TASTE_VERB: u32 = 30512;
    pub const G__CLAUSE_SPLIT: u32 = 30513;
    pub const G__ASK_FORM: u32 = 30514;
    pub const G__ASKS_FOR_A_THING: u32 = 30515;
    pub const G__HATED_CHORE: u32 = 30516;
    pub const G_read_all: u32 = 30517;
    pub const G_only_a_taste: u32 = 30518;
    pub const G_said_about: u32 = 30519;
    pub const G__ASK_START: u32 = 30520;
    pub const G__ASK_ADVERB: u32 = 30521;
    pub const G_ASKS_ABOUT_A_TASTE: u32 = 30522;
    pub const G_TASTE_ASKED_ABOUT: u32 = 30523;
    pub const G_asks_about_a_taste: u32 = 30524;
    pub const G_ASKS_FOR_TASTES: u32 = 30525;
    pub const G__OTHER_OWNER: u32 = 30526;
    pub const G__OTHER_SAYS: u32 = 30527;
    pub const G__OTHER_VERB: u32 = 30528;
    pub const G__OTHER_CLAUSE: u32 = 30529;
    pub const G__A_CLAUSE_AFTER: u32 = 30530;
    pub const G__ASKS_SOMETHING: u32 = 30531;
    pub const G__OTHER_TASTE: u32 = 30532;
    pub const G_read_other: u32 = 30533;
    pub const G__their_taste_in: u32 = 30534;
}


/// The words of the thing that are kept, with the index each had in `thing`.
pub fn _kept(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_index = V::Undef;
    let mut v_raw = V::Undef;
    let mut v_word = V::Undef;
    v_words = rt::split(&rt::str(&{ let o1 = v_thing.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } }))?;
    v_kept = V::list(vec![]);
    'l3: for x2 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w4 = x2;
        let u4 = rt::unpack(&w4, 2)?;
        v_index = u4[0].clone();
        v_raw = u4[1].clone();
        v_word = rt::method(&v_raw, "strip", &[rt::k(K + 1 /* .,;:!? */).clone()], &[])?;
        if !rt::truthy(&v_word) {
            continue 'l3;
        }
        if (rt::truthy(&v_kept) && (rt::contains(&rt::g(n::G_THING_STOP), &rt::lower(&v_word)?)? || rt::contains(rt::k(K + 2), &rt::lower(&v_word)?)?)) {
            break 'l3;
        }
        if (!rt::truthy(&v_kept) && rt::contains(&rt::g(n::G_TAIL), &rt::lower(&v_word)?)?) {
            continue 'l3;
        }
        let _ = rt::method(&v_kept, "append", &[V::tuple(vec![v_index.clone(), v_word.clone()])], &[])?;
    }
    'l5: loop {
        if !(rt::truthy(&v_kept) && rt::contains(&rt::g(n::G_TAIL), &rt::lower(&rt::index(&rt::index(&v_kept, &V::Int(-1))?, &V::Int(1))?)?)?) { break 'l5; }
        let _ = rt::method(&v_kept, "pop", &[], &[])?;
    }
    if (!rt::truthy(&v_kept) || rt::contains(&rt::g(n::G_NOT_A_THING), &rt::lower(&rt::index(&rt::index(&v_kept, &V::Int(0))?, &V::Int(1))?)?)?) {
        return Ok(V::list(vec![]));
    }
    return Ok(v_kept.clone());
}
static SIG__kept: rt::Sig = rt::Sig { name: "_kept", params: &["thing"], positional: 1, vararg: false, kwarg: false };

/// The thing with its tail off ("curry tho" -> "curry"), or None when it names nothing.
pub fn _clean(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_kept = V::Undef;
    let mut v_words = V::Undef;
    v_kept = self::_kept(&[v_thing.clone()])?;
    if !rt::truthy(&v_kept) {
        return Ok(V::None);
    }
    v_words = V::list({ let mut l6: Vec<V> = Vec::new();
    for x7 in rt::iter(&v_kept)? {
    let u8 = rt::unpack(&x7, 2)?;
    let v__ = u8[0].clone();
    let v_word = u8[1].clone();
    l6.push(v_word.clone());
    }
l6 });
    if rt::contains(rt::k(K + 3), &rt::lower(&rt::index(&v_words, &V::Int(0))?)?)? {
        let w9 = rt::k(K + 4 /* your */).clone();
        rt::set_index(&v_words, &V::Int(0), w9)?;
    }
    return Ok(rt::method(rt::k(K + 5 /*   */), "join", &[v_words.clone()], &[])?);
}
static SIG__clean: rt::Sig = rt::Sig { name: "_clean", params: &["thing"], positional: 1, vararg: false, kwarg: false };

/// Where the thing ends in the clause, so the words after it can be looked at.
pub fn _thing_end(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = a[1].clone();
    let mut v_took = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_last = V::Undef;
    v_took = rt::slice(&v_text, &rt::method(&v_match, "start", &[V::Int(1)], &[])?, &rt::method(&v_match, "end", &[V::Int(1)], &[])?, &V::None)?;
    v_kept = self::_kept(&[v_took.clone()])?;
    if !rt::truthy(&v_kept) {
        return Ok(rt::method(&v_match, "start", &[V::Int(1)], &[])?);
    }
    v_last = rt::index(&rt::split(&v_took)?, &rt::index(&rt::index(&v_kept, &V::Int(-1))?, &V::Int(0))?)?;
    return Ok(rt::add(&rt::add(&rt::method(&v_match, "start", &[V::Int(1)], &[])?, &rt::method(&v_took, "rfind", &[v_last.clone()], &[])?)?, &V::int(rt::len(&v_last)?))?);
}
static SIG__thing_end: rt::Sig = rt::Sig { name: "_thing_end", params: &["text", "match"], positional: 2, vararg: false, kwarg: false };

/// `(the taste in the clause, where in the clause it ends)`, or `(None, None)`.
///
/// The end is what lets a caller tell a line that is nothing but a taste from one that only
/// starts with one ("i hate cats so what should i cook").
pub fn _read_clause(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_pattern = V::Undef;
    let mut v_how = V::Undef;
    let mut v_match = V::Undef;
    let mut v_raw = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_shortfall = V::Undef;
    v_text = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::str(&{ let o10 = v_text.clone(); if rt::truthy(&o10) { o10 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    if (!rt::truthy(&v_text) || rt::truthy(&rt::method(&v_text, "endswith", &[rt::k(K + 6 /* ? */).clone()], &[])?)) {
        return Ok(rt::k(K + 7).clone());
    }
    'l12: for x11 in rt::iter(&V::tuple(vec![V::tuple(vec![rt::g(n::G_UNSURE), rt::k(K + 8 /* unsure */).clone()]), V::tuple(vec![rt::g(n::G_NO), rt::k(K + 9 /* no */).clone()]), V::tuple(vec![rt::g(n::G_NOT_KEEN), rt::k(K + 9 /* no */).clone()]), V::tuple(vec![rt::g(n::G_MY_THING), rt::k(K + 9 /* no */).clone()]), V::tuple(vec![rt::g(n::G_YES), rt::k(K + 10 /* yes */).clone()])]))? {
        let w13 = x11;
        let u13 = rt::unpack(&w13, 2)?;
        v_pattern = u13[0].clone();
        v_how = u13[1].clone();
        v_match = rt::method(&v_pattern, "search", &[v_text.clone()], &[])?;
        if rt::truthy(&v_match) {
            v_raw = rt::method(&v_match, "group", &[V::Int(1)], &[])?;
            if rt::truthy(&rt::b(B::re_match, &[rt::k(K + 11 /* \\s*to\\b */).clone(), v_raw.clone()], &[])?) {
                return Ok(rt::k(K + 7).clone());
            }
            v_thing = self::_clean(&[v_raw.clone()])?;
            v_shortfall = rt::method(&rt::g(n::G__SHORTFALL_VERB), "search", &[rt::slice(&v_text, &V::None, &rt::method(&v_match, "start", &[V::Int(1)], &[])?, &V::None)?], &[])?;
            if (rt::truthy(&v_thing) && !rt::truthy(&rt::method(&rt::g(n::G__QUANTITY), "match", &[v_thing.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__QUANTITY), "match", &[rt::strip(&v_raw)?], &[])?) && !(rt::truthy(&v_shortfall) && rt::truthy(&rt::method(&rt::g(n::G__SHORTFALL_TAIL), "search", &[v_raw.clone()], &[])?))) {
                return Ok(V::tuple(vec![{ let mut d14 = rt::Dict::default();
rt::dict_put(&mut d14, rt::k(K + 12 /* thing */).clone(), v_thing.clone())?;
rt::dict_put(&mut d14, rt::k(K + 13 /* how */).clone(), v_how.clone())?;
V::dict(d14) }, self::_thing_end(&[v_text.clone(), v_match.clone()])?]));
            }
        }
    }
    v_match = rt::method(&rt::g(n::G_HATE), "search", &[v_text.clone()], &[])?;
    if rt::truthy(&v_match) {
        v_raw = rt::method(&v_match, "group", &[V::Int(1)], &[])?;
        v_thing = self::_clean(&[v_raw.clone()])?;
        if (rt::truthy(&v_thing) && !rt::truthy(&rt::b(B::re_match, &[rt::k(K + 14 /* \\s*(?:my|our)\\b */).clone(), v_raw.clone(), V::Int(2)], &[])?)) {
            return Ok(V::tuple(vec![{ let mut d15 = rt::Dict::default();
rt::dict_put(&mut d15, rt::k(K + 12 /* thing */).clone(), v_thing.clone())?;
rt::dict_put(&mut d15, rt::k(K + 13 /* how */).clone(), rt::k(K + 9 /* no */).clone())?;
V::dict(d15) }, self::_thing_end(&[v_text.clone(), v_match.clone()])?]));
        }
    }
    return Ok(rt::k(K + 7).clone());
}
static SIG__read_clause: rt::Sig = rt::Sig { name: "_read_clause", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The taste in the line as `{"thing", "how"}`, or None.
///
/// `how` is "unsure" ("not sure if i like curry"), "no" ("i don't think i like fish") or "yes"
/// ("i love dogs"). Unsure is kept apart on purpose: it is a hedge, not a dislike.
pub fn read(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    return Ok(rt::index(&self::_read_clause(&[v_line.clone()])?, &V::Int(0))?);
}
static SIG_read: rt::Sig = rt::Sig { name: "read", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// Every taste in the line, in the order they said it.
///
/// `read()` answers with one taste, which is wrong for a line that holds two with different
/// polarity: "i like dogs but i hate cats" was kept as the single thing "dogs but i hate cats",
/// so the store called a dislike a like and said the person's own "i" back to them.
pub fn read_all(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_found = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_taste = V::Undef;
    v_text = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::str(&{ let o16 = v_line.clone(); if rt::truthy(&o16) { o16 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    v_found = V::list(vec![]);
    'l18: for x17 in rt::iter(&rt::method(&rt::g(n::G__CLAUSE_SPLIT), "split", &[v_text.clone()], &[])?)? {
        v_clause = x17;
        v_clause = rt::strip(&v_clause)?;
        if !rt::truthy(&v_clause) {
            continue 'l18;
        }
        if (rt::truthy(&rt::b(B::re_match, &[rt::g(n::G__TASTE_VERB), v_clause.clone(), V::Int(2)], &[])?) && !rt::truthy(&rt::b(B::re_match, &[rt::k(K + 15 /* (?:i|we|he|she|they)\\b */).clone(), v_clause.clone(), V::Int(2)], &[])?)) {
            v_clause = rt::add(rt::k(K + 16 /* i  */), &v_clause)?;
        }
        v_taste = self::read(&[v_clause.clone()])?;
        if (rt::truthy(&v_taste) && !rt::contains(&v_found, &v_taste)?) {
            let _ = rt::method(&v_found, "append", &[v_taste.clone()], &[])?;
        }
    }
    return Ok(v_found.clone());
}
static SIG_read_all: rt::Sig = rt::Sig { name: "read_all", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// Whether the line says nothing but tastes of theirs, one per clause.
///
/// "i like dogs but i hate cats" is a preference, not a household: an entry about introducing a
/// dog to a cat used to answer it ("keep them apart behind a baby gate"), because the line has
/// the two animals and the word "hate" in it. The store is what answers a taste, so the
/// knowledge base keeps out of a line that is only tastes. A line that carries anything else
/// ("i hate cats so what should i cook") is not this one.
pub fn only_a_taste(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_seen = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_said = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_taste = V::Undef;
    let mut v_end = V::Undef;
    let mut v_left = V::Undef;
    v_text = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::str(&{ let o19 = v_text.clone(); if rt::truthy(&o19) { o19 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    if (!rt::truthy(&v_text) || rt::contains(&v_text, rt::k(K + 6 /* ? */))?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__ASK_FORM), "search", &[v_text.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__HATED_CHORE), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__ASKS_FOR_A_THING), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_seen = V::Bool(false);
    'l21: for x20 in rt::iter(&rt::method(&rt::g(n::G__CLAUSE_SPLIT), "split", &[v_text.clone()], &[])?)? {
        v_clause = x20;
        v_clause = rt::strip(&v_clause)?;
        if !rt::truthy(&v_clause) {
            continue 'l21;
        }
        v_said = v_clause.clone();
        v_bare = { let o22 = rt::b(B::re_match, &[rt::g(n::G__TASTE_VERB), v_said.clone(), V::Int(2)], &[])?; if !rt::truthy(&o22) { o22 } else { V::Bool(!rt::truthy(&rt::b(B::re_match, &[rt::k(K + 15 /* (?:i|we|he|she|they)\\b */).clone(), v_said.clone(), V::Int(2)], &[])?)) } };
        if rt::truthy(&v_bare) {
            v_said = rt::add(rt::k(K + 16 /* i  */), &v_said)?;
        }
        let w23 = self::_read_clause(&[v_said.clone()])?;
        let u23 = rt::unpack(&w23, 2)?;
        v_taste = u23[0].clone();
        v_end = u23[1].clone();
        if !rt::truthy(&v_taste) {
            return Ok(V::Bool(false));
        }
        v_left = if !rt::truthy(&v_bare) { rt::slice(&v_said, &v_end, &V::None, &V::None)? } else { rt::slice(&v_said, &v_end, &V::None, &V::None)? };
        if rt::truthy(&rt::sub(&rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 17 /* [a-z']+ */).clone(), rt::lower(&v_left)?], &[])?], &[])?, &rt::g(n::G_TAIL))?) {
            return Ok(V::Bool(false));
        }
        v_seen = V::Bool(true);
    }
    return Ok(v_seen.clone());
}
static SIG_only_a_taste: rt::Sig = rt::Sig { name: "only_a_taste", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether the animal at `position` is what a taste in the line is about, not their own pet.
pub fn said_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_position = a[1].clone();
    let mut v_before = V::Undef;
    v_before = rt::slice(&v_text, &rt::b(B::max, &[V::Int(0), rt::sub(&v_position, &V::Int(30))?], &[])?, &v_position, &V::None)?;
    if !rt::truthy(&rt::method(&rt::g(n::G_LIKING_BEFORE), "search", &[v_before.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_OWNED_BEFORE), "search", &[rt::slice(&v_text, &rt::b(B::max, &[V::Int(0), rt::sub(&v_position, &V::Int(12))?], &[])?, &v_position, &V::None)?], &[])?)));
}
static SIG_said_about: rt::Sig = rt::Sig { name: "said_about", params: &["text", "position"], positional: 2, vararg: false, kwarg: false };

/// True when the line is a question about a taste of theirs ("do i like fish?").
pub fn asks_about_a_taste(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_ASKS_ABOUT_A_TASTE), "search", &[rt::str(&{ let o24 = v_line.clone(); if rt::truthy(&o24) { o24 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)));
}
static SIG_asks_about_a_taste: rt::Sig = rt::Sig { name: "asks_about_a_taste", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// Tastes somebody else has, as `[{"who"/"pronoun", "thing", "how"}]`.
///
/// "my sister loves cooking", "she doesnt like olives", "he is mad about football": the person
/// is the relation in front of the taste, or the pronoun when the line names nobody (the store
/// fills that in from the person the chat is on). The taste itself is read by the reader above,
/// on the clause rewritten as the person's own ("i love cooking"), so a quantity, a tail or a
/// pronoun for a thing is refused here in exactly the same way, and a line that carries more
/// than the taste ("she loves cooking so what do i cook") is not one.
pub fn read_other(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_found = V::Undef;
    let mut v_person = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_match = V::Undef;
    let mut v_said = V::Undef;
    let mut v_tasted = V::Undef;
    v_text = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::str(&{ let o25 = v_line.clone(); if rt::truthy(&o25) { o25 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    if (!rt::truthy(&v_text) || rt::truthy(&rt::method(&v_text, "endswith", &[rt::k(K + 6 /* ? */).clone()], &[])?)) {
        return Ok(V::list(vec![]));
    }
    v_found = V::list(vec![]);
    v_person = V::None;
    'l27: for x26 in rt::iter(&rt::method(&rt::g(n::G__OTHER_CLAUSE), "split", &[v_text.clone()], &[])?)? {
        v_clause = x26;
        v_clause = rt::strip(&v_clause)?;
        if !rt::truthy(&v_clause) {
            continue 'l27;
        }
        v_match = rt::method(&rt::g(n::G__OTHER_OWNER), "match", &[v_clause.clone()], &[])?;
        if rt::truthy(&v_match) {
            v_person = if rt::truthy(&rt::method(&v_match, "group", &[rt::k(K + 18 /* who */).clone()], &[])?) { { let mut d28 = rt::Dict::default();
rt::dict_put(&mut d28, rt::k(K + 18 /* who */).clone(), rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 18 /* who */).clone()], &[])?)?)?;
V::dict(d28) } } else { { let mut d29 = rt::Dict::default();
rt::dict_put(&mut d29, rt::k(K + 19 /* pronoun */).clone(), rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 19 /* pronoun */).clone()], &[])?)?)?;
V::dict(d29) } };
            v_clause = rt::method(&v_match, "group", &[rt::k(K + 20 /* rest */).clone()], &[])?;
        }
        if rt::is_none(&v_person) {
            continue 'l27;
        }
        v_said = rt::method(&rt::g(n::G__OTHER_TASTE), "match", &[v_clause.clone()], &[])?;
        if !rt::truthy(&v_said) {
            continue 'l27;
        }
        v_tasted = self::_their_taste_in(&[v_clause.clone(), v_said.clone()])?;
        if rt::truthy(&v_tasted) {
            let _ = rt::method(&v_found, "append", &[{ let mut d30 = rt::Dict::default();
rt::dict_update(&mut d30, &v_tasted)?;
rt::dict_update(&mut d30, &v_person)?;
V::dict(d30) }], &[])?;
        }
    }
    return Ok(v_found.clone());
}
static SIG_read_other: rt::Sig = rt::Sig { name: "read_other", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The taste one clause gives, read as the person's own ("i love cooking"), or None.
pub fn _their_taste_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_rest = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_verb = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_as_own = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_rewritten = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_taste = V::Undef;
    let mut v_end = V::Undef;
    let mut v_left = V::Undef;
    let mut v_words = V::Undef;
    let mut v_tasted = V::Undef;
    v_verb = rt::strip(&rt::method(&v_said, "group", &[V::Int(0)], &[])?)?;
    v_thing = rt::strip(&rt::slice(&v_rest, &rt::method(&v_said, "end", &[], &[])?, &V::None, &V::None)?)?;
    v_as_own = rt::k(K + 21 /* love */).clone();
    'l32: for x31 in rt::iter(&rt::g(n::G__OTHER_SAYS))? {
        let w33 = x31;
        let u33 = rt::unpack(&w33, 2)?;
        v_pattern = u33[0].clone();
        v_rewritten = u33[1].clone();
        if rt::truthy(&rt::b(B::re_fullmatch, &[v_pattern.clone(), v_verb.clone(), V::Int(2)], &[])?) {
            v_as_own = v_rewritten.clone();
            break 'l32;
        }
    }
    if !rt::truthy(&v_thing) {
        return Ok(V::None);
    }
    v_clause = rt::add(&rt::add(&rt::add(rt::k(K + 16 /* i  */), &v_as_own)?, rt::k(K + 5 /*   */))?, &v_thing)?;
    let w34 = self::_read_clause(&[v_clause.clone()])?;
    let u34 = rt::unpack(&w34, 2)?;
    v_taste = u34[0].clone();
    v_end = u34[1].clone();
    if !rt::truthy(&v_taste) {
        return Ok(V::None);
    }
    v_left = rt::slice(&v_clause, &v_end, &V::None, &V::None)?;
    v_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 17 /* [a-z']+ */).clone(), rt::lower(&v_left)?], &[])?], &[])?;
    if rt::truthy(&rt::sub(&v_words, &rt::g(n::G_TAIL))?) {
        if (!rt::truthy(&rt::method(&rt::g(n::G__A_CLAUSE_AFTER), "match", &[v_left.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__ASKS_SOMETHING), "search", &[v_left.clone()], &[])?)) {
            return Ok(V::None);
        }
    }
    v_tasted = { let mut d35 = rt::Dict::default();
rt::dict_put(&mut d35, rt::k(K + 12 /* thing */).clone(), rt::index(&v_taste, rt::k(K + 12 /* thing */))?)?;
rt::dict_put(&mut d35, rt::k(K + 13 /* how */).clone(), rt::index(&v_taste, rt::k(K + 13 /* how */))?)?;
V::dict(d35) };
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 22 /* \\b(?:eat|eats|ate|drink|drinks|drank)\\b */).clone(), v_verb.clone(), V::Int(2)], &[])?) {
        let w36 = V::Bool(true);
        rt::set_index(&v_tasted, rt::k(K + 23 /* eaten */), w36)?;
    }
    return Ok(v_tasted.clone());
}
static SIG__their_taste_in: rt::Sig = rt::Sig { name: "_their_taste_in", params: &["rest", "said"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_TAIL, rt::b(B::frozenset, &[rt::split(rt::k(K + 24))?], &[])?);
    rt::gset(n::G_THING_STOP, rt::b(B::frozenset, &[rt::split(rt::k(K + 25))?], &[])?);
    rt::gset(n::G_THING, rt::k(K + 26).clone());
    rt::gset(n::G_UNSURE, rt::pattern(&rt::add(rt::k(K + 27), &rt::g_checked(n::G_THING, "THING")?)?, &V::Int(2))?);
    rt::gset(n::G_NO, rt::pattern(&rt::add(rt::k(K + 28), &rt::g_checked(n::G_THING, "THING")?)?, &V::Int(2))?);
    rt::gset(n::G_NOT_KEEN, rt::pattern(&rt::add(rt::k(K + 29), &rt::g_checked(n::G_THING, "THING")?)?, &V::Int(2))?);
    rt::gset(n::G_HATE, rt::pattern(&rt::add(rt::k(K + 30), &rt::g_checked(n::G_THING, "THING")?)?, &V::Int(2))?);
    rt::gset(n::G_MY_THING, rt::pattern(&rt::add(&rt::add(rt::k(K + 31 /* \\b */), &rt::g_checked(n::G_THING, "THING")?)?, rt::k(K + 32))?, &V::Int(2))?);
    rt::gset(n::G_YES, rt::pattern(&rt::add(rt::k(K + 33), &rt::g_checked(n::G_THING, "THING")?)?, &V::Int(2))?);
    rt::gset(n::G_NOT_A_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 34))?], &[])?);
    rt::gset(n::G_DISLIKE_IN, rt::pattern(rt::k(K + 35), &V::Int(2))?);
    rt::gset(n::G_LIKING_BEFORE, rt::pattern(rt::k(K + 36), &V::Int(2))?);
    rt::gset(n::G_OWNED_BEFORE, rt::pattern(rt::k(K + 37 /* \\b(?:my|our|his|her|their|the|this|that)\\s+$ */), &V::Int(2))?);
    rt::gset(n::G__kept, rt::def(&SIG__kept, vec![], self::_kept));
    rt::gset(n::G__clean, rt::def(&SIG__clean, vec![], self::_clean));
    rt::gset(n::G__thing_end, rt::def(&SIG__thing_end, vec![], self::_thing_end));
    rt::gset(n::G__QUANTITY, rt::pattern(rt::k(K + 38), &V::Int(2))?);
    rt::gset(n::G__SHORTFALL_TAIL, rt::pattern(rt::k(K + 39 /* \\b(?:at\\s+all|any\\s?more)\\s*$ */), &V::Int(2))?);
    rt::gset(n::G__SHORTFALL_VERB, rt::pattern(rt::k(K + 40 /* \\b(?:eat|drink)\\s+$ */), &V::Int(2))?);
    rt::gset(n::G__read_clause, rt::def(&SIG__read_clause, vec![], self::_read_clause));
    rt::gset(n::G_read, rt::def(&SIG_read, vec![], self::read));
    rt::gset(n::G__TASTE_VERB, rt::k(K + 41).clone());
    rt::gset(n::G__CLAUSE_SPLIT, rt::pattern(&rt::add(&rt::add(rt::k(K + 42 /* \\s*;\\s*|\\s+(?:but|and|though|whereas)\\s+(?= */), &rt::g_checked(n::G__TASTE_VERB, "_TASTE_VERB")?)?, rt::k(K + 43 /* ) */))?, &V::Int(2))?);
    rt::gset(n::G__ASK_FORM, rt::pattern(rt::k(K + 44), &V::Int(2))?);
    rt::gset(n::G__ASKS_FOR_A_THING, rt::pattern(rt::k(K + 45), &V::Int(2))?);
    rt::gset(n::G__HATED_CHORE, rt::pattern(rt::k(K + 46), &V::Int(2))?);
    rt::gset(n::G_read_all, rt::def(&SIG_read_all, vec![], self::read_all));
    rt::gset(n::G_only_a_taste, rt::def(&SIG_only_a_taste, vec![], self::only_a_taste));
    rt::gset(n::G_said_about, rt::def(&SIG_said_about, vec![], self::said_about));
    rt::gset(n::G__ASK_START, rt::k(K + 47 /* ^\\W*(?:(?:so|and|but|ok|okay|hmm|oh|well|wait)\\b[,.]?\\s+)* */).clone());
    rt::gset(n::G__ASK_ADVERB, rt::k(K + 48 /* (?:(?:still|really|actually|even|now|just|ever)\\s+)* */).clone());
    rt::gset(n::G_ASKS_ABOUT_A_TASTE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G__ASK_START, "_ASK_START")?, rt::k(K + 49 /* (?:(?:do|did|does)\\s+(?:i|we)\\s+ */))?, &rt::g_checked(n::G__ASK_ADVERB, "_ASK_ADVERB")?)?, rt::k(K + 50 /* (?:like|love|enjoy|eat|drink|want)\\b|am\\s+i\\s+ */))?, &rt::g_checked(n::G__ASK_ADVERB, "_ASK_ADVERB")?)?, rt::k(K + 51))?, &V::Int(2))?);
    rt::gset(n::G_TASTE_ASKED_ABOUT, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G__ASK_START, "_ASK_START")?, rt::k(K + 49 /* (?:(?:do|did|does)\\s+(?:i|we)\\s+ */))?, &rt::g_checked(n::G__ASK_ADVERB, "_ASK_ADVERB")?)?, rt::k(K + 52 /* (?:like|love|enjoy|eat|drink|want)\\s+|am\\s+i\\s+ */))?, &rt::g_checked(n::G__ASK_ADVERB, "_ASK_ADVERB")?)?, rt::k(K + 53))?, &V::Int(2))?);
    rt::gset(n::G_asks_about_a_taste, rt::def(&SIG_asks_about_a_taste, vec![], self::asks_about_a_taste));
    rt::gset(n::G_ASKS_FOR_TASTES, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G__ASK_START, "_ASK_START")?, rt::k(K + 54 /* (?:(?:what|which)\\b[^?.!]*?\\bdo\\s+(?:i|we)\\s+ */))?, &rt::g_checked(n::G__ASK_ADVERB, "_ASK_ADVERB")?)?, rt::k(K + 55))?, &V::Int(2))?);
    rt::gset(n::G__OTHER_OWNER, rt::pattern(rt::k(K + 56), &V::Int(2))?);
    rt::gset(n::G__OTHER_SAYS, rt::k(K + 57).clone());
    rt::gset(n::G__OTHER_VERB, rt::join(rt::k(K + 58 /* | */), { let mut l37: Vec<V> = Vec::new();
    for x38 in rt::iter(&rt::g_checked(n::G__OTHER_SAYS, "_OTHER_SAYS")?)? {
    let u39 = rt::unpack(&x38, 2)?;
    let v_pattern = u39[0].clone();
    let v__ = u39[1].clone();
    l37.push(rt::rem(rt::k(K + 59 /* (?:%s) */), &v_pattern)?);
    }
l37 })?);
    rt::gset(n::G__OTHER_CLAUSE, rt::pattern(&rt::add(&rt::add(rt::k(K + 60), &rt::g_checked(n::G__OTHER_VERB, "_OTHER_VERB")?)?, rt::k(K + 61 /* )\\b) */))?, &V::Int(2))?);
    rt::gset(n::G__A_CLAUSE_AFTER, rt::pattern(rt::k(K + 62), &V::Int(2))?);
    rt::gset(n::G__ASKS_SOMETHING, rt::pattern(rt::k(K + 63), &V::Int(2))?);
    rt::gset(n::G__OTHER_TASTE, rt::pattern(&rt::add(&rt::add(rt::k(K + 64), &rt::g_checked(n::G__OTHER_VERB, "_OTHER_VERB")?)?, rt::k(K + 65 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G_read_other, rt::def(&SIG_read_other, vec![], self::read_other));
    rt::gset(n::G__their_taste_in, rt::def(&SIG__their_taste_in, vec![], self::_their_taste_in));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
