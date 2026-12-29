//! Generated from `bot/knowledge/vegetables.py` by tools/py2rs.py.
//!
//! How long a vegetable takes, and what "done" looks like when it gets there.
//!
//! One domain of its own so its many vegetable names cannot change how rare a word is inside
//! another domain's keys (lookup.entries points that out: a new domain may not take a point away
//! from an entry somewhere else).
//!
//! The boiling and steaming times of the vegetables `cooking.py` does not already answer:
//! cauliflower, carrots, cabbage, swede, leek, courgette, asparagus, sweetcorn, spinach, kale,
//! butternut squash, celeriac, mange tout, beetroot, turnip, fennel, pak choi and spring greens.
//! "how long does cauliflower take to boil" was a fallback before this table.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 279;
const K: u32 = 52894;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 22738;
    pub const G_entry: u32 = 22739;
    pub const G_tokens: u32 = 22740;
    pub const G_ANSWERS: u32 = 22741;
    pub const G__phrase_in: u32 = 22742;
    pub const G_VEG_TIME: u32 = 22743;
    pub const G_VEG_HOW: u32 = 22744;
    pub const G_VEG_HOW_EXTRA: u32 = 22745;
    pub const G_VEG_HOW_ASKS: u32 = 22746;
    pub const G_VEG_NAMED_METHOD: u32 = 22747;
    pub const G_VEG_OTHER: u32 = 22748;
    pub const G_VEG_TIME_WORDS: u32 = 22749;
    pub const G_VEG_NOT_FOR_US: u32 = 22750;
    pub const G_VEG_ASK_BETWEEN: u32 = 22751;
    pub const G_VEG_FILLER: u32 = 22752;
    pub const G_VEG_COOK: u32 = 22753;
    pub const G__takes_to: u32 = 22754;
    pub const G_VEG_ASKS: u32 = 22755;
    pub const G__near: u32 = 22756;
    pub const G__a_word: u32 = 22757;
    pub const G__name_in: u32 = 22758;
    pub const G_RULE_OUT: u32 = 22759;
    pub const G__RULE_OUT_REACH: u32 = 22760;
    pub const G__ruled_out: u32 = 22761;
    pub const G__typed_line: u32 = 22762;
    pub const G__reply_for: u32 = 22763;
    pub const G_ROAST_MINUTES: u32 = 22764;
    pub const G_ROAST_WORDS: u32 = 22765;
    pub const G_ROAST_NOT_FOR_US: u32 = 22766;
    pub const G__roast_reply: u32 = 22767;
    pub const G_VEG_EXTRA_AVOID: u32 = 22768;
    pub const G__slug: u32 = 22769;
    pub const G_ENTRIES: u32 = 22770;
    pub const G_WATER_WORDS: u32 = 22771;
    pub const G_WATER_FAMILIES: u32 = 22772;
    pub const G__watery_veg: u32 = 22773;
    pub const G_VEG_SOFT_FAULTS: u32 = 22774;
    pub const G_VEG_SOFT_NAMES: u32 = 22775;
    pub const G_VEG_ROASTED: u32 = 22776;
    pub const G_VEG_WET: u32 = 22777;
    pub const G_VEG_LEAVES: u32 = 22778;
    pub const G_VEG_PODS: u32 = 22779;
    pub const G_VEG_RAW_FAULTS: u32 = 22780;
    pub const G_VEG_PREVENTION: u32 = 22781;
    pub const G_VEG_GENERIC: u32 = 22782;
    pub const G_VEG_COOKED: u32 = 22783;
    pub const G_VEG_BRASSICAS: u32 = 22784;
    pub const G__soft_veg: u32 = 22785;
}


/// True when the phrase is in the line, on word boundaries ("soft" is not "soften").
pub fn _phrase_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_phrase = a[1].clone();
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 0 /* (?<![a-z]) */), &rt::b(B::re_escape, &[v_phrase.clone()], &[])?)?, rt::k(K + 1 /* (?![a-z]) */))?, v_text.clone()], &[])?)));
}
static SIG__phrase_in: rt::Sig = rt::Sig { name: "_phrase_in", params: &["text", "phrase"], positional: 2, vararg: false, kwarg: false };

/// True for "carrots take to roast" and "carrots take in the oven", and nothing else.
pub fn _takes_to(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_position = a[1].clone();
    let mut v_spot = a[2].clone();
    let mut v_between = V::Undef;
    v_between = rt::slice(&v_words, &rt::add(&v_position, &V::Int(1))?, &v_spot, &V::None)?;
    if (!rt::truthy(&v_between) || !{ let mut r1 = true;
    'g1: for x2 in rt::iter(&v_between)? {
    let v_word = x2;
    if !rt::contains(&rt::g(n::G_VEG_FILLER), &v_word)? { r1 = false; break 'g1; }
    }
r1 }) {
        return Ok(V::Bool(false));
    }
    if { let mut r3 = false;
    'g3: for x4 in rt::iter(&v_between)? {
    let v_word = x4;
    if rt::contains(&rt::g(n::G_VEG_COOK), &v_word)? { r3 = true; break 'g3; }
    }
r3 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r5 = false;
    'g5: for x6 in rt::iter(&v_between)? {
    let v_word = x6;
    if rt::contains(rt::k(K + 2), &v_word)? { r5 = true; break 'g5; }
    }
r5 }));
}
static SIG__takes_to: rt::Sig = rt::Sig { name: "_takes_to", params: &["words", "position", "spot"], positional: 3, vararg: false, kwarg: false };

