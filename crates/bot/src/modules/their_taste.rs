//! Generated from `bot/modules/their_taste.py` by tools/py2rs.py.
//!
//! A taste of their own, said plainly, gets a reply that answers back.
//!
//! People say what they like and what they cannot stand in the middle of a conversation, usually as
//! a line on its own: "i love thai food", "i really like jazz", "im not a fan of football", "i cant
//! stand mushrooms". No module reads them, so they reach the composer, and the composer hands the
//! sentence back with a receipt on it:
//!
//!     i love thai food            -> "Got it — you love thai food."
//!     i like a girl at work       -> "Noted: you like a girl at work."
//!     i really like jazz          -> nothing at all from any module above the composer
//!
//! A friend does not hand a person their own sentence. They say what they think of the thing
//! ("Can't argue with thai food"), and then ask the one thing only the person can answer: what got
//! them into it, how often they get it, what it is about it they like. That is all this module does,
//! for a like and for a dislike, because the two take different lines.
//!
//! Only a whole line is one of these: the taste has to be the line and not the beginning of a story
//! ("i love thai food but it's so expensive to make" is a story with a taste in it). A thing that is
//! a person ("i like a girl at work", "i love you"), a thing that is the bot's own, or a word that
//! stands in for a thing ("i love it here", "i like that") is not a taste this can answer, and
//! neither is a line about their own life going wrong ("i hate my life", "i hate my job" after "my
//! boss has it in for me") - those keep whatever turn they have. A taste said straight after heavy
//! news is not a question back, either: the module stands down for the turn before.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 500;
const K: u32 = 73294;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 39004;
    pub const G_fallback: u32 = 39005;
    pub const G_pick: u32 = 39006;
    pub const G__obstacle: u32 = 39007;
    pub const G_PRIORITY: u32 = 39008;
    pub const G__LIKES: u32 = 39009;
    pub const G__DISLIKES: u32 = 39010;
    pub const G__LIKE_VERBS: u32 = 39011;
    pub const G__DISLIKE_VERBS: u32 = 39012;
    pub const G__FAN_OF: u32 = 39013;
    pub const G__TONE: u32 = 39014;
    pub const G__LEAD: u32 = 39015;
    pub const G__THING: u32 = 39016;
    pub const G__NOT_A_THING: u32 = 39017;
    pub const G__A_PERSON: u32 = 39018;
    pub const G__THEIRS_BUT_NOT_A_THING: u32 = 39019;
    pub const G__NOT_A_TASTE: u32 = 39020;
    pub const G__I_SAY: u32 = 39021;
    pub const G__TYPED: u32 = 39022;
    pub const G__STORY: u32 = 39023;
    pub const G__HEAVY: u32 = 39024;
    pub const G__PLACEHOLDER_OPENINGS: u32 = 39025;
    pub const G__the_composer_would_answer: u32 = 39026;
    pub const G__the_greeting_would_answer: u32 = 39027;
    pub const G__the_line_before: u32 = 39028;
    pub const G__the_thread_is_heavy: u32 = 39029;
    pub const G__said_plainly: u32 = 39030;
    pub const G__a_taste: u32 = 39031;
    pub const G__the_thing_said: u32 = 39032;
    pub const G__pick: u32 = 39033;
    pub const G__the_reply: u32 = 39034;
    pub const G_respond: u32 = 39035;
}


