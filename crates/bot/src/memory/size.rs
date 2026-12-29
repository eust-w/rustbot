//! Generated from `bot/memory/size.py` by tools/py2rs.py.
//!
//! The same thing in another size, asked straight after the answer.
//!
//! "how long do i roast a chicken" is answered with a rule that already carries the size in it ("20
//! minutes per 500g plus 20 minutes"), and "what about a bigger one" is the person asking that rule
//! for their own bird. The follow-up names no food and no number, so every reader refused it and the
//! person was told the bot did not know enough to answer honestly, with a search suggested - one
//! turn after an answer that had the whole of it.
//!
//! Two things follow the answer, and both are said with what the answer already said:
//!
//! * a rate ("per 500g", "for every pound") is the answer for any size, so the rule is said again
//!   and the sum is left to the person;
//! * times that were given for one unnamed size ("6 minutes for a runny yolk", "about an hour for a
//!   medium potato") are times for that size, so a bigger one wants a few minutes more and a smaller
//!   one a few minutes less, with the method unchanged.
//!
//! Only a follow-up that says "bigger", "larger", "smaller" and so on about "one" reaches this, and
//! only when the answer on the screen gave a time. Anything else is left to the modules below.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 374;
const K: u32 = 61813;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 28803;
    pub const G__ANOTHER_SIZE: u32 = 28804;
    pub const G__SIZE_WORD: u32 = 28805;
    pub const G__POINTS_BACK: u32 = 28806;
    pub const G__A_TIME: u32 = 28807;
    pub const G__RULE_STOPS: u32 = 28808;
    pub const G__A_RATE: u32 = 28809;
    pub const G__SENTENCE: u32 = 28810;
    pub const G_BIGGER: u32 = 28811;
    pub const G_SMALLER: u32 = 28812;
    pub const G_SAID_BIGGER: u32 = 28813;
    pub const G_SAID_SMALLER: u32 = 28814;
    pub const G_MORE: u32 = 28815;
    pub const G_LESS: u32 = 28816;
    pub const G__flat: u32 = 28817;
    pub const G__OUR_SHORT_LINES: u32 = 28818;
    pub const G__OUR_RULE_LEADS: u32 = 28819;
    pub const G__one_of_ours: u32 = 28820;
    pub const G__BY_WEIGHT: u32 = 28821;
    pub const G__FOOD: u32 = 28822;
    pub const G__SIZED_THING: u32 = 28823;
    pub const G__SIZED_ASKED: u32 = 28824;
    pub const G__the_thing_asked: u32 = 28825;
    pub const G__the_last_line: u32 = 28826;
    pub const G__the_answer: u32 = 28827;
    pub const G__the_rule: u32 = 28828;
    pub const G_answer_for: u32 = 28829;
}


pub fn _flat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::lower(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::method(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }), "rstrip", &[rt::k(K + 2 /* . */).clone()], &[])?)?], &[])?)?);
}
static SIG__flat: rt::Sig = rt::Sig { name: "_flat", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line is one of this module's own shapes.
pub fn _one_of_ours(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_flat = V::Undef;
    v_flat = self::_flat(&[v_answer.clone()])?;
    if rt::contains(&rt::g(n::G__OUR_SHORT_LINES), &v_flat)? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r2 = false;
    'g2: for x3 in rt::iter(&rt::g(n::G__OUR_RULE_LEADS))? {
    let v_lead = x3;
    if rt::truthy(&rt::method(&v_flat, "startswith", &[v_lead.clone()], &[])?) { r2 = true; break 'g2; }
    }
r2 }));
}
static SIG__one_of_ours: rt::Sig = rt::Sig { name: "_one_of_ours", params: &["answer"], positional: 1, vararg: false, kwarg: false };

