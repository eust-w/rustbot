//! Generated from `bot/modules/familyask.py` by tools/py2rs.py.
//!
//! A question about the bot's own family: there is no family to ask about.
//!
//! People ask the bot about a life of its own the way they would ask a friend - "were your mum and
//! dad there", "have you got any brothers", "what did your dad say", "are your aunt and uncle
//! coming". The bot already has an honest answer for the singular shapes ("do you have kids" gets
//! "No family and no friends of my own - I'm a program"), because those are the shapes an ask was
//! written for. The plural, the past tense and the extended relations were read as questions about
//! the world instead, and went to the search hedge:
//!
//!     > were your mum and dad there
//!     < I don't know enough to answer that honestly. A search should sort you out quickly
//!     > have you got any brothers
//!     < That's beyond what I know well, sorry. Searching for it will turn up better sources
//!     > what did your dad say
//!     < I'm not sure about that one, sorry - I'd rather not guess. A quick search online
//!
//! No search engine knows whether the bot's parents were at anything, and a person being friendly
//! is the last moment to answer with a placeholder.
//!
//! The rule is the one the rest of the bot's own life is read by, said the other way round: a
//! relation is a fact of a life and never a thing of the world, so "your" in front of one is the
//! ask, whatever the verb is and whatever follows it. What keeps the person's own family out is
//! the question: an ask has a question word or an auxiliary at the front, or a question mark at the
//! end. "give your mum a ring", "ask your dad about it" and "i rang your mum yesterday" are about
//! their family and keep their own reading, and so does anything that names a thing of the world
//! ("does your gran want a curry" is the curry's turn, at a priority above this one).
//!
//! The reply names the relation that was asked about, says plainly there is none, and hands the
//! turn back to their family, because that is what the person wanted to talk about (STYLE.md,
//! "Not knowing, honestly": say what you can't do in a few words, then keep going).

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 446;
const K: u32 = 69370;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 35001;
    pub const G_fallback: u32 = 35002;
    pub const G_PRIORITY: u32 = 35003;
    pub const G_ANSWERS: u32 = 35004;
    pub const G__PARENTS: u32 = 35005;
    pub const G__GRANDPARENTS: u32 = 35006;
    pub const G__SIBLINGS: u32 = 35007;
    pub const G__CHILDREN: u32 = 35008;
    pub const G__PARTNER: u32 = 35009;
    pub const G__EXTENDED: u32 = 35010;
    pub const G__FAMILY: u32 = 35011;
    pub const G_CLASSES: u32 = 35012;
    pub const G_RELATION: u32 = 35013;
    pub const G__class: u32 = 35014;
    pub const G__words: u32 = 35015;
    pub const G__word: u32 = 35016;
    pub const G__ALL_RELATIONS: u32 = 35017;
    pub const G_THE_RELATION: u32 = 35018;
    pub const G__LEAD_IN: u32 = 35019;
    pub const G_A_HAVE_RELATION: u32 = 35020;
    pub const G_A_RELATION: u32 = 35021;
    pub const G_HOW_MANY_RELATION: u32 = 35022;
    pub const G_A_QUESTION: u32 = 35023;
    pub const G_AND_ANOTHER: u32 = 35024;
    pub const G_NOT_ABOUT_THE_BOT: u32 = 35025;
    pub const G_NO_ONE: u32 = 35026;
    pub const G__HOW_IT_WENT: u32 = 35027;
    pub const G__THE_PEOPLE: u32 = 35028;
    pub const G_A_PAST_ASK: u32 = 35029;
    pub const G__NO_HAND_BACK: u32 = 35030;
    pub const G_the_relation: u32 = 35031;
    pub const G_the_class: u32 = 35032;
    pub const G_A_CHOICE: u32 = 35033;
    pub const G_is_a_family_ask: u32 = 35034;
    pub const G_reply_for: u32 = 35035;
    pub const G_TAKES_AS_IT_COMES: u32 = 35036;
    pub const G_respond: u32 = 35037;
}


