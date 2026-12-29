//! Generated from `bot/modules/judge_ask.py` by tools/py2rs.py.
//!
//! A line asking whether this bot judges people is answered, not searched.
//!
//! "do you judge people" and "do you judge people by their past" were answered "That's beyond what I
//! know well, sorry. Searching for it will turn up better sources than I can offer" - an answer about
//! a search engine for a question about the bot. "are you judging them" the same. Nobody owned it:
//! the about-the-bot reader stops short of the judging word, and the composer's own judging pool is
//! written for the person being told ("Not judging, no. Say it plainly"), not for a question about
//! people in general.
//!
//! The reading is narrow on purpose, and it is a floor. On today's main the composer already answers
//! the plain plea to the bot ("dont judge me", "will you judge me", "please dont judge me for it") and
//! the person who holds the judgement ("i feel like everyone is judging me", "my mum would judge me"),
//! so this module is not asked about them at all: it reads only the bot being asked what it makes of
//! people, and it asks the composer first, so a line the composer answers whole keeps its turn.
//!
//! Anything else stands down and goes on to whatever answered it before: a thing being judged ("dont
//! judge the cake by its look", "do you judge a book by its cover"), a court ("the judge said i have to
//! go to court"), a standard of judgement with no people in it ("judging by the weather"), and somebody
//! else holding the judgement ("are people judging me").

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 458;
const K: u32 = 69656;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 35307;
    pub const G_fallback: u32 = 35308;
    pub const G_greeting: u32 = 35309;
    pub const G_PRIORITY: u32 = 35310;
    pub const G_JUDGE_PEOPLE_ASK: u32 = 35311;
    pub const G_JUDGE_A_THING_NOT_PEOPLE: u32 = 35312;
    pub const G_JUDGE_BY_A_STANDARD: u32 = 35313;
    pub const G_JUDGE_SOMEONE_ELSE: u32 = 35314;
    pub const G_PEOPLE_LINES: u32 = 35315;
    pub const G_EMPTY_HEADS: u32 = 35316;
    pub const G__says_nothing: u32 = 35317;
    pub const G__the_composer_says_nothing: u32 = 35318;
    pub const G_reads_it: u32 = 35319;
    pub const G_respond: u32 = 35320;
}


