//! Generated from `bot/compose/limit.py` by tools/py2rs.py.
//!
//! A line that only rules something out is answered inside the answer before it.
//!
//! "recommend a film" / "no horror" and "training the lead" / "no treats" are follow-ups, not new
//! subjects. Left to the modules, the word after "no" is a topic word like any other and the bot
//! answers the thing the person has just taken away (a horror list after "no horror", the treat
//! again after "no treats"). The understanding engine reads the line as a limit on the last
//! answer (`memory["understood"]["excludes"]`, `["constraint"]`); this composer turns that reading
//! into a reply.
//!
//! The rule, in one line: keep the bot's own last answer, take out the parts of it that carry the
//! thing they ruled out, and say what is left. Nothing here knows what a genre, a food or a dog
//! treat is. It works on the words of the answer above, so the same code answers a horror film, a
//! jar of garlic and a pocket of treats.
//!
//! It only speaks when the answer above actually carries the thing: where it never mentioned it
//! there is nothing to take out, and the answer that was already given (or the next module) is
//! left alone rather than replaced with a remark about itself.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 50;
const K: u32 = 5234;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 6951;
    pub const G_PART: u32 = 6952;
    pub const G_CONTINUES: u32 = 6953;
    pub const G_COUNTED: u32 = 6954;
    pub const G_WORD: u32 = 6955;
    pub const G_FRAME: u32 = 6956;
    pub const G_BACK_REFERENCE: u32 = 6957;
    pub const G_KEPT: u32 = 6958;
    pub const G_NOTHING_LEFT: u32 = 6959;
    pub const G_LEAST_KEPT: u32 = 6960;
    pub const G_LEAST_WORDS: u32 = 6961;
    pub const G_RESTATED: u32 = 6962;
    pub const G_restates_the_answer: u32 = 6963;
    pub const G_A_STATE_IS_NOT_A_LIMIT: u32 = 6964;
    pub const G_forms_of: u32 = 6965;
    pub const G__carries: u32 = 6966;
    pub const G__last_answer: u32 = 6967;
    pub const G__pick: u32 = 6968;
    pub const G__take_out: u32 = 6969;
    pub const G_steps_left: u32 = 6970;
    pub const G__the_parts_left: u32 = 6971;
    pub const G__joined: u32 = 6972;
    pub const G__a_fact_put_right: u32 = 6973;
    pub const G_NOTHING_THAT_LIMITS: u32 = 6974;
    pub const G_NO_LAUGH_OR_SCARES: u32 = 6975;
    pub const G_a_limit_on_the_answer: u32 = 6976;
    pub const G_A_LIMIT_SHAPE: u32 = 6977;
    pub const G_MISSED_LIMIT: u32 = 6978;
    pub const G_a_limit_the_reading_missed: u32 = 6979;
    pub const G_reply_for: u32 = 6980;
}


/// True when this bot line is one of ours: the answer above, said again with a limit out.
pub fn restates_the_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_bot_line = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_RESTATED), "match", &[rt::strip(&rt::str(&{ let o1 = v_bot_line.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)));
}
static SIG_restates_the_answer: rt::Sig = rt::Sig { name: "restates_the_answer", params: &["bot_line"], positional: 1, vararg: false, kwarg: false };

