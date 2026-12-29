//! Generated from `bot/memory/dream.py` by tools/py2rs.py.
//!
//! The reading of a line that is about a dream, and the scene the dream was made of.
//!
//! A dream is a scene rather than an event, and the words of one are the words of the real thing:
//!
//!     i dreamt my dad died              the loss composer offered sympathy for a death
//!     i keep dreaming my teeth fall out a child's milk teeth were explained
//!     i had a dream my house was on fire  "ugh, that's a lot to carry"
//!
//! One reading serves all three, because the only thing that separates a dream from the event is the
//! frame around it - `dreamt`, `dreamed`, `i had a dream`, `i keep dreaming`. It is here rather than
//! in one module because three readers need it: `bot/modules/dreams.py` answers the dream,
//! `bot/compose/loss.py` has to stand down when the death is inside one, and the knowledge entries
//! have to stand down when the tooth or the fire is inside one.
//!
//! The frame is read the way the sentence is built: the dream verb comes *before* the scene it is
//! about, and the speaker is in it. That is what keeps two other lines out:
//!
//!     my dad died and i dreamt about him      the death is real, and it came first
//!     why do we dream / what do dreams mean   nobody in the line is dreaming

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 313;
const K: u32 = 57024;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 25088;
    pub const G_DREAM: u32 = 25089;
    pub const G_FIRST_PERSON: u32 = 25090;
    pub const G_NAMED_A_NIGHTMARE: u32 = 25091;
    pub const G_A_WISH: u32 = 25092;
    pub const G_A_WISH_TO_BE_GONE: u32 = 25093;
    pub const G_DREAM_VERB: u32 = 25094;
    pub const G_A_SAID_WISH: u32 = 25095;
    pub const G_A_DREAM_AHEAD: u32 = 25096;
    pub const G_A_SCENE_OF_NOTHING: u32 = 25097;
    pub const G_the_scene: u32 = 25098;
    pub const G_named: u32 = 25099;
    pub const G_dreamed_before: u32 = 25100;
    pub const G_SETTLED_IT: u32 = 25101;
    pub const G_DREAM_NAMED: u32 = 25102;
    pub const G_DREAM_NAMED_LOOSE: u32 = 25103;
    pub const G_DREAM_IS_HAPPENING_NOW: u32 = 25104;
    pub const G_told_in_the_turn_before: u32 = 25105;
    pub const G_told_as_a_dream: u32 = 25106;
    pub const G_a_dream_is_not_happening: u32 = 25107;
    pub const G_A_DEATH_BEFORE_THE_DREAM: u32 = 25108;
    pub const G_a_death_came_first: u32 = 25109;
}