/// True when the composer has a line of its own for this line, rather than a placeholder.
pub fn _the_composer_would_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_reply = V::Undef;
    let mut v_said = V::Undef;
    let r1: Result<(), rt::Exc> = 't1: {
        v_reply = rt::tr!('t1, crate::compose::fallback_chain::reply_for(&[v_text.clone(), v_memory.clone(), V::Bool(true)]));
        Ok(())
    };
    if let Err(e1) = r1 {
        {
            return Ok(V::Bool(false));
        }
    }
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o2 = v_reply.clone(); if rt::truthy(&o2) { o2 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    if { let mut r3 = false;
    'g3: for x4 in rt::iter(&rt::g(n::G__PLACEHOLDER_OPENINGS))? {
    let v_opening = x4;
    if rt::truthy(&rt::method(&v_said, "startswith", &[v_opening.clone()], &[])?) { r3 = true; break 'g3; }
    }
r3 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__the_composer_would_answer: rt::Sig = rt::Sig { name: "_the_composer_would_answer", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the band below this module has a line of its own, rather than a placeholder.
///
/// `fallback.reply_for` is not the whole floor. `greeting` sits one band down and has a reader of
/// its own for a taste which names the thing and asks about it in the person's own terms - "Ah,
/// thai food. What got you into that?", "Your new flat - I can see why. What do you like most
/// about it?", "The sea, nice one. What is the draw for you?". Asking only the composer meant a
/// tailored line was replaced by one of three templates: a receipt is dead, but a flat template
/// over a good line is worse, and it is the same mistake in the other direction.
///
/// The receipts it also gives ("Noted: you love thai food") are the placeholder openings above,
/// so those still stand this module up.
pub fn _the_greeting_would_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_reply = V::Undef;
    let mut v_said = V::Undef;
    let r5: Result<(), rt::Exc> = 't5: {
        let _ = rt::tr!('t5, rt::import_from(crate::modules::ID, "greeting"));
        Ok(())
    };
    if let Err(e5) = r5 {
        {
            return Ok(V::Bool(false));
        }
    }
    let r6: Result<(), rt::Exc> = 't6: {
        v_reply = rt::tr!('t6, rt::call(&rt::g(crate::modules::greeting::n::G_respond), &[v_text.clone(), v_memory.clone()], &[]));
        Ok(())
    };
    if let Err(e6) = r6 {
        {
            return Ok(V::Bool(false));
        }
    }
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o7 = v_reply.clone(); if rt::truthy(&o7) { o7 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    if { let mut r8 = false;
    'g8: for x9 in rt::iter(&rt::g(n::G__PLACEHOLDER_OPENINGS))? {
    let v_opening = x9;
    if rt::truthy(&rt::method(&v_said, "startswith", &[v_opening.clone()], &[])?) { r8 = true; break 'g8; }
    }
r8 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__the_greeting_would_answer: rt::Sig = rt::Sig { name: "_the_greeting_would_answer", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// What the person said on the turn before this one, or "" on the first turn.
pub fn _the_line_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    v_turns = V::list({ let mut l10: Vec<V> = Vec::new();
    for x11 in rt::iter(&{ let o12 = rt::get(&{ let o14 = v_memory.clone(); if rt::truthy(&o14) { o14 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* turns */))?; if rt::truthy(&o12) { o12 } else { V::list(vec![]) } })? {
    let v_turn = x11;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l10.push(v_turn.clone());
    }
l10 });
    return Ok(if rt::truthy(&v_turns) { rt::str(&{ let o15 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 3 /* user */))?; if rt::truthy(&o15) { o15 } else { rt::k(K + 1 /*  */).clone() } }) } else { rt::k(K + 1 /*  */).clone() });
}
static SIG__the_line_before: rt::Sig = rt::Sig { name: "_the_line_before", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the turn before this one was heavy news rather than ordinary talk.
pub fn _the_thread_is_heavy(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_before = V::Undef;
    v_before = self::_the_line_before(&[v_memory.clone()])?;
    if !rt::truthy(&v_before) {
        return Ok(V::Bool(false));
    }
    let r16: Result<(), rt::Exc> = 't16: {
        if rt::truthy(&rt::tr!('t16, crate::compose::fallback::_reads_as_heavy_news(&[v_before.clone()]))) {
            return Ok(V::Bool(true));
        }
        Ok(())
    };
    if let Err(e16) = r16 {
        {
        }
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__HEAVY), "search", &[v_before.clone()], &[])?)));
}
static SIG__the_thread_is_heavy: rt::Sig = rt::Sig { name: "_the_thread_is_heavy", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The line without the throat-clearing and the trailing tone words.
pub fn _said_plainly(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_typed = V::Undef;
    let mut v_proper = V::Undef;
    let mut v_changed = V::Undef;
    let mut v_stripped = V::Undef;
    v_said = v_clean.clone();
    'l18: for x17 in rt::iter(&rt::g(n::G__TYPED))? {
        let w19 = x17;
        let u19 = rt::unpack(&w19, 2)?;
        v_typed = u19[0].clone();
        v_proper = u19[1].clone();
        if rt::truthy(&rt::method(&v_said, "startswith", &[v_typed.clone()], &[])?) {
            v_said = rt::add(&v_proper, &rt::slice(&v_said, &V::int(rt::len(&v_typed)?), &V::None, &V::None)?)?;
        }
    }
    v_said = rt::b(B::re_sub, &[rt::add(rt::k(K + 4 /* ^ */), &rt::g(n::G__LEAD))?, rt::k(K + 1 /*  */).clone(), v_said.clone()], &[])?;
    v_changed = V::Bool(true);
    'l20: loop {
        if !rt::truthy(&v_changed) { break 'l20; }
        v_stripped = rt::method(&rt::g(n::G__TONE), "sub", &[rt::k(K + 1 /*  */).clone(), v_said.clone()], &[])?;
        v_changed = V::Bool(!rt::eq(&v_stripped, &v_said));
        v_said = v_stripped.clone();
    }
    return Ok(rt::strip(&v_said)?);
}
static SIG__said_plainly: rt::Sig = rt::Sig { name: "_said_plainly", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// (kind, the thing as they said it) for a line that is a taste on its own, or None.
pub fn _a_taste(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_kind = V::Undef;
    let mut v_verbs = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_verb = V::Undef;
    let mut v_head = V::Undef;
    let mut v_match = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_first = V::Undef;
    let mut v_held = V::Undef;
    if (!rt::truthy(&v_clean) || rt::contains(&v_clean, rt::k(K + 5 /* ? */))?) {
        return Ok(V::None);
    }
    'l22: for x21 in rt::iter(&V::tuple(vec![V::tuple(vec![rt::k(K + 6 /* like */).clone(), rt::g(n::G__LIKE_VERBS), rt::g(n::G__LIKES)]), V::tuple(vec![rt::k(K + 7 /* dislike */).clone(), rt::g(n::G__DISLIKE_VERBS), rt::g(n::G__DISLIKES)])]))? {
        let w23 = x21;
        let u23 = rt::unpack(&w23, 3)?;
        v_kind = u23[0].clone();
        v_verbs = u23[1].clone();
        v_pool = u23[2].clone();
        'l25: for x24 in rt::iter(&rt::add(&v_verbs, &V::tuple(vec![rt::getattr(&rt::g(n::G__FAN_OF), "pattern")?]))?)? {
            v_verb = x24;
            v_head = rt::add(&rt::add(&rt::g(n::G__I_SAY), &if rt::is(&v_verb, &rt::getattr(&rt::g(n::G__FAN_OF), "pattern")?) { v_verb.clone() } else { rt::b(B::re_escape, &[v_verb.clone()], &[])? })?, rt::k(K + 8 /* \\s+ */))?;
            v_match = rt::b(B::re_match, &[v_head.clone(), v_clean.clone(), V::Int(2)], &[])?;
            if !rt::truthy(&v_match) {
                continue 'l25;
            }
            v_rest = rt::strip(&rt::slice(&v_clean, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?)?;
            if (!rt::truthy(&v_rest) || rt::truthy(&rt::method(&rt::g(n::G__STORY), "search", &[v_rest.clone()], &[])?)) {
                continue 'l25;
            }
            v_thing = rt::method(&rt::g(n::G__THING), "match", &[v_rest.clone()], &[])?;
            if !rt::truthy(&v_thing) {
                continue 'l25;
            }
            v_rest = rt::method(&v_thing, "group", &[rt::k(K + 9 /* thing */).clone()], &[])?;
            if (rt::contains(&rt::g(n::G__NOT_A_THING), &v_rest)? || rt::truthy(&rt::method(&rt::g(n::G__A_PERSON), "search", &[v_rest.clone()], &[])?)) {
                continue 'l25;
            }
            if (rt::eq_str(&v_kind, "dislike") && rt::truthy(&rt::method(&rt::g(n::G__NOT_A_TASTE), "search", &[v_rest.clone()], &[])?)) {
                continue 'l25;
            }
            v_first = rt::index(&rt::split(&v_rest)?, &V::Int(0))?;
            if rt::contains(rt::k(K + 10), &v_first)? {
                continue 'l25;
            }
            if rt::eq_str(&v_first, "my") {
                v_held = rt::strip(&rt::slice(&v_rest, &V::Int(3), &V::None, &V::None)?)?;
                if (!rt::truthy(&v_held) || rt::truthy(&rt::method(&rt::g(n::G__THEIRS_BUT_NOT_A_THING), "search", &[v_held.clone()], &[])?)) {
                    continue 'l25;
                }
            }
            if rt::truthy(&rt::b(B::re_match, &[rt::k(K + 12 /* ^(?:your|this|that|these|those)\\s+ */).clone(), v_rest.clone()], &[])?) {
                continue 'l25;
            }
            return Ok(V::tuple(vec![v_kind.clone(), v_rest.clone()]));
        }
    }
    return Ok(V::None);
}
static SIG__a_taste: rt::Sig = rt::Sig { name: "_a_taste", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The thing in the person's own words, with their "my" turned round.
pub fn _the_thing_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::split(&v_thing)?;
    if (rt::truthy(&v_words) && rt::eq_str(&rt::index(&v_words, &V::Int(0))?, "my")) {
        let w26 = rt::k(K + 13 /* your */).clone();
        rt::set_index(&v_words, &V::Int(0), w26)?;
    }
    return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[v_words.clone()], &[])?);
}
static SIG__the_thing_said: rt::Sig = rt::Sig { name: "_the_thing_said", params: &["thing"], positional: 1, vararg: false, kwarg: false };

