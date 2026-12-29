//! Generated from `bot/compose/what_decides_it.py` by tools/py2rs.py.
//!
//! A qualifier after a knowledge answer: say the test the answer gave, in its own words.
//!
//!     i keep getting heartburn      "An antacid settles most heartburn ... See a GP if it lasts more
//!                                    than three weeks or you find food sticking on the way down."
//!     im 34 and not overweight      the fallback: "I'm listening - say more if it helps."
//!
//!     what should i get from the chippy    "Fish and chips feeds a group for the least money ..."
//!     not that hungry                      the fallback: "Got it. Is there anything you'd like a
//!                                          hand with?"
//!
//! The second line is not a question and asks for nothing new. It is the person putting a fact about
//! themselves against what they were just told - an age, a weight, a negation ("not that hungry",
//! "i dont smoke"), the kind of thing they have ("its the flat pack kind with two doors"). A friend
//! answers that by saying which part of what they said that fact actually bears on, and the answer is
//! already in the reply: the test it gave ("if it lasts more than three weeks", "if you find food
//! sticking") is what decides, not the age or the weight.
//!
//! This reader quotes that test back and nothing else. It never invents a rule, never says whether the
//! person's fact matters - when the qualifier and the test share a content word (`i dont smoke` against
//! `if you smoke, take extra care`) the two are in contact and the reply stops being the bot's to give,
//! so the reading stands down and the line goes where it went before. The bar for it is the same one
//! `bot/compose/kept_nearby.py` keeps: name the kind, stay inside what the bot itself said.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 119;
const K: u32 = 9499;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 10492;
    pub const G_ANSWER_MODULE: u32 = 10493;
    pub const G__CONDITION: u32 = 10494;
    pub const G__HANDOFF: u32 = 10495;
    pub const G__LIMIT: u32 = 10496;
    pub const G__MORE_THAN: u32 = 10497;
    pub const G__NEGATION: u32 = 10498;
    pub const G__AMOUNT: u32 = 10499;
    pub const G__QUESTION_START: u32 = 10500;
    pub const G__CORRECTION: u32 = 10501;
    pub const G_LEAD: u32 = 10502;
    pub const G_POOL: u32 = 10503;
    pub const G_STOP: u32 = 10504;
    pub const G__turns: u32 = 10505;
    pub const G__clean: u32 = 10506;
    pub const G__answer_above: u32 = 10507;
    pub const G__is_a_qualifier: u32 = 10508;
    pub const G__content: u32 = 10509;
    pub const G__sentences: u32 = 10510;
    pub const G__is_a_test: u32 = 10511;
    pub const G__the_test: u32 = 10512;
    pub const G__in_contact: u32 = 10513;
    pub const G_answer_for: u32 = 10514;
}