/// The word forms of a ruled-out thing that count as the same thing in the bot's own line.
pub fn forms_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_out = V::Undef;
    let mut v_word = V::Undef;
    let mut v_stem = V::Undef;
    v_words = V::list({ let mut l2: Vec<V> = Vec::new();
    for x3 in rt::iter(&rt::method(&rt::g(n::G_WORD), "findall", &[rt::lower(&v_thing)?], &[])?)? {
    let v_w = x3;
    if !rt::truthy(&v_w) { continue; }
    l2.push(v_w.clone());
    }
l2 });
    if !rt::truthy(&v_words) {
        return Ok(rt::k(K + 1).clone());
    }
    v_out = rt::b(B::set, &[], &[])?;
    'l5: for x4 in rt::iter(&v_words)? {
        v_word = x4;
        let _ = rt::method(&v_out, "add", &[v_word.clone()], &[])?;
        if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 2 /* ing */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(5))?) {
            v_stem = rt::slice(&v_word, &V::None, &V::Int(-3), &V::None)?;
            let _ = rt::method(&v_out, "update", &[rt::set(vec![v_stem.clone(), rt::add(&v_stem, rt::k(K + 3 /* e */))?])?], &[])?;
            if (rt::gt(&V::int(rt::len(&v_stem)?), &V::Int(2))? && rt::eq(&rt::index(&v_stem, &V::Int(-1))?, &rt::index(&v_stem, &V::Int(-2))?)) {
                let _ = rt::method(&v_out, "add", &[rt::slice(&v_stem, &V::None, &V::Int(-1), &V::None)?], &[])?;
            }
        }
        if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 4 /* ies */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(4))?) {
            let _ = rt::method(&v_out, "add", &[rt::add(&rt::slice(&v_word, &V::None, &V::Int(-3), &V::None)?, rt::k(K + 5 /* y */))?], &[])?;
        } else {
            if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 6 /* es */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))?) {
                let _ = rt::method(&v_out, "add", &[rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)?], &[])?;
                let _ = rt::method(&v_out, "add", &[rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?], &[])?;
            } else {
                if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 7 /* s */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))?) {
                    let _ = rt::method(&v_out, "add", &[rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?], &[])?;
                } else {
                    let _ = rt::method(&v_out, "add", &[rt::add(&v_word, rt::k(K + 7 /* s */))?], &[])?;
                    let _ = rt::method(&v_out, "add", &[rt::add(&v_word, rt::k(K + 6 /* es */))?], &[])?;
                }
            }
        }
    }
    return Ok(rt::b(B::tuple, &[rt::b(B::sorted, &[v_out.clone()], &[])?], &[])?);
}
static SIG_forms_of: rt::Sig = rt::Sig { name: "forms_of", params: &["thing"], positional: 1, vararg: false, kwarg: false };

/// True when this part of the bot's own answer is about the thing ruled out.
pub fn _carries(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    let mut v_forms = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::b(B::set, &[rt::method(&rt::g(n::G_WORD), "findall", &[rt::lower(&v_part)?], &[])?], &[])?;
    return Ok(V::Bool({ let mut r6 = false;
    'g6: for x7 in rt::iter(&v_forms)? {
    let v_form = x7;
    if rt::contains(&v_said, &v_form)? { r6 = true; break 'g6; }
    }
r6 }));
}
static SIG__carries: rt::Sig = rt::Sig { name: "_carries", params: &["part", "forms"], positional: 2, vararg: false, kwarg: false };

