//! Generated from `bot/modules/a_figure_beside_the_state.py` by tools/py2rs.py.
//!
//! A bare figure of heat said beside how a person feels.
//!
//! "its 20 degrees and im freezing" holds two halves: a figure of heat with nothing else around it,
//! and a person saying how they are. The figure is the weather or the room, and the state is the
//! person's, so what a friend does is one practical thing and one question about the situation.
//!
//! The engine already reads the warmth of the person (`understood["warmth"]`), and the composer
//! already has the pools for a body state - but only for a line that is the state and nothing else
//! ("im cold"). A figure in front of the state is what the two readings disagree about: the knowledge
//! base reads the figure as a subject ("Water freezes at 0C (32F)", and with a room named "A degree
//! passes at 40% in most UK universities"), and it still holds the turn because a card that matched a
//! word outranks the composer's pool. So the reading is done here, before the knowledge base: take the
//! bare figure out of the line, and ask the composer's own reader whether what is left is a body state.
//! That is the whole of the rule, and it needs no list of the substances a figure can be about:
//!
//! * "its 20 degrees and im freezing" -> "and im freezing" -> cold -> the warm pool;
//! * "im freezing, its 20 degrees" -> "im freezing" -> cold;
//! * "its 30 degrees and im boiling" -> "and im boiling" -> hot -> the cool pool;
//! * "its 20 degrees and im hungry" -> hungry;
//! * but "the office is 20 degrees and im freezing" leaves "the office is and im freezing", and a
//!   room named is the heating answer's, so this passes;
//! * "what temperature does water freeze", "my pipes are freezing", "im roasting a chicken at 180
//!   degrees" and "is 20 degrees cold enough to freeze the pipes" have no state left, or no figure,
//!   and pass.
//!
//! The words of the pools are the composer's: this module never writes a reply of its own.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 411;
const K: u32 = 66045;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 32246;
    pub const G_PRIORITY: u32 = 32247;
    pub const G__NUMBER: u32 = 32248;
    pub const G__UNIT: u32 = 32249;
    pub const G__LEAD: u32 = 32250;
    pub const G_FIGURE: u32 = 32251;
    pub const G_MINUS_FIGURE: u32 = 32252;
    pub const G_MINUS_WORD: u32 = 32253;
    pub const G_FIGURE_WITH_LEAD: u32 = 32254;
    pub const G_a_figure_of_heat: u32 = 32255;
    pub const G_without_the_figure: u32 = 32256;
    pub const G_a_state_said_with_a_figure: u32 = 32257;
    pub const G_respond: u32 = 32258;
    pub const G_takes_as_it_comes: u32 = 32259;
    pub const G_TAKES_AS_IT_COMES: u32 = 32260;
}