pub fn _turns(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    return Ok(V::list({ let mut l1: Vec<V> = Vec::new();
    for x2 in rt::iter(&{ let o3 = rt::get(&{ let o5 = v_memory.clone(); if rt::truthy(&o5) { o5 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 0 /* turns */))?; if rt::truthy(&o3) { o3 } else { V::list(vec![]) } })? {
    let v_t = x2;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l1.push(v_t.clone());
    }
l1 }));
}
static SIG__turns: rt::Sig = rt::Sig { name: "_turns", params: &["memory"], positional: 1, vararg: false, kwarg: false };

pub fn _clean(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o6 = v_text.clone(); if rt::truthy(&o6) { o6 } else { rt::k(K + 2 /*  */).clone() } }))?, "replace", &[rt::k(K + 3 /* ’ */).clone(), rt::k(K + 4 /* ' */).clone()], &[])?)?], &[])?);
}
static SIG__clean: rt::Sig = rt::Sig { name: "_clean", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The bot's own last reply, when it was a knowledge answer.
pub fn _answer_above(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    v_turns = self::_turns(&[v_memory.clone()])?;
    if !rt::truthy(&v_turns) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    v_last = rt::index(&v_turns, &V::Int(-1))?;
    if !rt::eq(&rt::str(&{ let o7 = rt::get(&v_last, rt::k(K + 5 /* module */))?; if rt::truthy(&o7) { o7 } else { rt::k(K + 2 /*  */).clone() } }), &rt::g(n::G_ANSWER_MODULE)) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    return Ok(rt::strip(&rt::str(&{ let o8 = rt::get(&v_last, rt::k(K + 6 /* bot */))?; if rt::truthy(&o8) { o8 } else { rt::k(K + 2 /*  */).clone() } }))?);
}
static SIG__answer_above: rt::Sig = rt::Sig { name: "_answer_above", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// A short statement about themselves, not a question and not a new subject.
pub fn _is_a_qualifier(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_words = V::Undef;
    if (!rt::truthy(&v_clean) || rt::contains(&v_clean, rt::k(K + 7 /* ? */))?) {
        return Ok(V::Bool(false));
    }
    v_words = rt::split(&v_clean)?;
    if rt::gt(&V::int(rt::len(&v_words)?), &V::Int(10))? {
        return Ok(V::Bool(false));
    }
    if rt::contains(&rt::g(n::G__QUESTION_START), &rt::method(&rt::index(&v_words, &V::Int(0))?, "strip", &[rt::k(K + 8 /* ,. */).clone()], &[])?)? {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__CORRECTION), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G__NEGATION), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__AMOUNT), "search", &[v_clean.clone()], &[])?) || rt::contains(&v_clean, rt::k(K + 9 /* kind */))? || rt::contains(&v_clean, rt::k(K + 10 /* sort of */))?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__is_a_qualifier: rt::Sig = rt::Sig { name: "_is_a_qualifier", params: &["clean"], positional: 1, vararg: false, kwarg: false };

