//! Generated from `bot/knowledge/explains.py` by tools/py2rs.py.
//!
//! Everyday things explained: how a machine, a screen or a system actually works.
//!
//! Answers lane domain. People ask about the world the way a curious friend would - "how does
//! wifi work", "how does a washing machine work", "what is a heat pump" - and main had no entry
//! for any of them, so the whole class of question met the search hedge. Where a repair entry
//! already answered the trouble ("my washing machine is not working"), it also took the
//! explanation, so "how does a washing machine work" got fault-finding steps.
//!
//! The key is the machine plus the explain ask, never the machine alone: the subject is what the
//! line is about, but a line about a broken one is a different question. Each entry therefore
//! carries EXPLAIN in `ask` (a "how", "what" or "why" must be in the line) and TROUBLE in
//! `avoid` (a fault word turns it off), so a repair line keeps its repair answer.
//!
//! The reply is the mechanism in the first sentence, then the one detail that makes it click -
//! the same shape as bot/knowledge/science.py, which owns the physics half (why the sky is blue,
//! why ice floats). This file owns the made things: networks, screens, the kitchen, the heating.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 174;
const K: u32 = 22513;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 15024;
    pub const G_A_WHAT_TO_WEAR: u32 = 15025;
    pub const G_entry: u32 = 15026;
    pub const G_not_the_ask_about_the_order: u32 = 15027;
    pub const G_ANSWERS: u32 = 15028;
    pub const G_EXPLAIN: u32 = 15029;
    pub const G_WORKS: u32 = 15030;
    pub const G_SPELLED: u32 = 15031;
    pub const G_ASKS_A_NAME: u32 = 15032;
    pub const G_TROUBLE: u32 = 15033;
    pub const G_SYMPTOM: u32 = 15034;
    pub const G_THE_HOUR: u32 = 15035;
    pub const G__explain: u32 = 15036;
    pub const G__HOW_TO_ASK: u32 = 15037;
    pub const G__ASKS_THE_MECHANISM: u32 = 15038;
    pub const G__not_a_how_to_ask: u32 = 15039;
    pub const G__not_a_telling: u32 = 15040;
    pub const G__not_a_garden_chat: u32 = 15041;
    pub const G__as_written: u32 = 15042;
    pub const G__ASK_BEFORE: u32 = 15043;
    pub const G__ASK_AFTER: u32 = 15044;
    pub const G__about_the_word: u32 = 15045;
    pub const G__both: u32 = 15046;
    pub const G__name: u32 = 15047;
    pub const G__A_DEVICE_IN_THE_LINE: u32 = 15048;
    pub const G__SPACE_AS_A_NEED: u32 = 15049;
    pub const G__SPACE_FOR_A_THING: u32 = 15050;
    pub const G__SPACE_IN_A_PLACE: u32 = 15051;
    pub const G__SPACE_TO_DO_A_JOB: u32 = 15052;
    pub const G__A_SIZE_ASK: u32 = 15053;
    pub const G__THE_ASK_TO_MAKE_ROOM: u32 = 15054;
    pub const G_not_the_space_in_a_relationship: u32 = 15055;
    pub const G_ENTRIES: u32 = 15056;
    pub const G_COIL_NAMES: u32 = 15057;
    pub const G_COIL_ASKS: u32 = 15058;
    pub const G_NOT_A_COIL: u32 = 15059;
    pub const G_NOT_A_COIL_QUESTION: u32 = 15060;
    pub const G_SPELLED_OUT: u32 = 15061;
    pub const G_SPELLED_OUT_STAND_DOWN: u32 = 15062;
    pub const G_DIFFERENCE_CLAIM_SKIP: u32 = 15063;
    pub const G_DIFFERENCES: u32 = 15064;
    pub const G_DIFFERENCE_ASKS: u32 = 15065;
    pub const G_DIFFERENCE_STRONG_ASKS: u32 = 15066;
    pub const G_DIFFERENCE_NAMES: u32 = 15067;
    pub const G_DIFFERENCE_FILLER: u32 = 15068;
    pub const G_DIFFERENCE_MINE: u32 = 15069;
    pub const G__names_in: u32 = 15070;
    pub const G__is_a_difference_ask: u32 = 15071;
    pub const G__difference: u32 = 15072;
    pub const G__COIL_HURT: u32 = 15073;
    pub const G__COIL_LIFE: u32 = 15074;
    pub const G__COIL_FREE: u32 = 15075;
    pub const G__COIL_BLEED: u32 = 15076;
    pub const G__COIL_OUT: u32 = 15077;
    pub const G__COIL_YOUNG: u32 = 15078;
    pub const G__COIL_BABY: u32 = 15079;
    pub const G__COIL_SOON: u32 = 15080;
    pub const G__COIL_EFFECT: u32 = 15081;
    pub const G__COIL_SAFE: u32 = 15082;
    pub const G__COIL_AFTER: u32 = 15083;
    pub const G__COIL_PREGNANT: u32 = 15084;
    pub const G__COIL_LOST: u32 = 15085;
    pub const G__COIL_REMOVAL_ASK: u32 = 15086;
    pub const G__coil_line: u32 = 15087;
    pub const G__the_coil: u32 = 15088;
    pub const G__MOVE_OR_STAY: u32 = 15089;
    pub const G__DIY_OR_A_TRADE: u32 = 15090;
    pub const G__TRADES: u32 = 15091;
    pub const G__DO_IT_MYSELF: u32 = 15092;
    pub const G_CHOOSING: u32 = 15093;
    pub const G__choosing_rows: u32 = 15094;
    pub const G_CHOOSING_NAMES: u32 = 15095;
    pub const G_CHOOSING_ASKS: u32 = 15096;
    pub const G__choosing: u32 = 15097;
    pub const G__one_of_them_is_actually_named: u32 = 15098;
    pub const G__GOVERNMENT_ASK: u32 = 15099;
    pub const G__NOT_CIVICS: u32 = 15100;
    pub const G__ANOTHER_COUNTRY: u32 = 15101;
    pub const G__A_PARTY_TALLY: u32 = 15102;
    pub const G__only_this_country: u32 = 15103;
    pub const G__not_one_party: u32 = 15104;
    pub const G__OWN_SUBJECT: u32 = 15105;
    pub const G__NOT_CIVICS_ELSE: u32 = 15106;
    pub const G__CIVICS_ASK: u32 = 15107;
    pub const G__civics_new: u32 = 15108;
    pub const G__civics: u32 = 15109;
}