/// True when the line says a temperature: "20 degrees", "20c", "minus three degrees".
pub fn a_figure_of_heat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    v_line = rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } });
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_FIGURE), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_MINUS_WORD), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_MINUS_FIGURE), "search", &[v_line.clone()], &[])?))));
}
static SIG_a_figure_of_heat: rt::Sig = rt::Sig { name: "a_figure_of_heat", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The line with a bare figure of heat taken out, and the join left tidy.
///
/// Only the figure and the words that introduce it go, so the rest of the line reads as it did:
/// "its 20 degrees and im freezing" is "and im freezing", and "im freezing, its 20 degrees" is
/// "im freezing,". A figure inside a longer phrase ("at 180 degrees for an hour") is left alone
/// by the caller's own reading, because what is left of the line is not a body state.
pub fn without_the_figure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    v_line = rt::method(&rt::g(n::G_FIGURE_WITH_LEAD), "sub", &[rt::k(K + 1 /*   */).clone(), rt::str(&{ let o2 = v_text.clone(); if rt::truthy(&o2) { o2 } else { rt::k(K + 0 /*  */).clone() } })], &[])?;
    v_line = rt::method(&rt::g(n::G_MINUS_FIGURE), "sub", &[rt::k(K + 1 /*   */).clone(), v_line.clone()], &[])?;
    v_line = rt::b(B::re_sub, &[rt::k(K + 2 /* \\s+ */).clone(), rt::k(K + 1 /*   */).clone(), v_line.clone()], &[])?;
    v_line = rt::b(B::re_sub, &[rt::k(K + 3).clone(), rt::k(K + 0 /*  */).clone(), rt::strip(&v_line)?], &[])?;
    v_line = rt::b(B::re_sub, &[rt::k(K + 4 /* [\\s,;:-]+$ */).clone(), rt::k(K + 0 /*  */).clone(), rt::strip(&v_line)?], &[])?;
    v_line = rt::b(B::re_sub, &[rt::k(K + 5).clone(), rt::k(K + 0 /*  */).clone(), rt::strip(&v_line)?], &[])?;
    return Ok(rt::strip(&v_line)?);
}
static SIG_without_the_figure: rt::Sig = rt::Sig { name: "without_the_figure", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The body state the line says beside a figure ("cold", "hot"), or None.
///
/// The composer's reader is the authority on what counts as a body state, so it is asked about
/// the line with the figure taken out. A line with no figure at all is not this module's.
pub fn a_state_said_with_a_figure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_rest = V::Undef;
    v_line = rt::str(&{ let o3 = v_text.clone(); if rt::truthy(&o3) { o3 } else { rt::k(K + 0 /*  */).clone() } });
    if !rt::truthy(&self::a_figure_of_heat(&[v_line.clone()])?) {
        return Ok(V::None);
    }
    v_rest = self::without_the_figure(&[v_line.clone()])?;
    if !rt::truthy(&v_rest) {
        return Ok(V::None);
    }
    let _ = rt::import_from(crate::compose::ID, "fallback")?;
    let _ = rt::import_from(crate::compose::fallback_chain::ID, "_body_state")?;
    let r4: Result<(), rt::Exc> = 't4: {
        return Ok(rt::tr!('t4, crate::compose::fallback_chain::_body_state(&[v_rest.clone()])));
        Ok(())
    };
    if let Err(e4) = r4 {
        {
            return Ok(V::None);
        }
    }
    unreachable!();
}
static SIG_a_state_said_with_a_figure: rt::Sig = rt::Sig { name: "a_state_said_with_a_figure", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The body state's own pool for a line that says a figure of heat beside it, or None.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_understood = V::Undef;
    let mut v_clean = V::Undef;
    let mut v_state = V::Undef;
    let mut v_pool = V::Undef;
    v_understood = { let o6 = rt::get(&v_memory, rt::k(K + 6 /* understood */))?; if rt::truthy(&o6) { o6 } else { V::dict(rt::Dict::default()) } };
    v_clean = { let o7 = rt::get(&v_understood, rt::k(K + 7 /* clean */))?; if rt::truthy(&o7) { o7 } else { v_text.clone() } };
    v_state = self::a_state_said_with_a_figure(&[v_clean.clone()])?;
    if !rt::truthy(&v_state) {
        return Ok(V::None);
    }
    let _ = rt::import_from(crate::compose::ID, "fallback")?;
    let _ = rt::import_from(crate::compose::fallback_chain::ID, "_choose")?;
    let _ = rt::import_from(crate::compose::fallback_data::ID, "BODY_POOLS")?;
    v_pool = rt::get(&rt::g(crate::compose::fallback_data::n::G_BODY_POOLS), &v_state)?;
    if !rt::truthy(&v_pool) {
        return Ok(V::None);
    }
    let r8: Result<(), rt::Exc> = 't8: {
        return Ok(rt::tr!('t8, crate::compose::fallback_chain::_choose(&[v_pool.clone(), v_memory.clone(), v_clean.clone(), V::None])));
        Ok(())
    };
    if let Err(e8) = r8 {
        {
            return Ok(V::None);
        }
    }
    unreachable!();
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Only on a line that says a figure of heat beside a body state, and nowhere else.
pub fn takes_as_it_comes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_understood = V::Undef;
    v_understood = { let o10 = rt::get(&v_memory, rt::k(K + 6 /* understood */))?; if rt::truthy(&o10) { o10 } else { V::dict(rt::Dict::default()) } };
    let r11: Result<(), rt::Exc> = 't11: {
        return Ok(V::Bool(rt::truthy(&rt::tr!('t11, self::a_state_said_with_a_figure(&[{ let o12 = rt::tr!('t11, rt::get(&v_understood, rt::k(K + 7 /* clean */))); if rt::truthy(&o12) { o12 } else { v_text.clone() } }])))));
        Ok(())
    };
    if let Err(e11) = r11 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG_takes_as_it_comes: rt::Sig = rt::Sig { name: "takes_as_it_comes", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_PRIORITY, V::Int(1000));
    rt::gset(n::G__NUMBER, rt::k(K + 8).clone());
    rt::gset(n::G__UNIT, rt::k(K + 9 /* (?:degrees?|deg\\b|°|celsius|centigrade|fahrenheit|c\\b|f\\b) */).clone());
    rt::gset(n::G__LEAD, rt::k(K + 10).clone());
    rt::gset(n::G_FIGURE, rt::pattern(&{ let mut s13 = String::new(); s13.push_str("\\b"); rt::push_str(&mut s13, &rt::g_checked(n::G__NUMBER, "_NUMBER")?); s13.push_str("\\s*"); rt::push_str(&mut s13, &rt::g_checked(n::G__UNIT, "_UNIT")?); s13.push_str("\\b"); V::from(s13) }, &V::Int(2))?);
    rt::gset(n::G_MINUS_FIGURE, rt::pattern(rt::k(K + 11), &V::Int(2))?);
    rt::gset(n::G_MINUS_WORD, rt::pattern(rt::k(K + 12 /* (?<!\\w)minus\\s+\\d+ */), &V::Int(2))?);
    rt::gset(n::G_FIGURE_WITH_LEAD, rt::pattern(&{ let mut s14 = String::new(); s14.push_str("\\b(?:(?:"); rt::push_str(&mut s14, &rt::g_checked(n::G__LEAD, "_LEAD")?); s14.push_str(")\\s+)*"); rt::push_str(&mut s14, &rt::g_checked(n::G__NUMBER, "_NUMBER")?); s14.push_str("\\s*"); rt::push_str(&mut s14, &rt::g_checked(n::G__UNIT, "_UNIT")?); s14.push_str("\\b(?:\\s+(?:outside|out\\s+there|in\\s+here|here|today|tonight|now|outside|already|still))?"); V::from(s14) }, &V::Int(2))?);
    rt::gset(n::G_a_figure_of_heat, rt::def(&SIG_a_figure_of_heat, vec![], self::a_figure_of_heat));
    rt::gset(n::G_without_the_figure, rt::def(&SIG_without_the_figure, vec![], self::without_the_figure));
    rt::gset(n::G_a_state_said_with_a_figure, rt::def(&SIG_a_state_said_with_a_figure, vec![], self::a_state_said_with_a_figure));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    rt::gset(n::G_takes_as_it_comes, rt::def(&SIG_takes_as_it_comes, vec![], self::takes_as_it_comes));
    rt::gset(n::G_TAKES_AS_IT_COMES, rt::g(n::G_takes_as_it_comes));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