/// One line of the pool, seeded by the person's line and never the one just given.
///
/// The composer's own pick is used rather than the first unseen line, because a pool of three
/// read out in order means every person who says a taste on their first turn gets the same
/// sentence: eleven deck chats changed to "Can't argue with ...", word for word.
pub fn _pick(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_pool = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = a[2].clone();
    return Ok(crate::compose::pick(&[v_pool.clone(), v_memory.clone(), { let o27 = v_said.clone(); if rt::truthy(&o27) { o27 } else { rt::k(K + 1 /*  */).clone() } }])?);
}
static SIG__pick: rt::Sig = rt::Sig { name: "_pick", params: &["pool", "memory", "said"], positional: 3, vararg: false, kwarg: false };

pub fn _the_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_kind = a[0].clone();
    let mut v_thing = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_pool = V::Undef;
    let mut v_line = V::Undef;
    v_thing = self::_the_thing_said(&[v_thing.clone()])?;
    v_pool = if rt::eq_str(&v_kind, "like") { rt::g(n::G__LIKES) } else { rt::g(n::G__DISLIKES) };
    v_line = self::_pick(&[v_pool.clone(), v_memory.clone(), rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&v_thing))?], &[])?])?;
    return Ok(rt::method(&rt::method(&v_line, "replace", &[rt::k(K + 14 /* {Thing} */).clone(), rt::add(&rt::method(&rt::slice(&v_thing, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_thing, &V::Int(1), &V::None, &V::None)?)?], &[])?, "replace", &[rt::k(K + 15 /* {thing} */).clone(), v_thing.clone()], &[])?);
}
static SIG__the_reply: rt::Sig = rt::Sig { name: "_the_reply", params: &["kind", "thing", "memory"], positional: 3, vararg: false, kwarg: false };

