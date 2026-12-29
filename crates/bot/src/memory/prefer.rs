//! Generated from `bot/memory/prefer.py` by tools/py2rs.py.
//!
//! A taste named on the next line is a request for more of it, in the thing on the table.
//!
//!     what should i watch tonight / i like sci fi      -> the science fiction films
//!     any good books / i like crime                    -> the crime books
//!
//! Both used to be acknowledged and dropped ("Got it - you like sci fi."), because "i like sci fi" on
//! its own names no medium: the knowledge base knows science fiction films and science fiction books,
//! and nothing in the line says which. The medium is in the answer just given, so the line carries it
//! along and the entry that answered the first turn answers this one too.
//!
//! Three things keep it from firing where it should not:
//!
//!   * the answer before it has to have offered choices (two named things to pick between) - "any
//!     good books for my son" is answered with how to read with him, and a taste said next to that is
//!     not asking for a list of books;
//!   * a taste with nothing on the table is a fact about the person ("i like crime" on its own), and
//!     stays one;
//!   * a taste said twice running is served once (the second one would hand the same list back);
//!   * the answer it reaches has to say something new, which is checked where the answer is made
//!     (`bot/modules/answers.py`, `_same_as_the_last_answer`), because an entry with no picks for
//!     that taste hands the same list back and the person hears what they have just heard.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 356;
const K: u32 = 60345;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 27639;
    pub const G_TASTE: u32 = 27640;
    pub const G_WANTS: u32 = 27641;
    pub const G_SOMETHING: u32 = 27642;
    pub const G__VAGUE_LEAD: u32 = 27643;
    pub const G__ASKS_SOMETHING: u32 = 27644;
    pub const G_REFUSED: u32 = 27645;
    pub const G_MEDIUM: u32 = 27646;
    pub const G__TITLE: u32 = 27647;
    pub const G__LEAD: u32 = 27648;
    pub const G_POINTS_BACK: u32 = 27649;
    pub const G_MOST_WORDS: u32 = 27650;
    pub const G__offered_choices: u32 = 27651;
    pub const G__said_the_medium: u32 = 27652;
    pub const G__last_turn: u32 = 27653;
    pub const G__taste: u32 = 27654;
    pub const G_MEDIUM_WORDS: u32 = 27655;
    pub const G_about_the_medium: u32 = 27656;
    pub const G_served_already: u32 = 27657;
    pub const G_follow_up: u32 = 27658;
}


