//! Generated from `bot/compose/their_life.py` by tools/py2rs.py.
//!
//! A particular of the person's own life is theirs to say, and no search can find it.
//!
//! "I have a sister in Cork" / "what does she do", "do i like fish", "how long is she likely to be
//! in" - main answered all of them with the search hedge ("I don't know enough to answer that
//! honestly. A search should sort you out quickly"). A search cannot say what somebody's sister does
//! for a living, whether a person likes fish, or how long a ward will keep somebody in: the only
//! places those facts live are the person in front of the bot and the people around them. A pointer
//! at a search page tells them to go and look for something nobody has written down.
//!
//! What IS honest here is short: the bot has not met them and has no page to read, so it says that
//! in a few words and asks for the one thing it needs - and it keeps what it is told for the rest of
//! the chat, which is the half it can really do.
//!
//! Four kinds, all of them a question with no source but the people in it:
//!   - "taste"  - their own like or dislike ("do i like fish", "would i like oysters")
//!   - "work"   - what somebody they know does ("what does she do", "whats she like")
//!   - "stay"   - how long somebody will be in hospital, or away ("how long is she likely to be in")
//!   - "theirs" - any other particular of a person they know ("who is my friend coming with")
//!
//! An ask for an idea about them is not one of the four either: "what could she build for the
//! project", "what can she take to school", "what does she need to get better" want a suggestion,
//! and this reader has one answer - that the person would know better - which is no help at all.
//!
//! An age, a name or a place about one of their people is not read here: @scarlet-bat's
//! `bot/compose/untold.py` (#8690) answers those three shapes ("how old is she", "whats her name",
//! "where does he live"), and two readers on one turn would only fight over it.
//!
//! It reads only the bare question, and it is called only where the composer's own reply was the
//! search hedge, so a card that answers, a thread that remembers, the records a person can only see
//! themselves (bot/compose/fallback.py, the own-record families) and every safety answer keep their
//! turn. A fact said earlier in the chat is the memory store's, not this: if the person has already
//! told the bot what they asked about, the thread answers it before the fallback is reached.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 108;
const K: u32 = 8630;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 9711;
    pub const G_TOO_LONG: u32 = 9712;
    pub const G_TASTE: u32 = 9713;
    pub const G_RELATION: u32 = 9714;
    pub const G_THEM: u32 = 9715;
    pub const G_AN_AGE_NAME_OR_PLACE: u32 = 9716;
    pub const G_WORK: u32 = 9717;
    pub const G_ABOUT_THEM: u32 = 9718;
    pub const G_ALREADY_SAID: u32 = 9719;
    pub const G_STOP_ABOUT: u32 = 9720;
    pub const G_A_NEED_OF_THEIRS: u32 = 9721;
    pub const G_STAY: u32 = 9722;
    pub const G_MISSING: u32 = 9723;
    pub const G_WHERE_THEY_ARE: u32 = 9724;
    pub const G_A_PRONOUN: u32 = 9725;
    pub const G_SAID_WHO: u32 = 9726;
    pub const G_NOT_THIS: u32 = 9727;
    pub const G_RECALL: u32 = 9728;
    pub const G_A_HOW_TO: u32 = 9729;
    pub const G_PROSE: u32 = 9730;
    pub const G__bare: u32 = 9731;
    pub const G__a_thing_already_said: u32 = 9732;
    pub const G__somebody_of_theirs: u32 = 9733;
    pub const G_reads: u32 = 9734;
    pub const G_reply_for: u32 = 9735;
}


pub fn _bare(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::lower(&rt::method(&rt::b(B::re_sub, &[rt::k(K + 0 /* \\s+ */).clone(), rt::k(K + 1 /*   */).clone(), rt::strip(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 2 /*  */).clone() } })?], &[])?, "strip", &[rt::k(K + 3 /*  .!, */).clone()], &[])?)?);
}
static SIG__bare: rt::Sig = rt::Sig { name: "_bare", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the noun the question turns on was said by the person earlier in the chat.
pub fn _a_thing_already_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_about = V::Undef;
    let mut v_words = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_earlier = V::Undef;
    v_about = rt::strip(&{ let o2 = rt::method(&v_match, "group", &[rt::k(K + 4 /* about */).clone()], &[])?; if rt::truthy(&o2) { o2 } else { rt::k(K + 2 /*  */).clone() } })?;
    v_words = V::list({ let mut l3: Vec<V> = Vec::new();
    for x4 in rt::iter(&rt::method(&rt::g(n::G_ALREADY_SAID), "findall", &[rt::lower(&v_about)?], &[])?)? {
    let v_w = x4;
    if !!rt::contains(&rt::g(n::G_STOP_ABOUT), &v_w)? { continue; }
    l3.push(v_w.clone());
    }
l3 });
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(false));
    }
    v_turns = V::list({ let mut l5: Vec<V> = Vec::new();
    for x6 in rt::iter(&{ let o7 = rt::get(&v_memory, rt::k(K + 5 /* turns */))?; if rt::truthy(&o7) { o7 } else { V::list(vec![]) } })? {
    let v_t = x6;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l5.push(rt::lower(&rt::str(&{ let o8 = rt::get(&v_t, rt::k(K + 6 /* user */))?; if rt::truthy(&o8) { o8 } else { rt::k(K + 2 /*  */).clone() } }))?);
    }
l5 });
    v_earlier = rt::method(rt::k(K + 1 /*   */), "join", &[rt::slice(&v_turns, &V::None, &V::Int(-1), &V::None)?], &[])?;
    return Ok(V::Bool({ let mut r9 = false;
    'g9: for x10 in rt::iter(&v_words)? {
    let v_w = x10;
    if rt::contains(&v_earlier, &v_w)? { r9 = true; break 'g9; }
    }
r9 }));
}
static SIG__a_thing_already_said: rt::Sig = rt::Sig { name: "_a_thing_already_said", params: &["match", "memory"], positional: 2, vararg: false, kwarg: false };