/// What the dream was about, or None when the line is not a dream somebody had.
pub fn the_scene(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_found = V::Undef;
    let mut v_before = V::Undef;
    let mut v_scene = V::Undef;
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1 = v_line.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_text) || rt::gt(&V::int(rt::len(&v_text)?), &V::Int(400))?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_NAMED_A_NIGHTMARE), "search", &[v_text.clone()], &[])?) {
        return Ok(V::None);
    }
    v_found = rt::method(&rt::g(n::G_DREAM), "search", &[v_text.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    v_before = rt::slice(&v_text, &V::None, &rt::method(&v_found, "start", &[], &[])?, &V::None)?;
    if !rt::truthy(&rt::method(&rt::g(n::G_FIRST_PERSON), "search", &[v_before.clone()], &[])?) {
        return Ok(V::None);
    }
    v_scene = rt::method(&rt::slice(&v_text, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?, "strip", &[rt::k(K + 2 /*  ,.:;!- */).clone()], &[])?;
    if (rt::truthy(&rt::method(&rt::g(n::G_A_WISH), "search", &[v_text.clone()], &[])?) || rt::contains(&v_scene, rt::k(K + 3 /* one day */))? || rt::truthy(&rt::method(&rt::g(n::G_A_SCENE_OF_NOTHING), "match", &[v_scene.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_WISH_TO_BE_GONE), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_SAID_WISH), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_DREAM_AHEAD), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_DREAM_VERB), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    return Ok({ let o2 = v_scene.clone(); if rt::truthy(&o2) { o2 } else { V::None } });
}
static SIG_the_scene: rt::Sig = rt::Sig { name: "the_scene", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the line is a dream the speaker had, so a reader of the scene stands down.
pub fn named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    return Ok(V::Bool(!rt::is_none(&self::the_scene(&[v_line.clone()])?)));
}
static SIG_named: rt::Sig = rt::Sig { name: "named", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when `pattern` is found inside the dream and not before it.
///
/// `i dreamt my dad died` is a dream; `my dad died and i dreamt about him` is a death with a
/// dream after it, and the death is what the line is for.
pub fn dreamed_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_pattern = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_scene = V::Undef;
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o3 = v_line.clone(); if rt::truthy(&o3) { o3 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    v_scene = self::the_scene(&[v_text.clone()])?;
    if (rt::is_none(&v_scene) || !rt::truthy(&rt::method(&v_pattern, "search", &[v_scene.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&v_pattern, "search", &[rt::slice(&v_text, &V::None, &rt::method(&v_text, "find", &[v_scene.clone()], &[])?, &V::None)?], &[])?)));
}
static SIG_dreamed_before: rt::Sig = rt::Sig { name: "dreamed_before", params: &["line", "pattern"], positional: 2, vararg: false, kwarg: false };

/// True when the turn just before this one was a dream, so a line can be about that dream.
///
/// A follow-up that settles it names no frame of its own - "hes fine its just a dream" - and
/// every reader of `SETTLED_IT` has to know that the dream is in the turn before, not in the
/// line. One reading in one place: `bot/modules/dreams.py` takes the turn and
/// `bot/compose/loss.py` stands down, both by asking this.
pub fn told_in_the_turn_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&{ let o5 = v_memory.clone(); if rt::truthy(&o5) { o5 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* turns */))? } else { V::None };
    if !(rt::isa(&v_turns, &[B::list]) && rt::truthy(&v_turns) && rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict])) {
        return Ok(V::Bool(false));
    }
    v_last = rt::index(&v_turns, &V::Int(-1))?;
    if rt::eq_str(&rt::str(&{ let o6 = rt::get(&v_last, rt::k(K + 6 /* module */))?; if rt::truthy(&o6) { o6 } else { rt::k(K + 1 /*  */).clone() } }), "dreams") {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::is_none(&self::the_scene(&[rt::str(&{ let o7 = rt::get(&v_last, rt::k(K + 7 /* user */))?; if rt::truthy(&o7) { o7 } else { rt::k(K + 1 /*  */).clone() } })])?)));
}
static SIG_told_in_the_turn_before: rt::Sig = rt::Sig { name: "told_in_the_turn_before", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the line tells a dream of its own and nothing in it says the room has it.
///
/// What a knowledge entry stands down for: "i had a bad dream last night" names no scene and the
/// sleep entry is the answer to it, and "i dreamt my baby stopped breathing and shes not
/// breathing now" is the room, so neither stands anything down.
pub fn told_as_a_dream(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    return Ok({ let o8 = self::named(&[v_line.clone()])?; if !rt::truthy(&o8) { o8 } else { self::a_dream_is_not_happening(&[v_line.clone()])? } });
}
static SIG_told_as_a_dream: rt::Sig = rt::Sig { name: "told_as_a_dream", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the line is about a dream and nothing in it says it is happening now.
pub fn a_dream_is_not_happening(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_text = V::Undef;
    if !rt::truthy(&v_line) {
        return Ok(V::Bool(false));
    }
    v_text = rt::str(&v_line);
    if !(rt::truthy(&rt::method(&rt::g(n::G_DREAM_NAMED), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_DREAM_NAMED_LOOSE), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_WISH_TO_BE_GONE), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_SAID_WISH), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_DREAM_AHEAD), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_DREAM_VERB), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_DREAM_IS_HAPPENING_NOW), "search", &[v_text.clone()], &[])?)));
}
static SIG_a_dream_is_not_happening: rt::Sig = rt::Sig { name: "a_dream_is_not_happening", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the line names a death before it names a dream.
pub fn a_death_came_first(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_DEATH_BEFORE_THE_DREAM), "search", &[rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o9 = v_line.clone(); if rt::truthy(&o9) { o9 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?], &[])?)));
}
static SIG_a_death_came_first: rt::Sig = rt::Sig { name: "a_death_came_first", params: &["line"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_DREAM, rt::pattern(rt::k(K + 8 /* \\b(dreamt|dreamed|dreaming|dream|dreams)\\b */), &V::Int(0))?);
    rt::gset(n::G_FIRST_PERSON, rt::pattern(rt::k(K + 9 /* \\b(?:i|im|i'm|ive|i've|id|i'd|my|me)\\b */), &V::Int(0))?);
    rt::gset(n::G_NAMED_A_NIGHTMARE, rt::pattern(rt::k(K + 10), &V::Int(0))?);
    rt::gset(n::G_A_WISH, rt::pattern(rt::k(K + 11), &V::Int(0))?);
    rt::gset(n::G_A_WISH_TO_BE_GONE, rt::pattern(rt::k(K + 12), &V::Int(2))?);
    rt::gset(n::G_DREAM_VERB, rt::pattern(rt::k(K + 13 /* \\b(?:dreamt|dreamed|dreaming)\\b */), &V::Int(0))?);
    rt::gset(n::G_A_SAID_WISH, rt::pattern(rt::k(K + 14), &V::Int(2))?);
    rt::gset(n::G_A_DREAM_AHEAD, rt::pattern(rt::k(K + 15), &V::Int(0))?);
    rt::gset(n::G_A_SCENE_OF_NOTHING, rt::pattern(rt::k(K + 16 /* ^(?:about\\s+)?(?:it|that|this|him|her|them|one)?$ */), &V::Int(0))?);
    rt::gset(n::G_the_scene, rt::def(&SIG_the_scene, vec![], self::the_scene));
    rt::gset(n::G_named, rt::def(&SIG_named, vec![], self::named));
    rt::gset(n::G_dreamed_before, rt::def(&SIG_dreamed_before, vec![], self::dreamed_before));
    rt::gset(n::G_SETTLED_IT, rt::pattern(rt::k(K + 17), &V::Int(2))?);
    rt::gset(n::G_DREAM_NAMED, rt::pattern(rt::k(K + 18), &V::Int(2))?);
    rt::gset(n::G_DREAM_NAMED_LOOSE, rt::pattern(rt::k(K + 19), &V::Int(2))?);
    rt::gset(n::G_DREAM_IS_HAPPENING_NOW, rt::pattern(rt::k(K + 20), &V::Int(2))?);
    rt::gset(n::G_told_in_the_turn_before, rt::def(&SIG_told_in_the_turn_before, vec![], self::told_in_the_turn_before));
    rt::gset(n::G_told_as_a_dream, rt::def(&SIG_told_as_a_dream, vec![], self::told_as_a_dream));
    rt::gset(n::G_a_dream_is_not_happening, rt::def(&SIG_a_dream_is_not_happening, vec![], self::a_dream_is_not_happening));
    rt::gset(n::G_A_DEATH_BEFORE_THE_DREAM, rt::pattern(rt::k(K + 21), &V::Int(2))?);
    rt::gset(n::G_a_death_came_first, rt::def(&SIG_a_death_came_first, vec![], self::a_death_came_first));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
