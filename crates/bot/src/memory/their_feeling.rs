//! Generated from `bot/memory/their_feeling.py` by tools/py2rs.py.
//!
//! Somebody the chat has named, and how they are finding a thing the chat has named.
//!
//!     my son is 7 / hes just started school / he hates it
//!       was: I'm listening - say more if it helps.
//!       now: Starting school is hard going for your son, then. What's the worst part?
//!
//!     my daughter started a new job / she hates it
//!       was: Got it. Is there anything you'd like a hand with?
//!       now: ...
//!
//!     my mum is in hospital / she hates the food
//!       was: Go on. I'm here.
//!       now: ...
//!
//! The composer's note that fits any message ("I'm listening - say more if it helps") is what a
//! feeling report from somebody else got, because every reader of feelings in the bot is about the
//! person typing: `obstacle.the_thing` reads "i hate it" and refuses the pronoun on purpose, and the
//! acknowledgements read a day going badly for them. A line about a third person ("he hates it",
//! "she cant stand the food", "my partner hates his job") names no trouble of their own, so it fell
//! through to the note.
//!
//! What the line carries is a person and a feeling; what the chat carries is what the feeling is
//! about, which the question the bot asked last turn ("How's it going so far?", "How were the first
//! days?") is the one thing still owed. So the reply names the person and asks for the part of it
//! that is worst - a friend's question, not a line that would fit any message.
//!
//! The reader refuses more than it takes:
//!
//! * a question ("do you think he hates it?") is for the answer modules;
//! * the first person ("i hate it") is `obstacle`'s and the composer's, and the frame does not fit;
//! * an opening line naming a fresh subject in a plain word ("my son hates school") is a subject of
//!   its own and the knowledge base answers it with the school answer - reading it here would put a
//!   question in place of an answer. A first line is read only when the thing is a possessive or a
//!   definite one ("my partner hates his job", "she hates the food"), which is a continuation of
//!   something the person has in mind rather than a request about a subject;
//! * a pronoun with nobody in the chat for it to point at names nobody, and "he hates it" three
//!   lines after the last person is a guess.
//!
//! The feeling is read in both directions: a thing somebody hates, and a thing somebody loves, since
//! "That's a good sign - what does he like best about his teacher?" is the reply to the second and
//! the school-letters answer the bot gave was about a different question.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 387;
const K: u32 = 64094;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 30601;
    pub const G_person_pronouns: u32 = 30602;
    pub const G_relations: u32 = 30603;
    pub const G_LEAD: u32 = 30604;
    pub const G_PERSON: u32 = 30605;
    pub const G_DISLIKE: u32 = 30606;
    pub const G_LIKES: u32 = 30607;
    pub const G_FEELING: u32 = 30608;
    pub const G_A_THING: u32 = 30609;
    pub const G_POINTS_BACK: u32 = 30610;
    pub const G_ASKING: u32 = 30611;
    pub const G_DEFINITE: u32 = 30612;
    pub const G_WORDS: u32 = 30613;
    pub const G_WITH_THING: u32 = 30614;
    pub const G_WITHOUT_THING: u32 = 30615;
    pub const G__the_last_person: u32 = 30616;
    pub const G_reply_for: u32 = 30617;
    pub const G__says_something: u32 = 30618;
    pub const G__an_earlier_turn: u32 = 30619;
    pub const G__fill: u32 = 30620;
    pub const G__vary: u32 = 30621;
}