pub fn _content(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_word = V::Undef;
    v_out = rt::b(B::set, &[], &[])?;
    'l10: for x9 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 11 /* [a-z']+ */).clone(), self::_clean(&[v_text.clone()])?], &[])?)? {
        v_word = x9;
        v_word = rt::method(&v_word, "strip", &[rt::k(K + 4 /* ' */).clone()], &[])?;
        if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(4))? || rt::contains(&rt::g(n::G_STOP), &v_word)?) {
            continue 'l10;
        }
        let _ = rt::method(&v_out, "add", &[if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 12 /* s */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(4))?) { rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)? } else { v_word.clone() }], &[])?;
    }
    return Ok(v_out.clone());
}
static SIG__content: rt::Sig = rt::Sig { name: "_content", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _sentences(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_parts = V::Undef;
    v_parts = rt::b(B::re_split, &[rt::k(K + 13 /* (?<=[.!?])\\s+ */).clone(), rt::strip(&rt::str(&{ let o11 = v_answer.clone(); if rt::truthy(&o11) { o11 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?;
    return Ok(V::list({ let mut l12: Vec<V> = Vec::new();
    for x13 in rt::iter(&v_parts)? {
    let v_p = x13;
    if !rt::truthy(&rt::strip(&v_p)?) { continue; }
    l12.push(rt::strip(&v_p)?);
    }
l12 }));
}
static SIG__sentences: rt::Sig = rt::Sig { name: "_sentences", params: &["answer"], positional: 1, vararg: false, kwarg: false };

pub fn _is_a_test(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_lowered = V::Undef;
    v_lowered = rt::add(&rt::add(rt::k(K + 1 /*   */), &rt::lower(&v_sentence)?)?, rt::k(K + 1 /*   */))?;
    if (!rt::truthy(&rt::method(&rt::g(n::G__CONDITION), "search", &[v_lowered.clone()], &[])?) || rt::lt(&V::int(rt::len(&rt::split(&v_sentence)?)?), &V::Int(5))?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__HANDOFF), "search", &[v_lowered.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__LIMIT), "search", &[v_lowered.clone()], &[])?) || (rt::truthy(&rt::method(&rt::g(n::G__MORE_THAN), "search", &[v_lowered.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__LIMIT), "search", &[v_lowered.clone()], &[])?)))));
}
static SIG__is_a_test: rt::Sig = rt::Sig { name: "_is_a_test", params: &["sentence"], positional: 1, vararg: false, kwarg: false };

/// The answer's own deciding sentence: the last one that carries a condition.
pub fn _the_test(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_words = V::Undef;
    let mut v_cut = V::Undef;
    let mut v_comma = V::Undef;
    let mut v_first = V::Undef;
    v_found = rt::k(K + 2 /*  */).clone();
    'l15: for x14 in rt::iter(&self::_sentences(&[v_answer.clone()])?)? {
        v_sentence = x14;
        if rt::truthy(&self::_is_a_test(&[v_sentence.clone()])?) {
            v_found = v_sentence.clone();
        }
    }
    if !rt::truthy(&v_found) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    v_words = rt::split(&rt::method(&v_found, "rstrip", &[rt::k(K + 14 /*  .;:, */).clone()], &[])?)?;
    if rt::gt(&V::int(rt::len(&v_words)?), &V::Int(34))? {
        v_cut = rt::method(rt::k(K + 1 /*   */), "join", &[rt::slice(&v_words, &V::None, &V::Int(34), &V::None)?], &[])?;
        v_comma = rt::method(&v_cut, "rfind", &[rt::k(K + 15 /* , */).clone()], &[])?;
        v_words = rt::split(&if rt::gt(&v_comma, &V::Int(60))? { rt::slice(&v_cut, &V::None, &v_comma, &V::None)? } else { v_cut.clone() })?;
    }
    v_found = rt::method(&rt::method(rt::k(K + 1 /*   */), "join", &[v_words.clone()], &[])?, "rstrip", &[rt::k(K + 16 /*  ,;: */).clone()], &[])?;
    v_first = rt::index(&rt::method(&v_found, "split", &[rt::k(K + 1 /*   */).clone(), V::Int(1)], &[])?, &V::Int(0))?;
    if (rt::truthy(&rt::method(&rt::slice(&v_first, &V::None, &V::Int(1), &V::None)?, "isupper", &[], &[])?) && rt::truthy(&rt::method(&rt::slice(&v_first, &V::Int(1), &V::None, &V::None)?, "islower", &[], &[])?)) {
        v_found = rt::add(&rt::lower(&rt::index(&v_found, &V::Int(0))?)?, &rt::slice(&v_found, &V::Int(1), &V::None, &V::None)?)?;
    }
    return Ok(v_found.clone());
}
static SIG__the_test: rt::Sig = rt::Sig { name: "_the_test", params: &["answer"], positional: 1, vararg: false, kwarg: false };

/// True when the person's own words bear on the test: then the reply is not ours to give.
pub fn _in_contact(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_test = a[1].clone();
    return Ok(V::Bool(rt::meets(&self::_content(&[v_clean.clone()])?, &self::_content(&[v_test.clone()])?)?));
}
static SIG__in_contact: rt::Sig = rt::Sig { name: "_in_contact", params: &["clean", "test"], positional: 2, vararg: false, kwarg: false };

/// One line naming the test the answer above gave, or None when the line is not a qualifier.
pub fn answer_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_answer = V::Undef;
    let mut v_test = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_line = V::Undef;
    v_clean = self::_clean(&[v_text.clone()])?;
    v_answer = self::_answer_above(&[v_memory.clone()])?;
    if (!rt::truthy(&v_answer) || !rt::truthy(&self::_is_a_qualifier(&[v_clean.clone()])?)) {
        return Ok(V::None);
    }
    v_test = self::_the_test(&[v_answer.clone()])?;
    if (!rt::truthy(&v_test) || rt::truthy(&self::_in_contact(&[v_clean.clone(), v_test.clone()])?)) {
        return Ok(V::None);
    }
    v_lead = rt::index(&rt::g(n::G_LEAD), &rt::rem(&rt::b(B::sum, &[rt::generator({ let mut l16: Vec<V> = Vec::new();
    for x17 in rt::iter(&v_clean)? {
    let v_c = x17;
    l16.push(rt::b(B::ord, &[v_c.clone()], &[])?);
    }
l16 })], &[])?, &V::int(rt::len(&rt::g(n::G_LEAD))?))?)?;
    v_line = rt::index(&rt::g(n::G_POOL), &rt::rem(&rt::b(B::sum, &[rt::generator({ let mut l18: Vec<V> = Vec::new();
    for x19 in rt::iter(&rt::add(&v_clean, &v_test)?)? {
    let v_c = x19;
    l18.push(rt::b(B::ord, &[v_c.clone()], &[])?);
    }
l18 })], &[])?, &V::int(rt::len(&rt::g(n::G_POOL))?))?)?;
    return Ok(rt::method(&v_line, "format", &[], &[("lead", v_lead.clone()), ("clause", v_test.clone())])?);
}
static SIG_answer_for: rt::Sig = rt::Sig { name: "answer_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_ANSWER_MODULE, rt::k(K + 17 /* answers */).clone());
    rt::gset(n::G__CONDITION, rt::pattern(rt::k(K + 18 /* \\b(if|unless|until|once|before|after|whenever|as long as)\\b */), &V::Int(0))?);
    rt::gset(n::G__HANDOFF, rt::pattern(rt::k(K + 19), &V::Int(0))?);
    rt::gset(n::G__LIMIT, rt::pattern(rt::k(K + 20), &V::Int(0))?);
    rt::gset(n::G__MORE_THAN, rt::pattern(rt::k(K + 21 /* \\b(more than|over|longer than|up to|at least)\\b */), &V::Int(0))?);
    rt::gset(n::G__NEGATION, rt::pattern(rt::k(K + 22), &V::Int(0))?);
    rt::gset(n::G__AMOUNT, rt::pattern(rt::k(K + 23 /* \\b(\\d+|one|two|three|four|five|six|seven|eight|nine|ten)\\b */), &V::Int(0))?);
    rt::gset(n::G__QUESTION_START, rt::b(B::frozenset, &[rt::k(K + 24).clone()], &[])?);
    rt::gset(n::G__CORRECTION, rt::pattern(rt::k(K + 25), &V::Int(0))?);
    rt::gset(n::G_LEAD, rt::k(K + 26).clone());
    rt::gset(n::G_POOL, rt::k(K + 27).clone());
    rt::gset(n::G_STOP, rt::b(B::frozenset, &[rt::split(rt::k(K + 28))?], &[])?);
    rt::gset(n::G__turns, rt::def(&SIG__turns, vec![], self::_turns));
    rt::gset(n::G__clean, rt::def(&SIG__clean, vec![], self::_clean));
    rt::gset(n::G__answer_above, rt::def(&SIG__answer_above, vec![], self::_answer_above));
    rt::gset(n::G__is_a_qualifier, rt::def(&SIG__is_a_qualifier, vec![], self::_is_a_qualifier));
    rt::gset(n::G__content, rt::def(&SIG__content, vec![], self::_content));
    rt::gset(n::G__sentences, rt::def(&SIG__sentences, vec![], self::_sentences));
    rt::gset(n::G__is_a_test, rt::def(&SIG__is_a_test, vec![], self::_is_a_test));
    rt::gset(n::G__the_test, rt::def(&SIG__the_test, vec![], self::_the_test));
    rt::gset(n::G__in_contact, rt::def(&SIG__in_contact, vec![], self::_in_contact));
    rt::gset(n::G_answer_for, rt::def(&SIG_answer_for, vec![V::Undef, V::None], self::answer_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
