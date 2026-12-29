//! Generated from `bot/memory/setback.py` by tools/py2rs.py.
//!
//! Something went wrong for them, and they have not said how.
//!
//! "my cake was a disaster", "the boiler went wrong", "the party went badly", "everything went
//! wrong today": the person is handing over a setback and waiting for the one thing a friend asks,
//! which is what happened. Every one of these lines was answered by the bot filing it away -
//! "Got it - your cake was a disaster", "Noted: the curry was a disaster", "You ruined everything,
//! good to know" - or with a stock line that would fit any message ("Got it. Is there anything
//! you'd like a hand with?"). Saying a person's bad news back to them as a receipt is the coldest
//! reply in STYLE.md, and on a line this open it also answers nothing.
//!
//! So this reads the vague setback and the composer asks about it (bot/compose/trouble.py, which
//! owns the turn for "something of theirs has gone wrong"): a short acknowledgement and the one
//! question the line leaves open, in the person's own thing where the line names one ("what
//! happened with your cake?", not "what happened?").
//!
//! The same line in the present tense is the other half of this: "the deadline is killing me",
//! "this spreadsheet is killing me", "the commute is a nightmare". Nothing has happened yet, so the
//! question is not what happened but which part of it wears most ("what's the worst bit of it?"),
//! which is the reply STYLE.md gives for a spreadsheet that is killing somebody. Both were filed
//! away before - "Got it - the deadline is killing you".
//!
//! Guards, because the shape is easy to over-read:
//!
//! * only the vague report. The line has to stop at the setback: "the cake went wrong and it sank"
//!   or "my laptop went wrong after the update" says what happened, and the entry that diagnoses
//!   it has the better answer, so a line that goes on is left alone.
//! * never a question ("why did my cake go wrong?"), never a line about somebody else ("my mum was
//!   a nightmare" - trouble.py refuses those too), never a line about their body ("my knee is
//!   killing me" is an ache, and the body modules answer it), and never a line that names its own
//!   fault ("my cake flopped", "my sourdough failed"): those are the knowledge base's diagnosis.
//! * the thing named has to be theirs: "my hair went wrong" is "your hair", not "the hair", and a
//!   day, a week or a life is spoken to as a day rather than as a gadget ("what did your life do?"
//!   is the question this file exists to avoid).

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 373;
const K: u32 = 61771;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 28774;
    pub const G_VAGUE: u32 = 28775;
    pub const G_NOW: u32 = 28776;
    pub const G_HELPLESS: u32 = 28777;
    pub const G_BLAME: u32 = 28778;
    pub const G_OWNER: u32 = 28779;
    pub const G_MODIFIER: u32 = 28780;
    pub const G_YOURS: u32 = 28781;
    pub const G_NOT_A_THING: u32 = 28782;
    pub const G_PEOPLE: u32 = 28783;
    pub const G_GOES_ON: u32 = 28784;
    pub const G_MORE_THAN: u32 = 28785;
    pub const G_ABOUT_THING: u32 = 28786;
    pub const G_ABOUT_OCCASION: u32 = 28787;
    pub const G_ONGOING: u32 = 28788;
    pub const G_WHOLE: u32 = 28789;
    pub const G_WHOLE_NOW: u32 = 28790;
    pub const G_JOINERS: u32 = 28791;
    pub const G_NOT_A_DOER: u32 = 28792;
    pub const G__flat: u32 = 28793;
    pub const G__thing: u32 = 28794;
    pub const G__named_after: u32 = 28795;
    pub const G__bare_subject: u32 = 28796;
    pub const G__refused: u32 = 28797;
    pub const G_reading: u32 = 28798;
    pub const G__NOT_A_PLURAL_ENDING: u32 = 28799;
    pub const G__a_plural_thing: u32 = 28800;
    pub const G__agrees_with_the_thing: u32 = 28801;
    pub const G_pool: u32 = 28802;
}