/// Where the phrase sits among the words of the line, or None.
///
/// The plural counts as the same word: "how long do i roast carrots" has the method word next
/// to the vegetable, and reading "carrot" alone would have missed it.
pub fn _near(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_phrase = a[1].clone();
    let mut v_wanted = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    v_wanted = rt::lower(&rt::str(&v_phrase))?;
    'l8: for x7 in rt::iter(&rt::b(B::enumerate, &[rt::split(&rt::method(&rt::lower(&rt::str(&v_text))?, "replace", &[rt::k(K + 3 /* ' */).clone(), rt::k(K + 4 /*   */).clone()], &[])?)?], &[])?)? {
        let w9 = x7;
        let u9 = rt::unpack(&w9, 2)?;
        v_index = u9[0].clone();
        v_word = u9[1].clone();
        if (rt::eq(&v_word, &v_wanted) || rt::eq(&v_word, &rt::add(&v_wanted, rt::k(K + 5 /* s */))?) || rt::eq(&rt::add(&v_word, rt::k(K + 5 /* s */))?, &v_wanted)) {
            return Ok(v_index.clone());
        }
    }
    return Ok(V::None);
}
static SIG__near: rt::Sig = rt::Sig { name: "_near", params: &["text", "phrase"], positional: 2, vararg: false, kwarg: false };

