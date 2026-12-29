//! Generated from `bot/modules/words.py` by tools/py2rs.py.
//!
//! The words to say, when the answer just gave them.
//!
//! A person who has been told what to do often asks for the words next: "what should i say to
//! her", "how do i word it", "what do i text him", "what should i put in the email". By then the
//! answer has usually already put the sentence in their mouth - "Mention it lightly instead of
//! letting it fester: 'I missed hearing from you on my birthday, did it slip your mind?'", "ask
//! for a specific figure with the reason attached: "I'd like to move to 34,000, given..."" - and
//! the bot was answering all of those with "Keep it to two sentences... send me the gist and I'll
//! draft it", asking again for what it had already written. A wording ask is answered with the
//! words the last answer quoted, so the person can copy them.
//!
//! So this module answers only when all three hold: the line asks for the words themselves, the
//! bot has just said something, and that something quoted a sentence of three words or more. It
//! never invents a sentence and never guesses at one: no quote in the last answer, no reply.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 511;
const K: u32 = 73399;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 39127;
    pub const G_pick: u32 = 39128;
    pub const G_last_bot: u32 = 39129;
    pub const G_PRIORITY: u32 = 39130;
    pub const G_ASKS_WORDS: u32 = 39131;
    pub const G_QUOTED: u32 = 39132;
    pub const G_LINES: u32 = 39133;
    pub const G_EXAMPLED: u32 = 39134;
    pub const G__quoted: u32 = 39135;
    pub const G_ASK_OBJECT: u32 = 39136;
    pub const G_ASK_FILLER: u32 = 39137;
    pub const G__names_its_own: u32 = 39138;
    pub const G__the_words: u32 = 39139;
    pub const G_TAKES_AS_IT_COMES: u32 = 39140;
    pub const G_respond: u32 = 39141;
}


/// The first quoted sentence of three words or more in the bot's last reply, with its marks.
///
/// The marks come back with it because the answer chose them: a sentence the answer set in
/// double quotes is handed back in double quotes, so it looks on screen as it did a turn ago.
pub fn _quoted(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_match = V::Undef;
    let mut v_words = V::Undef;
    v_text = rt::str(&{ let o1 = v_said.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } });
    'l3: for x2 in rt::iter(&rt::method(&rt::g(n::G_QUOTED), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x2;
        v_words = rt::strip(&'n4: {         for x5 in rt::iter(&rt::method(&v_match, "groups", &[], &[])?)? {
        let v_group = x5;
        if !rt::truthy(&v_group) { continue; }
        break 'n4 v_group.clone();
        }