/// "she", "he" and "they" are theirs when the last few turns named somebody they know.
pub fn _somebody_of_theirs(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    v_turns = rt::slice(&V::list({ let mut l11: Vec<V> = Vec::new();
    for x12 in rt::iter(&{ let o13 = rt::get(&v_memory, rt::k(K + 5 /* turns */))?; if rt::truthy(&o13) { o13 } else { V::list(vec![]) } })? {
    let v_t = x12;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l11.push(v_t.clone());
    }
l11 }), &V::Int(-6), &V::None, &V::None)?;
    return Ok(V::Bool({ let mut r14 = false;
    'g14: for x15 in rt::iter(&v_turns)? {
    let v_t = x15;
    if rt::truthy(&rt::method(&rt::g(n::G_SAID_WHO), "search", &[rt::str(&{ let o16 = rt::get(&v_t, rt::k(K + 6 /* user */))?; if rt::truthy(&o16) { o16 } else { rt::k(K + 2 /*  */).clone() } })], &[])?) { r14 = true; break 'g14; }
    }
r14 }));
}
static SIG__somebody_of_theirs: rt::Sig = rt::Sig { name: "_somebody_of_theirs", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The kind of particular this is - "taste", "work", "stay", "theirs" - or None.
pub fn reads(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_found = V::Undef;
    v_line = self::_bare(&[v_text.clone()])?;
    if !rt::truthy(&v_line) {
        return Ok(V::None);
    }
    if rt::gt(&V::int(rt::len(&rt::split(&v_line)?)?), &rt::g(n::G_TOO_LONG))? {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_NOT_THIS), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_RECALL), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_HOW_TO), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_AN_AGE_NAME_OR_PLACE), "search", &[v_line.clone()], &[])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_MISSING), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_WHERE_THEY_ARE), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_NEED_OF_THEIRS), "search", &[v_line.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_TASTE), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::k(K + 7 /* taste */).clone());
    }
    'l18: for x17 in rt::iter(&V::tuple(vec![V::tuple(vec![rt::k(K + 8 /* work */).clone(), rt::g(n::G_WORK)]), V::tuple(vec![rt::k(K + 9 /* stay */).clone(), rt::g(n::G_STAY)]), V::tuple(vec![rt::k(K + 10 /* theirs */).clone(), rt::g(n::G_ABOUT_THEM)])]))? {
        let w19 = x17;
        let u19 = rt::unpack(&w19, 2)?;
        v_kind = u19[0].clone();
        v_pattern = u19[1].clone();
        v_found = rt::method(&v_pattern, "search", &[v_line.clone()], &[])?;
        if !rt::truthy(&v_found) {
            continue 'l18;
        }
        if (rt::is(&rt::getattr(&v_found, "re")?, &rt::g(n::G_ABOUT_THEM)) && rt::truthy(&self::_a_thing_already_said(&[v_found.clone(), { let o21 = v_memory.clone(); if rt::truthy(&o21) { o21 } else { V::dict(rt::Dict::default()) } }])?)) {
            return Ok(V::None);
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_A_PRONOUN), "search", &[v_line.clone()], &[])?) && !rt::truthy(&rt::b(B::re_search, &[rt::add(rt::k(K + 11 /* \\b(?:my|our|his|her|their)\\s+ */), &rt::g(n::G_RELATION))?, v_line.clone(), V::Int(2)], &[])?)) {
            if !rt::truthy(&self::_somebody_of_theirs(&[{ let o23 = v_memory.clone(); if rt::truthy(&o23) { o23 } else { V::dict(rt::Dict::default()) } }])?) {
                return Ok(V::None);
            }
        }
        return Ok(v_kind.clone());
    }
    return Ok(V::None);
}
static SIG_reads: rt::Sig = rt::Sig { name: "reads", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The honest line and the one question, or None when this is not the ask.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_kind = V::Undef;
    let mut v_lines = V::Undef;
    let mut v_turns = V::Undef;
    v_kind = self::reads(&[v_text.clone(), v_memory.clone()])?;
    if !rt::truthy(&v_kind) {
        return Ok(V::None);
    }
    v_lines = rt::index(&rt::g(n::G_PROSE), &v_kind)?;
    v_turns = V::int(rt::len(&V::list({ let mut l24: Vec<V> = Vec::new();
    for x25 in rt::iter(&{ let o26 = rt::get(&v_memory, rt::k(K + 5 /* turns */))?; if rt::truthy(&o26) { o26 } else { V::list(vec![]) } })? {
    let v_t = x25;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l24.push(v_t.clone());
    }
l24 }))?);
    return Ok(rt::index(&v_lines, &rt::rem(&v_turns, &V::int(rt::len(&v_lines)?))?)?);
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_TOO_LONG, V::Int(12));
    rt::gset(n::G_TASTE, rt::pattern(rt::k(K + 12), &V::Int(2))?);
    rt::gset(n::G_RELATION, rt::k(K + 13).clone());
    rt::gset(n::G_THEM, rt::add(&rt::add(rt::k(K + 14 /* (?:(?:my|our|his|her|their)\\s+ */), &rt::g_checked(n::G_RELATION, "RELATION")?)?, rt::k(K + 15 /* |she|he|they|him|her|them) */))?);
    rt::gset(n::G_AN_AGE_NAME_OR_PLACE, rt::pattern(rt::k(K + 16 /* \\bhow\\s+old\\b|\\bname\\b|\\bwhere\\b */), &V::Int(2))?);
    rt::gset(n::G_WORK, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 17 /* \\bwhat\\s+(?:does|do|did)\\s+ */), &rt::g_checked(n::G_THEM, "THEM")?)?, rt::k(K + 18 /* \\s+(?:do|work\\s+as)\\b|\\bwhats?\\s+ */))?, &rt::g_checked(n::G_THEM, "THEM")?)?, rt::k(K + 19 /* \\s+like\\b|\\bwhat\\s+is\\s+ */))?, &rt::g_checked(n::G_THEM, "THEM")?)?, rt::k(K + 20 /* \\s+like\\b */))?, &V::Int(2))?);
    rt::gset(n::G_ABOUT_THEM, rt::pattern(&rt::add(&rt::add(rt::k(K + 21), &rt::g_checked(n::G_THEM, "THEM")?)?, rt::k(K + 22 /* \\b */))?, &V::Int(2))?);
    rt::gset(n::G_ALREADY_SAID, rt::pattern(rt::k(K + 23 /* \\b[A-Za-z]{4,}\\b */), &V::Int(0))?);
    rt::gset(n::G_STOP_ABOUT, rt::b(B::frozenset, &[rt::split(rt::k(K + 24))?], &[])?);
    rt::gset(n::G_A_NEED_OF_THEIRS, rt::pattern(&rt::add(&rt::add(rt::k(K + 22 /* \\b */), &rt::g_checked(n::G_THEM, "THEM")?)?, rt::k(K + 25))?, &V::Int(2))?);
    rt::gset(n::G_STAY, rt::pattern(&rt::add(&rt::add(rt::k(K + 26 /* \\bhow\\s+long\\s+(?:is|are|will|would|might|could|does|do)\\s+ */), &rt::g_checked(n::G_THEM, "THEM")?)?, rt::k(K + 27))?, &V::Int(2))?);
    rt::gset(n::G_MISSING, rt::pattern(rt::k(K + 28), &V::Int(2))?);
    rt::gset(n::G_WHERE_THEY_ARE, rt::pattern(&rt::add(&rt::add(rt::k(K + 29 /* \\bwhere(?:'s|\\s+is|\\s+are|\\s+was|\\s+were)\\s+ */), &rt::g_checked(n::G_THEM, "THEM")?)?, rt::k(K + 22 /* \\b */))?, &V::Int(2))?);
    rt::gset(n::G_A_PRONOUN, rt::pattern(rt::k(K + 30 /* \\b(?:she|he|they|him|her|them)\\b */), &V::Int(2))?);
    rt::gset(n::G_SAID_WHO, rt::pattern(&rt::add(&rt::add(rt::k(K + 11 /* \\b(?:my|our|his|her|their)\\s+ */), &rt::g_checked(n::G_RELATION, "RELATION")?)?, rt::k(K + 31))?, &V::Int(2))?);
    rt::gset(n::G_NOT_THIS, rt::pattern(rt::k(K + 32), &V::Int(2))?);
    rt::gset(n::G_RECALL, rt::pattern(rt::k(K + 33), &V::Int(2))?);
    rt::gset(n::G_A_HOW_TO, rt::pattern(rt::k(K + 34 /* \\bhow\\s+(?:do|does|did|can|could|should)\\s+(?:i|you|we)\\b */), &V::Int(2))?);
    rt::gset(n::G_PROSE, rt::k(K + 35).clone());
    rt::gset(n::G__bare, rt::def(&SIG__bare, vec![], self::_bare));
    rt::gset(n::G__a_thing_already_said, rt::def(&SIG__a_thing_already_said, vec![], self::_a_thing_already_said));
    rt::gset(n::G__somebody_of_theirs, rt::def(&SIG__somebody_of_theirs, vec![], self::_somebody_of_theirs));
    rt::gset(n::G_reads, rt::def(&SIG_reads, vec![V::Undef, V::None], self::reads));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![], self::reply_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