/// The line that the answer above answered, word for word, or "".
///
/// The walk goes back the way `_the_answer` does: the current line and this module's own size asks
/// are both skipped, so the egg row's second size ask still finds "how long do i boil an egg".
pub fn _the_thing_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_here = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_asked = V::Undef;
    v_here = self::_flat(&[v_text.clone()])?;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 3 /* turns */))? } else { V::None };
    'l6: for x4 in rt::iter(&rt::b(B::reversed, &[rt::b(B::list, &[{ let o5 = v_turns.clone(); if rt::truthy(&o5) { o5 } else { V::list(vec![]) } }], &[])?], &[])?)? {
        v_turn = x4;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l6;
        }
        v_asked = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o7 = rt::get(&v_turn, rt::k(K + 4 /* user */))?; if rt::truthy(&o7) { o7 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
        if (!rt::truthy(&v_asked) || rt::eq(&self::_flat(&[v_asked.clone()])?, &v_here)) {
            continue 'l6;
        }
        if rt::truthy(&self::_one_of_ours(&[rt::str(&{ let o8 = rt::get(&v_turn, rt::k(K + 5 /* bot */))?; if rt::truthy(&o8) { o8 } else { rt::k(K + 1 /*  */).clone() } })])?) {
            continue 'l6;
        }
        return Ok(v_asked.clone());
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__the_thing_asked: rt::Sig = rt::Sig { name: "_the_thing_asked", params: &["memory", "text"], positional: 2, vararg: false, kwarg: false };

/// The bot's last line, word for word, or "".
pub fn _the_last_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 3 /* turns */))? } else { V::None };
    'l11: for x9 in rt::iter(&rt::b(B::reversed, &[rt::b(B::list, &[{ let o10 = v_turns.clone(); if rt::truthy(&o10) { o10 } else { V::list(vec![]) } }], &[])?], &[])?)? {
        v_turn = x9;
        if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::get(&v_turn, rt::k(K + 5 /* bot */))?)) {
            return Ok(rt::strip(&rt::str(&{ let o12 = rt::get(&v_turn, rt::k(K + 5 /* bot */))?; if rt::truthy(&o12) { o12 } else { rt::k(K + 1 /*  */).clone() } }))?);
        }
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__the_last_line: rt::Sig = rt::Sig { name: "_the_last_line", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The last answer with a time in it, walking back past this module's own lines.
///
/// A line of anybody else's with no time in it is not the answer, so the walk stops there and the
/// ask is left to the modules below.
pub fn _the_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_answer = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 3 /* turns */))? } else { V::None };
    'l15: for x13 in rt::iter(&rt::b(B::reversed, &[rt::b(B::list, &[{ let o14 = v_turns.clone(); if rt::truthy(&o14) { o14 } else { V::list(vec![]) } }], &[])?], &[])?)? {
        v_turn = x13;
        if (!rt::isa(&v_turn, &[B::dict]) || !rt::truthy(&rt::get(&v_turn, rt::k(K + 5 /* bot */))?)) {
            continue 'l15;
        }
        v_answer = rt::strip(&rt::str(&{ let o16 = rt::get(&v_turn, rt::k(K + 5 /* bot */))?; if rt::truthy(&o16) { o16 } else { rt::k(K + 1 /*  */).clone() } }))?;
        if rt::truthy(&self::_one_of_ours(&[v_answer.clone()])?) {
            continue 'l15;
        }
        if rt::truthy(&rt::method(&rt::g(n::G__A_TIME), "search", &[v_answer.clone()], &[])?) {
            return Ok(v_answer.clone());
        }
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__the_answer: rt::Sig = rt::Sig { name: "_the_answer", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The sentence of the answer that is the rule for any size, or "".
pub fn _the_rule(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_sentence = V::Undef;
    let mut v_said = V::Undef;
    let mut v_after = V::Undef;
    let mut v_piece = V::Undef;
    let mut v_stop = V::Undef;
    'l19: for x17 in rt::iter(&rt::method(&rt::g(n::G__SENTENCE), "finditer", &[{ let o18 = v_answer.clone(); if rt::truthy(&o18) { o18 } else { rt::k(K + 1 /*  */).clone() } }], &[])?)? {
        v_sentence = x17;
        v_said = rt::strip(&rt::method(&v_sentence, "group", &[V::Int(0)], &[])?)?;
        if !(rt::truthy(&rt::method(&rt::g(n::G__A_RATE), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__A_TIME), "search", &[v_said.clone()], &[])?)) {
            continue 'l19;
        }
        v_after = if rt::contains(&v_said, rt::k(K + 6 /* :  */))? { rt::strip(&rt::index(&rt::method(&v_said, "rsplit", &[rt::k(K + 6 /* :  */).clone(), V::Int(1)], &[])?, &V::Int(1))?)? } else { rt::k(K + 1 /*  */).clone() };
        'l21: for x20 in rt::iter(&V::tuple(vec![v_after.clone(), v_said.clone()]))? {
            v_piece = x20;
            if !(rt::truthy(&rt::method(&rt::g(n::G__A_RATE), "search", &[v_piece.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__A_TIME), "search", &[v_piece.clone()], &[])?)) {
                continue 'l21;
            }
            v_stop = rt::method(&rt::g(n::G__RULE_STOPS), "search", &[v_piece.clone()], &[])?;
            if rt::truthy(&v_stop) {
                v_piece = rt::strip(&rt::slice(&v_piece, &V::None, &rt::method(&v_stop, "start", &[], &[])?, &V::None)?)?;
            }
            if rt::truthy(&v_piece) {
                return Ok(v_piece.clone());
            }
        }
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__the_rule: rt::Sig = rt::Sig { name: "_the_rule", params: &["answer"], positional: 1, vararg: false, kwarg: false };

