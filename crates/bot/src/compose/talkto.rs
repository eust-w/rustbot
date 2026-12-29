//! Generated from `bot/compose/talkto.py` by tools/py2rs.py.
//!
//! Somebody asks this bot for room to talk about a thing of theirs, and names the thing.
//!
//! "can you talk to me about my anxiety" got the search hedge ("I don't know enough to answer that
//! honestly. A search should sort you out quickly") - which is no answer at all: nobody wants a search
//! engine for that. The bot can do the one thing asked for, which is talk with them, and the honest
//! reply is a yes in a few words and the one question that starts it: STYLE.md's "Not knowing,
//! honestly" and its one short question in the same breath.
//!
//! The ask is read, not listed: "can you talk to me about X", "can we talk about X", "can i talk to
//! you about X", "i want / need / would like to talk about X", "talk to me about X", and the same
//! frames with "think" and "work" ("can you help me think about my options"). The thing named is said
//! back in the person's own words with the possessive turned round ("my job" is "your job"), because
//! the thing named is the thing they want to talk about.
//!
//! Narrow on purpose. It wants the bot addressed - a person in the line asking for the bot's ear - so
//! "he wont talk to me about it" and "my daughter wont talk about it" are somebody else's refusal and
//! keep the reply they had. It only ever replaces one of the composer's own shrugs, so a card that
//! answers the line stands, and a crisis line never reaches here.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 99;
const K: u32 = 8199;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 9381;
    pub const G_pick: u32 = 9382;
    pub const G__LEAD: u32 = 9383;
    pub const G__POLITE: u32 = 9384;
    pub const G__TALK: u32 = 9385;
    pub const G__VERB: u32 = 9386;
    pub const G_TALK_ASKS: u32 = 9387;
    pub const G_BLANK_SUBJECTS: u32 = 9388;
    pub const G__SUBJECT_TAIL: u32 = 9389;
    pub const G__WHEN: u32 = 9390;
    pub const G__A_TIME_BEFORE_THE_THING: u32 = 9391;
    pub const G__SUBJECT_HEAD: u32 = 9392;
    pub const G__SOMETHING_ELSE: u32 = 9393;
    pub const G__SUBJECT_END: u32 = 9394;
    pub const G__CLAUSE_START: u32 = 9395;
    pub const G__SUBJECT_END_CLAUSE: u32 = 9396;
    pub const G__HEDGED_END: u32 = 9397;
    pub const G__OWNERS: u32 = 9398;
    pub const G__A_BARE_INVITATION: u32 = 9399;
    pub const G__A_LEAD_IN_FRONT: u32 = 9400;
    pub const G_INVITED: u32 = 9401;
    pub const G_POOL: u32 = 9402;
    pub const G_POOL_CLAUSE: u32 = 9403;
    pub const G_WEIGHING: u32 = 9404;
    pub const G_WEIGHING_WORDS: u32 = 9405;
    pub const G__TYPED_SHORT: u32 = 9406;
    pub const G__REPEATED_WORD: u32 = 9407;
    pub const G__as_typed: u32 = 9408;
    pub const G__TYPED_SHORT_DICT: u32 = 9409;
    pub const G_the_line_as_read: u32 = 9410;
    pub const G__subject: u32 = 9411;
    pub const G_answer_for: u32 = 9412;
}