/// The relation the line asks about, echoed as the person wrote it, or None.
///
/// "your mum and dad" comes back as "mum and dad" because that is the pair they asked about.
pub fn the_relation(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_match = V::Undef;
    let mut v_words = V::Undef;
    let mut v_found = V::Undef;
    let mut v_rest = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    v_match = { let o3 = rt::method(&rt::g(n::G_THE_RELATION), "search", &[v_said.clone()], &[])?; if rt::truthy(&o3) { o3 } else { { let o2 = rt::method(&rt::g(n::G_A_HAVE_RELATION), "match", &[v_said.clone()], &[])?; if rt::truthy(&o2) { o2 } else { rt::method(&rt::g(n::G_HOW_MANY_RELATION), "match", &[v_said.clone()], &[])? } } } };
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_words = V::list({ let mut l4: Vec<V> = Vec::new();
    for x5 in rt::iter(&rt::split(&rt::method(&v_match, "group", &[V::Int(0)], &[])?)?)? {
    let v_w = x5;
    l4.push(rt::method(&rt::lower(&v_w)?, "strip", &[rt::k(K + 2 /* ,.' */).clone()], &[])?);
    }
l4 });
    v_found = V::list({ let mut l6: Vec<V> = Vec::new();
    for x7 in rt::iter(&v_words)? {
    let v_w = x7;
    if !rt::contains(&rt::g(n::G_RELATION), &v_w)? { continue; }
    l6.push(v_w.clone());
    }
l6 });
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_AND_ANOTHER), "search", &[rt::slice(&v_said, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?], &[])?) {
        v_rest = rt::method(&rt::g(n::G_A_RELATION), "search", &[rt::slice(&v_said, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?], &[])?;
        if (rt::truthy(&v_rest) && !rt::eq(&rt::lower(&rt::method(&v_rest, "group", &[V::Int(0)], &[])?)?, &rt::index(&v_found, &V::Int(0))?)) {
            return Ok(rt::add(&rt::add(&rt::index(&v_found, &V::Int(0))?, rt::k(K + 3 /*  and  */))?, &rt::lower(&rt::method(&v_rest, "group", &[V::Int(0)], &[])?)?)?);
        }
    }
    return Ok(rt::index(&v_found, &V::Int(0))?);
}
static SIG_the_relation: rt::Sig = rt::Sig { name: "the_relation", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Which class of relation the line named; "family" when it names none in particular.
pub fn the_class(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_match = V::Undef;
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o8 = v_text.clone(); if rt::truthy(&o8) { o8 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    v_match = { let o10 = rt::method(&rt::g(n::G_THE_RELATION), "search", &[v_said.clone()], &[])?; if rt::truthy(&o10) { o10 } else { { let o9 = rt::method(&rt::g(n::G_A_HAVE_RELATION), "match", &[v_said.clone()], &[])?; if rt::truthy(&o9) { o9 } else { rt::method(&rt::g(n::G_HOW_MANY_RELATION), "match", &[v_said.clone()], &[])? } } } };
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_words = V::list({ let mut l11: Vec<V> = Vec::new();
    for x12 in rt::iter(&rt::split(&rt::method(&v_match, "group", &[V::Int(0)], &[])?)?)? {
    let v_w = x12;
    l11.push(rt::method(&rt::lower(&v_w)?, "strip", &[rt::k(K + 2 /* ,.' */).clone()], &[])?);
    }
l11 });
    'l14: for x13 in rt::iter(&v_words)? {
        v_word = x13;
        if rt::contains(&rt::g(n::G_RELATION), &v_word)? {
            return Ok(rt::index(&rt::g(n::G_RELATION), &v_word)?);
        }
    }
    return Ok(V::None);
}
static SIG_the_class: rt::Sig = rt::Sig { name: "the_class", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks the bot about a relation of its own, and asks at all.
pub fn is_a_family_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o15 = v_text.clone(); if rt::truthy(&o15) { o15 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G_THE_RELATION), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_HAVE_RELATION), "match", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_HOW_MANY_RELATION), "match", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_NOT_ABOUT_THE_BOT), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_CHOICE), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_A_QUESTION), "match", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_HAVE_RELATION), "match", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_HOW_MANY_RELATION), "match", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&v_said, "endswith", &[rt::k(K + 4 /* ? */).clone()], &[])?))));
}
static SIG_is_a_family_ask: rt::Sig = rt::Sig { name: "is_a_family_ask", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The honest answer to a question about the bot's own family, or None.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_told = V::Undef;
    let mut v_said_of = V::Undef;
    let mut v_seed = V::Undef;
    let mut v_honest = V::Undef;
    if !rt::truthy(&self::is_a_family_ask(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o16 = v_text.clone(); if rt::truthy(&o16) { o16 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    v_kind = { let o17 = self::the_class(&[v_said.clone()])?; if rt::truthy(&o17) { o17 } else { rt::k(K + 5 /* family */).clone() } };
    v_told = rt::index(&rt::g(n::G_NO_ONE), &v_kind)?;
    v_said_of = if rt::truthy(&rt::method(&rt::g(n::G_A_PAST_ASK), "search", &[v_said.clone()], &[])?) { rt::g(n::G__HOW_IT_WENT) } else { rt::g(n::G__THE_PEOPLE) };
    v_seed = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o18 = v_text.clone(); if rt::truthy(&o18) { o18 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    v_honest = crate::compose::pick(&[v_told.clone(), { let o20 = v_memory.clone(); if rt::truthy(&o20) { o20 } else { V::dict(rt::Dict::default()) } }, v_seed.clone()])?;
    if rt::truthy(&rt::method(&rt::g(n::G__NO_HAND_BACK), "search", &[v_said.clone()], &[])?) {
        return Ok(v_honest.clone());
    }
    return Ok(rt::add(&rt::add(&v_honest, rt::k(K + 0 /*   */))?, &crate::compose::pick(&[v_said_of.clone(), { let o22 = v_memory.clone(); if rt::truthy(&o22) { o22 } else { V::dict(rt::Dict::default()) } }, v_seed.clone()])?)?);
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// A question about the bot's own family is this module's line whole.
///
/// Nobody else can answer it: the knowledge base has nothing about a program's parents, and its
/// topic entries read the words of the line ("strangers", "curry") and answer a different
/// question. The reading is the same one `respond` makes, so a line this module would not answer
/// is not claimed either.
pub fn TAKES_AS_IT_COMES(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    return Ok(self::is_a_family_ask(&[v_text.clone()])?);
}
static SIG_TAKES_AS_IT_COMES: rt::Sig = rt::Sig { name: "TAKES_AS_IT_COMES", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The line a question about the bot's family gets; None for every other line.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    if !rt::isa(&v_memory, &[B::dict]) {
        v_memory = V::dict(rt::Dict::default());
    }
    return Ok(self::reply_for(&[v_text.clone(), v_memory.clone()])?);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_fallback, rt::import_from(crate::compose::ID, "fallback")?);
    rt::gset(n::G_PRIORITY, V::Int(1100));
    rt::gset(n::G_ANSWERS, rt::k(K + 6).clone());
    rt::gset(n::G__PARENTS, rt::k(K + 7).clone());
    rt::gset(n::G__GRANDPARENTS, rt::k(K + 8).clone());
    rt::gset(n::G__SIBLINGS, rt::k(K + 9).clone());
    rt::gset(n::G__CHILDREN, rt::k(K + 10).clone());
    rt::gset(n::G__PARTNER, rt::k(K + 11).clone());
    rt::gset(n::G__EXTENDED, rt::k(K + 12).clone());
    rt::gset(n::G__FAMILY, rt::k(K + 13).clone());
    rt::gset(n::G_CLASSES, V::tuple(vec![V::tuple(vec![rt::k(K + 14 /* grandparent */).clone(), rt::g_checked(n::G__GRANDPARENTS, "_GRANDPARENTS")?]), V::tuple(vec![rt::k(K + 15 /* parent */).clone(), rt::g_checked(n::G__PARENTS, "_PARENTS")?]), V::tuple(vec![rt::k(K + 16 /* sibling */).clone(), rt::g_checked(n::G__SIBLINGS, "_SIBLINGS")?]), V::tuple(vec![rt::k(K + 17 /* child */).clone(), rt::g_checked(n::G__CHILDREN, "_CHILDREN")?]), V::tuple(vec![rt::k(K + 18 /* partner */).clone(), rt::g_checked(n::G__PARTNER, "_PARTNER")?]), V::tuple(vec![rt::k(K + 19 /* extended */).clone(), rt::g_checked(n::G__EXTENDED, "_EXTENDED")?]), V::tuple(vec![rt::k(K + 5 /* family */).clone(), rt::g_checked(n::G__FAMILY, "_FAMILY")?])]));
    rt::gset(n::G_RELATION, V::dict(rt::Dict::default()));
    'l26: for x25 in rt::iter(&rt::g_checked(n::G_CLASSES, "CLASSES")?)? {
        let w27 = x25;
        let u27 = rt::unpack(&w27, 2)?;
        rt::gset(n::G__class, u27[0].clone());
        rt::gset(n::G__words, u27[1].clone());
        'l29: for x28 in rt::iter(&rt::g_checked(n::G__words, "_words")?)? {
            rt::gset(n::G__word, x28);
            let w30 = rt::g_checked(n::G__class, "_class")?;
            rt::set_index(&rt::g_checked(n::G_RELATION, "RELATION")?, &rt::g_checked(n::G__word, "_word")?, w30)?;
        }
    }
    rt::gset(n::G__ALL_RELATIONS, rt::b(B::sorted, &[rt::g_checked(n::G_RELATION, "RELATION")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?);
    rt::gset(n::G_THE_RELATION, rt::pattern(&rt::add(&rt::add(rt::k(K + 20 /* \\b(?:your|ur|yours|you're|youre)\\s+(?:\\w+\\s+){0,2}?(?: */), &rt::join(rt::k(K + 21 /* | */), { let mut l31: Vec<V> = Vec::new();
    for x32 in rt::iter(&rt::g_checked(n::G__ALL_RELATIONS, "_ALL_RELATIONS")?)? {
    let v_w = x32;
    l31.push(rt::b(B::re_escape, &[v_w.clone()], &[])?);
    }
l31 })?)?, rt::k(K + 22 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G__LEAD_IN, rt::k(K + 23).clone());
    rt::gset(n::G_A_HAVE_RELATION, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 24 /* ^ */), &rt::g_checked(n::G__LEAD_IN, "_LEAD_IN")?)?, rt::k(K + 25))?, &rt::join(rt::k(K + 21 /* | */), { let mut l33: Vec<V> = Vec::new();
    for x34 in rt::iter(&rt::g_checked(n::G__ALL_RELATIONS, "_ALL_RELATIONS")?)? {
    let v_w = x34;
    l33.push(rt::b(B::re_escape, &[v_w.clone()], &[])?);
    }
l33 })?)?, rt::k(K + 22 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G_A_RELATION, rt::pattern(&rt::add(&rt::add(rt::k(K + 26 /* \\b(?: */), &rt::join(rt::k(K + 21 /* | */), { let mut l35: Vec<V> = Vec::new();
    for x36 in rt::iter(&rt::g_checked(n::G__ALL_RELATIONS, "_ALL_RELATIONS")?)? {
    let v_w = x36;
    l35.push(rt::b(B::re_escape, &[v_w.clone()], &[])?);
    }
l35 })?)?, rt::k(K + 22 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G_HOW_MANY_RELATION, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 24 /* ^ */), &rt::g_checked(n::G__LEAD_IN, "_LEAD_IN")?)?, rt::k(K + 27 /* how many\\s+(?:\\w+\\s+){0,2}?(?: */))?, &rt::join(rt::k(K + 21 /* | */), { let mut l37: Vec<V> = Vec::new();
    for x38 in rt::iter(&rt::g_checked(n::G__ALL_RELATIONS, "_ALL_RELATIONS")?)? {
    let v_w = x38;
    l37.push(rt::b(B::re_escape, &[v_w.clone()], &[])?);
    }
l37 })?)?, rt::k(K + 28 /* )\\b[\\w\\s,']*\\b(?:you|u|ya)\\b */))?, &V::Int(2))?);
    rt::gset(n::G_A_QUESTION, rt::pattern(&rt::add(&rt::add(rt::k(K + 24 /* ^ */), &rt::g_checked(n::G__LEAD_IN, "_LEAD_IN")?)?, rt::k(K + 29))?, &V::Int(2))?);
    rt::gset(n::G_AND_ANOTHER, rt::pattern(rt::k(K + 30 /* \\band\\b\\s+(?:your|ur)\\s+\\w+ */), &V::Int(2))?);
    rt::gset(n::G_NOT_ABOUT_THE_BOT, rt::pattern(&rt::add(&rt::add(rt::k(K + 31 /* \\b(?:my|our|his|her|their)\\s+(?: */), &rt::join(rt::k(K + 21 /* | */), { let mut l39: Vec<V> = Vec::new();
    for x40 in rt::iter(&rt::g_checked(n::G__ALL_RELATIONS, "_ALL_RELATIONS")?)? {
    let v_w = x40;
    l39.push(rt::b(B::re_escape, &[v_w.clone()], &[])?);
    }
l39 })?)?, rt::k(K + 22 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G_NO_ONE, rt::k(K + 32).clone());
    rt::gset(n::G__HOW_IT_WENT, rt::k(K + 33).clone());
    rt::gset(n::G__THE_PEOPLE, rt::k(K + 34).clone());
    rt::gset(n::G_A_PAST_ASK, rt::pattern(rt::k(K + 35), &V::Int(2))?);
    rt::gset(n::G__NO_HAND_BACK, rt::pattern(rt::k(K + 36 /* \\b(?:think|feel|felt|mind|care|miss|lonely|sorry|upset)\\b */), &V::Int(2))?);
    rt::gset(n::G_the_relation, rt::def(&SIG_the_relation, vec![], self::the_relation));
    rt::gset(n::G_the_class, rt::def(&SIG_the_class, vec![], self::the_class));
    rt::gset(n::G_A_CHOICE, rt::pattern(&rt::add(&rt::add(rt::k(K + 37), &rt::join(rt::k(K + 21 /* | */), { let mut l41: Vec<V> = Vec::new();
    for x42 in rt::iter(&rt::g_checked(n::G__ALL_RELATIONS, "_ALL_RELATIONS")?)? {
    let v_w = x42;
    l41.push(rt::b(B::re_escape, &[v_w.clone()], &[])?);
    }
l41 })?)?, rt::k(K + 38 /* )\\b)\\w+ */))?, &V::Int(2))?);
    rt::gset(n::G_is_a_family_ask, rt::def(&SIG_is_a_family_ask, vec![], self::is_a_family_ask));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![V::Undef, V::None], self::reply_for));
    rt::gset(n::G_TAKES_AS_IT_COMES, rt::def(&SIG_TAKES_AS_IT_COMES, vec![], self::TAKES_AS_IT_COMES));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