/// The person the line is about, as the store words them: "son", "partner", "mum".
pub fn _the_last_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_low = V::Undef;
    let mut v_match = V::Undef;
    let mut v_who = V::Undef;
    let mut v_person = V::Undef;
    v_low = rt::lower(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } }))?;
    v_match = rt::method(&rt::g(n::G_FEELING), "match", &[v_low.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(rt::k(K + 1).clone());
    }
    v_who = rt::method(&v_match, "group", &[rt::k(K + 2 /* who */).clone()], &[])?;
    if rt::truthy(&rt::method(&v_who, "startswith", &[rt::k(K + 3).clone()], &[])?) {
        return Ok(V::tuple(vec![rt::add(rt::k(K + 4 /* your  */), &rt::index(&rt::split(&v_who)?, &V::Int(-1))?)?, rt::index(&rt::split(&v_who)?, &V::Int(-1))?]));
    }
    if rt::truthy(&rt::method(&v_who, "startswith", &[rt::k(K + 5).clone()], &[])?) {
        return Ok(V::tuple(vec![rt::k(K + 0 /*  */).clone(), v_who.clone()]));
    }
    v_person = rt::k(K + 0 /*  */).clone();
    let r2: Result<(), rt::Exc> = 't2: {
        v_person = { let o3 = rt::tr!('t2, crate::memory::relations::_person_from_pronoun(&[v_low.clone(), v_memory.clone(), rt::default(crate::memory::relations::n::G__person_from_pronoun, 2)])); if rt::truthy(&o3) { o3 } else { rt::k(K + 0 /*  */).clone() } };
        Ok(())
    };
    if let Err(e2) = r2 {
        {
            v_person = rt::k(K + 0 /*  */).clone();
        }
    }
    if (rt::truthy(&v_person) && !rt::truthy(&rt::b(B::re_match, &[rt::k(K + 6 /* ^(?:my|our|your|his|her|their)\\b */).clone(), v_person.clone()], &[])?)) {
        v_person = rt::add(rt::k(K + 4 /* your  */), &v_person)?;
    }
    return Ok(V::tuple(vec![v_person.clone(), v_who.clone()]));
}
static SIG__the_last_person: rt::Sig = rt::Sig { name: "_the_last_person", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The reply to a line about how somebody else is finding a thing, or None.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_low = V::Undef;
    let mut v_match = V::Undef;
    let mut v_person = V::Undef;
    let mut v__ = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_back = V::Undef;
    let mut v_how = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_filled = V::Undef;
    v_low = rt::method(rt::k(K + 7 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o4 = v_text.clone(); if rt::truthy(&o4) { o4 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_low) || rt::truthy(&rt::method(&rt::g(n::G_ASKING), "search", &[v_low.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_match = rt::method(&rt::g(n::G_FEELING), "match", &[v_low.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    let w5 = self::_the_last_person(&[v_low.clone(), v_memory.clone()])?;
    let u5 = rt::unpack(&w5, 2)?;
    v_person = u5[0].clone();
    v__ = u5[1].clone();
    if !rt::truthy(&v_person) {
        return Ok(V::None);
    }
    v_thing = rt::method(&rt::method(&v_match, "group", &[rt::k(K + 8 /* thing */).clone()], &[])?, "strip", &[rt::k(K + 9 /*  .,!;: */).clone()], &[])?;
    if !rt::truthy(&v_thing) {
        return Ok(V::None);
    }
    v_back = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_POINTS_BACK), "match", &[v_thing.clone()], &[])?));
    if !rt::truthy(&v_back) {
        if !rt::truthy(&rt::method(&rt::g(n::G_A_THING), "match", &[v_thing.clone()], &[])?) {
            return Ok(V::None);
        }
        if (!rt::truthy(&rt::method(&rt::g(n::G_DEFINITE), "match", &[v_thing.clone()], &[])?) && !rt::truthy(&self::_an_earlier_turn(&[v_memory.clone(), v_low.clone()])?)) {
            return Ok(V::None);
        }
        if (!rt::truthy(&rt::method(&rt::g(n::G_DEFINITE), "match", &[v_thing.clone()], &[])?) && !rt::truthy(&self::_says_something(&[v_thing.clone()])?)) {
            return Ok(V::None);
        }
    }
    if (!rt::truthy(&self::_an_earlier_turn(&[v_memory.clone(), v_low.clone()])?) && !rt::truthy(&rt::method(&rt::g(n::G_DEFINITE), "match", &[v_thing.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_how = if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 10 /* (?:^|\\s)(?: */), &rt::g(n::G_DISLIKE))?, rt::k(K + 11 /* )(?:\\s|$) */))?, rt::method(&v_match, "group", &[rt::k(K + 12 /* how */).clone()], &[])?], &[])?) { rt::k(K + 13 /* no */).clone() } else { rt::k(K + 14 /* yes */).clone() };
    v_pool = if rt::truthy(&v_back) { rt::index(&rt::g(n::G_WITHOUT_THING), &v_how)? } else { rt::index(&rt::g(n::G_WITH_THING), &v_how)? };
    v_filled = V::list({ let mut l6: Vec<V> = Vec::new();
    for x7 in rt::iter(&v_pool)? {
    let v_frame = x7;
    l6.push(self::_fill(&[v_frame.clone(), v_person.clone(), if !rt::truthy(&v_back) { v_thing.clone() } else { rt::k(K + 0 /*  */).clone() }])?);
    }
l6 });
    return Ok(self::_vary(&[v_filled.clone(), v_memory.clone(), v_low.clone()])?);
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the thing named is more than the words that say nothing on their own.
pub fn _says_something(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l8: Vec<V> = Vec::new();
    for x9 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 15 /* [^a-z']+ */).clone(), rt::lower(&v_thing)?], &[])?)? {
    let v_word = x9;
    if !rt::truthy(&v_word) { continue; }
    l8.push(v_word.clone());
    }
l8 });
    return Ok(V::Bool((rt::truthy(&v_words) && { let mut r12 = false;
    'g12: for x13 in rt::iter(&v_words)? {
    let v_word = x13;
    if !rt::contains(&rt::g(n::G_WORDS), &v_word)? { r12 = true; break 'g12; }
    }
r12 })));
}
static SIG__says_something: rt::Sig = rt::Sig { name: "_says_something", params: &["thing"], positional: 1, vararg: false, kwarg: false };