/// One explanation, keyed on the thing named plus the ask for its mechanism.
pub fn _explain(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_id = a[0].clone();
    let mut v_subject = a[1].clone();
    let mut v_reply = a[2].clone();
    let mut v_bias = a[3].clone();
    let mut v_avoid = a[4].clone();
    let mut v_guard = a[5].clone();
    let mut v_named = V::Undef;
    v_named = { let mut d1 = rt::Dict::default();
rt::dict_put(&mut d1, rt::k(K + 0 /* guard */).clone(), if rt::is_none(&v_guard) { rt::g(n::G__not_a_how_to_ask) } else { { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_guard = v_guard.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok({ let o2 = self::_not_a_how_to_ask(&[v_understood.clone()])?; if !rt::truthy(&o2) { o2 } else { rt::call(&v_guard.clone(), &[v_understood.clone()], &[])? } })
}) } })?;
V::dict(d1) };
    return Ok(rt::call(&rt::g(crate::knowledge::lookup::n::G_entry), &[v_id.clone(), V::tuple(vec![v_subject.clone(), rt::g(n::G_WORKS)]), v_reply.clone()], &{ let mut w3: Vec<(&'static str, V)> = Vec::new(); w3.push(("avoid", rt::add(&rt::add(&rt::g(n::G_TROUBLE), &rt::g(n::G_SYMPTOM))?, &rt::b(B::tuple, &[v_avoid.clone()], &[])?)?)); w3.push(("ask", rt::g(n::G_EXPLAIN))); w3.push(("bias", v_bias.clone())); w3.extend(rt::keywords(&v_named)?); w3 })?);
}
static SIG__explain: rt::Sig = rt::Sig { name: "_explain", params: &["id", "subject", "reply", "bias", "avoid", "guard"], positional: 6, vararg: false, kwarg: false };

/// False when the line asks the person's own what-to-do and never asks how the thing works.
pub fn _not_a_how_to_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_read = V::Undef;
    let mut v_said = V::Undef;
    v_read = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_said = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o6 = rt::get(&v_read, rt::k(K + 4 /* clean */))?; if rt::truthy(&o6) { o6 } else { { let o5 = rt::get(&v_read, rt::k(K + 3 /* text */))?; if rt::truthy(&o5) { o5 } else { rt::k(K + 2 /*  */).clone() } } } }))?)?], &[])?;
    if !rt::truthy(&rt::method(&rt::g(n::G__HOW_TO_ASK), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__ASKS_THE_MECHANISM), "search", &[v_said.clone()], &[])?)));
}
static SIG__not_a_how_to_ask: rt::Sig = rt::Sig { name: "_not_a_how_to_ask", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// "telly" is one edit from "tells", and the fuzzy match is worth keeping for the nickname.
///
/// "What is a telly" wants how the screen makes a picture, so the word stays in the key; "what
/// do i say when a friend tells me she is pregnant" is news you answer with congratulations, and
/// the only thing that made it a television was that one-edit match on "tells". A line with a
/// telling in it is a person's news, whichever row it lands on.
pub fn _not_a_telling(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    v_words = { let o7 = rt::get(&{ let o9 = v_understood.clone(); if rt::truthy(&o9) { o9 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* words */))?; if rt::truthy(&o7) { o7 } else { V::list(vec![]) } };
    return Ok(V::Bool(!{ let mut r10 = false;
    'g10: for x11 in rt::iter(&v_words)? {
    let v_word = x11;
    if (rt::truthy(&rt::method(&rt::lower(&rt::str(&v_word))?, "startswith", &[rt::k(K + 6 /* tell */).clone()], &[])?) && !rt::contains(rt::k(K + 7), &rt::lower(&rt::str(&v_word))?)?) { r10 = true; break 'g10; }
    }
r10 }));
}
static SIG__not_a_telling: rt::Sig = rt::Sig { name: "_not_a_telling", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// "spring" in a chat about the garden is the season, and the garden answers it.
pub fn _not_a_garden_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_topics = V::Undef;
    let mut v_key = V::Undef;
    let mut v_held = V::Undef;
    let mut v_line = V::Undef;
    v_topics = V::list(vec![]);
    'l13: for x12 in rt::iter(rt::k(K + 8))? {
        v_key = x12;
        v_held = rt::get(&{ let o15 = v_understood.clone(); if rt::truthy(&o15) { o15 } else { V::dict(rt::Dict::default()) } }, &v_key)?;
        if rt::isa(&v_held, &[B::str]) {
            let _ = rt::method(&v_topics, "append", &[v_held.clone()], &[])?;
        } else {
            if rt::isa(&v_held, &[B::list, B::tuple, B::set]) {
                let _ = rt::method(&v_topics, "extend", &[rt::generator({ let mut l16: Vec<V> = Vec::new();
                for x17 in rt::iter(&v_held)? {
                let v_one = x17;
                l16.push(rt::str(&v_one));
                }
l16 })], &[])?;
            }
        }
    }
    if rt::contains(&v_topics, rt::k(K + 9 /* garden-and-plants */))? {
        return Ok(V::Bool(false));
    }
    v_line = rt::add(&rt::add(rt::k(K + 1 /*   */), &rt::b(B::re_sub, &[rt::k(K + 10 /* [^a-z0-9' ]+ */).clone(), rt::k(K + 1 /*   */).clone(), rt::lower(&rt::str(&{ let o21 = rt::get(&{ let o23 = v_understood.clone(); if rt::truthy(&o23) { o23 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* clean */))?; if rt::truthy(&o21) { o21 } else { { let o18 = rt::get(&{ let o20 = v_understood.clone(); if rt::truthy(&o20) { o20 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* text */))?; if rt::truthy(&o18) { o18 } else { rt::k(K + 2 /*  */).clone() } } } }))?], &[])?)?, rt::k(K + 1 /*   */))?;
    return Ok(V::Bool(!{ let mut r24 = false;
    'g24: for x25 in rt::iter(rt::k(K + 11))? {
    let v_word = x25;
    if rt::contains(&v_line, &rt::rem(rt::k(K + 12 /*  %s  */), &v_word)?)? { r24 = true; break 'g24; }
    }
r24 }));
}
static SIG__not_a_garden_chat: rt::Sig = rt::Sig { name: "_not_a_garden_chat", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The letters the row is about, spelled as the row spells them, or the long name.
///
/// A three or four letter key also catches the inflections of longer words: the matcher reads
/// "paying" as a form of "pay", and "paye" comes out of that same stem, so the PAYE row answered
/// "what should i be paying" with what PAYE stands for - a wage question handed a tax form. The
/// row is about the letters, so it wants one of its own words in the line as typed ("paye",
/// "pips", "a&e"), or the name written out ("pay as you earn", "personal independence payment").
/// A form of another word is not the letters.
pub fn _as_written(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_single = V::Undef;
    let mut v_phrased = V::Undef;
    let mut v_guard = V::Undef;
    v_single = V::tuple({ let mut l26: Vec<V> = Vec::new();
    for x27 in rt::iter(&v_words)? {
    let v_word = x27;
    if !!rt::contains(&v_word, rt::k(K + 1 /*   */))? { continue; }
    l26.push(v_word.clone());
    }
l26 });
    v_phrased = V::tuple({ let mut l28: Vec<V> = Vec::new();
    for x29 in rt::iter(&v_words)? {
    let v_word = x29;
    if !rt::contains(&v_word, rt::k(K + 1 /*   */))? { continue; }
    l28.push(v_word.clone());
    }
l28 });
    v_guard = { static SIG: rt::Sig = rt::Sig { name: "guard", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_phrased = v_phrased.clone(); let v_single = v_single.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_word = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 1 /*   */), &rt::lower(&rt::str(&{ let o31 = rt::get(&v_understood, rt::k(K + 4 /* clean */))?; if rt::truthy(&o31) { o31 } else { { let o30 = rt::get(&v_understood, rt::k(K + 3 /* text */))?; if rt::truthy(&o30) { o30 } else { rt::k(K + 2 /*  */).clone() } } } }))?)?, rt::k(K + 1 /*   */))?;
    'l33: for x32 in rt::iter(&v_single)? {
        v_word = x32;
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 13 /* (?<![a-z]) */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 14 /* (?![a-z]) */))?, v_text.clone()], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool({ let mut r34 = false;
    'g34: for x35 in rt::iter(&v_phrased)? {
    let v_word = x35;
    if rt::contains(&v_text, &rt::add(&rt::add(rt::k(K + 1 /*   */), &v_word)?, rt::k(K + 1 /*   */))?)? { r34 = true; break 'g34; }
    }
r34 }));
}) };
    return Ok(v_guard.clone());
}
static SIG__as_written: rt::Sig = rt::Sig { name: "_as_written", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// A guard for one acronym row: true when the line is asking about the letters themselves.
///
/// `subject` is the row's own tuple of spellings, so "e g" and "eg" both count. Read as a guard
/// and not as an ask, because an ask is a word anywhere in the line and the whole fault was that
/// "what" anywhere in the line is not the same as asking what the letters mean.
pub fn _about_the_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_subject = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_guard = V::Undef;
    v_words = V::list({ let mut l36: Vec<V> = Vec::new();
    for x37 in rt::iter(&v_subject)? {
    let v_one = x37;
    if !rt::truthy(&rt::strip(&rt::str(&v_one))?) { continue; }
    l36.push(rt::lower(&rt::str(&v_one))?);
    }
l36 });
    v_pattern = rt::b(B::re_compile, &[rt::add(&rt::add(rt::k(K + 15 /* (?<![a-z0-9])(?: */), &rt::join(rt::k(K + 16 /* | */), { let mut l38: Vec<V> = Vec::new();
    for x39 in rt::iter(&v_words)? {
    let v_one = x39;
    l38.push(rt::b(B::re_escape, &[v_one.clone()], &[])?);
    }
l38 })?)?, rt::k(K + 17 /* )(?![a-z0-9]) */))?, V::Int(2)], &[])?;
    v_guard = { static SIG: rt::Sig = rt::Sig { name: "guard", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_pattern = v_pattern.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_found = V::Undef;
    v_text = { let o46 = rt::get(&{ let o48 = v_understood.clone(); if rt::truthy(&o48) { o48 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* clean */))?; if rt::truthy(&o46) { o46 } else { { let o43 = rt::get(&{ let o45 = v_understood.clone(); if rt::truthy(&o45) { o45 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* text */))?; if rt::truthy(&o43) { o43 } else { rt::method(rt::k(K + 1 /*   */), "join", &[{ let o40 = rt::get(&{ let o42 = v_understood.clone(); if rt::truthy(&o42) { o42 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* words */))?; if rt::truthy(&o40) { o40 } else { rt::k(K + 18).clone() } }], &[])? } } } };
    v_text = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&v_text))?)?], &[])?;
    if !rt::truthy(&v_text) {
        return Ok(V::Bool(false));
    }
    'l50: for x49 in rt::iter(&rt::method(&v_pattern, "finditer", &[v_text.clone()], &[])?)? {
        v_found = x49;
        if rt::truthy(&rt::method(&rt::g(n::G__ASK_BEFORE), "search", &[rt::slice(&v_text, &V::None, &rt::method(&v_found, "start", &[], &[])?, &V::None)?], &[])?) {
            return Ok(V::Bool(true));
        }
        if rt::truthy(&rt::method(&rt::g(n::G__ASK_AFTER), "match", &[rt::slice(&v_text, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?], &[])?) {
            return Ok(V::Bool(true));
        }
        if (!rt::truthy(&rt::method(&rt::slice(&v_text, &V::None, &rt::method(&v_found, "start", &[], &[])?, &V::None)?, "strip", &[rt::k(K + 19 /*  .!?,- */).clone()], &[])?) && !rt::truthy(&rt::method(&rt::slice(&v_text, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?, "strip", &[rt::k(K + 19 /*  .!?,- */).clone()], &[])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}) };
    return Ok(v_guard.clone());
}
static SIG__about_the_word: rt::Sig = rt::Sig { name: "_about_the_word", params: &["subject"], positional: 1, vararg: false, kwarg: false };

/// Two guards on one row: every one of them has to pass.
///
/// The letters rows need both - the letters written as typed, so a form of another word is not
/// the letters (#8010), and an ask made of the letters, so "lol what should i cook tonight" is
/// the cooking question and not the spelling-out (#9093).
pub fn _both(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_guards = a[0].clone();
    let mut v_guard = V::Undef;
    v_guard = { static SIG: rt::Sig = rt::Sig { name: "guard", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_guards = v_guards.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool({ let mut r51 = true;
    'g51: for x52 in rt::iter(&v_guards)? {
    let v_one = x52;
    if !rt::truthy(&rt::call(&v_one.clone(), &[v_understood.clone()], &[])?) { r51 = false; break 'g51; }
    }
r51 }));
}) };
    return Ok(v_guard.clone());
}
static SIG__both: rt::Sig = rt::Sig { name: "_both", params: &[], positional: 0, vararg: true, kwarg: false };

/// One acronym spelled out: the letters asked about, not the mechanism behind them.
pub fn _name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_id = a[0].clone();
    let mut v_subject = a[1].clone();
    let mut v_reply = a[2].clone();
    let mut v_bias = a[3].clone();
    let mut v_avoid = a[4].clone();
    return Ok(crate::knowledge::lookup::entry(&[v_id.clone(), V::tuple(vec![v_subject.clone(), rt::g(n::G_ASKS_A_NAME)]), v_reply.clone(), rt::add(&rt::g(n::G_TROUBLE), &rt::b(B::tuple, &[v_avoid.clone()], &[])?)?, v_bias.clone(), rt::g(n::G_EXPLAIN), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), self::_both(&[V::tuple(vec![self::_as_written(&[v_subject.clone()])?, self::_about_the_word(&[v_subject.clone()])?])])?, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
}
static SIG__name: rt::Sig = rt::Sig { name: "_name", params: &["id", "subject", "reply", "bias", "avoid"], positional: 5, vararg: false, kwarg: false };

/// True when the line's "space" is room on a drive, for the drive-size row.
///
/// Capacity words decide first, because a line can name a person and a drive at once ("my mum
/// needs more space on her phone", "i need space for my photos") and the drive is the answer.
/// Room in a house ("space for a desk", "space in the kitchen", "space to park") and room in a
/// life ("space from my mum", "i need some space") stand the row down for the rows that answer
/// those. What is left is a bare size ask, which is the drive.
pub fn not_the_space_in_a_relationship(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_said = { let o54 = rt::get(&v_understood, rt::k(K + 3 /* text */))?; if rt::truthy(&o54) { o54 } else { { let o53 = rt::get(&v_understood, rt::k(K + 4 /* clean */))?; if rt::truthy(&o53) { o53 } else { rt::k(K + 2 /*  */).clone() } } } };
    if !rt::truthy(&v_said) {
        v_said = rt::method(rt::k(K + 1 /*   */), "join", &[{ let o55 = rt::get(&v_understood, rt::k(K + 5 /* words */))?; if rt::truthy(&o55) { o55 } else { rt::k(K + 18).clone() } }], &[])?;
    }
    v_said = rt::str(&v_said);
    if rt::truthy(&rt::method(&rt::g(n::G__A_SIZE_ASK), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__A_DEVICE_IN_THE_LINE), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__THE_ASK_TO_MAKE_ROOM), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__SPACE_AS_A_NEED), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__SPACE_FOR_A_THING), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__SPACE_IN_A_PLACE), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__SPACE_TO_DO_A_JOB), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG_not_the_space_in_a_relationship: rt::Sig = rt::Sig { name: "not_the_space_in_a_relationship", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _names_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_names = a[1].clone();
    return Ok(V::Bool({ let mut r56 = false;
    'g56: for x57 in rt::iter(&v_names)? {
    let v_name = x57;
    if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 13 /* (?<![a-z]) */), &rt::b(B::re_escape, &[v_name.clone()], &[])?)?, rt::k(K + 14 /* (?![a-z]) */))?, v_text.clone()], &[])?) { r56 = true; break 'g56; }
    }
r56 }));
}
static SIG__names_in: rt::Sig = rt::Sig { name: "_names_in", params: &["text", "names"], positional: 2, vararg: false, kwarg: false };

/// Is this line a question about the pair, or just a line with both names in it?
pub fn _is_a_difference_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_raw = a[1].clone();
    let mut v_left = a[2].clone();
    let mut v_right = a[3].clone();
    let mut v_words = V::Undef;
    let mut v_names = V::Undef;
    if { let mut r58 = false;
    'g58: for x59 in rt::iter(&rt::g(n::G_DIFFERENCE_STRONG_ASKS))? {
    let v_shape = x59;
    if rt::contains(&v_text, &v_shape)? { r58 = true; break 'g58; }
    }
r58 } {
        return Ok(V::Bool(true));
    }
    if (rt::contains(&v_text, rt::k(K + 20 /* which */))? || rt::contains(&v_raw, rt::k(K + 21 /* ? */))?) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_DIFFERENCE_MINE), "search", &[v_text.clone()], &[])?) && !rt::contains(&v_raw, rt::k(K + 22 /* or */))?) {
        return Ok(V::Bool(false));
    }
    v_words = V::list({ let mut l60: Vec<V> = Vec::new();
    for x61 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 23 /* [a-z']+ */).clone(), v_raw.clone()], &[])?)? {
    let v_w = x61;
    if !!rt::contains(&rt::g(n::G_DIFFERENCE_FILLER), &v_w)? { continue; }
    l60.push(v_w.clone());
    }