/// The bot's own last line, or "" when there is not one. A safety line is never edited.
pub fn _last_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_said = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 8 /* turns */))? } else { V::None };
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    'l9: for x8 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_last = x8;
        if !rt::isa(&v_last, &[B::dict]) {
            return Ok(rt::k(K + 0 /*  */).clone());
        }
        if rt::contains(rt::k(K + 9), &rt::str(&{ let o10 = rt::get(&v_last, rt::k(K + 10 /* module */))?; if rt::truthy(&o10) { o10 } else { rt::k(K + 0 /*  */).clone() } }))? {
            return Ok(rt::k(K + 0 /*  */).clone());
        }
        v_said = rt::strip(&rt::str(&{ let o11 = rt::get(&v_last, rt::k(K + 11 /* bot */))?; if rt::truthy(&o11) { o11 } else { rt::k(K + 0 /*  */).clone() } }))?;
        if rt::truthy(&v_said) {
            return Ok(v_said.clone());
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__last_answer: rt::Sig = rt::Sig { name: "_last_answer", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// One line from a pool, never the line the bot has just said.
pub fn _pick(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_pool = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_last = V::Undef;
    let mut v_line = V::Undef;
    let mut v_head = V::Undef;
    v_last = self::_last_answer(&[v_memory.clone()])?;
    'l13: for x12 in rt::iter(&v_pool)? {
        v_line = x12;
        v_head = rt::strip(&rt::index(&rt::method(&v_line, "split", &[rt::k(K + 12 /* { */).clone()], &[])?, &V::Int(0))?)?;
        if (rt::truthy(&v_head) && rt::truthy(&v_last) && rt::contains(&v_last, &v_head)?) {
            continue 'l13;
        }
        return Ok(v_line.clone());
    }
    return Ok(rt::index(&v_pool, &V::Int(0))?);
}
static SIG__pick: rt::Sig = rt::Sig { name: "_pick", params: &["pool", "memory"], positional: 2, vararg: false, kwarg: false };

/// The answer above with the parts about the thing taken out, or "" when enough is left.
pub fn _take_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_forms = a[1].clone();
    let mut v_kept = V::Undef;
    let mut v__dropped = V::Undef;
    let mut v_left = V::Undef;
    let w14 = self::_the_parts_left(&[v_said.clone(), v_forms.clone()])?;
    let u14 = rt::unpack(&w14, 2)?;
    v_kept = u14[0].clone();
    v__dropped = u14[1].clone();
    if !rt::truthy(&v_kept) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_left = self::_joined(&[v_kept.clone()])?;
    if (rt::lt(&V::int(rt::len(&v_left)?), &rt::g(n::G_LEAST_KEPT))? || rt::lt(&V::int(rt::len(&rt::split(&v_left)?)?), &rt::g(n::G_LEAST_WORDS))?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(v_left.clone());
}
static SIG__take_out: rt::Sig = rt::Sig { name: "_take_out", params: &["said", "forms"], positional: 2, vararg: false, kwarg: false };

/// The parts of the answer above that the limit leaves, in the order they were given.
///
/// The reply is the whole of them, so the turn after it - "whats the first thing to change" - is
/// the first of them rather than a new search (`bot/memory/limit.py`, `move_after_a_limit`).
pub fn steps_left(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_things = V::Undef;
    let mut v_said = V::Undef;
    let mut v_kept = V::Undef;
    let mut v__dropped = V::Undef;
    if (!rt::isa(&v_understood, &[B::dict]) || !rt::truthy(&rt::get(&v_understood, rt::k(K + 13 /* constraint */))?)) {
        return Ok(V::list(vec![]));
    }
    v_things = V::list({ let mut l15: Vec<V> = Vec::new();
    for x16 in rt::iter(&{ let o17 = rt::get(&v_understood, rt::k(K + 14 /* excludes */))?; if rt::truthy(&o17) { o17 } else { V::list(vec![]) } })? {
    let v_thing = x16;
    if !rt::truthy(&rt::strip(&rt::str(&v_thing))?) { continue; }
    l15.push(rt::strip(&rt::str(&v_thing))?);
    }
l15 });
    v_said = self::_last_answer(&[v_memory.clone()])?;
    if (!rt::truthy(&v_things) || !rt::truthy(&v_said)) {
        return Ok(V::list(vec![]));
    }
    let w18 = self::_the_parts_left(&[v_said.clone(), self::forms_of(&[rt::index(&v_things, &V::Int(0))?])?])?;
    let u18 = rt::unpack(&w18, 2)?;
    v_kept = u18[0].clone();
    v__dropped = u18[1].clone();
    return Ok(V::list({ let mut l19: Vec<V> = Vec::new();
    for x20 in rt::iter(&v_kept)? {
    let v_part = x20;
    if !(rt::truthy(&rt::strip(&v_part)?) && !rt::truthy(&rt::method(&rt::strip(&v_part)?, "endswith", &[rt::k(K + 15 /* : */).clone()], &[])?)) { continue; }
    l19.push(rt::method(&rt::strip(&v_part)?, "rstrip", &[rt::k(K + 16 /* .,;: */).clone()], &[])?);
    }
l19 }));
}
static SIG_steps_left: rt::Sig = rt::Sig { name: "steps_left", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

/// (the parts of the answer that survive the limit, how many were taken out).
pub fn _the_parts_left(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_forms = a[1].clone();
    let mut v_parts = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_dropped = V::Undef;
    let mut v_after_a_colon = V::Undef;
    let mut v_part = V::Undef;
    v_parts = V::list({ let mut l21: Vec<V> = Vec::new();
    for x22 in rt::iter(&rt::method(&rt::g(n::G_PART), "split", &[v_said.clone()], &[])?)? {
    let v_part = x22;
    if !rt::truthy(&rt::strip(&v_part)?) { continue; }
    l21.push(v_part.clone());
    }
l21 });
    v_kept = V::list(vec![]);
    v_dropped = V::Int(0);
    v_after_a_colon = V::Bool(false);
    'l24: for x23 in rt::iter(&v_parts)? {
        v_part = x23;
        if (!rt::truthy(&v_kept) && rt::truthy(&rt::method(&rt::g(n::G_FRAME), "match", &[rt::strip(&v_part)?], &[])?) && !rt::truthy(&self::_carries(&[v_part.clone(), v_forms.clone()])?)) {
            let z25 = V::Int(1);
            rt::iadd(&mut v_dropped, &z25)?;
            continue 'l24;
        }
        if (rt::truthy(&self::_carries(&[v_part.clone(), v_forms.clone()])?) || (rt::truthy(&v_dropped) && rt::truthy(&rt::method(&rt::g(n::G_CONTINUES), "match", &[v_part.clone()], &[])?)) || rt::truthy(&v_after_a_colon)) {
            if (rt::truthy(&v_kept) && rt::truthy(&rt::method(&rt::method(&rt::index(&v_kept, &V::Int(-1))?, "rstrip", &[], &[])?, "endswith", &[rt::k(K + 15 /* : */).clone()], &[])?)) {
                let _ = rt::method(&v_kept, "pop", &[], &[])?;
            }
            v_after_a_colon = rt::method(&rt::method(&v_part, "rstrip", &[], &[])?, "endswith", &[rt::k(K + 15 /* : */).clone()], &[])?;
            let z26 = V::Int(1);
            rt::iadd(&mut v_dropped, &z26)?;
            continue 'l24;
        }
        v_after_a_colon = V::Bool(false);
        if (rt::truthy(&v_dropped) && rt::truthy(&rt::method(&rt::g(n::G_COUNTED), "search", &[v_part.clone()], &[])?)) {
            let z27 = V::Int(1);
            rt::iadd(&mut v_dropped, &z27)?;
            continue 'l24;
        }
        let _ = rt::method(&v_kept, "append", &[rt::strip(&v_part)?], &[])?;
    }
    if (!rt::truthy(&v_dropped) || !rt::truthy(&v_kept)) {
        return Ok(V::tuple(vec![V::list(vec![]), v_dropped.clone()]));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_BACK_REFERENCE), "match", &[rt::index(&v_kept, &V::Int(0))?], &[])?) {
        return Ok(V::tuple(vec![V::list(vec![]), v_dropped.clone()]));
    }
    return Ok(V::tuple(vec![v_kept.clone(), v_dropped.clone()]));
}
static SIG__the_parts_left: rt::Sig = rt::Sig { name: "_the_parts_left", params: &["said", "forms"], positional: 2, vararg: false, kwarg: false };