pub fn _flat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?, "replace", &[rt::k(K + 2 /* ’ */).clone(), rt::k(K + 3 /* ' */).clone()], &[])?)?], &[])?);
}
static SIG__flat: rt::Sig = rt::Sig { name: "_flat", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The person's own words for the thing that went wrong, or "" for a day or nothing.
pub fn _thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_qualifier = V::Undef;
    let mut v_word = V::Undef;
    let mut v_after = V::Undef;
    let mut v_owner = V::Undef;
    'l3: for x2 in rt::iter(&rt::b(B::reversed, &[rt::b(B::list, &[rt::method(&rt::g(n::G_OWNER), "finditer", &[v_text.clone()], &[])?], &[])?], &[])?)? {
        v_match = x2;
        let p4_0 = rt::method(&v_match, "group", &[V::Int(1)], &[])?;
        let p4_1 = rt::method(&v_match, "group", &[V::Int(2)], &[])?;
        let p4_2 = { let o5 = rt::method(&v_match, "group", &[V::Int(3)], &[])?; if rt::truthy(&o5) { o5 } else { rt::k(K + 1 /*  */).clone() } };
        v_qualifier = p4_0;
        v_word = p4_1;
        v_after = p4_2;
        if (rt::contains(rt::k(K + 4), &v_word)? && rt::truthy(&v_after)) {
            let p6_0 = v_after.clone();
            let p6_1 = rt::k(K + 1 /*  */).clone();
            v_word = p6_0;
            v_after = p6_1;
        } else {
            if (rt::contains(&rt::g(n::G_MODIFIER), &v_word)? && rt::truthy(&v_after)) {
                let p7_0 = rt::add(&rt::add(&v_word, rt::k(K + 0 /*   */))?, &v_after)?;
                let p7_1 = rt::k(K + 1 /*  */).clone();
                v_word = p7_0;
                v_after = p7_1;
            } else {
                if rt::contains(&rt::g(n::G_JOINERS), &v_after)? {
                    v_after = rt::k(K + 1 /*  */).clone();
                }
            }
        }
        if rt::contains(&rt::g(n::G_NOT_A_THING), &v_word)? {
            return Ok(rt::k(K + 1 /*  */).clone());
        }
        v_owner = if rt::contains(&rt::g(n::G_YOURS), &v_qualifier)? { rt::k(K + 5 /* your */).clone() } else { rt::k(K + 6 /* the */).clone() };
        return Ok(rt::strip(&rt::add(&rt::add(&rt::add(&v_owner, rt::k(K + 0 /*   */))?, &v_word)?, &if rt::truthy(&v_after) { rt::add(rt::k(K + 0 /*   */), &v_after)? } else { rt::k(K + 1 /*  */).clone() })?)?);
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__thing: rt::Sig = rt::Sig { name: "_thing", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The thing after a blaming verb: "i messed up the cake" -> "your cake".
pub fn _named_after(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_word = V::Undef;
    let mut v_after = V::Undef;
    v_match = rt::b(B::re_search, &[rt::k(K + 7).clone(), v_text.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    let p8_0 = rt::method(&v_match, "group", &[V::Int(1)], &[])?;
    let p8_1 = { let o9 = rt::method(&v_match, "group", &[V::Int(2)], &[])?; if rt::truthy(&o9) { o9 } else { rt::k(K + 1 /*  */).clone() } };
    v_word = p8_0;
    v_after = p8_1;
    if (rt::contains(&rt::g(n::G_MODIFIER), &v_word)? && rt::truthy(&v_after)) {
        let p10_0 = rt::add(&rt::add(&v_word, rt::k(K + 0 /*   */))?, &v_after)?;
        let p10_1 = rt::k(K + 1 /*  */).clone();
        v_word = p10_0;
        v_after = p10_1;
    } else {
        if rt::contains(&rt::g(n::G_JOINERS), &v_after)? {
            v_after = rt::k(K + 1 /*  */).clone();
        }
    }
    if rt::contains(&rt::g(n::G_NOT_A_THING), &v_word)? {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(rt::add(&rt::add(rt::k(K + 8 /* your  */), &v_word)?, &if rt::truthy(&v_after) { rt::add(rt::k(K + 0 /*   */), &v_after)? } else { rt::k(K + 1 /*  */).clone() })?);
}
static SIG__named_after: rt::Sig = rt::Sig { name: "_named_after", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The thing a line names with no "my"/"the" in front of it: "work is killing me".
pub fn _bare_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_head = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    v_words = V::list({ let mut l11: Vec<V> = Vec::new();
    for x12 in rt::iter(&rt::split(&v_head)?)? {
    let v_word = x12;
    if !rt::truthy(&v_word) { continue; }
    l11.push(v_word.clone());
    }
l11 });
    'l13: loop {
        if !(rt::truthy(&v_words) && rt::contains(rt::k(K + 9), &rt::index(&v_words, &V::Int(-1))?)?) { break 'l13; }
        let _ = rt::method(&v_words, "pop", &[], &[])?;
    }
    if !rt::truthy(&v_words) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_word = rt::index(&v_words, &V::Int(-1))?;
    if (rt::contains(&rt::g(n::G_NOT_A_THING), &v_word)? || rt::contains(rt::k(K + 10), &v_word)?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(v_word.clone());
}
static SIG__bare_subject: rt::Sig = rt::Sig { name: "_bare_subject", params: &["head"], positional: 1, vararg: false, kwarg: false };

/// Whether the thing the line names is not a thing to ask about.
pub fn _refused(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_name = a[0].clone();
    return Ok(V::Bool((rt::truthy(&v_name) && rt::contains(&rt::g(n::G_PEOPLE), &rt::index(&rt::split(&v_name)?, &V::Int(-1))?)?)));
}
static SIG__refused: rt::Sig = rt::Sig { name: "_refused", params: &["name"], positional: 1, vararg: false, kwarg: false };

/// (name, "past") | (name, "now") for a setback or a thing wearing on them, or None.
///
/// `name` is the person's own phrase for the thing ("your cake"), or "" for a whole day and
/// for a person blaming themselves without naming it, which are answered with the same short
/// question in its own tense.
pub fn reading(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_clean = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_tense = V::Undef;
    let mut v_match = V::Undef;
    let mut v_after = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_name = V::Undef;
    v_clean = self::_flat(&[v_text.clone()])?;
    if (!rt::truthy(&v_clean) || rt::contains(&v_clean, rt::k(K + 11 /* ? */))?) {
        return Ok(V::None);
    }
    'l15: for x14 in rt::iter(&V::tuple(vec![V::tuple(vec![rt::g(n::G_VAGUE), rt::k(K + 12 /* past */).clone()]), V::tuple(vec![rt::g(n::G_NOW), rt::k(K + 13 /* now */).clone()]), V::tuple(vec![rt::g(n::G_BLAME), rt::k(K + 12 /* past */).clone()])]))? {
        let w16 = x14;
        let u16 = rt::unpack(&w16, 2)?;
        v_pattern = u16[0].clone();
        v_tense = u16[1].clone();
        v_match = rt::method(&v_pattern, "search", &[v_clean.clone()], &[])?;
        if !rt::truthy(&v_match) {
            continue 'l15;
        }
        v_after = rt::split(&rt::slice(&v_clean, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?)?;
        v_rest = if rt::truthy(&v_after) { rt::split(&rt::method(&rt::g(n::G_HELPLESS), "sub", &[rt::k(K + 1 /*  */).clone(), rt::slice(&v_clean, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?], &[])?)? } else { V::list(vec![]) };
        if (rt::gt(&V::int(rt::len(&v_rest)?), &rt::g(n::G_MORE_THAN))? || { let mut r17 = false;
        'g17: for x18 in rt::iter(&v_rest)? {
        let v_word = x18;
        if rt::contains(&rt::g(n::G_GOES_ON), &rt::method(&v_word, "strip", &[rt::k(K + 14 /* .,! */).clone()], &[])?)? { r17 = true; break 'g17; }
        }
r17 }) {
            return Ok(V::None);
        }
        v_name = self::_thing(&[rt::slice(&v_clean, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?])?;
        if (!rt::truthy(&v_name) && rt::is(&v_pattern, &rt::g(n::G_BLAME))) {
            v_name = self::_named_after(&[rt::slice(&v_clean, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?])?;
        }
        if (!rt::truthy(&v_name) && rt::is(&v_pattern, &rt::g(n::G_NOW))) {
            v_name = self::_bare_subject(&[rt::slice(&v_clean, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?])?;
        }
        if rt::truthy(&self::_refused(&[v_name.clone()])?) {
            return Ok(V::None);
        }
        return Ok(V::tuple(vec![v_name.clone(), v_tense.clone()]));
    }
    return Ok(V::None);
}
static SIG_reading: rt::Sig = rt::Sig { name: "reading", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether the phrase for the thing reads as a plural ("the lessons", "my feet").
pub fn _a_plural_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_name = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_last = V::Undef;
    v_words = rt::split(&rt::str(&{ let o19 = v_name.clone(); if rt::truthy(&o19) { o19 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(false));
    }
    v_last = rt::method(&rt::lower(&rt::index(&v_words, &V::Int(-1))?)?, "strip", &[rt::k(K + 15 /* .,!?;: */).clone()], &[])?;
    if !rt::truthy(&rt::method(&v_last, "endswith", &[rt::k(K + 16 /* s */).clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&v_last, "endswith", &[rt::g(n::G__NOT_A_PLURAL_ENDING)], &[])?)));
}
static SIG__a_plural_thing: rt::Sig = rt::Sig { name: "_a_plural_thing", params: &["name"], positional: 1, vararg: false, kwarg: false };

/// The pool line with its verb made to agree with the thing that fills it.
pub fn _agrees_with_the_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_name = a[1].clone();
    if rt::truthy(&self::_a_plural_thing(&[v_name.clone()])?) {
        return Ok(rt::method(&rt::method(&v_line, "replace", &[rt::k(K + 17 /*  sounds  */).clone(), rt::k(K + 18 /*  sound  */).clone()], &[])?, "replace", &[rt::k(K + 19 /*  it sounds  */).clone(), rt::k(K + 20 /*  they sound  */).clone()], &[])?);
    }
    return Ok(v_line.clone());
}
static SIG__agrees_with_the_thing: rt::Sig = rt::Sig { name: "_agrees_with_the_thing", params: &["line", "name"], positional: 2, vararg: false, kwarg: false };

/// The replies for a setback, in the person's own thing where the line named one.
pub fn pool(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_name = V::Undef;
    let mut v_tense = V::Undef;
    let mut v_last = V::Undef;
    let mut v_lines = V::Undef;
    v_said = self::reading(&[v_text.clone()])?;
    if !rt::truthy(&v_said) {
        return Ok(rt::k(K + 21).clone());
    }
    let w20 = v_said.clone();
    let u20 = rt::unpack(&w20, 2)?;
    v_name = u20[0].clone();
    v_tense = u20[1].clone();
    if !rt::truthy(&v_name) {
        return Ok(if rt::eq_str(&v_tense, "now") { rt::g(n::G_WHOLE_NOW) } else { rt::g(n::G_WHOLE) });
    }
    if rt::eq_str(&v_tense, "now") {
        return Ok(V::tuple({ let mut l21: Vec<V> = Vec::new();
        for x22 in rt::iter(&rt::g(n::G_ONGOING))? {
        let v_line = x22;
        l21.push(self::_agrees_with_the_thing(&[rt::method(&v_line, "format", &[], &[("thing", v_name.clone())])?, v_name.clone()])?);
        }
l21 }));
    }
    v_last = rt::index(&rt::split(&v_name)?, &V::Int(-1))?;
    v_lines = if rt::contains(&rt::g(n::G_NOT_A_DOER), &v_last)? { rt::g(n::G_ABOUT_OCCASION) } else { rt::g(n::G_ABOUT_THING) };
    return Ok(V::tuple({ let mut l23: Vec<V> = Vec::new();
    for x24 in rt::iter(&v_lines)? {
    let v_line = x24;
    l23.push(rt::method(&v_line, "format", &[], &[("thing", v_name.clone())])?);
    }
l23 }));
}
static SIG_pool: rt::Sig = rt::Sig { name: "pool", params: &["text"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_VAGUE, rt::pattern(rt::k(K + 22), &V::Int(64))?);
    rt::gset(n::G_NOW, rt::pattern(rt::k(K + 23), &V::Int(64))?);
    rt::gset(n::G_HELPLESS, rt::pattern(rt::k(K + 24), &V::Int(64))?);
    rt::gset(n::G_BLAME, rt::pattern(rt::k(K + 25), &V::Int(64))?);
    rt::gset(n::G_OWNER, rt::pattern(rt::k(K + 26), &V::Int(0))?);
    rt::gset(n::G_MODIFIER, rt::b(B::frozenset, &[rt::split(rt::k(K + 27))?], &[])?);
    rt::gset(n::G_YOURS, rt::b(B::frozenset, &[rt::k(K + 28).clone()], &[])?);
    rt::gset(n::G_NOT_A_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 29))?], &[])?);
    rt::gset(n::G_PEOPLE, rt::b(B::frozenset, &[rt::split(rt::k(K + 30))?], &[])?);
    rt::gset(n::G_GOES_ON, rt::b(B::frozenset, &[rt::k(K + 31).clone()], &[])?);
    rt::gset(n::G_MORE_THAN, V::Int(4));
    rt::gset(n::G_ABOUT_THING, rt::k(K + 32).clone());
    rt::gset(n::G_ABOUT_OCCASION, rt::add(&V::tuple({ let mut l25: Vec<V> = Vec::new();
    for x26 in rt::iter(&rt::g_checked(n::G_ABOUT_THING, "ABOUT_THING")?)? {
    let v_line = x26;
    if !(rt::contains(&v_line, rt::k(K + 33 /* what happened with */))? || rt::contains(&v_line, rt::k(K + 34 /* what went wrong with */))?) { continue; }
    l25.push(v_line.clone());
    }
l25 }), rt::k(K + 35))?);
    rt::gset(n::G_ONGOING, rt::k(K + 36).clone());
    rt::gset(n::G_WHOLE, rt::k(K + 37).clone());
    rt::gset(n::G_WHOLE_NOW, rt::k(K + 38).clone());
    rt::gset(n::G_JOINERS, rt::b(B::frozenset, &[rt::k(K + 39).clone()], &[])?);
    rt::gset(n::G_NOT_A_DOER, rt::b(B::frozenset, &[rt::k(K + 40).clone()], &[])?);
    rt::gset(n::G__flat, rt::def(&SIG__flat, vec![], self::_flat));
    rt::gset(n::G__thing, rt::def(&SIG__thing, vec![], self::_thing));
    rt::gset(n::G__named_after, rt::def(&SIG__named_after, vec![], self::_named_after));
    rt::gset(n::G__bare_subject, rt::def(&SIG__bare_subject, vec![], self::_bare_subject));
    rt::gset(n::G__refused, rt::def(&SIG__refused, vec![], self::_refused));
    rt::gset(n::G_reading, rt::def(&SIG_reading, vec![], self::reading));
    rt::gset(n::G__NOT_A_PLURAL_ENDING, rt::k(K + 41).clone());
    rt::gset(n::G__a_plural_thing, rt::def(&SIG__a_plural_thing, vec![], self::_a_plural_thing));
    rt::gset(n::G__agrees_with_the_thing, rt::def(&SIG__agrees_with_the_thing, vec![], self::_agrees_with_the_thing));
    rt::gset(n::G_pool, rt::def(&SIG_pool, vec![], self::pool));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