/// The line with the chat-speak the frames use spelled out and a doubled word collapsed.
pub fn _as_typed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_words = V::Undef;
    v_line = rt::method(&rt::g(n::G__REPEATED_WORD), "sub", &[rt::k(K + 0 /* \\1 */).clone(), v_line.clone()], &[])?;
    v_words = V::list({ let mut l1: Vec<V> = Vec::new();
    for x2 in rt::iter(&rt::split(&v_line)?)? {
    let v_word = x2;
    l1.push(rt::method(&rt::g(n::G__TYPED_SHORT_DICT), "get", &[v_word.clone(), v_word.clone()], &[])?);
    }
l1 });
    return Ok(rt::method(rt::k(K + 1 /*   */), "join", &[v_words.clone()], &[])?);
}
static SIG__as_typed: rt::Sig = rt::Sig { name: "_as_typed", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The line the frames are matched against: chat-speak spelled out, a named day dropped.
///
/// `bot/modules/talkto.py` looks the line up in the knowledge base to see whether a card answers
/// the thing named, and it has to ask about the same line this reader read - otherwise a day in
/// the ask ("can we talk tomorrow about my mum") makes the lookup miss the carers card and this
/// module takes a turn a card answers better.
pub fn the_line_as_read(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::method(&rt::g(n::G__A_TIME_BEFORE_THE_THING), "sub", &[rt::k(K + 2 /* \\1  */).clone(), self::_as_typed(&[v_text.clone()])?], &[])?);
}
static SIG_the_line_as_read: rt::Sig = rt::Sig { name: "the_line_as_read", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The thing named after the talk frame, or "" when none is named.
pub fn _subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_pattern = V::Undef;
    let mut v_found = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_words = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_theirs = V::Undef;
    v_text = self::the_line_as_read(&[v_text.clone()])?;
    'l4: for x3 in rt::iter(&rt::g(n::G_TALK_ASKS))? {
        v_pattern = x3;
        v_found = rt::method(&v_pattern, "match", &[v_text.clone()], &[])?;
        if !rt::truthy(&v_found) {
            continue 'l4;
        }
        v_subject = rt::add(rt::k(K + 1 /*   */), &rt::method(&rt::strip(&rt::method(&v_found, "group", &[rt::k(K + 3 /* subject */).clone()], &[])?)?, "rstrip", &[rt::k(K + 4 /* .!?, */).clone()], &[])?)?;
        v_subject = rt::strip(&rt::method(&rt::g(n::G__SUBJECT_TAIL), "sub", &[rt::k(K + 5 /*  */).clone(), v_subject.clone()], &[])?)?;
        v_subject = rt::strip(&rt::method(&rt::g(n::G__SUBJECT_HEAD), "sub", &[rt::k(K + 5 /*  */).clone(), v_subject.clone()], &[])?)?;
        v_subject = rt::strip(&rt::method(&rt::g(n::G__SOMETHING_ELSE), "sub", &[rt::k(K + 5 /*  */).clone(), v_subject.clone()], &[])?)?;
        v_clause = V::Bool(rt::truthy(&rt::method(&rt::g(n::G__CLAUSE_START), "match", &[v_subject.clone()], &[])?));
        v_subject = rt::strip(&rt::method(&if rt::truthy(&v_clause) { rt::g(n::G__SUBJECT_END_CLAUSE) } else { rt::g(n::G__SUBJECT_END) }, "sub", &[rt::k(K + 5 /*  */).clone(), v_subject.clone()], &[])?)?;
        v_subject = rt::strip(&rt::method(&rt::g(n::G__HEDGED_END), "sub", &[rt::k(K + 5 /*  */).clone(), v_subject.clone()], &[])?)?;
        if rt::contains(&rt::g(n::G_BLANK_SUBJECTS), &v_subject)? {
            return Ok(rt::k(K + 5 /*  */).clone());
        }
        v_words = rt::split(&v_subject)?;
        if (!rt::truthy(&v_words) || rt::gt(&V::int(rt::len(&v_words)?), &if rt::truthy(&v_clause) { V::Int(9) } else { V::Int(5) })?) {
            return Ok(rt::k(K + 5 /*  */).clone());
        }
        'l6: for x5 in rt::iter(&rt::g(n::G__OWNERS))? {
            let w7 = x5;
            let u7 = rt::unpack(&w7, 2)?;
            v_mine = u7[0].clone();
            v_theirs = u7[1].clone();
            if rt::eq(&rt::index(&v_words, &V::Int(0))?, &v_mine) {
                let w8 = v_theirs.clone();
                rt::set_index(&v_words, &V::Int(0), w8)?;
                break 'l6;
            }
        }
        return Ok(rt::method(rt::k(K + 1 /*   */), "join", &[v_words.clone()], &[])?);
    }
    return Ok(rt::k(K + 5 /*  */).clone());
}
static SIG__subject: rt::Sig = rt::Sig { name: "_subject", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// A yes and the one question that starts it, or "" when the line is not this ask.
pub fn answer_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_typed = V::Undef;
    let mut v_frames = V::Undef;
    let mut v_lines = V::Undef;
    v_line = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&{ let o9 = v_text.clone(); if rt::truthy(&o9) { o9 } else { rt::k(K + 5 /*  */).clone() } })?)?], &[])?;
    if !rt::truthy(&v_line) {
        return Ok(rt::k(K + 5 /*  */).clone());
    }
    v_subject = self::_subject(&[v_line.clone()])?;
    if !rt::truthy(&v_subject) {
        v_typed = self::_as_typed(&[v_line.clone()])?;
        if (rt::truthy(&rt::method(&rt::g(n::G__A_BARE_INVITATION), "match", &[v_typed.clone()], &[])?) && (rt::truthy(&rt::method(&rt::g(n::G__A_LEAD_IN_FRONT), "match", &[v_typed.clone()], &[])?) || rt::truthy(&rt::method(&rt::method(&v_typed, "rstrip", &[], &[])?, "endswith", &[rt::k(K + 6 /* ? */).clone()], &[])?))) {
            return Ok(crate::compose::pick(&[rt::g(n::G_INVITED), { let o11 = v_memory.clone(); if rt::truthy(&o11) { o11 } else { V::dict(rt::Dict::default()) } }, v_text.clone()])?);
        }
        return Ok(rt::k(K + 5 /*  */).clone());
    }
    if rt::meets(&rt::b(B::set, &[rt::split(&v_subject)?], &[])?, &rt::g(n::G_WEIGHING_WORDS))? {
        return Ok(crate::compose::pick(&[rt::g(n::G_WEIGHING), { let o13 = v_memory.clone(); if rt::truthy(&o13) { o13 } else { V::dict(rt::Dict::default()) } }, v_text.clone()])?);
    }
    v_frames = if rt::truthy(&rt::method(&rt::g(n::G__CLAUSE_START), "match", &[v_subject.clone()], &[])?) { rt::g(n::G_POOL_CLAUSE) } else { rt::g(n::G_POOL) };
    v_lines = V::list({ let mut l14: Vec<V> = Vec::new();
    for x15 in rt::iter(&v_frames)? {
    let v_one = x15;
    l14.push(rt::method(&v_one, "format", &[], &[("thing", v_subject.clone()), ("Thing", rt::add(&rt::method(&rt::slice(&v_subject, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_subject, &V::Int(1), &V::None, &V::None)?)?)])?);
    }
l14 });
    return Ok(crate::compose::pick(&[v_lines.clone(), { let o17 = v_memory.clone(); if rt::truthy(&o17) { o17 } else { V::dict(rt::Dict::default()) } }, v_text.clone()])?);
}
static SIG_answer_for: rt::Sig = rt::Sig { name: "answer_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G__LEAD, rt::k(K + 7 /* (?:(?:ok|okay|so|right|hi|hey|well)\\s+)? */).clone());
    rt::gset(n::G__POLITE, rt::k(K + 8 /* (?:(?:please|just)\\s+)? */).clone());
    rt::gset(n::G__TALK, rt::k(K + 9 /* (?:talk|chat|speak) */).clone());
    rt::gset(n::G__VERB, rt::k(K + 10).clone());
    rt::gset(n::G_TALK_ASKS, V::tuple({ let mut l18: Vec<V> = Vec::new();
    for x19 in rt::iter(&V::tuple(vec![rt::add(&rt::add(&rt::add(rt::k(K + 11 /* (?:can|could|would|will)\\s+you\\s+ */), &rt::g_checked(n::G__POLITE, "_POLITE")?)?, &rt::g_checked(n::G__TALK, "_TALK")?)?, rt::k(K + 12 /* \\s+(?:to|with)\\s+me\\s+(?:about|through)\\s+(?P<subject>.+)$ */))?, rt::add(&rt::add(rt::k(K + 13 /* (?:can|could|may)\\s+(?:i|we)\\s+(?:please\\s+)? */), &rt::g_checked(n::G__TALK, "_TALK")?)?, rt::k(K + 14))?, rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 15 /* (?:i|we)\\s+(?:just\\s+|really\\s+|honestly\\s+)? */), &rt::g_checked(n::G__VERB, "_VERB")?)?, rt::k(K + 16 /* \\s+(?:to\\s+)? */))?, &rt::g_checked(n::G__TALK, "_TALK")?)?, rt::k(K + 14))?, rt::add(&rt::add(&rt::g_checked(n::G__POLITE, "_POLITE")?, &rt::g_checked(n::G__TALK, "_TALK")?)?, rt::k(K + 17 /* \\s+to\\s+me\\s+(?:about|through)\\s+(?P<subject>.+)$ */))?, rt::add(&rt::add(rt::k(K + 11 /* (?:can|could|would|will)\\s+you\\s+ */), &rt::g_checked(n::G__POLITE, "_POLITE")?)?, rt::k(K + 18))?, rt::add(&rt::add(rt::k(K + 19 /* (?:i|we)\\s+(?:just\\s+|really\\s+)? */), &rt::g_checked(n::G__VERB, "_VERB")?)?, rt::k(K + 20))?]))? {
    let v_pattern = x19;
    l18.push(rt::pattern(&rt::add(&rt::g_checked(n::G__LEAD, "_LEAD")?, &v_pattern)?, &V::Int(0))?);
    }