/// True when the whole word (or its plain plural) is in the line.
///
/// `_same_word` is deliberately loose, which suits a dish name typed with a slip but not a
/// vegetable: it would read "cake" as "kale". A vegetable timing is a claim about one food,
/// so it is matched exactly.
pub fn _a_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_word = a[1].clone();
    let mut v_have = V::Undef;
    let mut v_one = V::Undef;
    v_have = crate::knowledge::lookup::tokens(&[v_text.clone()])?;
    if !rt::truthy(&v_have) {
        return Ok(V::Bool(false));
    }
    'l11: for x10 in rt::iter(&v_have)? {
        v_one = x10;
        if (rt::eq(&v_one, &v_word) || rt::eq(&v_one, &rt::add(&v_word, rt::k(K + 5 /* s */))?) || rt::eq(&rt::add(&v_one, rt::k(K + 5 /* s */))?, &v_word)) {
            return Ok(V::Bool(true));
        }
        if (rt::truthy(&rt::method(&v_one, "endswith", &[rt::k(K + 6 /* es */).clone()], &[])?) && rt::eq(&rt::slice(&v_one, &V::None, &V::Int(-2), &V::None)?, &v_word)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_word: rt::Sig = rt::Sig { name: "_a_word", params: &["text", "word"], positional: 2, vararg: false, kwarg: false };

/// True when `name` is in the line as whole words, singular or plural.
///
/// "mange tout" and "pak choi" are two words, and the plural of "runner bean" is "runner
/// beans": the last word of the name takes the plural, the rest has to match exactly.
pub fn _name_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_name = a[1].clone();
    let mut v_wanted = V::Undef;
    let mut v_have = V::Undef;
    let mut v_last = V::Undef;
    let mut v_i = V::Undef;
    let mut v_run = V::Undef;
    v_wanted = crate::knowledge::lookup::tokens(&[v_name.clone()])?;
    v_have = crate::knowledge::lookup::tokens(&[v_text.clone()])?;
    if (!rt::truthy(&v_wanted) || !rt::truthy(&v_have)) {
        return Ok(V::Bool(false));
    }
    v_last = rt::sub(&V::int(rt::len(&v_wanted)?), &V::Int(1))?;
    'l13: for x12 in rt::iter(&rt::b(B::range, &[rt::add(&rt::sub(&V::int(rt::len(&v_have)?), &V::int(rt::len(&v_wanted)?))?, &V::Int(1))?], &[])?)? {
        v_i = x12;
        v_run = rt::slice(&v_have, &v_i, &rt::add(&v_i, &V::int(rt::len(&v_wanted)?))?, &V::None)?;
        if (rt::eq(&rt::slice(&v_run, &V::None, &v_last, &V::None)?, &rt::slice(&v_wanted, &V::None, &v_last, &V::None)?) && rt::truthy(&self::_a_word(&[rt::method(rt::k(K + 4 /*   */), "join", &[rt::slice(&v_run, &v_last, &V::None, &V::None)?], &[])?, rt::index(&v_wanted, &v_last)?])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__name_in: rt::Sig = rt::Sig { name: "_name_in", params: &["text", "name"], positional: 2, vararg: false, kwarg: false };

/// True when the line names one of these foods only to rule it out.
///
/// The rule-out word has to be close in front of the food it rules out, so "i dont like
/// mushrooms, how long do i cook carrots" keeps the carrot row, and "carrots with no butter"
/// keeps it too: the words after the vegetable are another ingredient's.
pub fn _ruled_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_names = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_name = V::Undef;
    let mut v_wanted = V::Undef;
    let mut v_start = V::Undef;
    let mut v_run = V::Undef;
    let mut v_before = V::Undef;
    v_words = rt::split(&rt::method(&rt::lower(&rt::str(&{ let o14 = v_text.clone(); if rt::truthy(&o14) { o14 } else { rt::k(K + 7 /*  */).clone() } }))?, "replace", &[rt::k(K + 3 /* ' */).clone(), rt::k(K + 4 /*   */).clone()], &[])?)?;
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(false));
    }
    'l16: for x15 in rt::iter(&v_names)? {
        v_name = x15;
        v_wanted = rt::split(&rt::method(&rt::lower(&rt::str(&v_name))?, "replace", &[rt::k(K + 3 /* ' */).clone(), rt::k(K + 4 /*   */).clone()], &[])?)?;
        if !rt::truthy(&v_wanted) {
            continue 'l16;
        }
        'l18: for x17 in rt::iter(&rt::b(B::range, &[rt::add(&rt::sub(&V::int(rt::len(&v_words)?), &V::int(rt::len(&v_wanted)?))?, &V::Int(1))?], &[])?)? {
            v_start = x17;
            v_run = rt::slice(&v_words, &v_start, &rt::add(&v_start, &V::int(rt::len(&v_wanted)?))?, &V::None)?;
            if (!rt::eq(&rt::slice(&v_run, &V::None, &V::Int(-1), &V::None)?, &rt::slice(&v_wanted, &V::None, &V::Int(-1), &V::None)?) && !rt::eq(&v_run, &v_wanted)) {
                continue 'l18;
            }
            if !rt::truthy(&self::_a_word(&[rt::method(rt::k(K + 4 /*   */), "join", &[rt::slice(&v_run, &V::Int(-1), &V::None, &V::None)?], &[])?, rt::index(&v_wanted, &V::Int(-1))?])?) {
                continue 'l18;
            }
            v_before = rt::slice(&v_words, &rt::b(B::max, &[V::Int(0), rt::sub(&v_start, &rt::g(n::G__RULE_OUT_REACH))?], &[])?, &v_start, &V::None)?;
            if { let mut r19 = false;
            'g19: for x20 in rt::iter(&v_before)? {
            let v_word = x20;
            if rt::contains(&rt::g(n::G_RULE_OUT), &v_word)? { r19 = true; break 'g19; }
            }
r19 } {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__ruled_out: rt::Sig = rt::Sig { name: "_ruled_out", params: &["text", "names"], positional: 2, vararg: false, kwarg: false };

/// The line as the person typed it, or "".
///
/// The `understood` an entry is handed has the context words of the conversation appended to
/// it ("and how long does that take egg spinach"), and a follow-up is about the dish, not about
/// its spinach: that line, after a frittata with spinach, was answered "Spinach: 1 to 2
/// minutes" - a true fact and the wrong answer. `memory["understood"]` holds the line typed.
pub fn _typed_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_now = V::Undef;
    if rt::isa(&v_memory, &[B::dict]) {
        v_now = rt::get(&v_memory, rt::k(K + 8 /* understood */))?;
        if (rt::isa(&v_now, &[B::dict]) && rt::truthy(&rt::get(&v_now, rt::k(K + 9 /* text */))?)) {
            return Ok(rt::index(&v_now, rt::k(K + 9 /* text */))?);
        }
    }
    if rt::isa(&v_understood, &[B::dict]) {
        return Ok({ let o21 = rt::get(&v_understood, rt::k(K + 9 /* text */))?; if rt::truthy(&o21) { o21 } else { rt::k(K + 7 /*  */).clone() } });
    }
    return Ok(rt::k(K + 7 /*  */).clone());
}
static SIG__typed_line: rt::Sig = rt::Sig { name: "_typed_line", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The entry for one vegetable: its own time, or how to cook it, or None.
///
/// One entry per vegetable rather than one entry for the table, because a follow-up is
/// answered from the answer just given: `bot/modules/answers.py` narrows the last reply to the
/// figure asked for, and it stands down only when the thing the line names reached an entry of
/// its own. With a single `veg-time` entry every vegetable was the same entry, so "how long to
/// boil a swede" straight after a kohlrabi answer came back "12 to 15 minutes." - the kohlrabi
/// time with its name trimmed off. An entry of its own makes each vegetable a thing of its own.
pub fn _reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_names = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_how = a[2].clone();
    let mut v_answer = V::Undef;
    v_answer = { static SIG: rt::Sig = rt::Sig { name: "answer", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; let v_how = v_how.clone(); let v_names = v_names.clone(); let v_said = v_said.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_how_asked = V::Undef;
    let mut v_where = V::Undef;
    let mut v_name = V::Undef;
    let mut v_position = V::Undef;
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    let mut v_spot = V::Undef;
    let mut v_between = V::Undef;
    let mut v_head = V::Undef;
    v_text = self::_typed_line(&[v_memory.clone(), v_understood.clone()])?;
    if !rt::truthy(&v_text) {
        return Ok(V::None);
    }
    if !{ let mut r22 = false;
    'g22: for x23 in rt::iter(&rt::g(n::G_VEG_ASKS))? {
    let v_word = x23;
    if rt::truthy(&self::_a_word(&[v_text.clone(), v_word.clone()])?) { r22 = true; break 'g22; }
    }
r22 } {
        return Ok(V::None);
    }
    if rt::truthy(&self::_ruled_out(&[v_text.clone(), v_names.clone()])?) {
        return Ok(V::None);
    }
    v_how_asked = V::Bool((!rt::is_none(&v_how) && { let mut r26 = false;
    'g26: for x27 in rt::iter(&rt::g(n::G_VEG_HOW_ASKS))? {
    let v_word = x27;
    if rt::truthy(&self::_a_word(&[v_text.clone(), v_word.clone()])?) { r26 = true; break 'g26; }
    }
r26 } && !{ let mut r28 = false;
    'g28: for x29 in rt::iter(&rt::g(n::G_VEG_TIME_WORDS))? {
    let v_word = x29;
    if rt::truthy(&self::_phrase_in(&[v_text.clone(), v_word.clone()])?) { r28 = true; break 'g28; }
    }
r28 } && !{ let mut r30 = false;
    'g30: for x31 in rt::iter(&rt::g(n::G_VEG_NAMED_METHOD))? {
    let v_word = x31;
    if rt::truthy(&self::_a_word(&[v_text.clone(), v_word.clone()])?) { r30 = true; break 'g30; }
    }
r30 }));
    if (!rt::truthy(&v_how_asked) && !{ let mut r32 = false;
    'g32: for x33 in rt::iter(&rt::g(n::G_VEG_TIME_WORDS))? {
    let v_word = x33;
    if rt::truthy(&self::_phrase_in(&[v_text.clone(), v_word.clone()])?) { r32 = true; break 'g32; }
    }
r32 }) {
        return Ok(V::None);
    }
    if ({ let mut r34 = false;
    'g34: for x35 in rt::iter(rt::k(K + 10))? {
    let v_word = x35;
    if rt::truthy(&self::_a_word(&[v_text.clone(), v_word.clone()])?) { r34 = true; break 'g34; }
    }
r34 } && !{ let mut r36 = false;
    'g36: for x37 in rt::iter(rt::k(K + 11))? {
    let v_word = x37;
    if rt::truthy(&self::_a_word(&[v_text.clone(), v_word.clone()])?) { r36 = true; break 'g36; }
    }
r36 }) {
        return Ok(V::None);
    }
    v_where = V::None;
    'l39: for x38 in rt::iter(&rt::b(B::sorted, &[v_names.clone()], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
        v_name = x38;
        if rt::truthy(&self::_name_in(&[v_text.clone(), v_name.clone()])?) {
            v_where = v_name.clone();
            break 'l39;
        }
    }
    if rt::is_none(&v_where) {
        return Ok(V::None);
    }
    if { let mut r40 = false;
    'g40: for x41 in rt::iter(rt::k(K + 12))? {
    let v_phrase = x41;
    if rt::truthy(&self::_phrase_in(&[v_text.clone(), v_phrase.clone()])?) { r40 = true; break 'g40; }
    }
r40 } {
        return Ok(V::None);
    }
    v_position = self::_near(&[v_text.clone(), rt::index(&rt::split(&v_where)?, &V::Int(-1))?])?;
    v_words = rt::split(&rt::method(&rt::lower(&rt::str(&v_text))?, "replace", &[rt::k(K + 3 /* ' */).clone(), rt::k(K + 4 /*   */).clone()], &[])?)?;
    'l43: for x42 in rt::iter(&rt::g(n::G_VEG_OTHER))? {
        v_word = x42;
        if !rt::truthy(&self::_phrase_in(&[v_text.clone(), v_word.clone()])?) {
            continue 'l43;
        }
        if rt::contains(&rt::split(&v_word)?, &v_where)? {
            return Ok(V::None);
        }
        v_spot = self::_near(&[v_text.clone(), v_word.clone()])?;
        if (rt::is_none(&v_position) || rt::is_none(&v_spot)) {
            continue 'l43;
        }
        if rt::lt(&v_spot, &v_position)? {
            v_between = rt::slice(&v_words, &rt::add(&v_spot, &V::Int(1))?, &v_position, &V::None)?;
            if !{ let mut r44 = false;
            'g44: for x45 in rt::iter(&rt::g(n::G_VEG_ASK_BETWEEN))? {
            let v_ask = x45;
            if rt::contains(&v_between, &v_ask)? { r44 = true; break 'g44; }
            }
r44 } {
                return Ok(V::None);
            }
        } else {
            if (rt::gt(&v_spot, &v_position)? && rt::truthy(&self::_takes_to(&[v_words.clone(), v_position.clone(), v_spot.clone()])?)) {
                return Ok(V::None);
            } else {
                if rt::le(&rt::sub(&v_spot, &v_position)?, &V::Int(2))? {
                    return Ok(V::None);
                }
            }
        }
    }
    v_head = rt::add(&rt::method(&rt::index(&v_where, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_where, &V::Int(1), &V::None, &V::None)?)?;
    if rt::truthy(&v_how_asked) {
        if rt::truthy(&self::_a_word(&[v_text.clone(), rt::k(K + 13 /* frozen */).clone()])?) {
            return Ok(rt::add(&rt::add(&v_head, rt::k(K + 14))?, &v_how)?);
        }
        return Ok(rt::add(&rt::add(&v_head, rt::k(K + 15 /* :  */))?, &v_how)?);
    }
    if !rt::truthy(&v_said) {
        return Ok(rt::add(&rt::add(&v_head, rt::k(K + 15 /* :  */))?, &v_how)?);
    }
    if rt::truthy(&self::_a_word(&[v_text.clone(), rt::k(K + 13 /* frozen */).clone()])?) {
        return Ok(rt::add(&rt::add(&v_head, rt::k(K + 16))?, &v_said)?);
    }
    return Ok(rt::add(&rt::add(&v_head, rt::k(K + 15 /* :  */))?, &v_said)?);
}) };
    return Ok(v_answer.clone());
}
static SIG__reply_for: rt::Sig = rt::Sig { name: "_reply_for", params: &["names", "said", "how"], positional: 3, vararg: false, kwarg: false };