/// The kept parts as one line, with the punctuation the missing parts have left behind fixed.
pub fn _joined(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_kept = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_part = V::Undef;
    let mut v_starts_a_sentence = V::Undef;
    let mut v_left = V::Undef;
    v_out = V::list(vec![]);
    'l29: for x28 in rt::iter(&v_kept)? {
        v_part = x28;
        v_part = rt::b(B::re_sub, &[rt::k(K + 17 /* ^(?:and|or|then|but|plus|so|because|also|instead)\\s+ */).clone(), rt::k(K + 0 /*  */).clone(), v_part.clone()], &[("flags", V::Int(2))])?;
        if !rt::truthy(&v_part) {
            continue 'l29;
        }
        v_starts_a_sentence = { let o30 = rt::method(&rt::slice(&v_part, &V::None, &V::Int(1), &V::None)?, "isupper", &[], &[])?; if rt::truthy(&o30) { o30 } else { V::Bool(rt::contains(rt::k(K + 18 /* *\"'( */), &rt::slice(&v_part, &V::None, &V::Int(1), &V::None)?)?) } };
        if rt::truthy(&v_out) {
            if (rt::truthy(&v_starts_a_sentence) && rt::contains(rt::k(K + 19 /* ,;: */), &rt::index(&rt::index(&v_out, &V::Int(-1))?, &V::Int(-1))?)?) {
                let w31 = rt::add(&rt::slice(&rt::index(&v_out, &V::Int(-1))?, &V::None, &V::Int(-1), &V::None)?, rt::k(K + 20 /* . */))?;
                rt::set_index(&v_out, &V::Int(-1), w31)?;
            }
            if (rt::contains(rt::k(K + 21 /* .!? */), &rt::index(&rt::index(&v_out, &V::Int(-1))?, &V::Int(-1))?)? && rt::truthy(&rt::method(&rt::slice(&v_part, &V::None, &V::Int(1), &V::None)?, "islower", &[], &[])?)) {
                v_part = rt::add(&rt::method(&rt::slice(&v_part, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_part, &V::Int(1), &V::None, &V::None)?)?;
            }
        }
        let _ = rt::method(&v_out, "append", &[v_part.clone()], &[])?;
    }
    v_left = rt::method(&rt::method(rt::k(K + 22 /*   */), "join", &[v_out.clone()], &[])?, "rstrip", &[rt::k(K + 23 /*  ,;: */).clone()], &[])?;
    if (rt::truthy(&v_left) && !rt::contains(rt::k(K + 21 /* .!? */), &rt::index(&v_left, &V::Int(-1))?)?) {
        let z32 = rt::k(K + 20 /* . */).clone();
        rt::iadd(&mut v_left, &z32)?;
    }
    if rt::truthy(&rt::method(&rt::slice(&v_left, &V::None, &V::Int(1), &V::None)?, "islower", &[], &[])?) {
        v_left = rt::add(&rt::method(&rt::slice(&v_left, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_left, &V::Int(1), &V::None, &V::None)?)?;
    }
    return Ok(v_left.clone());
}
static SIG__joined: rt::Sig = rt::Sig { name: "_joined", params: &["kept"], positional: 1, vararg: false, kwarg: false };

/// True when this line corrects one of their own facts rather than limiting the answer.
///
/// "we are going to rome in may" / "no, florence not rome": the reading that files anything
/// after a "no" as a thing ruled out takes the whole pair as the excluded thing ("florence not
/// rome"), and the Rome paragraph above is said back with a clause of it on the end - "Right -
/// no florence not rome, then. The Pantheon. Book the Vatican museums online." The person did
/// not rule anything out: the value after the "no" is the one they are moving *to*, and the
/// memory store has already replaced Rome with Florence and written the line that says which
/// value the bot goes with now.
///
/// The store writes `memory["correction"]` on the turn of the correction and it carries the
/// value that replaced the old one, so the composer asks that rather than reading the sentence a
/// second time. Where nothing was put right the key is absent and the limit reading stands - the
/// case it was written for ("recommend a film" / "no horror" takes the horror out of the list)
/// is untouched.
pub fn _a_fact_put_right(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_fixed = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_fixed = rt::get(&v_memory, rt::k(K + 24 /* correction */))?;
    return Ok(V::Bool((rt::isa(&v_fixed, &[B::dict]) && rt::truthy(&rt::get(&v_fixed, rt::k(K + 25 /* value */))?))));
}
static SIG__a_fact_put_right: rt::Sig = rt::Sig { name: "_a_fact_put_right", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the line is a thing taken out of the answer above, not a report of their day.
pub fn a_limit_on_the_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 22 /*   */), &rt::method(rt::k(K + 22 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o33 = v_text.clone(); if rt::truthy(&o33) { o33 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?)?, rt::k(K + 22 /*   */))?;
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_NOTHING_THAT_LIMITS), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NO_LAUGH_OR_SCARES), "search", &[v_said.clone()], &[])?))));
}
static SIG_a_limit_on_the_answer: rt::Sig = rt::Sig { name: "a_limit_on_the_answer", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The reply for a limit the reading did not file, or None to leave the line alone.
pub fn a_limit_the_reading_missed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_above = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 22 /*   */), &rt::method(rt::k(K + 22 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o34 = v_clean.clone(); if rt::truthy(&o34) { o34 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?)?, rt::k(K + 22 /*   */))?;
    if !rt::truthy(&rt::strip(&v_said)?) {
        return Ok(V::None);
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G_A_LIMIT_SHAPE), "match", &[rt::strip(&v_said)?], &[])?) || !rt::truthy(&self::a_limit_on_the_answer(&[v_said.clone()])?)) {
        return Ok(V::None);
    }
    v_above = self::_last_answer(&[v_memory.clone()])?;
    if (!rt::truthy(&v_above) || rt::truthy(&rt::method(&rt::method(&v_above, "rstrip", &[], &[])?, "endswith", &[rt::k(K + 26 /* ? */).clone()], &[])?)) {
        return Ok(V::None);
    }
    return Ok(self::_pick(&[rt::g(n::G_MISSED_LIMIT), v_memory.clone()])?);
}
static SIG_a_limit_the_reading_missed: rt::Sig = rt::Sig { name: "a_limit_the_reading_missed", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// The reply for a line that only rules something out, or None to leave the line alone.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_things = V::Undef;
    let mut v_said = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_left = V::Undef;
    let mut v_reply = V::Undef;
    if (!rt::isa(&v_understood, &[B::dict]) || !rt::truthy(&rt::get(&v_understood, rt::k(K + 13 /* constraint */))?)) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_a_fact_put_right(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    v_things = V::list({ let mut l35: Vec<V> = Vec::new();
    for x36 in rt::iter(&{ let o37 = rt::get(&v_understood, rt::k(K + 14 /* excludes */))?; if rt::truthy(&o37) { o37 } else { V::list(vec![]) } })? {
    let v_t = x36;
    if !rt::truthy(&rt::strip(&rt::str(&v_t))?) { continue; }
    l35.push(rt::strip(&rt::str(&v_t))?);
    }
l35 });
    if !rt::truthy(&v_things) {
        return Ok(V::None);
    }
    v_said = self::_last_answer(&[v_memory.clone()])?;
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    v_thing = rt::index(&v_things, &V::Int(0))?;
    if rt::truthy(&rt::method(&rt::g(n::G_A_STATE_IS_NOT_A_LIMIT), "match", &[v_thing.clone()], &[])?) {
        return Ok(V::None);
    }
    v_left = self::_take_out(&[v_said.clone(), self::forms_of(&[v_thing.clone()])?])?;
    if !rt::truthy(&v_left) {
        if !rt::truthy(&self::_carries(&[v_said.clone(), self::forms_of(&[v_thing.clone()])?])?) {
            return Ok(V::None);
        }
        v_reply = rt::method(&self::_pick(&[rt::g(n::G_NOTHING_LEFT), v_memory.clone()])?, "format", &[], &[("thing", v_thing.clone())])?;
    } else {
        v_reply = rt::method(&self::_pick(&[rt::g(n::G_KEPT), v_memory.clone()])?, "format", &[], &[("thing", v_thing.clone()), ("kept", v_left.clone())])?;
    }
    return Ok(v_reply.clone());
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_PART, rt::pattern(rt::k(K + 27 /* (?<=[.?!;:,])\\s+ */), &V::Int(0))?);
    rt::gset(n::G_CONTINUES, rt::pattern(rt::k(K + 28), &V::Int(2))?);
    rt::gset(n::G_COUNTED, rt::pattern(rt::k(K + 29), &V::Int(2))?);
    rt::gset(n::G_WORD, rt::pattern(rt::k(K + 30 /* [a-z0-9']*[a-z][a-z0-9']* */), &V::Int(0))?);
    rt::gset(n::G_FRAME, rt::pattern(rt::k(K + 31), &V::Int(2))?);
    rt::gset(n::G_BACK_REFERENCE, rt::pattern(rt::k(K + 32), &V::Int(2))?);
    rt::gset(n::G_KEPT, rt::k(K + 33).clone());
    rt::gset(n::G_NOTHING_LEFT, rt::k(K + 34).clone());
    rt::gset(n::G_LEAST_KEPT, V::Int(20));
    rt::gset(n::G_LEAST_WORDS, V::Int(4));
    rt::gset(n::G_RESTATED, rt::pattern(rt::k(K + 35), &V::Int(2))?);
    rt::gset(n::G_restates_the_answer, rt::def(&SIG_restates_the_answer, vec![], self::restates_the_answer));
    rt::gset(n::G_A_STATE_IS_NOT_A_LIMIT, rt::pattern(rt::k(K + 36), &V::Int(2))?);
    rt::gset(n::G_forms_of, rt::def(&SIG_forms_of, vec![], self::forms_of));
    rt::gset(n::G__carries, rt::def(&SIG__carries, vec![], self::_carries));
    rt::gset(n::G__last_answer, rt::def(&SIG__last_answer, vec![], self::_last_answer));
    rt::gset(n::G__pick, rt::def(&SIG__pick, vec![], self::_pick));
    rt::gset(n::G__take_out, rt::def(&SIG__take_out, vec![], self::_take_out));
    rt::gset(n::G_steps_left, rt::def(&SIG_steps_left, vec![], self::steps_left));
    rt::gset(n::G__the_parts_left, rt::def(&SIG__the_parts_left, vec![], self::_the_parts_left));
    rt::gset(n::G__joined, rt::def(&SIG__joined, vec![], self::_joined));
    rt::gset(n::G__a_fact_put_right, rt::def(&SIG__a_fact_put_right, vec![], self::_a_fact_put_right));
    rt::gset(n::G_NOTHING_THAT_LIMITS, rt::pattern(rt::k(K + 37), &V::Int(0))?);
    rt::gset(n::G_NO_LAUGH_OR_SCARES, rt::pattern(rt::k(K + 38), &V::Int(0))?);
    rt::gset(n::G_a_limit_on_the_answer, rt::def(&SIG_a_limit_on_the_answer, vec![], self::a_limit_on_the_answer));
    rt::gset(n::G_A_LIMIT_SHAPE, rt::pattern(rt::k(K + 39), &V::Int(0))?);
    rt::gset(n::G_MISSED_LIMIT, rt::k(K + 40).clone());
    rt::gset(n::G_a_limit_the_reading_missed, rt::def(&SIG_a_limit_the_reading_missed, vec![], self::a_limit_the_reading_missed));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![], self::reply_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