rt::k(K + 0 /*  */).clone() })?;
        if rt::lt(&V::int(rt::len(&rt::split(&v_words)?)?), &V::Int(3))? {
            continue 'l3;
        }
        if rt::truthy(&rt::method(&rt::g(n::G_EXAMPLED), "search", &[rt::slice(&v_text, &rt::b(B::max, &[V::Int(0), rt::sub(&rt::method(&v_match, "start", &[], &[])?, &V::Int(18))?], &[])?, &rt::method(&v_match, "start", &[], &[])?, &V::None)?], &[])?) {
            if (!rt::truthy(&rt::b(B::re_search, &[rt::k(K + 1 /* [?!.]$ */).clone(), v_words.clone()], &[])?) && !rt::contains(&v_words, rt::k(K + 2 /* , */))?) {
                continue 'l3;
            }
        }
        return Ok(rt::strip(&rt::method(&v_match, "group", &[V::Int(0)], &[])?)?);
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__quoted: rt::Sig = rt::Sig { name: "_quoted", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks for the words *and* says what they are for.
///
/// "what should i say to him" is the ask and nothing else, so the words of the last answer are
/// the answer. "how do i say sorry" and "how do i say it without a row" carry their own subject,
/// and the answer two turns back is not it.
pub fn _names_its_own(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_step = V::Undef;
    let mut v_moved = V::Undef;
    let mut v__ = V::Undef;
    let mut v_filler = V::Undef;
    v_match = rt::method(&rt::g(n::G_ASKS_WORDS), "search", &[v_line.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::Bool(true));
    }
    v_rest = rt::strip(&rt::slice(&v_line, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?)?;
    'l7: for x6 in rt::iter(&rt::b(B::range, &[V::Int(2)], &[])?)? {
        v_step = x6;
        v_rest = rt::method(&v_rest, "strip", &[rt::k(K + 3 /*  ,.- */).clone()], &[])?;
        v_moved = rt::method(&rt::g(n::G_ASK_OBJECT), "match", &[v_rest.clone()], &[])?;
        if rt::truthy(&v_moved) {
            v_rest = rt::strip(&rt::slice(&v_rest, &rt::method(&v_moved, "end", &[], &[])?, &V::None, &V::None)?)?;
        }
        'l9: for x8 in rt::iter(&rt::b(B::range, &[V::Int(3)], &[])?)? {
            v__ = x8;
            v_filler = rt::method(&rt::g(n::G_ASK_FILLER), "match", &[v_rest.clone()], &[])?;
            if !rt::truthy(&v_filler) {
                break 'l9;
            }
            v_rest = rt::strip(&rt::slice(&v_rest, &rt::method(&v_filler, "end", &[], &[])?, &V::None, &V::None)?)?;
        }
    }
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_sub, &[rt::k(K + 4 /* [^a-z0-9] */).clone(), rt::k(K + 0 /*  */).clone(), rt::lower(&v_rest)?], &[])?)));
}
static SIG__names_its_own: rt::Sig = rt::Sig { name: "_names_its_own", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The quoted words this line is asking for, or "" when this line is not that ask.
pub fn _the_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    v_line = rt::strip(&rt::str(&{ let o10 = v_text.clone(); if rt::truthy(&o10) { o10 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if (!rt::truthy(&v_line) || rt::gt(&V::int(rt::len(&rt::split(&v_line)?)?), &V::Int(14))? || !rt::truthy(&rt::method(&rt::g(n::G_ASKS_WORDS), "search", &[v_line.clone()], &[])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::truthy(&self::_names_its_own(&[v_line.clone()])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(self::_quoted(&[crate::memory::last_bot(&[v_memory.clone()])?])?);
}
static SIG__the_words: rt::Sig = rt::Sig { name: "_the_words", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// This line is asking for the words the last answer already gave, so it is this module's.
///
/// The reply is a quote of the answer, so on the surface it looks like the bot saying the same
/// thing twice, and a general module that answers the same line about something else - a
/// birthday-card line for "what should i say to her" - is preferred to it by the specialist
/// fit. Declaring the line instead of raising PRIORITY says that for this reading only.
pub fn TAKES_AS_IT_COMES(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    return Ok(V::Bool(rt::truthy(&self::_the_words(&[v_text.clone(), v_memory.clone()])?)));
}
static SIG_TAKES_AS_IT_COMES: rt::Sig = rt::Sig { name: "TAKES_AS_IT_COMES", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_words = V::Undef;
    v_line = rt::strip(&rt::str(&{ let o11 = v_text.clone(); if rt::truthy(&o11) { o11 } else { rt::k(K + 0 /*  */).clone() } }))?;
    v_words = self::_the_words(&[v_text.clone(), v_memory.clone()])?;
    if !rt::truthy(&v_words) {
        return Ok(V::None);
    }
    return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_LINES), v_memory.clone(), v_line.clone()])?, "format", &[], &[("words", v_words.clone())])?);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_last_bot, rt::import_from(crate::memory::ID, "last_bot")?);
    rt::gset(n::G_PRIORITY, V::Int(1200));
    rt::gset(n::G_ASKS_WORDS, rt::pattern(rt::k(K + 5), &V::Int(2))?);
    rt::gset(n::G_QUOTED, rt::pattern(rt::k(K + 6), &V::Int(0))?);
    rt::gset(n::G_LINES, rt::k(K + 7).clone());
    rt::gset(n::G_EXAMPLED, rt::pattern(rt::k(K + 8 /* (?:\\b(?:a|an|the|one|like|such\\s+as|e\\.g\\.))\\s*$ */), &V::Int(2))?);
    rt::gset(n::G__quoted, rt::def(&SIG__quoted, vec![], self::_quoted));
    rt::gset(n::G_ASK_OBJECT, rt::pattern(rt::k(K + 9), &V::Int(2))?);
    rt::gset(n::G_ASK_FILLER, rt::pattern(rt::k(K + 10 /* ^(?:please|then|instead|just|really|up|out|loud|back)\\b[,.]? */), &V::Int(2))?);
    rt::gset(n::G__names_its_own, rt::def(&SIG__names_its_own, vec![], self::_names_its_own));
    rt::gset(n::G__the_words, rt::def(&SIG__the_words, vec![], self::_the_words));
    rt::gset(n::G_TAKES_AS_IT_COMES, rt::def(&SIG_TAKES_AS_IT_COMES, vec![], self::TAKES_AS_IT_COMES));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