pub fn _an_earlier_turn(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_low = a[1].clone();
    let _ = rt::import_from(crate::memory::history::ID, "an_earlier_turn")?;
    let r14: Result<(), rt::Exc> = 't14: {
        return Ok(rt::tr!('t14, crate::memory::history::an_earlier_turn(&[v_memory.clone(), v_low.clone()])));
        Ok(())
    };
    if let Err(e14) = r14 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__an_earlier_turn: rt::Sig = rt::Sig { name: "_an_earlier_turn", params: &["memory", "low"], positional: 2, vararg: false, kwarg: false };

/// One frame with the person and the thing in it, and the words around them agreeing.
pub fn _fill(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_frame = a[0].clone();
    let mut v_person = a[1].clone();
    let mut v_thing = a[2].clone();
    let mut v_they = V::Undef;
    let mut v_said = V::Undef;
    v_they = rt::index(&crate::compose::remark::person_pronouns(&[v_person.clone()])?, &V::Int(0))?;
    v_said = rt::method(&rt::method(&v_frame, "replace", &[rt::k(K + 16 /* {person} */).clone(), v_person.clone()], &[])?, "replace", &[rt::k(K + 17 /* {they} */).clone(), v_they.clone()], &[])?;
    if (rt::contains(&v_frame, rt::k(K + 18 /* {thing */))? || rt::contains(&v_frame, rt::k(K + 19 /* {Thing} */))?) {
        v_said = rt::method(&rt::method(&rt::method(&v_said, "replace", &[rt::k(K + 20 /* {thingcap} */).clone(), rt::add(&rt::method(&rt::slice(&v_thing, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_thing, &V::Int(1), &V::None, &V::None)?)?], &[])?, "replace", &[rt::k(K + 19 /* {Thing} */).clone(), rt::add(&rt::method(&rt::slice(&v_thing, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_thing, &V::Int(1), &V::None, &V::None)?)?], &[])?, "replace", &[rt::k(K + 21 /* {thing} */).clone(), v_thing.clone()], &[])?;
    }
    return Ok(rt::add(&rt::method(&rt::slice(&v_said, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?);
}
static SIG__fill: rt::Sig = rt::Sig { name: "_fill", params: &["frame", "person", "thing"], positional: 3, vararg: false, kwarg: false };

/// One of the ways to say it, not the same one twice while the others are unused.
pub fn _vary(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_options = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = a[2].clone();
    let _ = rt::import_from(crate::compose::ID, "pick")?;
    return Ok(crate::compose::pick(&[v_options.clone(), v_memory.clone(), v_line.clone()])?);
}
static SIG__vary: rt::Sig = rt::Sig { name: "_vary", params: &["options", "memory", "line"], positional: 3, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_person_pronouns, rt::import_from(crate::compose::remark::ID, "person_pronouns")?);
    rt::gset(n::G_relations, rt::import_from(crate::memory::ID, "relations")?);
    rt::gset(n::G_LEAD, rt::k(K + 22).clone());
    rt::gset(n::G_PERSON, rt::k(K + 23).clone());
    rt::gset(n::G_DISLIKE, rt::k(K + 24).clone());
    rt::gset(n::G_LIKES, rt::k(K + 25).clone());
    rt::gset(n::G_FEELING, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_LEAD, "LEAD")?, &rt::g_checked(n::G_PERSON, "PERSON")?)?, rt::k(K + 26))?, &rt::g_checked(n::G_DISLIKE, "DISLIKE")?)?, rt::k(K + 27 /* | */))?, &rt::g_checked(n::G_LIKES, "LIKES")?)?, rt::k(K + 28 /* )\\s+(?P<thing>.+?)\\s*[.!]*$ */))?, &V::Int(2))?);
    rt::gset(n::G_A_THING, rt::pattern(rt::k(K + 29), &V::Int(2))?);
    rt::gset(n::G_POINTS_BACK, rt::pattern(rt::k(K + 30), &V::Int(2))?);
    rt::gset(n::G_ASKING, rt::pattern(rt::k(K + 31), &V::Int(2))?);
    rt::gset(n::G_DEFINITE, rt::pattern(rt::k(K + 32 /* ^(?:the|his|her|their|its|my|our|this|that|these|those)\\s+ */), &V::Int(2))?);
    rt::gset(n::G_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 33))?], &[])?);
    rt::gset(n::G_WITH_THING, rt::k(K + 34).clone());
    rt::gset(n::G_WITHOUT_THING, rt::k(K + 35).clone());
    rt::gset(n::G__the_last_person, rt::def(&SIG__the_last_person, vec![], self::_the_last_person));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![], self::reply_for));
    rt::gset(n::G__says_something, rt::def(&SIG__says_something, vec![], self::_says_something));
    rt::gset(n::G__an_earlier_turn, rt::def(&SIG__an_earlier_turn, vec![], self::_an_earlier_turn));
    rt::gset(n::G__fill, rt::def(&SIG__fill, vec![], self::_fill));
    rt::gset(n::G__vary, rt::def(&SIG__vary, vec![V::Undef, V::Undef, rt::k(K + 0 /*  */).clone()], self::_vary));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