/// How long one vegetable takes in the oven, or None when the line asks something else.
pub fn _roast_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_lowered = V::Undef;
    let mut v_where = V::Undef;
    let mut v_name = V::Undef;
    let mut v_minutes = V::Undef;
    let mut v_how = V::Undef;
    let mut v_head = V::Undef;
    v_text = self::_typed_line(&[v_memory.clone(), v_understood.clone()])?;
    if !rt::truthy(&v_text) {
        return Ok(V::None);
    }
    if !{ let mut r46 = false;
    'g46: for x47 in rt::iter(&rt::g(n::G_ROAST_WORDS))? {
    let v_word = x47;
    if rt::truthy(&self::_phrase_in(&[v_text.clone(), v_word.clone()])?) { r46 = true; break 'g46; }
    }
r46 } {
        return Ok(V::None);
    }
    v_lowered = rt::lower(&rt::str(&v_text))?;
    if { let mut r48 = false;
    'g48: for x49 in rt::iter(&rt::g(n::G_ROAST_NOT_FOR_US))? {
    let v_word = x49;
    if rt::truthy(&self::_a_word(&[v_text.clone(), v_word.clone()])?) { r48 = true; break 'g48; }
    }
r48 } {
        return Ok(V::None);
    }
    if rt::truthy(&self::_ruled_out(&[v_text.clone(), rt::b(B::tuple, &[rt::g(n::G_ROAST_MINUTES)], &[])?])?) {
        return Ok(V::None);
    }
    v_where = V::None;
    'l51: for x50 in rt::iter(&rt::b(B::sorted, &[rt::g(n::G_ROAST_MINUTES)], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
        v_name = x50;
        if rt::truthy(&self::_name_in(&[v_text.clone(), v_name.clone()])?) {
            v_where = v_name.clone();
            break 'l51;
        }
    }
    if rt::is_none(&v_where) {
        return Ok(V::None);
    }
    let w52 = rt::method(&rt::g(n::G_ROAST_MINUTES), "get", &[v_where.clone(), rt::k(K + 17).clone()], &[])?;
    let u52 = rt::unpack(&w52, 2)?;
    v_minutes = u52[0].clone();
    v_how = u52[1].clone();
    v_head = rt::add(&rt::method(&rt::index(&v_where, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_where, &V::Int(1), &V::None, &V::None)?)?;
    return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&v_head, rt::k(K + 15 /* :  */))?, &v_minutes)?, rt::k(K + 18 /*  minutes in the oven at 200C (180C fan),  */))?, &v_how)?, rt::k(K + 19))?);
}
static SIG__roast_reply: rt::Sig = rt::Sig { name: "_roast_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// An entry id for a vegetable: "butternut squash" is `veg-butternut-squash`.
pub fn _slug(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_name = a[0].clone();
    return Ok(rt::add(rt::k(K + 20 /* veg- */), &rt::method(&rt::b(B::re_sub, &[rt::k(K + 21 /* [^a-z0-9]+ */).clone(), rt::k(K + 22 /* - */).clone(), rt::lower(&v_name)?], &[])?, "strip", &[rt::k(K + 22 /* - */).clone()], &[])?)?);
}
static SIG__slug: rt::Sig = rt::Sig { name: "_slug", params: &["name"], positional: 1, vararg: false, kwarg: false };

/// The fix for a vegetable that has gone wet, per family; None when the line names none.
pub fn _watery_veg(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_text = V::Undef;
    let mut v_best = V::Undef;
    let mut v_names = V::Undef;
    let mut v_fix = V::Undef;
    let mut v_name = V::Undef;
    v_words = if rt::isa(&v_understood, &[B::dict]) { rt::get(&v_understood, rt::k(K + 23 /* words */))? } else { V::None };
    v_text = { let o56 = rt::join(rt::k(K + 4 /*   */), { let mut l57: Vec<V> = Vec::new();
    for x58 in rt::iter(&{ let o59 = v_words.clone(); if rt::truthy(&o59) { o59 } else { rt::k(K + 25).clone() } })? {
    let v_word = x58;
    l57.push(rt::str(&v_word));
    }
l57 })?; if rt::truthy(&o56) { o56 } else { rt::str(&{ let o53 = rt::get(&{ let o55 = v_understood.clone(); if rt::truthy(&o55) { o55 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 24 /* clean */))?; if rt::truthy(&o53) { o53 } else { rt::k(K + 7 /*  */).clone() } }) } };
    v_text = rt::lower(&v_text)?;
    v_best = V::None;
    'l61: for x60 in rt::iter(&rt::g(n::G_WATER_FAMILIES))? {
        let w62 = x60;
        let u62 = rt::unpack(&w62, 2)?;
        v_names = u62[0].clone();
        v_fix = u62[1].clone();
        'l64: for x63 in rt::iter(&v_names)? {
            v_name = x63;
            if (rt::truthy(&self::_phrase_in(&[v_text.clone(), v_name.clone()])?) && (rt::is_none(&v_best) || rt::gt(&V::int(rt::len(&v_name)?), &rt::index(&v_best, &V::Int(0))?)?)) {
                v_best = V::tuple(vec![V::int(rt::len(&v_name)?), v_fix.clone()]);
            }
        }
    }
    return Ok(if rt::truthy(&v_best) { rt::index(&v_best, &V::Int(1))? } else { V::None });
}
static SIG__watery_veg: rt::Sig = rt::Sig { name: "_watery_veg", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The fix for a vegetable that came out soft, wet or limp, or None.
pub fn _soft_veg(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    if (!rt::isa(&v_text, &[B::str]) || !rt::truthy(&v_text)) {
        return Ok(V::None);
    }
    if (!{ let mut r65 = false;
    'g65: for x66 in rt::iter(&rt::g(n::G_VEG_SOFT_NAMES))? {
    let v_name = x66;
    if rt::truthy(&self::_name_in(&[v_text.clone(), v_name.clone()])?) { r65 = true; break 'g65; }
    }
r65 } && rt::isa(&v_understood, &[B::dict])) {
        v_said = rt::lower(&rt::str(&{ let o67 = rt::get(&v_understood, rt::k(K + 9 /* text */))?; if rt::truthy(&o67) { o67 } else { rt::k(K + 7 /*  */).clone() } }))?;
        if (rt::truthy(&v_said) && !rt::eq(&v_said, &v_text)) {
            v_text = v_said.clone();
        }
    }
    if { let mut r68 = false;
    'g68: for x69 in rt::iter(rt::k(K + 26))? {
    let v_word = x69;
    if rt::truthy(&self::_phrase_in(&[v_text.clone(), v_word.clone()])?) { r68 = true; break 'g68; }
    }
r68 } {
        return Ok(rt::k(K + 27).clone());
    }
    if ({ let mut r70 = false;
    'g70: for x71 in rt::iter(&rt::g(n::G_VEG_RAW_FAULTS))? {
    let v_word = x71;
    if rt::truthy(&self::_phrase_in(&[v_text.clone(), v_word.clone()])?) { r70 = true; break 'g70; }
    }
r70 } && !{ let mut r72 = false;
    'g72: for x73 in rt::iter(&rt::g(n::G_VEG_COOKED))? {
    let v_word = x73;
    if rt::truthy(&self::_phrase_in(&[v_text.clone(), v_word.clone()])?) { r72 = true; break 'g72; }
    }
r72 }) {
        return Ok(rt::k(K + 28).clone());
    }
    if ({ let mut r74 = false;
    'g74: for x75 in rt::iter(&rt::g(n::G_VEG_PREVENTION))? {
    let v_word = x75;
    if rt::truthy(&self::_phrase_in(&[v_text.clone(), v_word.clone()])?) { r74 = true; break 'g74; }
    }
r74 } && !{ let mut r76 = false;
    'g76: for x77 in rt::iter(&rt::g(n::G_VEG_GENERIC))? {
    let v_word = x77;
    if rt::truthy(&self::_name_in(&[v_text.clone(), v_word.clone()])?) { r76 = true; break 'g76; }
    }
r76 }) {
        return Ok(V::None);
    }
    if { let mut r78 = false;
    'g78: for x79 in rt::iter(&rt::g(n::G_VEG_PODS))? {
    let v_name = x79;
    if rt::truthy(&self::_name_in(&[v_text.clone(), v_name.clone()])?) { r78 = true; break 'g78; }
    }
r78 } {
        return Ok(rt::k(K + 29).clone());
    }
    if { let mut r80 = false;
    'g80: for x81 in rt::iter(&rt::g(n::G_VEG_LEAVES))? {
    let v_name = x81;
    if rt::truthy(&self::_name_in(&[v_text.clone(), v_name.clone()])?) { r80 = true; break 'g80; }
    }
r80 } {
        return Ok(rt::k(K + 30).clone());
    }
    if { let mut r82 = false;
    'g82: for x83 in rt::iter(&rt::g(n::G_VEG_BRASSICAS))? {
    let v_name = x83;
    if rt::truthy(&self::_name_in(&[v_text.clone(), v_name.clone()])?) { r82 = true; break 'g82; }
    }
r82 } {
        return Ok(rt::k(K + 31).clone());
    }
    if { let mut r84 = false;
    'g84: for x85 in rt::iter(&rt::g(n::G_VEG_WET))? {
    let v_name = x85;
    if rt::truthy(&self::_name_in(&[v_text.clone(), v_name.clone()])?) { r84 = true; break 'g84; }
    }
r84 } {
        return Ok(rt::k(K + 32).clone());
    }
    if { let mut r86 = false;
    'g86: for x87 in rt::iter(&rt::g(n::G_VEG_ROASTED))? {
    let v_word = x87;
    if rt::truthy(&self::_phrase_in(&[v_text.clone(), v_word.clone()])?) { r86 = true; break 'g86; }
    }
r86 } {
        return Ok(rt::k(K + 33).clone());
    }
    return Ok(rt::k(K + 34).clone());
}
static SIG__soft_veg: rt::Sig = rt::Sig { name: "_soft_veg", params: &["text", "understood"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_tokens, rt::import_from(crate::knowledge::lookup::ID, "tokens")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 35).clone());
    rt::gset(n::G__phrase_in, rt::def(&SIG__phrase_in, vec![], self::_phrase_in));
    rt::gset(n::G_VEG_TIME, rt::k(K + 36).clone());
    rt::gset(n::G_VEG_HOW, rt::k(K + 37).clone());
    rt::gset(n::G_VEG_HOW_EXTRA, rt::k(K + 38).clone());
    rt::gset(n::G_VEG_HOW_ASKS, rt::k(K + 39).clone());
    rt::gset(n::G_VEG_NAMED_METHOD, rt::k(K + 40).clone());
    rt::gset(n::G_VEG_OTHER, rt::k(K + 41).clone());
    rt::gset(n::G_VEG_TIME_WORDS, rt::k(K + 42).clone());
    rt::gset(n::G_VEG_NOT_FOR_US, rt::k(K + 43).clone());
    rt::gset(n::G_VEG_ASK_BETWEEN, rt::k(K + 44).clone());
    rt::gset(n::G_VEG_FILLER, rt::k(K + 45).clone());
    rt::gset(n::G_VEG_COOK, rt::k(K + 46).clone());
    rt::gset(n::G__takes_to, rt::def(&SIG__takes_to, vec![], self::_takes_to));
    rt::gset(n::G_VEG_ASKS, rt::k(K + 47).clone());
    rt::gset(n::G__near, rt::def(&SIG__near, vec![], self::_near));
    rt::gset(n::G__a_word, rt::def(&SIG__a_word, vec![], self::_a_word));
    rt::gset(n::G__name_in, rt::def(&SIG__name_in, vec![], self::_name_in));
    rt::gset(n::G_RULE_OUT, rt::k(K + 48).clone());
    rt::gset(n::G__RULE_OUT_REACH, V::Int(4));
    rt::gset(n::G__ruled_out, rt::def(&SIG__ruled_out, vec![], self::_ruled_out));
    rt::gset(n::G__typed_line, rt::def(&SIG__typed_line, vec![], self::_typed_line));
    rt::gset(n::G__reply_for, rt::def(&SIG__reply_for, vec![V::Undef, V::Undef, V::None], self::_reply_for));
    rt::gset(n::G_ROAST_MINUTES, rt::k(K + 49).clone());
    rt::gset(n::G_ROAST_WORDS, rt::k(K + 50).clone());
    rt::gset(n::G_ROAST_NOT_FOR_US, rt::k(K + 51).clone());
    rt::gset(n::G__roast_reply, rt::def(&SIG__roast_reply, vec![], self::_roast_reply));
    rt::gset(n::G_VEG_EXTRA_AVOID, rt::k(K + 52).clone());
    rt::gset(n::G__slug, rt::def(&SIG__slug, vec![], self::_slug));
    rt::gset(n::G_ENTRIES, rt::add(&V::tuple({ let mut l88: Vec<V> = Vec::new();
    for x89 in rt::iter(&rt::g_checked(n::G_VEG_TIME, "VEG_TIME")?)? {
    let u90 = rt::unpack(&x89, 2)?;
    let v_names = u90[0].clone();
    let v_said = u90[1].clone();
    l88.push(crate::knowledge::lookup::entry(&[self::_slug(&[rt::index(&v_names, &V::Int(0))?])?, V::tuple(vec![v_names.clone(), rt::g_checked(n::G_VEG_ASKS, "VEG_ASKS")?]), self::_reply_for(&[v_names.clone(), v_said.clone(), rt::get(&rt::g_checked(n::G_VEG_HOW, "VEG_HOW")?, &rt::index(&v_names, &V::Int(0))?)?])?, rt::add(&rt::g_checked(n::G_VEG_NOT_FOR_US, "VEG_NOT_FOR_US")?, &rt::method(&rt::g_checked(n::G_VEG_EXTRA_AVOID, "VEG_EXTRA_AVOID")?, "get", &[rt::index(&v_names, &V::Int(0))?, rt::k(K + 25).clone()], &[])?)?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    }
l88 }), &V::tuple({ let mut l91: Vec<V> = Vec::new();
    for x92 in rt::iter(&rt::g_checked(n::G_VEG_HOW_EXTRA, "VEG_HOW_EXTRA")?)? {
    let u93 = rt::unpack(&x92, 2)?;
    let v_names = u93[0].clone();
    let v_how = u93[1].clone();
    l91.push(crate::knowledge::lookup::entry(&[self::_slug(&[rt::index(&v_names, &V::Int(0))?])?, V::tuple(vec![v_names.clone(), rt::g_checked(n::G_VEG_ASKS, "VEG_ASKS")?]), self::_reply_for(&[v_names.clone(), V::None, v_how.clone()])?, rt::g_checked(n::G_VEG_NOT_FOR_US, "VEG_NOT_FOR_US")?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    }
l91 }))?);
    rt::gset(n::G_ENTRIES, rt::add(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, &V::tuple(vec![crate::knowledge::lookup::entry(&[rt::k(K + 53 /* veg-roast */).clone(), V::tuple(vec![rt::b(B::tuple, &[rt::g_checked(n::G_ROAST_MINUTES, "ROAST_MINUTES")?], &[])?, rt::k(K + 54).clone()]), rt::g(n::G__roast_reply), rt::g_checked(n::G_VEG_NOT_FOR_US, "VEG_NOT_FOR_US")?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]))?);
    rt::gset(n::G_ENTRIES, rt::add(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, &V::tuple(vec![crate::knowledge::lookup::entry(&[rt::k(K + 55 /* veg-chips-crisp */).clone(), rt::k(K + 56).clone(), rt::k(K + 57).clone(), rt::k(K + 58).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 59 /* fried-crisp */).clone(), rt::k(K + 60).clone(), rt::k(K + 61).clone(), rt::k(K + 62).clone(), V::Int(5), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]))?);
    rt::gset(n::G_WATER_WORDS, rt::k(K + 63).clone());
    rt::gset(n::G_WATER_FAMILIES, rt::k(K + 64).clone());
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_ENTRIES, rt::add(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, &V::tuple(vec![crate::knowledge::lookup::entry(&[rt::k(K + 65 /* veg-watery */).clone(), V::tuple(vec![V::tuple({ let mut l94: Vec<V> = Vec::new();
    for x95 in rt::iter(&rt::g_checked(n::G_WATER_FAMILIES, "WATER_FAMILIES")?)? {
    let u96 = rt::unpack(&x95, 2)?;
    let v_names = u96[0].clone();
    let v__fix = u96[1].clone();
    for x97 in rt::iter(&v_names)? {
    let v_name = x97;
    l94.push(v_name.clone());
    }
    }
l94 }), rt::g_checked(n::G_WATER_WORDS, "WATER_WORDS")?]), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    Ok(self::_watery_veg(&[v_understood.clone()])?)
}) }, rt::k(K + 66).clone(), V::Int(5), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]))?);
    rt::gset(n::G__watery_veg, rt::def(&SIG__watery_veg, vec![], self::_watery_veg));
    rt::gset(n::G_VEG_SOFT_FAULTS, rt::k(K + 67).clone());
    rt::gset(n::G_VEG_SOFT_NAMES, rt::add(&rt::add(&rt::add(&V::tuple({ let mut l98: Vec<V> = Vec::new();
    for x99 in rt::iter(&rt::g_checked(n::G_VEG_TIME, "VEG_TIME")?)? {
    let u100 = rt::unpack(&x99, 2)?;
    let v_names = u100[0].clone();
    let v__said = u100[1].clone();
    for x101 in rt::iter(&v_names)? {
    let v_name = x101;
    l98.push(v_name.clone());
    }
    }
l98 }), &V::tuple({ let mut l102: Vec<V> = Vec::new();
    for x103 in rt::iter(&rt::g_checked(n::G_VEG_HOW_EXTRA, "VEG_HOW_EXTRA")?)? {
    let u104 = rt::unpack(&x103, 2)?;
    let v_names = u104[0].clone();
    let v__how = u104[1].clone();
    for x105 in rt::iter(&v_names)? {
    let v_name = x105;
    l102.push(v_name.clone());
    }
    }
l102 }))?, &rt::b(B::tuple, &[rt::g_checked(n::G_VEG_HOW, "VEG_HOW")?], &[])?)?, rt::k(K + 68))?);
    rt::gset(n::G_VEG_ROASTED, rt::k(K + 69).clone());
    rt::gset(n::G_VEG_WET, rt::k(K + 70).clone());
    rt::gset(n::G_VEG_LEAVES, rt::k(K + 71).clone());
    rt::gset(n::G_VEG_PODS, rt::k(K + 72).clone());
    rt::gset(n::G_VEG_RAW_FAULTS, rt::k(K + 73).clone());
    rt::gset(n::G_VEG_PREVENTION, rt::k(K + 74).clone());
    rt::gset(n::G_VEG_GENERIC, rt::k(K + 75).clone());
    rt::gset(n::G_VEG_COOKED, rt::k(K + 76).clone());
    rt::gset(n::G_VEG_BRASSICAS, rt::k(K + 77).clone());
    rt::gset(n::G__soft_veg, rt::def(&SIG__soft_veg, vec![V::Undef, V::None], self::_soft_veg));
    rt::gset(n::G_ENTRIES, rt::add(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, &V::tuple(vec![crate::knowledge::lookup::entry(&[rt::k(K + 78 /* veg-gone-soft */).clone(), V::tuple(vec![rt::g_checked(n::G_VEG_SOFT_NAMES, "VEG_SOFT_NAMES")?, rt::g_checked(n::G_VEG_SOFT_FAULTS, "VEG_SOFT_FAULTS")?]), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    Ok(self::_soft_veg(&[self::_typed_line(&[v_memory.clone(), v_understood.clone()])?, v_understood.clone()])?)
}) }, rt::k(K + 79).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]))?);
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    Ok(())
}