l18 }));
    rt::gset(n::G_BLANK_SUBJECTS, rt::b(B::frozenset, &[rt::k(K + 21).clone()], &[])?);
    rt::gset(n::G__SUBJECT_TAIL, rt::pattern(rt::k(K + 22), &V::Int(0))?);
    rt::gset(n::G__WHEN, rt::k(K + 23).clone());
    rt::gset(n::G__A_TIME_BEFORE_THE_THING, rt::pattern(&rt::add(&rt::add(rt::k(K + 24 /* \\b(talk|chat|speak|think|work)\\s+(?:to\\s+(?:you|me)\\s+)?(?: */), &rt::g_checked(n::G__WHEN, "_WHEN")?)?, rt::k(K + 25 /* \\s+)+(?=(?:about|through|out)\\b) */))?, &V::Int(0))?);
    rt::gset(n::G__SUBJECT_HEAD, rt::pattern(rt::k(K + 26 /* ^(?:the|that|this)\\s+thing\\s+(?:about|with)\\s+ */), &V::Int(0))?);
    rt::gset(n::G__SOMETHING_ELSE, rt::pattern(rt::k(K + 27), &V::Int(0))?);
    rt::gset(n::G__SUBJECT_END, rt::pattern(rt::k(K + 28), &V::Int(0))?);
    rt::gset(n::G__CLAUSE_START, rt::pattern(rt::k(K + 29), &V::Int(0))?);
    rt::gset(n::G__SUBJECT_END_CLAUSE, rt::pattern(rt::k(K + 30), &V::Int(0))?);
    rt::gset(n::G__HEDGED_END, rt::pattern(rt::k(K + 31), &V::Int(0))?);
    rt::gset(n::G__OWNERS, rt::k(K + 32).clone());
    rt::gset(n::G__A_BARE_INVITATION, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G__LEAD, "_LEAD")?, rt::k(K + 33 /* (?:(?:can|could|may|shall|should)\\s+(?:i|we)\\s+ */))?, &rt::g_checked(n::G__POLITE, "_POLITE")?)?, rt::k(K + 34 /* |(?:i|we)\\s+ */))?, &rt::g_checked(n::G__VERB, "_VERB")?)?, rt::k(K + 35 /* \\s+(?:to\\s+)?| */))?, &rt::g_checked(n::G__POLITE, "_POLITE")?)?, rt::k(K + 36 /* )(?:talk|chat|speak)(?:\\s+(?:to|with)\\s+(?:you|me))?(?:\\s+ */))?, &rt::g_checked(n::G__WHEN, "_WHEN")?)?, rt::k(K + 37 /* )+\\s*[?.!]*$ */))?, &V::Int(0))?);
    rt::gset(n::G__A_LEAD_IN_FRONT, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G__LEAD, "_LEAD")?, rt::k(K + 33 /* (?:(?:can|could|may|shall|should)\\s+(?:i|we)\\s+ */))?, &rt::g_checked(n::G__POLITE, "_POLITE")?)?, rt::k(K + 34 /* |(?:i|we)\\s+ */))?, &rt::g_checked(n::G__VERB, "_VERB")?)?, rt::k(K + 38 /* \\s+(?:to\\s+)?)(?:talk|chat|speak) */))?, &V::Int(0))?);
    rt::gset(n::G_INVITED, rt::k(K + 39).clone());
    rt::gset(n::G_POOL, rt::k(K + 40).clone());
    rt::gset(n::G_POOL_CLAUSE, V::tuple(vec![rt::index(&rt::g_checked(n::G_POOL, "POOL")?, &V::Int(0))?, rt::index(&rt::g_checked(n::G_POOL, "POOL")?, &V::Int(3))?]));
    rt::gset(n::G_WEIGHING, rt::k(K + 41).clone());
    rt::gset(n::G_WEIGHING_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 42 /* \noptions option choice choices decision decisions pros cons\n */))?], &[])?);
    rt::gset(n::G__TYPED_SHORT, rt::k(K + 43).clone());
    rt::gset(n::G__REPEATED_WORD, rt::pattern(rt::k(K + 44 /* \\b(\\w+)(\\s+\\1\\b)+ */), &V::Int(0))?);
    rt::gset(n::G__as_typed, rt::def(&SIG__as_typed, vec![], self::_as_typed));
    rt::gset(n::G__TYPED_SHORT_DICT, rt::b(B::dict, &[rt::g_checked(n::G__TYPED_SHORT, "_TYPED_SHORT")?], &[])?);
    rt::gset(n::G_the_line_as_read, rt::def(&SIG_the_line_as_read, vec![], self::the_line_as_read));
    rt::gset(n::G__subject, rt::def(&SIG__subject, vec![], self::_subject));
    rt::gset(n::G_answer_for, rt::def(&SIG_answer_for, vec![], self::answer_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