l60 });
    if rt::contains(&v_raw, rt::k(K + 22 /* or */))? {
        return Ok(V::Bool(rt::le(&V::int(rt::len(&v_words)?), &V::Int(5))?));
    }
    v_names = V::set({ let mut t62 = rt::Set::default();
    for x63 in rt::iter(&rt::add(&v_left, &v_right)?)? {
    let v_name = x63;
    for x64 in rt::iter(&rt::split(&v_name)?)? {
    let v_w = x64;
    let y62 = v_w.clone();
    rt::set_put(&mut t62, y62)?;
    }
    }
t62 });
    return Ok(V::Bool(rt::le(&rt::b(B::set, &[v_words.clone()], &[])?, &v_names)?));
}
static SIG__is_a_difference_ask: rt::Sig = rt::Sig { name: "_is_a_difference_ask", params: &["text", "raw", "left", "right"], positional: 4, vararg: false, kwarg: false };

pub fn _difference(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_raw = V::Undef;
    let mut v_left = V::Undef;
    let mut v_right = V::Undef;
    let mut v_reply = V::Undef;
    v_text = rt::lower(&{ let o66 = rt::get(&v_understood, rt::k(K + 4 /* clean */))?; if rt::truthy(&o66) { o66 } else { { let o65 = rt::get(&v_understood, rt::k(K + 3 /* text */))?; if rt::truthy(&o65) { o65 } else { rt::k(K + 2 /*  */).clone() } } } })?;
    v_raw = rt::lower(&{ let o67 = rt::get(&v_understood, rt::k(K + 3 /* text */))?; if rt::truthy(&o67) { o67 } else { rt::k(K + 2 /*  */).clone() } })?;
    'l69: for x68 in rt::iter(&rt::g(n::G_DIFFERENCES))? {
        let w70 = x68;
        let u70 = rt::unpack(&w70, 3)?;
        v_left = u70[0].clone();
        v_right = u70[1].clone();
        v_reply = u70[2].clone();
        if !(rt::truthy(&self::_names_in(&[v_text.clone(), v_left.clone()])?) && rt::truthy(&self::_names_in(&[v_text.clone(), v_right.clone()])?)) {
            continue 'l69;
        }
        if !rt::truthy(&self::_is_a_difference_ask(&[v_text.clone(), v_raw.clone(), v_left.clone(), v_right.clone()])?) {
            continue 'l69;
        }
        return Ok(v_reply.clone());
    }
    return Ok(V::None);
}
static SIG__difference: rt::Sig = rt::Sig { name: "_difference", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The words of this line as one string, so a phrase like "how long" can be looked for.
pub fn _coil_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_parts = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    v_parts = V::list(vec![rt::get(&v_understood, rt::k(K + 3 /* text */))?, rt::get(&v_understood, rt::k(K + 24 /* plain */))?, rt::get(&v_understood, rt::k(K + 4 /* clean */))?]);
    return Ok(rt::lower(&rt::join(rt::k(K + 1 /*   */), { let mut l71: Vec<V> = Vec::new();
    for x72 in rt::iter(&v_parts)? {
    let v_part = x72;
    l71.push(rt::str(&{ let o73 = v_part.clone(); if rt::truthy(&o73) { o73 } else { rt::k(K + 2 /*  */).clone() } }));
    }
l71 })?)?);
}
static SIG__coil_line: rt::Sig = rt::Sig { name: "_coil_line", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Which coil question this is, answered first, with the rest of the card behind it.
pub fn _the_coil(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = self::_coil_line(&[v_understood.clone()])?;
    if { let mut r74 = false;
    'g74: for x75 in rt::iter(&rt::g(n::G__COIL_SAFE))? {
    let v_word = x75;
    if rt::contains(&v_said, &v_word)? { r74 = true; break 'g74; }
    }
r74 } {
        return Ok(rt::k(K + 25).clone());
    }
    if { let mut r76 = false;
    'g76: for x77 in rt::iter(&rt::g(n::G__COIL_EFFECT))? {
    let v_word = x77;
    if rt::contains(&v_said, &v_word)? { r76 = true; break 'g76; }
    }
r76 } {
        return Ok(rt::k(K + 26).clone());
    }
    if { let mut r78 = false;
    'g78: for x79 in rt::iter(&rt::g(n::G__COIL_PREGNANT))? {
    let v_word = x79;
    if rt::contains(&v_said, &v_word)? { r78 = true; break 'g78; }
    }
r78 } {
        return Ok(rt::k(K + 27).clone());
    }
    if ({ let mut r80 = false;
    'g80: for x81 in rt::iter(&rt::g(n::G__COIL_LOST))? {
    let v_word = x81;
    if rt::contains(&v_said, &v_word)? { r80 = true; break 'g80; }
    }
r80 } && !{ let mut r82 = false;
    'g82: for x83 in rt::iter(&rt::g(n::G__COIL_REMOVAL_ASK))? {
    let v_word = x83;
    if rt::contains(&v_said, &v_word)? { r82 = true; break 'g82; }
    }
r82 }) {
        return Ok(rt::k(K + 28).clone());
    }
    if { let mut r84 = false;
    'g84: for x85 in rt::iter(&rt::g(n::G__COIL_SOON))? {
    let v_word = x85;
    if rt::contains(&v_said, &v_word)? { r84 = true; break 'g84; }
    }
r84 } {
        return Ok(rt::k(K + 29).clone());
    }
    if { let mut r86 = false;
    'g86: for x87 in rt::iter(&rt::g(n::G__COIL_OUT))? {
    let v_word = x87;
    if rt::contains(&v_said, &v_word)? { r86 = true; break 'g86; }
    }
r86 } {
        return Ok(rt::k(K + 30).clone());
    }
    if { let mut r88 = false;
    'g88: for x89 in rt::iter(&rt::g(n::G__COIL_YOUNG))? {
    let v_word = x89;
    if rt::contains(&v_said, &v_word)? { r88 = true; break 'g88; }
    }
r88 } {
        return Ok(rt::k(K + 31).clone());
    }
    if { let mut r90 = false;
    'g90: for x91 in rt::iter(&rt::g(n::G__COIL_BABY))? {
    let v_word = x91;
    if rt::contains(&v_said, &v_word)? { r90 = true; break 'g90; }
    }
r90 } {
        return Ok(rt::k(K + 32).clone());
    }
    if { let mut r92 = false;
    'g92: for x93 in rt::iter(&rt::g(n::G__COIL_AFTER))? {
    let v_word = x93;
    if rt::contains(&v_said, &v_word)? { r92 = true; break 'g92; }
    }
r92 } {
        return Ok(rt::k(K + 33).clone());
    }
    if { let mut r94 = false;
    'g94: for x95 in rt::iter(&rt::g(n::G__COIL_HURT))? {
    let v_word = x95;
    if rt::contains(&v_said, &v_word)? { r94 = true; break 'g94; }
    }
r94 } {
        return Ok(rt::k(K + 34).clone());
    }
    if { let mut r96 = false;
    'g96: for x97 in rt::iter(&rt::g(n::G__COIL_FREE))? {
    let v_word = x97;
    if rt::contains(&v_said, &v_word)? { r96 = true; break 'g96; }
    }
r96 } {
        return Ok(rt::k(K + 35).clone());
    }
    if { let mut r98 = false;
    'g98: for x99 in rt::iter(&rt::g(n::G__COIL_BLEED))? {
    let v_word = x99;
    if rt::contains(&v_said, &v_word)? { r98 = true; break 'g98; }
    }
r98 } {
        return Ok(rt::k(K + 36).clone());
    }
    if { let mut r100 = false;
    'g100: for x101 in rt::iter(&rt::g(n::G__COIL_LIFE))? {
    let v_word = x101;
    if rt::contains(&v_said, &v_word)? { r100 = true; break 'g100; }
    }
r100 } {
        return Ok(rt::k(K + 37).clone());
    }
    return Ok(rt::k(K + 38).clone());
}
static SIG__the_coil: rt::Sig = rt::Sig { name: "_the_coil", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Each row as (left, right, asks, reply, needs), with `needs` empty where the row has none.
///
/// A word in `needs` is a fifth element on the row: the line has to carry one of them for the row
/// to answer. Some names are shared between subjects - "heat pump" and "condenser" are a dryer's
/// kinds and a house's - and the row cannot tell them apart on its own.
pub fn _choosing_rows(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_row = V::Undef;
    let mut yielded: Vec<V> = Vec::new();
    'l103: for x102 in rt::iter(&rt::g(n::G_CHOOSING))? {
        v_row = x102;
        if rt::eq(&V::int(rt::len(&v_row)?), &V::Int(5)) {
            yielded.push(v_row.clone());
        } else {
            yielded.push(rt::add(&v_row, rt::k(K + 39))?);
        }
    }
    Ok(rt::generator(yielded))
}
static SIG__choosing_rows: rt::Sig = rt::Sig { name: "_choosing_rows", params: &[], positional: 0, vararg: false, kwarg: false };

pub fn _choosing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_left = V::Undef;
    let mut v_right = V::Undef;
    let mut v_asks = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_needs = V::Undef;
    v_text = rt::lower(&{ let o105 = rt::get(&v_understood, rt::k(K + 4 /* clean */))?; if rt::truthy(&o105) { o105 } else { { let o104 = rt::get(&v_understood, rt::k(K + 3 /* text */))?; if rt::truthy(&o104) { o104 } else { rt::k(K + 2 /*  */).clone() } } } })?;
    'l107: for x106 in rt::iter(&self::_choosing_rows(&[])?)? {
        let w108 = x106;
        let u108 = rt::unpack(&w108, 5)?;
        v_left = u108[0].clone();
        v_right = u108[1].clone();
        v_asks = u108[2].clone();
        v_reply = u108[3].clone();
        v_needs = u108[4].clone();
        if !rt::truthy(&self::_names_in(&[v_text.clone(), v_left.clone()])?) {
            continue 'l107;
        }
        if (rt::truthy(&v_right) && !rt::truthy(&self::_names_in(&[v_text.clone(), v_right.clone()])?)) {
            continue 'l107;
        }
        if !rt::truthy(&self::_names_in(&[v_text.clone(), v_asks.clone()])?) {
            continue 'l107;
        }
        if (rt::truthy(&v_needs) && !rt::truthy(&self::_names_in(&[v_text.clone(), v_needs.clone()])?)) {
            continue 'l107;
        }
        return Ok(v_reply.clone());
    }
    return Ok(V::None);
}
static SIG__choosing: rt::Sig = rt::Sig { name: "_choosing", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The entry answers only on a line that names a pair its own rows cover.
///
/// The key is the union of every row's two sides, so a single word from it - "boiler" - is enough
/// to score, and it scored above the costs row: "how much does a new boiler cost" was handed to
/// this entry, which then had no row to read and could not answer, and the price line lost its
/// card. A name is not a pair until the row that owns the pair has read the line.
pub fn _one_of_them_is_actually_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok({ let o109 = V::Bool(!rt::is_none(&self::_choosing(&[V::None, v_understood.clone()])?)); if !rt::truthy(&o109) { o109 } else { crate::knowledge::lookup::not_the_ask_about_the_order(&[v_understood.clone()])? } });
}
static SIG__one_of_them_is_actually_named: rt::Sig = rt::Sig { name: "_one_of_them_is_actually_named", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line is about how this country is run, not another one's elections.
pub fn _only_this_country(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = { let o113 = rt::get(&{ let o115 = v_understood.clone(); if rt::truthy(&o115) { o115 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* text */))?; if rt::truthy(&o113) { o113 } else { { let o110 = rt::get(&{ let o112 = v_understood.clone(); if rt::truthy(&o112) { o112 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* clean */))?; if rt::truthy(&o110) { o110 } else { rt::k(K + 2 /*  */).clone() } } } };
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__ANOTHER_COUNTRY), "search", &[rt::str(&v_text)], &[])?)));
}
static SIG__only_this_country: rt::Sig = rt::Sig { name: "_only_this_country", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks about parliament's members, not how many one party has.
pub fn _not_one_party(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = { let o119 = rt::get(&{ let o121 = v_understood.clone(); if rt::truthy(&o121) { o121 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* text */))?; if rt::truthy(&o119) { o119 } else { { let o116 = rt::get(&{ let o118 = v_understood.clone(); if rt::truthy(&o118) { o118 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* clean */))?; if rt::truthy(&o116) { o116 } else { rt::k(K + 2 /*  */).clone() } } } };
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__A_PARTY_TALLY), "search", &[rt::str(&v_text)], &[])?)));
}
static SIG__not_one_party: rt::Sig = rt::Sig { name: "_not_one_party", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// _civics, for a row whose subject is one of the names the older rows stand down on.
pub fn _civics_new(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_id = a[0].clone();
    let mut v_subject = a[1].clone();
    let mut v_reply = a[2].clone();
    let mut v_also = a[3].clone();
    let mut v_avoid = a[4].clone();
    let mut v_asks = a[5].clone();
    let mut v_guard = a[6].clone();
    return Ok(self::_civics(&[v_id.clone(), v_subject.clone(), v_reply.clone(), v_also.clone(), v_avoid.clone(), v_asks.clone(), v_guard.clone(), rt::g(n::G__NOT_CIVICS_ELSE), V::None])?);
}
static SIG__civics_new: rt::Sig = rt::Sig { name: "_civics_new", params: &["id", "subject", "reply", "also", "avoid", "asks", "guard"], positional: 7, vararg: false, kwarg: false };

/// One row about how the country is run: the thing named, plus how it is asked about.
///
/// `asks`: the shapes this row answers with, when the whole asking set is too wide. The row that
/// tells parliament and government apart is the case: with every ask word in its second half it
/// tied with the definition row on "what is the difference between parliament and government" and
/// the earlier row won, so it is keyed on the difference phrases alone.
pub fn _civics(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_id = a[0].clone();
    let mut v_subject = a[1].clone();
    let mut v_reply = a[2].clone();
    let mut v_also = a[3].clone();
    let mut v_avoid = a[4].clone();
    let mut v_asks = a[5].clone();
    let mut v_guard = a[6].clone();
    let mut v_blocked = a[7].clone();
    let mut v_ask = a[8].clone();
    return Ok(crate::knowledge::lookup::entry(&[v_id.clone(), rt::add(&V::tuple(vec![v_subject.clone(), if !rt::is_none(&v_asks) { rt::b(B::tuple, &[v_asks.clone()], &[])? } else { rt::g(n::G__GOVERNMENT_ASK) }]), &rt::b(B::tuple, &[v_also.clone()], &[])?)?, v_reply.clone(), rt::add(&v_blocked, &rt::b(B::tuple, &[v_avoid.clone()], &[])?)?, V::Int(0), if !rt::is_none(&v_ask) { v_ask.clone() } else { rt::g(n::G__CIVICS_ASK) }, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), v_guard.clone(), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
}
static SIG__civics: rt::Sig = rt::Sig { name: "_civics", params: &["id", "subject", "reply", "also", "avoid", "asks", "guard", "blocked", "ask"], positional: 9, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_A_WHAT_TO_WEAR, rt::import_from(crate::knowledge::lookup::ID, "A_WHAT_TO_WEAR")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_not_the_ask_about_the_order, rt::import_from(crate::knowledge::lookup::ID, "not_the_ask_about_the_order")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 40).clone());
    rt::gset(n::G_EXPLAIN, rt::k(K + 41).clone());
    rt::gset(n::G_WORKS, rt::k(K + 42).clone());
    rt::gset(n::G_SPELLED, rt::k(K + 43).clone());
    rt::gset(n::G_ASKS_A_NAME, rt::add(&rt::g_checked(n::G_SPELLED, "SPELLED")?, rt::k(K + 44))?);
    rt::gset(n::G_TROUBLE, rt::k(K + 45).clone());
    rt::gset(n::G_SYMPTOM, rt::k(K + 46).clone());
    rt::gset(n::G_THE_HOUR, rt::k(K + 47).clone());
    rt::gset(n::G__explain, rt::def(&SIG__explain, vec![V::Undef, V::Undef, V::Undef, V::Int(1), rt::k(K + 18).clone(), V::None], self::_explain));
    rt::gset(n::G__HOW_TO_ASK, rt::pattern(rt::k(K + 48), &V::Int(2))?);
    rt::gset(n::G__ASKS_THE_MECHANISM, rt::pattern(rt::k(K + 49), &V::Int(2))?);
    rt::gset(n::G__not_a_how_to_ask, rt::def(&SIG__not_a_how_to_ask, vec![], self::_not_a_how_to_ask));
    rt::gset(n::G__not_a_telling, rt::def(&SIG__not_a_telling, vec![], self::_not_a_telling));
    rt::gset(n::G__not_a_garden_chat, rt::def(&SIG__not_a_garden_chat, vec![], self::_not_a_garden_chat));
    rt::gset(n::G__as_written, rt::def(&SIG__as_written, vec![], self::_as_written));
    rt::gset(n::G__ASK_BEFORE, rt::pattern(rt::k(K + 50), &V::Int(2))?);
    rt::gset(n::G__ASK_AFTER, rt::pattern(rt::k(K + 51), &V::Int(2))?);
    rt::gset(n::G__about_the_word, rt::def(&SIG__about_the_word, vec![], self::_about_the_word));
    rt::gset(n::G__both, rt::def(&SIG__both, vec![], self::_both));
    rt::gset(n::G__name, rt::def(&SIG__name, vec![V::Undef, V::Undef, V::Undef, V::Int(2), rt::k(K + 18).clone()], self::_name));
    rt::gset(n::G__A_DEVICE_IN_THE_LINE, rt::pattern(rt::k(K + 52), &V::Int(2))?);
    rt::gset(n::G__SPACE_AS_A_NEED, rt::pattern(rt::k(K + 53), &V::Int(2))?);
    rt::gset(n::G__SPACE_FOR_A_THING, rt::pattern(rt::k(K + 54), &V::Int(2))?);
    rt::gset(n::G__SPACE_IN_A_PLACE, rt::pattern(rt::k(K + 55), &V::Int(2))?);
    rt::gset(n::G__SPACE_TO_DO_A_JOB, rt::pattern(rt::k(K + 56), &V::Int(2))?);
    rt::gset(n::G__A_SIZE_ASK, rt::pattern(rt::k(K + 57), &V::Int(2))?);
    rt::gset(n::G__THE_ASK_TO_MAKE_ROOM, rt::pattern(rt::k(K + 58), &V::Int(2))?);
    rt::gset(n::G_not_the_space_in_a_relationship, rt::def(&SIG_not_the_space_in_a_relationship, vec![], self::not_the_space_in_a_relationship));
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_ENTRIES, V::list({ let mut i122: Vec<V> = Vec::new();
i122.push(self::_explain(&[rt::k(K + 59 /* explain-wifi */).clone(), rt::k(K + 60).clone(), rt::k(K + 61).clone(), V::Int(1), rt::default(n::G__explain, 4), V::None])?);
i122.push(self::_explain(&[rt::k(K + 62 /* explain-internet */).clone(), rt::k(K + 63).clone(), rt::k(K + 64).clone(), V::Int(1), rt::default(n::G__explain, 4), V::None])?);
i122.push(self::_explain(&[rt::k(K + 65 /* explain-bluetooth */).clone(), rt::k(K + 66).clone(), rt::k(K + 67).clone(), V::Int(1), rt::default(n::G__explain, 4), V::None])?);
i122.push(self::_explain(&[rt::k(K + 68 /* explain-mobile-data */).clone(), rt::k(K + 69).clone(), rt::k(K + 70).clone(), V::Int(1), rt::default(n::G__explain, 4), V::None])?);
i122.push(self::_explain(&[rt::k(K + 71 /* explain-gps */).clone(), rt::k(K + 72).clone(), rt::k(K + 73).clone(), V::Int(1), rt::default(n::G__explain, 4), V::None])?);
i122.push(self::_explain(&[rt::k(K + 74 /* explain-router */).clone(), rt::k(K + 75).clone(), rt::k(K + 76).clone(), V::Int(1), rt::k(K + 77).clone(), V::None])?);
i122.push(self::_explain(&[rt::k(K + 78 /* explain-contactless */).clone(), rt::k(K + 79).clone(), rt::k(K + 80).clone(), V::Int(1), rt::default(n::G__explain, 4), V::None])?);
i122.push(self::_explain(&[rt::k(K + 81 /* explain-cash-machine */).clone(), rt::k(K + 82).clone(), rt::k(K + 83).clone(), V::Int(1), rt::k(K + 84).clone(), V::None])?);
i122.push(self::_explain(&[rt::k(K + 85 /* explain-touchscreen */).clone(), rt::k(K + 86).clone(), rt::k(K + 87).clone(), V::Int(1), rt::default(n::G__explain, 4), V::None])?);
i122.push(self::_explain(&[rt::k(K + 88 /* explain-noise-cancelling */).clone(), rt::k(K + 89).clone(), rt::k(K + 90).clone(), V::Int(1), rt::default(n::G__explain, 4), V::None])?);
i122.push(self::_explain(&[rt::k(K + 91 /* explain-wireless-charging */).clone(), rt::k(K + 92).clone(), rt::k(K + 93).clone(), V::Int(1), rt::default(n::G__explain, 4), V::None])?);
i122.push(self::_explain(&[rt::k(K + 94 /* explain-fingerprint */).clone(), rt::k(K + 95).clone(), rt::k(K + 96).clone(), V::Int(1), rt::default(n::G__explain, 4), V::None])?);
i122.push(self::_explain(&[rt::k(K + 97 /* explain-solar-panel */).clone(), rt::k(K + 98).clone(), rt::k(K + 99).clone(), V::Int(1), rt::default(n::G__explain, 4), V::None])?);
i122.push(self::_explain(&[rt::k(K + 100 /* explain-led */).clone(), rt::k(K + 101).clone(), rt::k(K + 102).clone(), V::Int(1), rt::default(n::G__explain, 4), V::None])?);
i122.push(self::_explain(&[rt::k(K + 103 /* explain-radio */).clone(), rt::k(K + 104).clone(), rt::k(K + 105).clone(), V::Int(1), rt::default(n::G__explain, 4), V::None])?);
i122.push(self::_explain(&[rt::k(K + 106 /* explain-tv-screen */).clone(), rt::k(K + 107).clone(), rt::k(K + 108).clone(), V::Int(1), rt::k(K + 109).clone(), rt::g(n::G__not_a_telling)])?);
i122.push(crate::knowledge::lookup::entry(&[rt::k(K + 110 /* explain-tv-resolution */).clone(), rt::k(K + 111).clone(), rt::k(K + 112).clone(), rt::g_checked(n::G_TROUBLE, "TROUBLE")?, V::Int(1), rt::g_checked(n::G_EXPLAIN, "EXPLAIN")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i122.push(self::_explain(&[rt::k(K + 113 /* explain-qr-code */).clone(), rt::k(K + 114).clone(), rt::k(K + 115).clone(), V::Int(1), rt::default(n::G__explain, 4), V::None])?);
i122.push(self::_explain(&[rt::k(K + 116 /* explain-washing-machine */).clone(), rt::k(K + 117).clone(), rt::k(K + 118).clone(), V::Int(1), rt::g_checked(n::G_THE_HOUR, "THE_HOUR")?, V::None])?);
i122.push(self::_explain(&[rt::k(K + 119 /* explain-dishwasher */).clone(), rt::k(K + 120).clone(), rt::k(K + 121).clone(), V::Int(1), rt::g_checked(n::G_THE_HOUR, "THE_HOUR")?, V::None])?);
i122.push(self::_explain(&[rt::k(K + 122 /* explain-tumble-dryer */).clone(), rt::k(K + 123).clone(), rt::k(K + 124).clone(), V::Int(1), rt::default(n::G__explain, 4), V::None])?);
i122.push(self::_explain(&[rt::k(K + 125 /* explain-air-fryer */).clone(), rt::k(K + 126).clone(), rt::k(K + 127).clone(), V::Int(1), rt::default(n::G__explain, 4), V::None])?);
i122.push(self::_explain(&[rt::k(K + 128 /* explain-electric-toothbrush */).clone(), rt::k(K + 129).clone(), rt::k(K + 130).clone(), V::Int(1), rt::default(n::G__explain, 4), V::None])?);
i122.push(self::_explain(&[rt::k(K + 131 /* explain-kettle */).clone(), rt::k(K + 132).clone(), rt::k(K + 133).clone(), V::Int(1), rt::k(K + 134).clone(), V::None])?);
i122.push(self::_explain(&[rt::k(K + 135 /* explain-toaster */).clone(), rt::k(K + 136).clone(), rt::k(K + 137).clone(), V::Int(1), rt::default(n::G__explain, 4), V::None])?);
i122.push(self::_explain(&[rt::k(K + 138 /* explain-oven-heat */).clone(), rt::k(K + 139).clone(), rt::k(K + 140).clone(), V::Int(1), rt::k(K + 141).clone(), V::None])?);
i122.push(self::_explain(&[rt::k(K + 142 /* explain-freezer */).clone(), rt::k(K + 143).clone(), rt::k(K + 144).clone(), V::Int(1), rt::k(K + 145).clone(), V::None])?);
i122.push(crate::knowledge::lookup::entry(&[rt::k(K + 146 /* explain-fridge-cold */).clone(), rt::k(K + 147).clone(), rt::k(K + 148).clone(), rt::add(&rt::g_checked(n::G_TROUBLE, "TROUBLE")?, rt::k(K + 149))?, V::Int(1), rt::g_checked(n::G_EXPLAIN, "EXPLAIN")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i122.push(crate::knowledge::lookup::entry(&[rt::k(K + 150 /* explain-phone-location */).clone(), rt::k(K + 151).clone(), rt::k(K + 152).clone(), rt::add(&rt::g_checked(n::G_TROUBLE, "TROUBLE")?, rt::k(K + 153))?, V::Int(1), rt::g_checked(n::G_EXPLAIN, "EXPLAIN")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i122.push(self::_explain(&[rt::k(K + 154 /* explain-radiator */).clone(), rt::k(K + 155).clone(), rt::k(K + 156).clone(), V::Int(1), rt::k(K + 157).clone(), V::None])?);
i122.push(self::_explain(&[rt::k(K + 158 /* explain-combi-boiler */).clone(), rt::k(K + 159).clone(), rt::k(K + 160).clone(), V::Int(1), rt::k(K + 161).clone(), V::None])?);
i122.push(self::_explain(&[rt::k(K + 162 /* explain-heat-pump */).clone(), rt::k(K + 163).clone(), rt::k(K + 164).clone(), V::Int(1), rt::default(n::G__explain, 4), V::None])?);
i122.push(self::_explain(&[rt::k(K + 165 /* explain-thermostat */).clone(), rt::k(K + 166).clone(), rt::k(K + 167).clone(), V::Int(1), rt::default(n::G__explain, 4), V::None])?);
i122.push(self::_explain(&[rt::k(K + 168 /* explain-smoke-alarm */).clone(), rt::k(K + 169).clone(), rt::k(K + 170).clone(), V::Int(1), rt::default(n::G__explain, 4), V::None])?);
i122.push(crate::knowledge::lookup::entry(&[rt::k(K + 171 /* explain-vacuum-cleaner */).clone(), V::tuple(vec![rt::k(K + 172).clone(), rt::g_checked(n::G_WORKS, "WORKS")?]), rt::k(K + 173).clone(), rt::add(&V::tuple({ let mut l123: Vec<V> = Vec::new();
    for x124 in rt::iter(&rt::g_checked(n::G_TROUBLE, "TROUBLE")?)? {
    let v_word = x124;
    if !!rt::eq_str(&v_word, "stuck") { continue; }
    l123.push(v_word.clone());
    }
l123 }), rt::k(K + 175))?, V::Int(0), rt::g_checked(n::G_EXPLAIN, "EXPLAIN")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_how_to_ask), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i122.push(self::_explain(&[rt::k(K + 176 /* explain-vacuum-flask */).clone(), rt::k(K + 177).clone(), rt::k(K + 178).clone(), V::Int(1), rt::default(n::G__explain, 4), V::None])?);
i122.push(self::_explain(&[rt::k(K + 179 /* explain-toilet-flush */).clone(), rt::k(K + 180).clone(), rt::k(K + 181).clone(), V::Int(1), rt::k(K + 182).clone(), V::None])?);
i122.push(self::_explain(&[rt::k(K + 183 /* explain-car-engine */).clone(), rt::k(K + 184).clone(), rt::k(K + 185).clone(), V::Int(2), rt::k(K + 186).clone(), V::None])?);
i122.push(self::_explain(&[rt::k(K + 187 /* explain-jet-engine */).clone(), rt::k(K + 188).clone(), rt::k(K + 189).clone(), V::Int(1), rt::k(K + 190).clone(), V::None])?);
i122.push(self::_explain(&[rt::k(K + 191 /* explain-wind-turbine */).clone(), rt::k(K + 192).clone(), rt::k(K + 193).clone(), V::Int(1), rt::k(K + 194).clone(), V::None])?);
i122.push(self::_explain(&[rt::k(K + 195 /* explain-fuse */).clone(), rt::k(K + 196).clone(), rt::k(K + 197).clone(), V::Int(1), rt::k(K + 198).clone(), V::None])?);
i122.push(self::_explain(&[rt::k(K + 199 /* explain-barometer */).clone(), rt::k(K + 200).clone(), rt::k(K + 201).clone(), V::Int(1), rt::k(K + 202).clone(), V::None])?);
i122.push(self::_explain(&[rt::k(K + 203 /* explain-tyre */).clone(), rt::k(K + 204).clone(), rt::k(K + 205).clone(), V::Int(1), rt::k(K + 206).clone(), V::None])?);
i122.push(self::_explain(&[rt::k(K + 207 /* explain-doorbell */).clone(), rt::k(K + 208).clone(), rt::k(K + 209).clone(), V::Int(1), rt::k(K + 210).clone(), V::None])?);
i122.push(self::_explain(&[rt::k(K + 211 /* explain-dehumidifier */).clone(), rt::k(K + 212).clone(), rt::k(K + 213).clone(), V::Int(1), rt::default(n::G__explain, 4), V::None])?);
i122.push(self::_explain(&[rt::k(K + 214 /* explain-water-softener */).clone(), rt::k(K + 215).clone(), rt::k(K + 216).clone(), V::Int(1), rt::default(n::G__explain, 4), V::None])?);
i122.push(self::_explain(&[rt::k(K + 217 /* explain-electric-car */).clone(), rt::k(K + 218).clone(), rt::k(K + 219).clone(), V::Int(1), rt::default(n::G__explain, 4), V::None])?);
i122.push(self::_explain(&[rt::k(K + 220 /* explain-hybrid-car */).clone(), rt::k(K + 221).clone(), rt::k(K + 222).clone(), V::Int(1), rt::k(K + 223).clone(), V::None])?);
i122.push(self::_explain(&[rt::k(K + 224 /* explain-mobile-phone */).clone(), rt::k(K + 225).clone(), rt::k(K + 226).clone(), V::Int(1), rt::k(K + 227).clone(), V::None])?);
i122.push(self::_explain(&[rt::k(K + 228 /* explain-lift */).clone(), rt::k(K + 229).clone(), rt::k(K + 230).clone(), V::Int(1), rt::k(K + 231).clone(), V::None])?);
i122.push(self::_explain(&[rt::k(K + 232 /* explain-ballpoint-pen */).clone(), rt::k(K + 233).clone(), rt::k(K + 234).clone(), V::Int(1), rt::k(K + 235).clone(), V::None])?);
i122.push(self::_explain(&[rt::k(K + 236 /* explain-microphone */).clone(), rt::k(K + 237).clone(), rt::k(K + 238).clone(), V::Int(1), rt::k(K + 239).clone(), V::None])?);
i122.push(self::_explain(&[rt::k(K + 240 /* explain-speaker */).clone(), rt::k(K + 241).clone(), rt::k(K + 242).clone(), V::Int(1), rt::k(K + 243).clone(), V::None])?);
i122.push(self::_explain(&[rt::k(K + 244 /* explain-camera */).clone(), rt::k(K + 245).clone(), rt::k(K + 246).clone(), V::Int(1), rt::k(K + 247).clone(), V::None])?);
i122.push(self::_explain(&[rt::k(K + 248 /* explain-printer */).clone(), rt::k(K + 249).clone(), rt::k(K + 250).clone(), V::Int(1), rt::k(K + 251).clone(), V::None])?);
i122.push(self::_explain(&[rt::k(K + 252 /* explain-zip */).clone(), rt::k(K + 253).clone(), rt::k(K + 254).clone(), V::Int(1), rt::k(K + 255).clone(), V::None])?);
i122.push(self::_explain(&[rt::k(K + 256 /* explain-lock */).clone(), rt::k(K + 257).clone(), rt::k(K + 258).clone(), V::Int(2), rt::k(K + 259).clone(), V::None])?);
i122.push(self::_explain(&[rt::k(K + 260 /* explain-hinge */).clone(), rt::k(K + 261).clone(), rt::k(K + 262).clone(), V::Int(1), rt::k(K + 263).clone(), V::None])?);
i122.push(self::_explain(&[rt::k(K + 264 /* explain-spring */).clone(), rt::k(K + 265).clone(), rt::k(K + 266).clone(), V::Int(1), rt::k(K + 267).clone(), rt::g(n::G__not_a_garden_chat)])?);
i122.push(self::_explain(&[rt::k(K + 268 /* explain-mirror */).clone(), rt::k(K + 269).clone(), rt::k(K + 270).clone(), V::Int(1), rt::k(K + 271).clone(), V::None])?);
i122.push(self::_explain(&[rt::k(K + 272 /* explain-fan */).clone(), rt::k(K + 273).clone(), rt::k(K + 274).clone(), V::Int(1), rt::k(K + 275).clone(), V::None])?);
i122.push(self::_explain(&[rt::k(K + 276 /* explain-pump */).clone(), rt::k(K + 277).clone(), rt::k(K + 278).clone(), V::Int(1), rt::k(K + 279).clone(), V::None])?);
i122.push(self::_explain(&[rt::k(K + 280 /* explain-sump-pump */).clone(), rt::k(K + 281).clone(), rt::k(K + 282).clone(), V::Int(1), rt::k(K + 283).clone(), V::None])?);
i122.push(self::_explain(&[rt::k(K + 284 /* explain-spray-can */).clone(), rt::k(K + 285).clone(), rt::k(K + 286).clone(), V::Int(1), rt::default(n::G__explain, 4), V::None])?);
i122.push(crate::knowledge::lookup::entry(&[rt::k(K + 287 /* explain-freezer-burn */).clone(), V::tuple(vec![rt::k(K + 288).clone(), rt::add(&rt::g_checked(n::G_WORKS, "WORKS")?, rt::k(K + 289))?]), rt::k(K + 290).clone(), V::tuple({ let mut l125: Vec<V> = Vec::new();
    for x126 in rt::iter(&rt::g_checked(n::G_TROUBLE, "TROUBLE")?)? {
    let v_w = x126;
    if !!rt::contains(rt::k(K + 291), &v_w)? { continue; }
    l125.push(v_w.clone());
    }
l125 }), V::Int(0), rt::add(&rt::g_checked(n::G_EXPLAIN, "EXPLAIN")?, rt::k(K + 292))?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i122.push(self::_explain(&[rt::k(K + 293 /* explain-seat-belt */).clone(), rt::k(K + 294).clone(), rt::k(K + 295).clone(), V::Int(1), rt::default(n::G__explain, 4), V::None])?);
i122.push(self::_explain(&[rt::k(K + 296 /* explain-airbag */).clone(), rt::k(K + 297).clone(), rt::k(K + 298).clone(), V::Int(1), rt::default(n::G__explain, 4), V::None])?);
i122.push(self::_explain(&[rt::k(K + 299 /* explain-chimney-draw */).clone(), rt::k(K + 300).clone(), rt::k(K + 301).clone(), V::Int(1), rt::k(K + 302).clone(), V::None])?);
i122.push(self::_explain(&[rt::k(K + 303 /* explain-shower-pump */).clone(), rt::k(K + 304).clone(), rt::k(K + 305).clone(), V::Int(1), rt::default(n::G__explain, 4), V::None])?);
i122.push(self::_explain(&[rt::k(K + 306 /* explain-speed-camera */).clone(), rt::k(K + 307).clone(), rt::k(K + 308).clone(), V::Int(1), rt::default(n::G__explain, 4), V::None])?);
i122.push(self::_name(&[rt::k(K + 309 /* explain-gps-name */).clone(), rt::k(K + 310).clone(), rt::k(K + 311).clone(), V::Int(2), rt::default(n::G__name, 4)])?);
i122.push(self::_name(&[rt::k(K + 312 /* explain-qr-name */).clone(), rt::k(K + 313).clone(), rt::k(K + 314).clone(), V::Int(2), rt::default(n::G__name, 4)])?);
i122.push(self::_name(&[rt::k(K + 315 /* explain-led-name */).clone(), rt::k(K + 316).clone(), rt::k(K + 317).clone(), V::Int(2), rt::default(n::G__name, 4)])?);
i122.push(self::_name(&[rt::k(K + 318 /* explain-wifi-name */).clone(), rt::k(K + 319).clone(), rt::k(K + 320).clone(), V::Int(2), rt::default(n::G__name, 4)])?);
i122.push(self::_name(&[rt::k(K + 321 /* explain-5g-name */).clone(), rt::k(K + 322).clone(), rt::k(K + 323).clone(), V::Int(2), rt::default(n::G__name, 4)])?);
i122.push(self::_name(&[rt::k(K + 324 /* explain-nhs-name */).clone(), rt::k(K + 325).clone(), rt::k(K + 326).clone(), V::Int(2), rt::default(n::G__name, 4)])?);
i122.push(self::_name(&[rt::k(K + 327 /* explain-asap-name */).clone(), rt::k(K + 328).clone(), rt::k(K + 329).clone(), V::Int(2), rt::default(n::G__name, 4)])?);
i122.push(self::_name(&[rt::k(K + 330 /* explain-gpu-name */).clone(), rt::k(K + 331).clone(), rt::k(K + 332).clone(), V::Int(2), rt::default(n::G__name, 4)])?);
i122.push(self::_name(&[rt::k(K + 333 /* explain-adhd-name */).clone(), rt::k(K + 334).clone(), rt::k(K + 335).clone(), V::Int(2), rt::default(n::G__name, 4)])?);
i122.push(self::_name(&[rt::k(K + 336 /* explain-html-name */).clone(), rt::k(K + 337).clone(), rt::k(K + 338).clone(), V::Int(2), rt::default(n::G__name, 4)])?);
i122.push(self::_name(&[rt::k(K + 339 /* explain-ict-name */).clone(), rt::k(K + 340).clone(), rt::k(K + 341).clone(), V::Int(2), rt::default(n::G__name, 4)])?);
i122.push(self::_name(&[rt::k(K + 342 /* explain-bbc-name */).clone(), rt::k(K + 343).clone(), rt::k(K + 344).clone(), V::Int(2), rt::k(K + 345).clone()])?);
i122.push(self::_name(&[rt::k(K + 346 /* explain-ps-name */).clone(), rt::k(K + 347).clone(), rt::k(K + 348).clone(), V::Int(2), rt::default(n::G__name, 4)])?);
i122.push(self::_name(&[rt::k(K + 349 /* explain-dvd-name */).clone(), rt::k(K + 350).clone(), rt::k(K + 351).clone(), V::Int(2), rt::default(n::G__name, 4)])?);
i122.push(self::_name(&[rt::k(K + 352 /* explain-usb-name */).clone(), rt::k(K + 353).clone(), rt::k(K + 354).clone(), V::Int(2), rt::default(n::G__name, 4)])?);
i122.push(self::_name(&[rt::k(K + 355 /* explain-sim-name */).clone(), rt::k(K + 356).clone(), rt::k(K + 357).clone(), V::Int(2), rt::default(n::G__name, 4)])?);
i122.push(self::_name(&[rt::k(K + 358 /* explain-pin-name */).clone(), rt::k(K + 359).clone(), rt::k(K + 360).clone(), V::Int(2), rt::k(K + 361).clone()])?);
i122.push(self::_name(&[rt::k(K + 362 /* explain-diy-name */).clone(), rt::k(K + 363).clone(), rt::k(K + 364).clone(), V::Int(2), rt::default(n::G__name, 4)])?);
i122.push(self::_name(&[rt::k(K + 365 /* explain-mot-name */).clone(), rt::k(K + 366).clone(), rt::k(K + 367).clone(), V::Int(2), rt::k(K + 368).clone()])?);
i122.push(self::_name(&[rt::k(K + 369 /* explain-lol-name */).clone(), rt::k(K + 370).clone(), rt::k(K + 371).clone(), V::Int(2), rt::default(n::G__name, 4)])?);
i122.push(self::_name(&[rt::k(K + 372 /* explain-ie-name */).clone(), rt::k(K + 373).clone(), rt::k(K + 374).clone(), V::Int(2), rt::default(n::G__name, 4)])?);
i122.push(self::_name(&[rt::k(K + 375 /* explain-eg-name */).clone(), rt::k(K + 376).clone(), rt::k(K + 377).clone(), V::Int(2), rt::default(n::G__name, 4)])?);
i122.push(crate::knowledge::lookup::entry(&[rt::k(K + 378 /* explain-rsvp-name */).clone(), V::tuple(vec![rt::k(K + 379).clone(), rt::add(&rt::g_checked(n::G_ASKS_A_NAME, "ASKS_A_NAME")?, rt::k(K + 380))?]), rt::k(K + 381).clone(), rt::add(&rt::g_checked(n::G_TROUBLE, "TROUBLE")?, rt::k(K + 382))?, V::Int(2), rt::g_checked(n::G_EXPLAIN, "EXPLAIN")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i122.push(self::_name(&[rt::k(K + 383 /* explain-btw-name */).clone(), rt::k(K + 384).clone(), rt::k(K + 385).clone(), V::Int(2), rt::default(n::G__name, 4)])?);
i122.push(self::_name(&[rt::k(K + 386 /* explain-sms-name */).clone(), rt::k(K + 387).clone(), rt::k(K + 388).clone(), V::Int(2), rt::default(n::G__name, 4)])?);
i122.push(self::_name(&[rt::k(K + 389 /* explain-url-name */).clone(), rt::k(K + 390).clone(), rt::k(K + 391).clone(), V::Int(2), rt::default(n::G__name, 4)])?);
i122.push(self::_name(&[rt::k(K + 392 /* explain-pdf-name */).clone(), rt::k(K + 393).clone(), rt::k(K + 394).clone(), V::Int(2), rt::default(n::G__name, 4)])?);
i122.push(self::_name(&[rt::k(K + 395 /* explain-hdmi-name */).clone(), rt::k(K + 396).clone(), rt::k(K + 397).clone(), V::Int(2), rt::default(n::G__name, 4)])?);
i122.push(crate::knowledge::lookup::entry(&[rt::k(K + 398 /* explain-bucket-list */).clone(), rt::k(K + 399).clone(), rt::k(K + 400).clone(), rt::add(&rt::g_checked(n::G_TROUBLE, "TROUBLE")?, rt::k(K + 401))?, V::Int(0), rt::g_checked(n::G_EXPLAIN, "EXPLAIN")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i122.push(self::_name(&[rt::k(K + 402 /* explain-ram-name */).clone(), rt::k(K + 403).clone(), rt::k(K + 404).clone(), V::Int(2), rt::default(n::G__name, 4)])?);
i122.push(self::_name(&[rt::k(K + 405 /* explain-cache-name */).clone(), rt::k(K + 406).clone(), rt::k(K + 407).clone(), V::Int(2), rt::default(n::G__name, 4)])?);
i122.push(self::_name(&[rt::k(K + 408 /* explain-browser-name */).clone(), rt::k(K + 409).clone(), rt::k(K + 410).clone(), V::Int(2), rt::default(n::G__name, 4)])?);
i122.push(self::_name(&[rt::k(K + 411 /* explain-mbps-name */).clone(), rt::k(K + 412).clone(), rt::k(K + 413).clone(), V::Int(2), rt::default(n::G__name, 4)])?);
i122.push(self::_name(&[rt::k(K + 414 /* explain-gb-name */).clone(), rt::k(K + 415).clone(), rt::k(K + 416).clone(), V::Int(2), rt::k(K + 417).clone()])?);
i122.push(self::_name(&[rt::k(K + 418 /* explain-ssd-name */).clone(), rt::k(K + 419).clone(), rt::k(K + 420).clone(), V::Int(2), rt::default(n::G__name, 4)])?);
i122.push(self::_name(&[rt::k(K + 421 /* explain-hard-disk-name */).clone(), rt::k(K + 422).clone(), rt::k(K + 423).clone(), V::Int(2), rt::default(n::G__name, 4)])?);
i122.push(self::_name(&[rt::k(K + 424 /* explain-gpu-name2 */).clone(), rt::k(K + 425).clone(), rt::k(K + 426).clone(), V::Int(2), rt::default(n::G__name, 4)])?);
i122.push(self::_name(&[rt::k(K + 427 /* explain-cpu-name */).clone(), rt::k(K + 428).clone(), rt::k(K + 429).clone(), V::Int(2), rt::k(K + 430).clone()])?);
i122.push(self::_name(&[rt::k(K + 431 /* explain-firewall-name */).clone(), rt::k(K + 432).clone(), rt::k(K + 433).clone(), V::Int(2), rt::default(n::G__name, 4)])?);
i122.push(self::_name(&[rt::k(K + 434 /* explain-malware-name */).clone(), rt::k(K + 435).clone(), rt::k(K + 436).clone(), V::Int(2), rt::k(K + 437).clone()])?);
i122.push(self::_name(&[rt::k(K + 438 /* explain-ip-name */).clone(), rt::k(K + 439).clone(), rt::k(K + 440).clone(), V::Int(2), rt::default(n::G__name, 4)])?);
i122.push(self::_name(&[rt::k(K + 441 /* explain-driver-name */).clone(), rt::k(K + 442).clone(), rt::k(K + 443).clone(), V::Int(2), rt::k(K + 444).clone()])?);
i122.push(self::_name(&[rt::k(K + 445 /* explain-os-name */).clone(), rt::k(K + 446).clone(), rt::k(K + 447).clone(), V::Int(2), rt::default(n::G__name, 4)])?);
i122.push(self::_name(&[rt::k(K + 448 /* explain-app-name */).clone(), rt::k(K + 449).clone(), rt::k(K + 450).clone(), V::Int(2), rt::k(K + 451).clone()])?);
i122.push(self::_name(&[rt::k(K + 452 /* explain-roaming-name */).clone(), rt::k(K + 453).clone(), rt::k(K + 454).clone(), V::Int(2), rt::k(K + 455).clone()])?);
i122.push(self::_name(&[rt::k(K + 456 /* explain-hotspot-name */).clone(), rt::k(K + 457).clone(), rt::k(K + 458).clone(), V::Int(2), rt::k(K + 459).clone()])?);
i122.push(self::_name(&[rt::k(K + 460 /* explain-unlimited-name */).clone(), rt::k(K + 461).clone(), rt::k(K + 462).clone(), V::Int(2), rt::k(K + 463).clone()])?);
i122.push(self::_name(&[rt::k(K + 464 /* explain-update-name */).clone(), rt::k(K + 465).clone(), rt::k(K + 466).clone(), V::Int(2), rt::k(K + 467).clone()])?);
i122.push(crate::knowledge::lookup::entry(&[rt::k(K + 468 /* roaming-cost */).clone(), rt::k(K + 469).clone(), rt::k(K + 470).clone(), rt::k(K + 471).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i122.push(crate::knowledge::lookup::entry(&[rt::k(K + 472 /* storage-how-much */).clone(), rt::k(K + 473).clone(), rt::k(K + 474).clone(), rt::k(K + 475).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G_not_the_space_in_a_relationship), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?); i122 }));
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G_COIL_NAMES, rt::k(K + 476).clone());
    rt::gset(n::G_COIL_ASKS, rt::add(&rt::g_checked(n::G_COIL_NAMES, "COIL_NAMES")?, rt::k(K + 477))?);
    rt::gset(n::G_NOT_A_COIL, rt::k(K + 478).clone());
    rt::gset(n::G_NOT_A_COIL_QUESTION, rt::k(K + 479).clone());
    rt::gset(n::G_SPELLED_OUT, V::tuple({ let mut i127: Vec<V> = Vec::new();
i127.push(rt::k(K + 480).clone());
i127.push(rt::k(K + 481).clone());
i127.push(rt::k(K + 482).clone());
i127.push(rt::k(K + 483).clone());
i127.push(rt::k(K + 484).clone());
i127.push(rt::k(K + 485).clone());
i127.push(rt::k(K + 486).clone());
i127.push(rt::k(K + 487).clone());
i127.push(rt::k(K + 488).clone());
i127.push(rt::k(K + 489).clone());
i127.push(rt::k(K + 490).clone());
i127.push(rt::k(K + 491).clone());
i127.push(rt::k(K + 492).clone());
i127.push(rt::k(K + 493).clone());
i127.push(rt::k(K + 494).clone());
i127.push(rt::k(K + 495).clone());
i127.push(rt::k(K + 496).clone());
i127.push(rt::k(K + 497).clone());
i127.push(rt::k(K + 498).clone());
i127.push(rt::k(K + 499).clone());
i127.push(rt::k(K + 500).clone());
i127.push(rt::k(K + 501).clone());
i127.push(rt::k(K + 502).clone());
i127.push(rt::k(K + 503).clone());
i127.push(rt::k(K + 504).clone());
i127.push(rt::k(K + 505).clone());
i127.push(rt::k(K + 506).clone());
i127.push(rt::k(K + 507).clone());
i127.push(rt::k(K + 508).clone());
i127.push(rt::k(K + 509).clone());
i127.push(rt::k(K + 510).clone());
i127.push(V::tuple(vec![rt::k(K + 511 /* iud */).clone(), rt::g_checked(n::G_COIL_NAMES, "COIL_NAMES")?, rt::k(K + 512).clone()]));
i127.push(rt::k(K + 513).clone());
i127.push(rt::k(K + 514).clone());
i127.push(rt::k(K + 515).clone());
i127.push(rt::k(K + 516).clone());
i127.push(rt::k(K + 517).clone());
i127.push(rt::k(K + 518).clone());
i127.push(rt::k(K + 519).clone());
i127.push(rt::k(K + 520).clone());
i127.push(rt::k(K + 521).clone());
i127.push(rt::k(K + 522).clone());
i127.push(rt::k(K + 523).clone());
i127.push(rt::k(K + 524).clone());
i127.push(rt::k(K + 525).clone());
i127.push(rt::k(K + 526).clone());
i127.push(rt::k(K + 527).clone()); i127 }));
    rt::gset(n::G_SPELLED_OUT_STAND_DOWN, { let mut d128 = rt::Dict::default();
rt::dict_put(&mut d128, rt::k(K + 511 /* iud */).clone(), rt::g_checked(n::G_NOT_A_COIL_QUESTION, "NOT_A_COIL_QUESTION")?)?;
rt::dict_put(&mut d128, rt::k(K + 528 /* gp */).clone(), rt::k(K + 529).clone())?;
rt::dict_put(&mut d128, rt::k(K + 530 /* hr */).clone(), rt::k(K + 531).clone())?;
rt::dict_put(&mut d128, rt::k(K + 532 /* mg */).clone(), rt::k(K + 533).clone())?;
rt::dict_put(&mut d128, rt::k(K + 534 /* cv */).clone(), rt::k(K + 535).clone())?;
rt::dict_put(&mut d128, rt::k(K + 536 /* atm */).clone(), rt::k(K + 537).clone())?;
rt::dict_put(&mut d128, rt::k(K + 538 /* ai */).clone(), rt::k(K + 539).clone())?;
rt::dict_put(&mut d128, rt::k(K + 540 /* cbt */).clone(), rt::k(K + 541).clone())?;
rt::dict_put(&mut d128, rt::k(K + 542 /* isa */).clone(), rt::k(K + 543).clone())?;
rt::dict_put(&mut d128, rt::k(K + 544 /* pip */).clone(), rt::k(K + 545).clone())?;
rt::dict_put(&mut d128, rt::k(K + 546 /* apr */).clone(), rt::k(K + 547).clone())?;
rt::dict_put(&mut d128, rt::k(K + 548 /* epc */).clone(), rt::k(K + 549).clone())?;
rt::dict_put(&mut d128, rt::k(K + 550 /* sti */).clone(), rt::k(K + 551).clone())?;
V::dict(d128) });
    rt::gset(n::G_DIFFERENCE_CLAIM_SKIP, rt::const_set(rt::k(K + 552), false));
    rt::gset(n::G_DIFFERENCES, rt::k(K + 553).clone());
    Ok(())
}

fn init_3() -> R<()> {
    let mut y129 = rt::g_checked(n::G_DIFFERENCES, "DIFFERENCES")?;
    let z129 = rt::k(K + 554).clone();
    rt::iadd(&mut y129, &z129)?;
    rt::gset(n::G_DIFFERENCES, y129);
    rt::gset(n::G_DIFFERENCE_ASKS, rt::k(K + 555).clone());
    rt::gset(n::G_DIFFERENCE_STRONG_ASKS, rt::k(K + 556).clone());
    rt::gset(n::G_DIFFERENCE_NAMES, rt::b(B::tuple, &[rt::b(B::sorted, &[V::set({ let mut t130 = rt::Set::default();
    for x131 in rt::iter(&rt::g_checked(n::G_DIFFERENCES, "DIFFERENCES")?)? {
    let u132 = rt::unpack(&x131, 3)?;
    let v_left = u132[0].clone();
    let v_right = u132[1].clone();
    let v__reply = u132[2].clone();
    for x133 in rt::iter(&rt::add(&v_left, &v_right)?)? {
    let v_name = x133;
    if !!rt::contains(&rt::g_checked(n::G_DIFFERENCE_CLAIM_SKIP, "DIFFERENCE_CLAIM_SKIP")?, &v_name)? { continue; }
    let y130 = v_name.clone();
    rt::set_put(&mut t130, y130)?;
    }
    }
t130 })], &[])?], &[])?);
    rt::gset(n::G_DIFFERENCE_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 557))?], &[])?);
    rt::gset(n::G_DIFFERENCE_MINE, rt::pattern(rt::k(K + 558 /* (?<![a-z])(i|im|ive|me|my|we|our|us)(?![a-z]) */), &V::Int(0))?);
    rt::gset(n::G__names_in, rt::def(&SIG__names_in, vec![], self::_names_in));
    rt::gset(n::G__is_a_difference_ask, rt::def(&SIG__is_a_difference_ask, vec![], self::_is_a_difference_ask));
    rt::gset(n::G__difference, rt::def(&SIG__difference, vec![], self::_difference));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "extend", &[rt::generator({ let mut l134: Vec<V> = Vec::new();
    for x135 in rt::iter(&rt::g_checked(n::G_SPELLED_OUT, "SPELLED_OUT")?)? {
    let u136 = rt::unpack(&x135, 3)?;
    let v_ident = u136[0].clone();
    let v_words = u136[1].clone();
    let v_reply = u136[2].clone();
    l134.push(self::_name(&[rt::add(&rt::add(rt::k(K + 559 /* explain- */), &v_ident)?, rt::k(K + 560 /* -name */))?, v_words.clone(), v_reply.clone(), V::Int(2), rt::method(&rt::g_checked(n::G_SPELLED_OUT_STAND_DOWN, "SPELLED_OUT_STAND_DOWN")?, "get", &[v_ident.clone(), rt::k(K + 18).clone()], &[])?])?);
    }
l134 })], &[])?;
    rt::gset(n::G__COIL_HURT, rt::k(K + 561).clone());
    rt::gset(n::G__COIL_LIFE, rt::k(K + 562).clone());
    rt::gset(n::G__COIL_FREE, rt::k(K + 563).clone());
    rt::gset(n::G__COIL_BLEED, rt::k(K + 564).clone());
    rt::gset(n::G__COIL_OUT, rt::k(K + 565).clone());
    rt::gset(n::G__COIL_YOUNG, rt::k(K + 566).clone());
    rt::gset(n::G__COIL_BABY, rt::k(K + 567).clone());
    rt::gset(n::G__COIL_SOON, rt::k(K + 568).clone());
    rt::gset(n::G__COIL_EFFECT, rt::k(K + 569).clone());
    rt::gset(n::G__COIL_SAFE, rt::k(K + 570).clone());
    rt::gset(n::G__COIL_AFTER, rt::k(K + 571).clone());
    rt::gset(n::G__COIL_PREGNANT, rt::k(K + 572).clone());
    rt::gset(n::G__COIL_LOST, rt::k(K + 573).clone());
    rt::gset(n::G__COIL_REMOVAL_ASK, rt::k(K + 574).clone());
    rt::gset(n::G__coil_line, rt::def(&SIG__coil_line, vec![], self::_coil_line));
    rt::gset(n::G__the_coil, rt::def(&SIG__the_coil, vec![], self::_the_coil));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 575 /* the-coil-how-to */).clone(), V::tuple(vec![rt::g_checked(n::G_COIL_ASKS, "COIL_ASKS")?, rt::k(K + 576).clone()]), rt::g(n::G__the_coil), rt::add(&rt::g_checked(n::G_NOT_A_COIL, "NOT_A_COIL")?, &rt::g_checked(n::G_NOT_A_COIL_QUESTION, "NOT_A_COIL_QUESTION")?)?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 577 /* difference-between */).clone(), V::tuple(vec![rt::g_checked(n::G_DIFFERENCE_ASKS, "DIFFERENCE_ASKS")?, rt::g_checked(n::G_DIFFERENCE_NAMES, "DIFFERENCE_NAMES")?]), rt::g(n::G__difference), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::g_checked(n::G_DIFFERENCE_NAMES, "DIFFERENCE_NAMES")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__MOVE_OR_STAY, rt::k(K + 578).clone());
    rt::gset(n::G__DIY_OR_A_TRADE, rt::k(K + 579).clone());
    rt::gset(n::G__TRADES, rt::k(K + 580).clone());
    rt::gset(n::G__DO_IT_MYSELF, rt::k(K + 581).clone());
    Ok(())
}

fn init_4() -> R<()> {
    rt::gset(n::G_CHOOSING, V::tuple(vec![V::tuple(vec![rt::g_checked(n::G__TRADES, "_TRADES")?, rt::g_checked(n::G__DO_IT_MYSELF, "_DO_IT_MYSELF")?, rt::k(K + 582).clone(), rt::g_checked(n::G__DIY_OR_A_TRADE, "_DIY_OR_A_TRADE")?]), V::tuple(vec![rt::k(K + 583).clone(), rt::k(K + 584).clone(), rt::k(K + 585).clone(), rt::g_checked(n::G__MOVE_OR_STAY, "_MOVE_OR_STAY")?]), V::tuple(vec![rt::k(K + 583).clone(), rt::k(K + 18).clone(), rt::k(K + 586).clone(), rt::g_checked(n::G__MOVE_OR_STAY, "_MOVE_OR_STAY")?]), rt::k(K + 587).clone(), rt::k(K + 588).clone(), rt::k(K + 589).clone(), rt::k(K + 590).clone(), rt::k(K + 591).clone(), rt::k(K + 592).clone(), rt::k(K + 593).clone(), rt::k(K + 594).clone(), rt::k(K + 595).clone(), rt::k(K + 596).clone(), rt::k(K + 597).clone(), rt::k(K + 598).clone(), rt::k(K + 599).clone(), rt::k(K + 600).clone(), rt::k(K + 601).clone(), rt::k(K + 602).clone()]));
    rt::gset(n::G__choosing_rows, rt::def(&SIG__choosing_rows, vec![], self::_choosing_rows));
    rt::gset(n::G_CHOOSING_NAMES, rt::b(B::tuple, &[rt::b(B::sorted, &[V::set({ let mut t137 = rt::Set::default();
    for x138 in rt::iter(&self::_choosing_rows(&[])?)? {
    let u139 = rt::unpack(&x138, 5)?;
    let v_left = u139[0].clone();
    let v_right = u139[1].clone();
    let v__asks = u139[2].clone();
    let v__reply = u139[3].clone();
    let v__needs = u139[4].clone();
    for x140 in rt::iter(&rt::add(&v_left, &v_right)?)? {
    let v_name = x140;
    let y137 = v_name.clone();
    rt::set_put(&mut t137, y137)?;
    }
    }
t137 })], &[])?], &[])?);
    rt::gset(n::G_CHOOSING_ASKS, rt::b(B::tuple, &[rt::b(B::sorted, &[V::set({ let mut t141 = rt::Set::default();
    for x142 in rt::iter(&self::_choosing_rows(&[])?)? {
    let u143 = rt::unpack(&x142, 5)?;
    let v__l = u143[0].clone();
    let v__r = u143[1].clone();
    let v_asks = u143[2].clone();
    let v__rep = u143[3].clone();
    let v__needs = u143[4].clone();
    for x144 in rt::iter(&v_asks)? {
    let v_ask = x144;
    let y141 = v_ask.clone();
    rt::set_put(&mut t141, y141)?;
    }
    }
t141 })], &[])?], &[])?);
    rt::gset(n::G__choosing, rt::def(&SIG__choosing, vec![], self::_choosing));
    rt::gset(n::G__one_of_them_is_actually_named, rt::def(&SIG__one_of_them_is_actually_named, vec![], self::_one_of_them_is_actually_named));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 603 /* choosing-between */).clone(), V::tuple(vec![rt::g_checked(n::G_CHOOSING_NAMES, "CHOOSING_NAMES")?, rt::g_checked(n::G_CHOOSING_ASKS, "CHOOSING_ASKS")?]), rt::g(n::G__choosing), rt::g_checked(n::G_A_WHAT_TO_WEAR, "A_WHAT_TO_WEAR")?, V::Int(1), rt::g_checked(n::G_CHOOSING_NAMES, "CHOOSING_NAMES")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__one_of_them_is_actually_named), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__GOVERNMENT_ASK, rt::k(K + 604).clone());
    rt::gset(n::G__NOT_CIVICS, rt::k(K + 605).clone());
    rt::gset(n::G__ANOTHER_COUNTRY, rt::pattern(rt::k(K + 606), &V::Int(2))?);
    rt::gset(n::G__A_PARTY_TALLY, rt::pattern(rt::k(K + 607), &V::Int(2))?);
    rt::gset(n::G__only_this_country, rt::def(&SIG__only_this_country, vec![], self::_only_this_country));
    rt::gset(n::G__not_one_party, rt::def(&SIG__not_one_party, vec![], self::_not_one_party));
    rt::gset(n::G__OWN_SUBJECT, rt::k(K + 608).clone());
    rt::gset(n::G__NOT_CIVICS_ELSE, V::tuple({ let mut l145: Vec<V> = Vec::new();
    for x146 in rt::iter(&rt::g_checked(n::G__NOT_CIVICS, "_NOT_CIVICS")?)? {
    let v_w = x146;
    if !!rt::contains(&rt::g_checked(n::G__OWN_SUBJECT, "_OWN_SUBJECT")?, &v_w)? { continue; }
    l145.push(v_w.clone());
    }
l145 }));
    rt::gset(n::G__CIVICS_ASK, rt::k(K + 609).clone());
    rt::gset(n::G__civics_new, rt::def(&SIG__civics_new, vec![V::Undef, V::Undef, V::Undef, rt::k(K + 18).clone(), rt::k(K + 18).clone(), V::None, V::None], self::_civics_new));
    rt::gset(n::G__civics, rt::def(&SIG__civics, vec![V::Undef, V::Undef, V::Undef, rt::k(K + 18).clone(), rt::k(K + 18).clone(), V::None, V::None, rt::g_checked(n::G__NOT_CIVICS, "_NOT_CIVICS")?, V::None], self::_civics));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[self::_civics(&[rt::k(K + 610 /* local-government */).clone(), rt::k(K + 611).clone(), rt::k(K + 612).clone(), rt::default(n::G__civics, 3), rt::k(K + 613).clone(), rt::k(K + 614).clone(), V::None, rt::default(n::G__civics, 7), V::None])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[self::_civics(&[rt::k(K + 615 /* how-parliament-works */).clone(), rt::k(K + 616).clone(), rt::k(K + 617).clone(), rt::default(n::G__civics, 3), rt::k(K + 618).clone(), V::None, V::None, rt::default(n::G__civics, 7), V::None])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[self::_civics(&[rt::k(K + 619 /* bill-becomes-law */).clone(), rt::k(K + 620).clone(), rt::k(K + 621).clone(), rt::k(K + 622).clone(), rt::k(K + 623).clone(), V::None, rt::g(n::G__only_this_country), rt::default(n::G__civics, 7), V::None])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[self::_civics(&[rt::k(K + 624 /* house-of-commons */).clone(), rt::k(K + 625).clone(), rt::k(K + 626).clone(), rt::k(K + 627).clone(), rt::k(K + 628).clone(), V::None, rt::g(n::G__not_one_party), rt::default(n::G__civics, 7), V::None])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[self::_civics(&[rt::k(K + 629 /* house-of-lords */).clone(), rt::k(K + 630).clone(), rt::k(K + 631).clone(), rt::default(n::G__civics, 3), rt::k(K + 632).clone(), V::None, V::None, rt::default(n::G__civics, 7), V::None])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[self::_civics(&[rt::k(K + 633 /* cabinet */).clone(), rt::k(K + 634).clone(), rt::k(K + 635).clone(), rt::default(n::G__civics, 3), rt::k(K + 636).clone(), V::None, V::None, rt::default(n::G__civics, 7), V::None])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[self::_civics(&[rt::k(K + 637 /* who-can-vote */).clone(), rt::k(K + 638).clone(), rt::k(K + 639).clone(), rt::k(K + 640).clone(), rt::k(K + 641).clone(), V::None, rt::g(n::G__only_this_country), rt::default(n::G__civics, 7), rt::add(&rt::g_checked(n::G__CIVICS_ASK, "_CIVICS_ASK")?, rt::k(K + 642))?])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[self::_civics(&[rt::k(K + 643 /* general-election */).clone(), rt::k(K + 644).clone(), rt::k(K + 645).clone(), rt::k(K + 646).clone(), rt::k(K + 647).clone(), V::None, rt::g(n::G__only_this_country), rt::default(n::G__civics, 7), rt::add(&rt::g_checked(n::G__CIVICS_ASK, "_CIVICS_ASK")?, rt::k(K + 648))?])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[self::_civics(&[rt::k(K + 649 /* referendum */).clone(), rt::k(K + 650).clone(), rt::k(K + 651).clone(), rt::default(n::G__civics, 3), rt::default(n::G__civics, 4), V::None, V::None, rt::default(n::G__civics, 7), V::None])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[self::_civics(&[rt::k(K + 652 /* constituency */).clone(), rt::k(K + 653).clone(), rt::k(K + 654).clone(), rt::default(n::G__civics, 3), rt::k(K + 655).clone(), V::None, V::None, rt::default(n::G__civics, 7), V::None])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[self::_civics(&[rt::k(K + 656 /* supreme-court */).clone(), rt::k(K + 657).clone(), rt::k(K + 658).clone(), rt::default(n::G__civics, 3), rt::k(K + 659).clone(), V::None, V::None, rt::default(n::G__civics, 7), V::None])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[self::_civics(&[rt::k(K + 660 /* devolution */).clone(), rt::k(K + 661).clone(), rt::k(K + 662).clone(), rt::k(K + 663).clone(), rt::default(n::G__civics, 4), V::None, V::None, rt::default(n::G__civics, 7), V::None])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[self::_civics(&[rt::k(K + 664 /* select-committee */).clone(), rt::k(K + 665).clone(), rt::k(K + 666).clone(), rt::default(n::G__civics, 3), rt::default(n::G__civics, 4), V::None, V::None, rt::default(n::G__civics, 7), V::None])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[self::_civics(&[rt::k(K + 667 /* voting-system */).clone(), rt::k(K + 668).clone(), rt::k(K + 669).clone(), rt::default(n::G__civics, 3), rt::k(K + 670).clone(), V::None, V::None, rt::default(n::G__civics, 7), V::None])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[self::_civics_new(&[rt::k(K + 671 /* hung-parliament */).clone(), rt::k(K + 672).clone(), rt::k(K + 673).clone(), rt::k(K + 674).clone(), rt::default(n::G__civics_new, 4), V::None, V::None])?], &[])?;
    Ok(())
}

fn init_5() -> R<()> {
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[self::_civics_new(&[rt::k(K + 675 /* mps-pay */).clone(), rt::k(K + 676).clone(), rt::k(K + 677).clone(), rt::k(K + 678).clone(), rt::default(n::G__civics_new, 4), V::None, V::None])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[self::_civics_new(&[rt::k(K + 679 /* bill-of-rights */).clone(), rt::k(K + 680).clone(), rt::k(K + 681).clone(), rt::default(n::G__civics_new, 3), rt::k(K + 682).clone(), V::None, V::None])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[self::_civics_new(&[rt::k(K + 683 /* lord-mayor */).clone(), rt::k(K + 684).clone(), rt::k(K + 685).clone(), rt::k(K + 686).clone(), rt::k(K + 687).clone(), V::None, V::None])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[self::_civics(&[rt::k(K + 688 /* parliament-vs-government */).clone(), rt::k(K + 689).clone(), rt::k(K + 690).clone(), rt::default(n::G__civics, 3), rt::default(n::G__civics, 4), rt::k(K + 691).clone(), V::None, rt::default(n::G__civics, 7), V::None])?], &[])?;
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    init_2()?;
    init_3()?;
    init_4()?;
    init_5()?;
    Ok(())
}