/// The line, when it is a taste on its own and the thread is not a heavy one.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_taste = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_thing = V::Undef;
    if !rt::isa(&v_text, &[B::str]) {
        return Ok(V::None);
    }
    v_clean = self::_said_plainly(&[rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&v_text)?)?], &[])?])?;
    if (!rt::truthy(&v_clean) || rt::contains(&v_clean, rt::k(K + 5 /* ? */))?) {
        return Ok(V::None);
    }
    v_taste = self::_a_taste(&[v_clean.clone()])?;
    if !rt::truthy(&v_taste) {
        return Ok(V::None);
    }
    if !rt::isa(&v_memory, &[B::dict]) {
        v_memory = V::dict(rt::Dict::default());
    }
    if rt::truthy(&self::_the_thread_is_heavy(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    if !rt::is_none(&rt::g(n::G__obstacle)) {
        let r29: Result<(), rt::Exc> = 't29: {
            if rt::truthy(&rt::tr!('t29, rt::method(&rt::g(n::G__obstacle), "answer_for", &[v_text.clone(), v_memory.clone()], &[]))) {
                return Ok(V::None);
            }
            Ok(())
        };
        if let Err(e29) = r29 {
            {
            }
        }
    }
    if rt::truthy(&self::_the_composer_would_answer(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_the_greeting_would_answer(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    let w30 = v_taste.clone();
    let u30 = rt::unpack(&w30, 2)?;
    v_kind = u30[0].clone();
    v_thing = u30[1].clone();
    return Ok(self::_the_reply(&[v_kind.clone(), v_thing.clone(), v_memory.clone()])?);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_fallback, rt::import_from(crate::compose::ID, "fallback")?);
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    let r31: Result<(), rt::Exc> = 't31: {
        rt::gset(n::G__obstacle, rt::tr!('t31, rt::import_from(crate::memory::ID, "obstacle")));
        Ok(())
    };
    if let Err(e31) = r31 {
        {
            rt::gset(n::G__obstacle, V::None);
        }
    }
    rt::gset(n::G_PRIORITY, V::Int(-960));
    rt::gset(n::G__LIKES, rt::k(K + 16).clone());
    rt::gset(n::G__DISLIKES, rt::k(K + 17).clone());
    rt::gset(n::G__LIKE_VERBS, rt::k(K + 18).clone());
    rt::gset(n::G__DISLIKE_VERBS, rt::k(K + 19).clone());
    rt::gset(n::G__FAN_OF, rt::pattern(rt::k(K + 20 /* (?:am|m)\\s+(?:a\\s+)?(?:\\w+\\s+){0,2}fan\\s+of */), &V::Int(2))?);
    rt::gset(n::G__TONE, rt::pattern(rt::k(K + 21), &V::Int(2))?);
    rt::gset(n::G__LEAD, rt::k(K + 22).clone());
    rt::gset(n::G__THING, rt::pattern(rt::k(K + 23 /* ^(?P<thing>[a-z][a-z'\\-]*(?:\\s+[a-z][a-z'\\-]*){0,4})$ */), &V::Int(0))?);
    rt::gset(n::G__NOT_A_THING, rt::b(B::frozenset, &[rt::k(K + 24).clone()], &[])?);
    rt::gset(n::G__A_PERSON, rt::pattern(rt::k(K + 25), &V::Int(2))?);
    rt::gset(n::G__THEIRS_BUT_NOT_A_THING, rt::pattern(rt::k(K + 26), &V::Int(2))?);
    rt::gset(n::G__NOT_A_TASTE, rt::pattern(rt::k(K + 27), &V::Int(2))?);
    rt::gset(n::G__I_SAY, rt::k(K + 28 /* ^(?:i|i'm|i've)\\s+ */).clone());
    rt::gset(n::G__TYPED, rt::k(K + 29).clone());
    rt::gset(n::G__STORY, rt::pattern(rt::k(K + 30), &V::Int(2))?);
    rt::gset(n::G__HEAVY, rt::pattern(rt::k(K + 31), &V::Int(2))?);
    rt::gset(n::G__PLACEHOLDER_OPENINGS, rt::k(K + 32).clone());
    rt::gset(n::G__the_composer_would_answer, rt::def(&SIG__the_composer_would_answer, vec![], self::_the_composer_would_answer));
    rt::gset(n::G__the_greeting_would_answer, rt::def(&SIG__the_greeting_would_answer, vec![], self::_the_greeting_would_answer));
    rt::gset(n::G__the_line_before, rt::def(&SIG__the_line_before, vec![], self::_the_line_before));
    rt::gset(n::G__the_thread_is_heavy, rt::def(&SIG__the_thread_is_heavy, vec![], self::_the_thread_is_heavy));
    rt::gset(n::G__said_plainly, rt::def(&SIG__said_plainly, vec![], self::_said_plainly));
    rt::gset(n::G__a_taste, rt::def(&SIG__a_taste, vec![], self::_a_taste));
    rt::gset(n::G__the_thing_said, rt::def(&SIG__the_thing_said, vec![], self::_the_thing_said));
    rt::gset(n::G__pick, rt::def(&SIG__pick, vec![], self::_pick));
    rt::gset(n::G__the_reply, rt::def(&SIG__the_reply, vec![], self::_the_reply));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
