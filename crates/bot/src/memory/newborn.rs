//! Generated from `bot/memory/newborn.py` by tools/py2rs.py.
//!
//! A new baby in the chat is what the next few lines are about.
//!
//! People tell you the news and then talk about it for a while without naming it again: "my sister
//! had her baby on tuesday", "a girl, 7lb 2oz", then "what should i get them". The store keeps the
//! turns, so a line that names no subject can still be read as being about the baby. This answers one
//! question only - is the chat about a new baby - and leaves what to say to whoever asked.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 339;
const K: u32 = 59687;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 27165;
    pub const G_BABY_WORDS: u32 = 27166;
    pub const G_A_BIRTH: u32 = 27167;
    pub const G_JUST_BORN: u32 = 27168;
    pub const G_A_YEAR: u32 = 27169;
    pub const G_A_BIRTH_WEIGHT: u32 = 27170;
    pub const G_NOT_THE_BABY: u32 = 27171;
    pub const G_HOW_MANY_TURNS: u32 = 27172;
    pub const G__the_lines: u32 = 27173;
    pub const G_the_thread_has_a_new_baby: u32 = 27174;
    pub const G_the_baby_is_new: u32 = 27175;
}


/// The last few turns as words, newest first, without the line being answered.
pub fn _the_lines(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_lines = V::Undef;
    let mut v_current = V::Undef;
    let mut v_record = V::Undef;
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    let mut v_text = V::Undef;
    v_lines = V::list(vec![]);
    v_current = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 0 /* topic */))? } else { V::None };
    if rt::isa(&v_current, &[B::dict]) {
        let _ = rt::method(&v_lines, "append", &[v_current.clone()], &[])?;
    }
    'l3: for x1 in rt::iter(&rt::b(B::reversed, &[rt::slice(&{ let o2 = rt::get(&v_memory, rt::k(K + 1 /* topics */))?; if rt::truthy(&o2) { o2 } else { V::list(vec![]) } }, &rt::neg(&rt::g(n::G_HOW_MANY_TURNS))?, &V::None, &V::None)?], &[])?)? {
        v_record = x1;
        if rt::isa(&v_record, &[B::dict]) {
            let _ = rt::method(&v_lines, "append", &[v_record.clone()], &[])?;
        }
    }
    v_said = V::list(vec![]);
    'l5: for x4 in rt::iter(&v_lines)? {
        v_record = x4;
        v_words = rt::get(&v_record, rt::k(K + 2 /* words */))?;
        v_text = { let o6 = rt::get(&v_record, rt::k(K + 4 /* text */))?; if rt::truthy(&o6) { o6 } else { rt::k(K + 3 /*  */).clone() } };
        let _ = rt::method(&v_said, "append", &[rt::method(rt::k(K + 5 /*   */), "join", &[if (rt::isa(&v_words, &[B::list]) && rt::truthy(&v_words)) { rt::add(&V::list(vec![v_text.clone()]), &rt::b(B::list, &[v_words.clone()], &[])?)? } else { V::list(vec![v_text.clone()]) }], &[])?], &[])?;
    }
    return Ok(v_said.clone());
}
static SIG__the_lines: rt::Sig = rt::Sig { name: "_the_lines", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the last few turns are about a baby arriving.
pub fn the_thread_has_a_new_baby(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_reading = V::Undef;
    let mut v_line = V::Undef;
    let mut v_said = V::Undef;
    let mut v_together = V::Undef;
    let mut v_words = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_line = rt::str(&{ let o9 = rt::get(&v_reading, rt::k(K + 6 /* clean */))?; if rt::truthy(&o9) { o9 } else { { let o8 = rt::get(&v_reading, rt::k(K + 4 /* text */))?; if rt::truthy(&o8) { o8 } else { rt::k(K + 3 /*  */).clone() } } } });
    if (rt::truthy(&v_line) && rt::truthy(&rt::method(&rt::g(n::G_NOT_THE_BABY), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    v_said = self::_the_lines(&[v_memory.clone()])?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    v_together = rt::method(rt::k(K + 5 /*   */), "join", &[v_said.clone()], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G_NOT_THE_BABY), "search", &[v_together.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 7 /* [a-z']+ */).clone(), rt::lower(&v_together)?], &[])?], &[])?;
    if (rt::truthy(&rt::method(&rt::g(n::G_JUST_BORN), "search", &[v_together.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_YEAR), "search", &[v_together.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    if (rt::meets(&v_words, &rt::g(n::G_BABY_WORDS))? && (rt::truthy(&rt::method(&rt::g(n::G_A_BIRTH), "search", &[v_together.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_BIRTH_WEIGHT), "search", &[v_together.clone()], &[])?))) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_BIRTH_WEIGHT), "search", &[v_together.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_A_BIRTH), "search", &[v_together.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG_the_thread_has_a_new_baby: rt::Sig = rt::Sig { name: "the_thread_has_a_new_baby", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the baby in the chat is a newborn, so a present is the newborn kind.
pub fn the_baby_is_new(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    return Ok(self::the_thread_has_a_new_baby(&[v_memory.clone(), v_understood.clone()])?);
}
static SIG_the_baby_is_new: rt::Sig = rt::Sig { name: "the_baby_is_new", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_BABY_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 8))?], &[])?);
    rt::gset(n::G_A_BIRTH, rt::pattern(rt::k(K + 9), &V::Int(2))?);
    rt::gset(n::G_JUST_BORN, rt::pattern(rt::k(K + 10 /* \\bborn\\b */), &V::Int(2))?);
    rt::gset(n::G_A_YEAR, rt::pattern(rt::k(K + 11 /* \\b(?:19|20)\\d\\d\\b */), &V::Int(0))?);
    rt::gset(n::G_A_BIRTH_WEIGHT, rt::pattern(rt::k(K + 12 /* \\b\\d+\\s*(?:lb|lbs|pound|pounds|oz|ounces)\\b */), &V::Int(2))?);
    rt::gset(n::G_NOT_THE_BABY, rt::pattern(rt::k(K + 13 /* \\b(?:puppy|kitten|dog|cat|lamb|calf|chick|seedling|plant)\\b */), &V::Int(2))?);
    rt::gset(n::G_HOW_MANY_TURNS, V::Int(3));
    rt::gset(n::G__the_lines, rt::def(&SIG__the_lines, vec![], self::_the_lines));
    rt::gset(n::G_the_thread_has_a_new_baby, rt::def(&SIG_the_thread_has_a_new_baby, vec![V::Undef, V::None], self::the_thread_has_a_new_baby));
    rt::gset(n::G_the_baby_is_new, rt::def(&SIG_the_baby_is_new, vec![V::Undef, V::None], self::the_baby_is_new));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