/// The same thing in another size, when that is what the line asks; otherwise None.
pub fn answer_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_answer = V::Undef;
    let mut v_bigger = V::Undef;
    let mut v_which = V::Undef;
    let mut v_rule = V::Undef;
    let mut v_answer_shapes = V::Undef;
    let mut v_shapes = V::Undef;
    let mut v_first = V::Undef;
    let mut v_reply = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::strip(&rt::str(&{ let o22 = v_text.clone(); if rt::truthy(&o22) { o22 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_said) || rt::gt(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(8))?) {
        return Ok(V::None);
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G__ANOTHER_SIZE), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__POINTS_BACK), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_answer = self::_the_answer(&[v_memory.clone()])?;
    if !rt::truthy(&v_answer) {
        return Ok(V::None);
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G__BY_WEIGHT), "search", &[v_answer.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__SIZED_THING), "search", &[v_answer.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__SIZED_ASKED), "search", &[self::_the_thing_asked(&[v_memory.clone(), v_said.clone()])?], &[])?)) {
        return Ok(V::None);
    }
    v_bigger = V::Bool(!rt::truthy(&rt::b(B::re_search, &[rt::k(K + 7 /* \\b(?:small|smaller|little|littler|thinner|narrower)\\b */).clone(), v_said.clone(), V::Int(2)], &[])?));
    v_which = rt::b(B::int, &[{ let o23 = rt::get(&v_memory, rt::k(K + 8 /* size_said */))?; if rt::truthy(&o23) { o23 } else { V::Int(0) } }], &[])?;
    let w24 = rt::add(&v_which, &V::Int(1))?;
    rt::set_index(&v_memory, rt::k(K + 8 /* size_said */), w24)?;
    v_rule = self::_the_rule(&[v_answer.clone()])?;
    if rt::truthy(&v_rule) {
        if rt::truthy(&self::_one_of_ours(&[self::_the_last_line(&[v_memory.clone()])?])?) {
            v_answer_shapes = if rt::truthy(&v_bigger) { rt::g(n::G_SAID_BIGGER) } else { rt::g(n::G_SAID_SMALLER) };
            return Ok(rt::index(&v_answer_shapes, &rt::rem(&v_which, &V::int(rt::len(&v_answer_shapes)?))?)?);
        }
        v_shapes = if rt::truthy(&v_bigger) { rt::g(n::G_BIGGER) } else { rt::g(n::G_SMALLER) };
        v_said = rt::method(&v_rule, "rstrip", &[rt::k(K + 2 /* . */).clone()], &[])?;
        v_first = if rt::truthy(&rt::split(&v_said)?) { rt::index(&rt::split(&v_said)?, &V::Int(0))? } else { rt::k(K + 1 /*  */).clone() };
        if (rt::truthy(&v_first) && !(rt::truthy(&rt::method(&v_first, "isupper", &[], &[])?) || rt::truthy(&rt::method(&rt::slice(&v_first, &V::None, &V::Int(1), &V::None)?, "isdigit", &[], &[])?))) {
            v_said = rt::add(&rt::lower(&rt::slice(&v_said, &V::None, &V::Int(1), &V::None)?)?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?;
        }
        v_reply = rt::method(&rt::index(&v_shapes, &rt::rem(&v_which, &V::int(rt::len(&v_shapes)?))?)?, "format", &[], &[("rule", v_said.clone())])?;
        return Ok(rt::add(&rt::add(&rt::method(&rt::slice(&v_reply, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_reply, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 2 /* . */))?);
    }
    v_shapes = if rt::truthy(&v_bigger) { rt::g(n::G_MORE) } else { rt::g(n::G_LESS) };
    return Ok(rt::index(&v_shapes, &rt::rem(&v_which, &V::int(rt::len(&v_shapes)?))?)?);
}
static SIG_answer_for: rt::Sig = rt::Sig { name: "answer_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G__ANOTHER_SIZE, rt::pattern(rt::k(K + 9), &V::Int(2))?);
    rt::gset(n::G__SIZE_WORD, rt::k(K + 10).clone());
    rt::gset(n::G__POINTS_BACK, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G__SIZE_WORD, "_SIZE_WORD")?, rt::k(K + 11))?, &rt::g_checked(n::G__SIZE_WORD, "_SIZE_WORD")?)?, rt::k(K + 12 /* \\s*[?.!]*$ */))?, &V::Int(2))?);
    rt::gset(n::G__A_TIME, rt::pattern(rt::k(K + 13), &V::Int(2))?);
    rt::gset(n::G__RULE_STOPS, rt::pattern(rt::k(K + 14 /* ,\\s*(?:so|which) |; |\\s-\\s|\\s\\u2014\\s */), &V::Int(0))?);
    rt::gset(n::G__A_RATE, rt::pattern(rt::k(K + 15), &V::Int(2))?);
    rt::gset(n::G__SENTENCE, rt::pattern(rt::k(K + 16 /* [^.!?]+[.!?]? */), &V::Int(0))?);
    rt::gset(n::G_BIGGER, rt::k(K + 17).clone());
    rt::gset(n::G_SMALLER, rt::k(K + 18).clone());
    rt::gset(n::G_SAID_BIGGER, rt::k(K + 19).clone());
    rt::gset(n::G_SAID_SMALLER, rt::k(K + 20).clone());
    rt::gset(n::G_MORE, rt::k(K + 21).clone());
    rt::gset(n::G_LESS, rt::k(K + 22).clone());
    rt::gset(n::G__flat, rt::def(&SIG__flat, vec![], self::_flat));
    rt::gset(n::G__OUR_SHORT_LINES, rt::freeze({ let mut t25 = rt::Set::default();
    for x26 in rt::iter(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_MORE, "MORE")?, &rt::g_checked(n::G_LESS, "LESS")?)?, &rt::g_checked(n::G_SAID_BIGGER, "SAID_BIGGER")?)?, &rt::g_checked(n::G_SAID_SMALLER, "SAID_SMALLER")?)?)? {
    let v_shape = x26;
    let y25 = self::_flat(&[v_shape.clone()])?;
    rt::set_put(&mut t25, y25)?;
    }