/// True when a reply is one of the pools that tell the person nothing.
pub fn _says_nothing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    v_said = rt::str(&{ let o1 = v_said.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } });
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&crate::compose::fallback::_is_a_hedge(&[v_said.clone()])?) {
        return Ok(V::Bool(true));
    }
    return Ok(rt::method(&rt::lower(&v_said)?, "startswith", &[rt::g(n::G_EMPTY_HEADS)], &[])?);
}
static SIG__says_nothing: rt::Sig = rt::Sig { name: "_says_nothing", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// True when the composer's own answer for this line is a nod, a receipt, a hedge or an echo.
///
/// The composer reads the thread and answers most judging lines better than a reassurance pool
/// ("i feel like a bad mum, dont judge me" gets the card about saying the one thing plainly), so
/// its answer is asked first and this module only fills the turns where it says nothing at all.
pub fn _the_composer_says_nothing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_reply = V::Undef;
    'l3: for x2 in rt::iter(&V::tuple(vec![rt::call(&rt::g(crate::modules::greeting::n::G_respond), &[v_text.clone(), v_memory.clone()], &[])?, crate::compose::fallback_chain::reply_for(&[v_text.clone(), v_memory.clone(), V::Bool(true)])?]))? {
        v_reply = x2;
        if (rt::truthy(&v_reply) && !rt::truthy(&self::_says_nothing(&[v_reply.clone()])?)) {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(true));
}
static SIG__the_composer_says_nothing: rt::Sig = rt::Sig { name: "_the_composer_says_nothing", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True for the lines this module reads whole: the bot asked what it makes of people.
pub fn reads_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o4 = v_text.clone(); if rt::truthy(&o4) { o4 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_JUDGE_PEOPLE_ASK), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!(rt::truthy(&rt::method(&rt::g(n::G_JUDGE_A_THING_NOT_PEOPLE), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_JUDGE_BY_A_STANDARD), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_JUDGE_SOMEONE_ELSE), "search", &[v_said.clone()], &[])?))));
}
static SIG_reads_it: rt::Sig = rt::Sig { name: "reads_it", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// One of the people lines, never the one the bot has just said, or None.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_start = V::Undef;
    let mut v_step = V::Undef;
    let mut v_line = V::Undef;
    if !rt::truthy(&self::reads_it(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_the_composer_says_nothing(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    v_turns = { let o5 = rt::get(&{ let o7 = v_memory.clone(); if rt::truthy(&o7) { o7 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* turns */))?; if rt::truthy(&o5) { o5 } else { V::list(vec![]) } };
    v_last = if rt::truthy(&v_turns) { rt::str(&{ let o8 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 3 /* bot */))?; if rt::truthy(&o8) { o8 } else { rt::k(K + 0 /*  */).clone() } }) } else { rt::k(K + 0 /*  */).clone() };
    v_start = rt::b(B::sum, &[rt::generator({ let mut l9: Vec<V> = Vec::new();
    for x10 in rt::iter(&rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o11 = v_text.clone(); if rt::truthy(&o11) { o11 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?)? {
    let v_ch = x10;
    l9.push(rt::b(B::ord, &[v_ch.clone()], &[])?);
    }
l9 })], &[])?;
    'l13: for x12 in rt::iter(&rt::b(B::range, &[V::int(rt::len(&rt::g(n::G_PEOPLE_LINES))?)], &[])?)? {
        v_step = x12;
        v_line = rt::index(&rt::g(n::G_PEOPLE_LINES), &rt::rem(&rt::add(&v_start, &v_step)?, &V::int(rt::len(&rt::g(n::G_PEOPLE_LINES))?))?)?;
        if (!rt::truthy(&v_last) || !rt::contains(&v_last, &rt::slice(&v_line, &V::None, &V::Int(24), &V::None)?)?) {
            return Ok(v_line.clone());
        }
    }
    return Ok(rt::index(&rt::g(n::G_PEOPLE_LINES), &rt::rem(&v_start, &V::int(rt::len(&rt::g(n::G_PEOPLE_LINES))?))?)?);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_fallback, rt::import_from(crate::compose::ID, "fallback")?);
    rt::gset(n::G_greeting, rt::import_from(crate::modules::ID, "greeting")?);
    rt::gset(n::G_PRIORITY, V::Int(-500));
    rt::gset(n::G_JUDGE_PEOPLE_ASK, rt::pattern(rt::k(K + 4), &V::Int(2))?);
    rt::gset(n::G_JUDGE_A_THING_NOT_PEOPLE, rt::pattern(rt::k(K + 5), &V::Int(2))?);
    rt::gset(n::G_JUDGE_BY_A_STANDARD, rt::pattern(rt::k(K + 6 /* \\bjudg(?:ing|ed)\\s+(?:by|on|from)\\b */), &V::Int(2))?);
    rt::gset(n::G_JUDGE_SOMEONE_ELSE, rt::pattern(rt::k(K + 7), &V::Int(2))?);
    rt::gset(n::G_PEOPLE_LINES, rt::k(K + 8).clone());
    rt::gset(n::G_EMPTY_HEADS, rt::k(K + 9).clone());
    rt::gset(n::G__says_nothing, rt::def(&SIG__says_nothing, vec![], self::_says_nothing));
    rt::gset(n::G__the_composer_says_nothing, rt::def(&SIG__the_composer_says_nothing, vec![], self::_the_composer_says_nothing));
    rt::gset(n::G_reads_it, rt::def(&SIG_reads_it, vec![], self::reads_it));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