/// Whether the answer named things to choose between ("*Groundhog Day*, *Knives Out* ...").
pub fn _offered_choices(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    return Ok(V::Bool(rt::ge(&V::int(rt::len(&rt::method(&rt::g(n::G__TITLE), "findall", &[rt::str(&{ let o1 = v_reply.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)?), &V::Int(2))?));
}
static SIG__offered_choices: rt::Sig = rt::Sig { name: "_offered_choices", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// The medium a line is about ("books", "films"), or "" - the earliest one named.
pub fn _said_the_medium(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_best = V::Undef;
    let mut v_at = V::Undef;
    let mut v_medium = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_found = V::Undef;
    v_low = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o2 = v_said.clone(); if rt::truthy(&o2) { o2 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_low) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    let p3_0 = rt::k(K + 0 /*  */).clone();
    let p3_1 = V::None;
    v_best = p3_0;
    v_at = p3_1;
    'l5: for x4 in rt::iter(&rt::g(n::G_MEDIUM))? {
        let w6 = x4;
        let u6 = rt::unpack(&w6, 2)?;
        v_medium = u6[0].clone();
        v_pattern = u6[1].clone();
        v_found = rt::method(&v_pattern, "search", &[v_low.clone()], &[])?;
        if (rt::truthy(&v_found) && (rt::is_none(&v_at) || rt::lt(&rt::method(&v_found, "start", &[], &[])?, &v_at)?)) {
            let p7_0 = v_medium.clone();
            let p7_1 = rt::method(&v_found, "start", &[], &[])?;
            v_best = p7_0;
            v_at = p7_1;
        }
    }
    return Ok(v_best.clone());
}
static SIG__said_the_medium: rt::Sig = rt::Sig { name: "_said_the_medium", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// What was asked and what was answered, which is where the medium is written.
pub fn _last_turn(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    v_turns = V::list({ let mut l8: Vec<V> = Vec::new();
    for x9 in rt::iter(&{ let o10 = rt::get(&{ let o12 = v_memory.clone(); if rt::truthy(&o12) { o12 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* turns */))?; if rt::truthy(&o10) { o10 } else { V::list(vec![]) } })? {
    let v_t = x9;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l8.push(v_t.clone());
    }
l8 });
    if !rt::truthy(&v_turns) {
        return Ok(rt::k(K + 3).clone());
    }
    return Ok(V::tuple(vec![rt::str(&{ let o13 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 4 /* user */))?; if rt::truthy(&o13) { o13 } else { rt::k(K + 0 /*  */).clone() } }), rt::str(&{ let o14 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 5 /* bot */))?; if rt::truthy(&o14) { o14 } else { rt::k(K + 0 /*  */).clone() } })]));
}
static SIG__last_turn: rt::Sig = rt::Sig { name: "_last_turn", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// What they like, in a few words, or "" when the line is not only a taste.
pub fn _taste(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_taste = V::Undef;
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    v_said = rt::method(&rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o15 = v_text.clone(); if rt::truthy(&o15) { o15 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?, "strip", &[rt::k(K + 6 /*  .,!? */).clone()], &[])?;
    if (!rt::truthy(&v_said) || rt::gt(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(8))?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__ASKS_SOMETHING), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_found = { let o17 = rt::method(&rt::g(n::G_TASTE), "match", &[v_said.clone()], &[])?; if rt::truthy(&o17) { o17 } else { { let o16 = rt::method(&rt::g(n::G_WANTS), "match", &[v_said.clone()], &[])?; if rt::truthy(&o16) { o16 } else { rt::method(&rt::g(n::G_SOMETHING), "match", &[v_said.clone()], &[])? } } } };
    if !rt::truthy(&v_found) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_taste = rt::method(&rt::method(&v_found, "group", &[V::Int(1)], &[])?, "strip", &[rt::k(K + 6 /*  .,!? */).clone()], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G_REFUSED), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    'l18: loop {
        if !rt::truthy(&rt::method(&rt::g(n::G__LEAD), "match", &[v_taste.clone()], &[])?) { break 'l18; }
        v_taste = rt::method(&rt::g(n::G__LEAD), "sub", &[rt::k(K + 0 /*  */).clone(), v_taste.clone()], &[])?;
    }
    'l19: loop {
        if !rt::truthy(&rt::method(&rt::g(n::G__VAGUE_LEAD), "match", &[v_taste.clone()], &[])?) { break 'l19; }
        v_taste = rt::method(&rt::g(n::G__VAGUE_LEAD), "sub", &[rt::k(K + 0 /*  */).clone(), v_taste.clone()], &[])?;
    }
    v_words = V::list({ let mut l20: Vec<V> = Vec::new();
    for x21 in rt::iter(&rt::split(&v_taste)?)? {
    let v_w = x21;
    if !rt::truthy(&v_w) { continue; }
    l20.push(v_w.clone());
    }
l20 });
    if (!rt::truthy(&v_words) || rt::gt(&V::int(rt::len(&v_words)?), &rt::g(n::G_MOST_WORDS))?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    'l23: for x22 in rt::iter(&v_words)? {
        v_word = x22;
        if rt::contains(&rt::g(n::G_POINTS_BACK), &v_word)? {
            return Ok(rt::k(K + 0 /*  */).clone());
        }
    }
    if rt::truthy(&self::_said_the_medium(&[v_taste.clone()])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(v_taste.clone());
}
static SIG__taste: rt::Sig = rt::Sig { name: "_taste", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether the answer a taste bought is about the medium the taste was put in.
///
/// True when there is no medium to check against, so the caller's own guards decide.
pub fn about_the_medium(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_asked = V::Undef;
    let mut v_answered = V::Undef;
    let mut v_medium = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_said = V::Undef;
    let w24 = self::_last_turn(&[v_memory.clone()])?;
    let u24 = rt::unpack(&w24, 2)?;
    v_asked = u24[0].clone();
    v_answered = u24[1].clone();
    v_medium = { let o25 = self::_said_the_medium(&[v_asked.clone()])?; if rt::truthy(&o25) { o25 } else { self::_said_the_medium(&[v_answered.clone()])? } };
    v_pattern = if rt::truthy(&v_medium) { rt::get(&rt::g(n::G_MEDIUM_WORDS), &v_medium)? } else { V::None };
    if rt::is_none(&v_pattern) {
        return Ok(V::Bool(true));
    }
    v_said = rt::str(&{ let o26 = v_answer.clone(); if rt::truthy(&o26) { o26 } else { rt::k(K + 0 /*  */).clone() } });
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__TITLE), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&v_pattern, "search", &[v_said.clone()], &[])?))));
}
static SIG_about_the_medium: rt::Sig = rt::Sig { name: "about_the_medium", params: &["answer", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when this is the same taste as the last turn, which was already answered with picks.
///
/// "i like sci fi" said twice running is one request, served once: asked again it would reach the
/// same entry and hand the same list back with a "Same as before" in front of it, which is the
/// bot talking at the person. A different taste in the same place ("i like crime" after the sci
/// fi films) has not been served and is not this.
pub fn served_already(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_taste = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_answered = V::Undef;
    v_taste = self::_taste(&[v_text.clone()])?;
    if !rt::truthy(&v_taste) {
        return Ok(V::Bool(false));
    }
    let w27 = self::_last_turn(&[v_memory.clone()])?;
    let u27 = rt::unpack(&w27, 2)?;
    v_asked = u27[0].clone();
    v_answered = u27[1].clone();
    return Ok({ let o28 = V::Bool(rt::eq(&self::_taste(&[v_asked.clone()])?, &v_taste)); if !rt::truthy(&o28) { o28 } else { self::_offered_choices(&[v_answered.clone()])? } });
}
static SIG_served_already: rt::Sig = rt::Sig { name: "served_already", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The ask this line carries ("any good crime books"), or "" when it carries none.
pub fn follow_up(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_taste = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_answered = V::Undef;
    let mut v_medium = V::Undef;
    v_taste = self::_taste(&[v_text.clone()])?;
    if !rt::truthy(&v_taste) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::truthy(&self::served_already(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    let w29 = self::_last_turn(&[v_memory.clone()])?;
    let u29 = rt::unpack(&w29, 2)?;
    v_asked = u29[0].clone();
    v_answered = u29[1].clone();
    if !rt::truthy(&self::_offered_choices(&[v_answered.clone()])?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_medium = { let o30 = self::_said_the_medium(&[v_asked.clone()])?; if rt::truthy(&o30) { o30 } else { self::_said_the_medium(&[v_answered.clone()])? } };
    if !rt::truthy(&v_medium) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(rt::add(&rt::add(&rt::add(rt::k(K + 7 /* any good  */), &v_taste)?, rt::k(K + 1 /*   */))?, &v_medium)?);
}
static SIG_follow_up: rt::Sig = rt::Sig { name: "follow_up", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_TASTE, rt::pattern(rt::k(K + 8), &V::Int(0))?);
    rt::gset(n::G_WANTS, rt::pattern(rt::k(K + 9), &V::Int(2))?);
    rt::gset(n::G_SOMETHING, rt::pattern(rt::k(K + 10 /* ^(?:something|anything)\\s+(\\S.*)$ */), &V::Int(2))?);
    rt::gset(n::G__VAGUE_LEAD, rt::pattern(rt::k(K + 11 /* ^(?:something|anything|some|any|a|an|the)\\s+ */), &V::Int(2))?);
    rt::gset(n::G__ASKS_SOMETHING, rt::pattern(rt::k(K + 12), &V::Int(0))?);
    rt::gset(n::G_REFUSED, rt::pattern(rt::k(K + 13), &V::Int(0))?);
    rt::gset(n::G_MEDIUM, V::tuple(vec![V::tuple(vec![rt::k(K + 14 /* books */).clone(), rt::pattern(rt::k(K + 15), &V::Int(0))?]), V::tuple(vec![rt::k(K + 16 /* films */).clone(), rt::pattern(rt::k(K + 17), &V::Int(0))?])]));
    rt::gset(n::G__TITLE, rt::pattern(rt::k(K + 18 /* \\*[^*\\n]{2,}\\* */), &V::Int(0))?);
    rt::gset(n::G__LEAD, rt::pattern(rt::k(K + 19 /* ^(?:a|an|the|good|nice|great)\\s+ */), &V::Int(0))?);
    rt::gset(n::G_POINTS_BACK, rt::k(K + 20).clone());
    rt::gset(n::G_MOST_WORDS, V::Int(4));
    rt::gset(n::G__offered_choices, rt::def(&SIG__offered_choices, vec![], self::_offered_choices));
    rt::gset(n::G__said_the_medium, rt::def(&SIG__said_the_medium, vec![], self::_said_the_medium));
    rt::gset(n::G__last_turn, rt::def(&SIG__last_turn, vec![], self::_last_turn));
    rt::gset(n::G__taste, rt::def(&SIG__taste, vec![], self::_taste));
    rt::gset(n::G_MEDIUM_WORDS, { let mut d31 = rt::Dict::default();
rt::dict_put(&mut d31, rt::k(K + 14 /* books */).clone(), rt::pattern(rt::k(K + 21), &V::Int(2))?)?;
rt::dict_put(&mut d31, rt::k(K + 16 /* films */).clone(), rt::pattern(rt::k(K + 22), &V::Int(2))?)?;
V::dict(d31) });
    rt::gset(n::G_about_the_medium, rt::def(&SIG_about_the_medium, vec![], self::about_the_medium));
    rt::gset(n::G_served_already, rt::def(&SIG_served_already, vec![], self::served_already));
    rt::gset(n::G_follow_up, rt::def(&SIG_follow_up, vec![], self::follow_up));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