t25 }));
    rt::gset(n::G__OUR_RULE_LEADS, rt::k(K + 23).clone());
    rt::gset(n::G__one_of_ours, rt::def(&SIG__one_of_ours, vec![], self::_one_of_ours));
    rt::gset(n::G__BY_WEIGHT, rt::pattern(rt::k(K + 24), &V::Int(2))?);
    rt::gset(n::G__FOOD, rt::k(K + 25).clone());
    rt::gset(n::G__SIZED_THING, rt::pattern(&rt::add(&rt::add(rt::k(K + 26 /* \\b(?: */), &rt::g_checked(n::G__FOOD, "_FOOD")?)?, rt::k(K + 27 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G__SIZED_ASKED, rt::pattern(&rt::add(&rt::add(rt::k(K + 26 /* \\b(?: */), &rt::g_checked(n::G__FOOD, "_FOOD")?)?, rt::k(K + 28))?, &V::Int(2))?);
    rt::gset(n::G__the_thing_asked, rt::def(&SIG__the_thing_asked, vec![], self::_the_thing_asked));
    rt::gset(n::G__the_last_line, rt::def(&SIG__the_last_line, vec![], self::_the_last_line));
    rt::gset(n::G__the_answer, rt::def(&SIG__the_answer, vec![], self::_the_answer));
    rt::gset(n::G__the_rule, rt::def(&SIG__the_rule, vec![], self::_the_rule));
    rt::gset(n::G_answer_for, rt::def(&SIG_answer_for, vec![V::Undef, V::None], self::answer_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
