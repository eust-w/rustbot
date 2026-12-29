//! Generated from `bot/memory/measure.py` by tools/py2rs.py.
//!
//! A follow-up that asks the measure again: "and how much", "and how often", "and how long".
//!
//! Nobody says the subject twice. The person asked how much water to drink, the answer gave six to
//! eight glasses, and then they asked "and how much" - and nothing in those three words says water,
//! so the knowledge base read them as words in their own right and answered from a different entry:
//!
//!     how much water should i drink a day
//!       Six to eight glasses a day, about 1.5 to 2 litres, is plenty, and more in heat or after ...
//!     and how much
//!       The UK limit is 14 units a week for men and women ... (the alcohol card, reached by "drink")
//!
//! The same shape took "and how often" after a dog-walking answer to the puppy paragraph, and after
//! a roast-chicken answer to "Same answer, and it covers this: About 20 minutes per 500g ...". The
//! figure is already in the answer above, so the follow-up is answered from that answer: the
//! sentence of it that carries the measure the person asked for, in the answer's own words.
//!
//! Narrow on purpose:
//!
//! * the line has to be *only* the measure - "and how much", "how often again", "and how long is
//!   that" - with no subject of its own, because "how much water for a puppy" asks about a puppy;
//! * the answer above has to be a card the bot really said on the turn before (the same check
//!   `bot/memory/topics.entry_answer` makes), so a chat line is never quoted back as an answer;
//! * the sentence handed back has to carry the measure that was asked for, or the module passes and
//!   the line is answered exactly as it was.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 335;
const K: u32 = 59082;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 26696;
    pub const G_MEASURES: u32 = 26697;
    pub const G_LEAD: u32 = 26698;
    pub const G_TAIL: u32 = 26699;
    pub const G_ASKED: u32 = 26700;
    pub const G_SENTENCE: u32 = 26701;
    pub const G_the_measure_asked: u32 = 26702;
    pub const G_KEEP_THEIR_TURN: u32 = 26703;
    pub const G__the_card_said_last: u32 = 26704;
    pub const G_A_NEW_CLAUSE: u32 = 26705;
    pub const G__the_clause_that_carries: u32 = 26706;
    pub const G__the_sentence_with: u32 = 26707;
    pub const G_THING_AFTER: u32 = 26708;
    pub const G_STOPS_THE_THING: u32 = 26709;
    pub const G__the_thing_the_line_named: u32 = 26710;
    pub const G_THING_NOT_WORTH_SAYING: u32 = 26711;
    pub const G_A_CONTAINER: u32 = 26712;
    pub const G__with_the_thing: u32 = 26713;
    pub const G__as_a_headline: u32 = 26714;
    pub const G__as_a_sentence: u32 = 26715;
    pub const G_reply_for: u32 = 26716;
}


/// Which measure the line asks for, or "" when the line is not only a measure.
///
/// "and how much" is the ask; "and how much is that in litres" carries words of its own and is a
/// question the person asked in full, so it is left to the module that can answer it.
pub fn the_measure_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_match = V::Undef;
    v_text = rt::strip(&rt::str(&{ let o1 = v_line.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if !rt::truthy(&v_text) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_text = rt::method(&rt::g(n::G_LEAD), "sub", &[rt::k(K + 0 /*  */).clone(), v_text.clone()], &[])?;
    v_text = rt::method(&rt::g(n::G_TAIL), "sub", &[rt::k(K + 0 /*  */).clone(), v_text.clone()], &[])?;
    v_text = rt::method(&v_text, "strip", &[rt::k(K + 1 /*  ?.!,:;- */).clone()], &[])?;
    v_text = rt::method(&rt::method(&rt::g(n::G_LEAD), "sub", &[rt::k(K + 0 /*  */).clone(), v_text.clone()], &[])?, "strip", &[rt::k(K + 1 /*  ?.!,:;- */).clone()], &[])?;
    v_match = rt::method(&rt::g(n::G_ASKED), "fullmatch", &[v_text.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(rt::lower(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?);
}
static SIG_the_measure_asked: rt::Sig = rt::Sig { name: "the_measure_asked", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The card the bot answered with on the turn before, or "" when the last turn was not one.
pub fn _the_card_said_last(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_said = V::Undef;
    let mut v_records = V::Undef;
    let mut v_record = V::Undef;
    let mut v_text = V::Undef;
    let mut v_opening = V::Undef;
    v_turns = rt::get(&v_memory, rt::k(K + 2 /* turns */))?;
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_last = rt::index(&v_turns, &V::Int(-1))?;
    if !rt::isa(&v_last, &[B::dict]) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    if rt::contains(&rt::g(n::G_KEEP_THEIR_TURN), &rt::str(&{ let o2 = rt::get(&v_last, rt::k(K + 3 /* module */))?; if rt::truthy(&o2) { o2 } else { rt::k(K + 0 /*  */).clone() } }))? {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_said = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o3 = rt::get(&v_last, rt::k(K + 5 /* bot */))?; if rt::truthy(&o3) { o3 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_records = rt::get(&v_memory, rt::k(K + 6 /* entry_answers */))?;
    if (!rt::isa(&v_records, &[B::list]) || !rt::truthy(&v_records)) {
        v_records = V::list(vec![rt::get(&v_memory, rt::k(K + 7 /* entry_answer */))?]);
    }
    'l5: for x4 in rt::iter(&rt::b(B::reversed, &[v_records.clone()], &[])?)? {
        v_record = x4;
        if !rt::isa(&v_record, &[B::dict]) {
            continue 'l5;
        }
        v_text = rt::strip(&rt::str(&{ let o6 = rt::get(&v_record, rt::k(K + 8 /* text */))?; if rt::truthy(&o6) { o6 } else { rt::k(K + 0 /*  */).clone() } }))?;
        if !rt::truthy(&v_text) {
            continue 'l5;
        }
        v_opening = rt::method(rt::k(K + 4 /*   */), "join", &[rt::slice(&rt::split(&rt::lower(&v_text)?)?, &V::None, &V::Int(8), &V::None)?], &[])?;
        if (rt::truthy(&rt::method(&v_said, "startswith", &[v_opening.clone()], &[])?) || rt::contains(&v_said, &rt::method(rt::k(K + 4 /*   */), "join", &[rt::slice(&rt::split(&rt::lower(&v_text)?)?, &V::None, &V::Int(5), &V::None)?], &[])?)?) {
            return Ok(v_text.clone());
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__the_card_said_last: rt::Sig = rt::Sig { name: "_the_card_said_last", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The first clause of the sentence that carries the measure, in the sentence's own words.
pub fn _the_clause_that_carries(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_pattern = a[1].clone();
    let mut v_boundary = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_first = V::Undef;
    let mut v_said = V::Undef;
    'l8: for x7 in rt::iter(&rt::b(B::re_finditer, &[rt::k(K + 9 /* [,;:]\\s+ */).clone(), v_sentence.clone()], &[])?)? {
        v_boundary = x7;
        v_rest = rt::slice(&v_sentence, &rt::method(&v_boundary, "end", &[], &[])?, &V::None, &V::None)?;
        v_first = rt::lower(&rt::method(&rt::index(&{ let o9 = rt::b(B::re_split, &[rt::k(K + 10 /* \\s+ */).clone(), rt::strip(&v_rest)?], &[])?; if rt::truthy(&o9) { o9 } else { V::list(vec![rt::k(K + 0 /*  */).clone()]) } }, &V::Int(0))?, "strip", &[rt::k(K + 11 /* ,.;: */).clone()], &[])?)?;
        if rt::contains(&rt::g(n::G_A_NEW_CLAUSE), &v_first)? {
            v_said = rt::strip(&rt::slice(&v_sentence, &V::None, &rt::method(&v_boundary, "start", &[], &[])?, &V::None)?)?;
            if rt::ge(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(4))? {
                return Ok(v_said.clone());
            }
        }
    }
    return Ok(v_sentence.clone());
}
static SIG__the_clause_that_carries: rt::Sig = rt::Sig { name: "_the_clause_that_carries", params: &["sentence", "pattern"], positional: 2, vararg: false, kwarg: false };

/// The clause of an answer that carries the measure asked for, or "" when none does.
pub fn _the_sentence_with(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_measure = a[1].clone();
    let mut v_pattern = V::Undef;
    let mut v_sentences = V::Undef;
    let mut v_sentence = V::Undef;
    v_pattern = rt::get(&rt::g(n::G_MEASURES), &v_measure)?;
    if !rt::truthy(&v_pattern) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_sentences = V::list({ let mut l10: Vec<V> = Vec::new();
    for x11 in rt::iter(&rt::method(&rt::g(n::G_SENTENCE), "split", &[v_text.clone()], &[])?)? {
    let v_part = x11;
    if !rt::truthy(&rt::strip(&v_part)?) { continue; }
    l10.push(rt::strip(&v_part)?);
    }
l10 });
    'l13: for x12 in rt::iter(&v_sentences)? {
        v_sentence = x12;
        if rt::truthy(&rt::method(&v_pattern, "search", &[v_sentence.clone()], &[])?) {
            return Ok(self::_the_clause_that_carries(&[v_sentence.clone(), v_pattern.clone()])?);
        }
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__the_sentence_with: rt::Sig = rt::Sig { name: "_the_sentence_with", params: &["text", "measure"], positional: 2, vararg: false, kwarg: false };

/// The short phrase the earlier line put straight after its measure word, or "".
///
/// Only when it is one to three words with no verb in it, so "how much water" gives "water" and
/// "how long do i roast a chicken for" gives nothing.
pub fn _the_thing_the_line_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_match = V::Undef;
    let mut v_words = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_word = V::Undef;
    let mut v_thing = V::Undef;
    v_said = rt::k(K + 0 /*  */).clone();
    'l16: for x14 in rt::iter(&rt::b(B::reversed, &[{ let o15 = rt::get(&v_memory, rt::k(K + 2 /* turns */))?; if rt::truthy(&o15) { o15 } else { V::list(vec![]) } }], &[])?)? {
        v_turn = x14;
        if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::strip(&rt::str(&{ let o17 = rt::get(&v_turn, rt::k(K + 12 /* user */))?; if rt::truthy(&o17) { o17 } else { rt::k(K + 0 /*  */).clone() } }))?)) {
            v_said = rt::str(&{ let o18 = rt::get(&v_turn, rt::k(K + 12 /* user */))?; if rt::truthy(&o18) { o18 } else { rt::k(K + 0 /*  */).clone() } });
            break 'l16;
        }
    }
    v_match = rt::method(&rt::g(n::G_THING_AFTER), "search", &[v_said.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_words = V::list({ let mut l19: Vec<V> = Vec::new();
    for x20 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 10 /* \\s+ */).clone(), rt::strip(&rt::method(&v_match, "group", &[rt::k(K + 13 /* thing */).clone()], &[])?)?], &[])?)? {
    let v_word = x20;
    if !rt::truthy(&v_word) { continue; }
    l19.push(v_word.clone());
    }
l19 });
    v_kept = V::list(vec![]);
    'l22: for x21 in rt::iter(&v_words)? {
        v_word = x21;
        if rt::contains(&rt::g(n::G_STOPS_THE_THING), &rt::method(&rt::lower(&v_word)?, "strip", &[rt::k(K + 11 /* ,.;: */).clone()], &[])?)? {
            break 'l22;
        }
        let _ = rt::method(&v_kept, "append", &[rt::method(&v_word, "strip", &[rt::k(K + 11 /* ,.;: */).clone()], &[])?], &[])?;
        if rt::eq(&V::int(rt::len(&v_kept)?), &V::Int(3)) {
            break 'l22;
        }
    }
    v_thing = rt::method(&rt::method(rt::k(K + 4 /*   */), "join", &[v_kept.clone()], &[])?, "strip", &[rt::k(K + 14 /*  ,.;:- */).clone()], &[])?;
    return Ok(if (rt::truthy(&v_thing) && !rt::contains(&rt::g(n::G_THING_NOT_WORTH_SAYING), &rt::lower(&v_thing)?)?) { v_thing.clone() } else { rt::k(K + 0 /*  */).clone() });
}
static SIG__the_thing_the_line_named: rt::Sig = rt::Sig { name: "_the_thing_the_line_named", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The sentence with the thing the line named set in front of its first container, or "".
pub fn _with_the_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_thing = a[1].clone();
    let mut v_found = V::Undef;
    let mut v_head = V::Undef;
    let mut v_tail = V::Undef;
    v_found = rt::method(&rt::g(n::G_A_CONTAINER), "search", &[v_sentence.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_head = rt::slice(&v_sentence, &V::None, &rt::method(&v_found, "end", &[], &[])?, &V::None)?;
    v_tail = rt::slice(&v_sentence, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?;
    return Ok(rt::rem(rt::k(K + 15 /* %s of %s%s */), &V::tuple(vec![v_head.clone(), v_thing.clone(), v_tail.clone()]))?);
}
static SIG__with_the_thing: rt::Sig = rt::Sig { name: "_with_the_thing", params: &["sentence", "thing"], positional: 2, vararg: false, kwarg: false };

/// The thing as a one-word headline, then the answer in lower case where it reads as prose.
pub fn _as_a_headline(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_sentence = a[1].clone();
    let mut v_first = V::Undef;
    let mut v_rest = V::Undef;
    v_first = rt::index(&v_sentence, &V::Int(0))?;
    v_rest = rt::slice(&v_sentence, &V::Int(1), &V::None, &V::None)?;
    if (rt::truthy(&rt::method(&v_first, "isupper", &[], &[])?) && rt::truthy(&rt::method(&rt::slice(&v_rest, &V::None, &V::Int(1), &V::None)?, "islower", &[], &[])?)) {
        v_sentence = rt::add(&rt::lower(&v_first)?, &v_rest)?;
    }
    return Ok(rt::rem(rt::k(K + 16 /* %s: %s */), &V::tuple(vec![rt::add(&rt::method(&rt::index(&v_thing, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_thing, &V::Int(1), &V::None, &V::None)?)?, v_sentence.clone()]))?);
}
static SIG__as_a_headline: rt::Sig = rt::Sig { name: "_as_a_headline", params: &["thing", "sentence"], positional: 2, vararg: false, kwarg: false };

/// The clause as the one sentence the reply is: a card's clause loses its full stop when it is
/// cut out of a longer sentence, and a reply line that ends on "about once a week" reads as if the
/// bot were cut off.
pub fn _as_a_sentence(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    if (rt::truthy(&v_text) && !rt::contains(rt::k(K + 17 /* .!? */), &rt::index(&v_text, &V::Int(-1))?)?) {
        return Ok(rt::add(&v_text, rt::k(K + 18 /* . */))?);
    }
    return Ok(v_text.clone());
}
static SIG__as_a_sentence: rt::Sig = rt::Sig { name: "_as_a_sentence", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The clause of the answer above that answers the measure asked again, or None.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_measure = V::Undef;
    let mut v_card = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_said = V::Undef;
    v_measure = self::the_measure_asked(&[v_text.clone()])?;
    if !rt::truthy(&v_measure) {
        return Ok(V::None);
    }
    v_card = self::_the_card_said_last(&[v_memory.clone()])?;
    if !rt::truthy(&v_card) {
        return Ok(V::None);
    }
    v_sentence = self::_the_sentence_with(&[v_card.clone(), v_measure.clone()])?;
    if !rt::truthy(&v_sentence) {
        return Ok(V::None);
    }
    v_thing = self::_the_thing_the_line_named(&[v_memory.clone()])?;
    if (rt::truthy(&v_thing) && !rt::contains(&rt::lower(&v_sentence)?, &rt::lower(&v_thing)?)?) {
        v_said = self::_with_the_thing(&[v_sentence.clone(), v_thing.clone()])?;
        if rt::truthy(&v_said) {
            return Ok(self::_as_a_sentence(&[v_said.clone()])?);
        }
        return Ok(self::_as_a_sentence(&[self::_as_a_headline(&[v_thing.clone(), v_sentence.clone()])?])?);
    }
    return Ok(self::_as_a_sentence(&[v_sentence.clone()])?);
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_MEASURES, { let mut d23 = rt::Dict::default();
rt::dict_put(&mut d23, rt::k(K + 19 /* much */).clone(), rt::pattern(rt::k(K + 20 /* \\b\\d */), &V::Int(2))?)?;
rt::dict_put(&mut d23, rt::k(K + 21 /* many */).clone(), rt::pattern(rt::k(K + 22), &V::Int(2))?)?;
rt::dict_put(&mut d23, rt::k(K + 23 /* often */).clone(), rt::pattern(rt::k(K + 24), &V::Int(2))?)?;
rt::dict_put(&mut d23, rt::k(K + 25 /* long */).clone(), rt::pattern(rt::k(K + 26), &V::Int(2))?)?;
rt::dict_put(&mut d23, rt::k(K + 27 /* far */).clone(), rt::pattern(rt::k(K + 28), &V::Int(2))?)?;
rt::dict_put(&mut d23, rt::k(K + 29 /* hot */).clone(), rt::pattern(rt::k(K + 30 /* \\b\\d{2,3}\\s*(?:\\u00b0|c\\b|f\\b|degrees?)|\\bgas\\s*mark\\s*\\d */), &V::Int(2))?)?;
rt::dict_put(&mut d23, rt::k(K + 31 /* deep */).clone(), rt::pattern(rt::k(K + 32), &V::Int(2))?)?;
rt::dict_put(&mut d23, rt::k(K + 33 /* big */).clone(), rt::pattern(rt::k(K + 34), &V::Int(2))?)?;
V::dict(d23) });
    rt::gset(n::G_LEAD, rt::pattern(rt::k(K + 35), &V::Int(2))?);
    rt::gset(n::G_TAIL, rt::pattern(rt::k(K + 36), &V::Int(2))?);
    rt::gset(n::G_ASKED, rt::pattern(rt::k(K + 37 /* \\bhow\\s+(much|many|often|long|far|hot|deep|big)\\b */), &V::Int(2))?);
    rt::gset(n::G_SENTENCE, rt::pattern(rt::k(K + 38 /* (?<=[.!?])\\s+ */), &V::Int(0))?);
    rt::gset(n::G_the_measure_asked, rt::def(&SIG_the_measure_asked, vec![], self::the_measure_asked));
    rt::gset(n::G_KEEP_THEIR_TURN, rt::b(B::frozenset, &[rt::k(K + 39).clone()], &[])?);
    rt::gset(n::G__the_card_said_last, rt::def(&SIG__the_card_said_last, vec![], self::_the_card_said_last));
    rt::gset(n::G_A_NEW_CLAUSE, rt::b(B::frozenset, &[rt::split(rt::k(K + 40))?], &[])?);
    rt::gset(n::G__the_clause_that_carries, rt::def(&SIG__the_clause_that_carries, vec![V::Undef, V::None], self::_the_clause_that_carries));
    rt::gset(n::G__the_sentence_with, rt::def(&SIG__the_sentence_with, vec![], self::_the_sentence_with));
    rt::gset(n::G_THING_AFTER, rt::pattern(rt::k(K + 41), &V::Int(2))?);
    rt::gset(n::G_STOPS_THE_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 42))?], &[])?);
    rt::gset(n::G__the_thing_the_line_named, rt::def(&SIG__the_thing_the_line_named, vec![], self::_the_thing_the_line_named));
    rt::gset(n::G_THING_NOT_WORTH_SAYING, rt::b(B::frozenset, &[rt::k(K + 43).clone()], &[])?);
    rt::gset(n::G_A_CONTAINER, rt::pattern(rt::k(K + 44), &V::Int(2))?);
    rt::gset(n::G__with_the_thing, rt::def(&SIG__with_the_thing, vec![], self::_with_the_thing));
    rt::gset(n::G__as_a_headline, rt::def(&SIG__as_a_headline, vec![], self::_as_a_headline));
    rt::gset(n::G__as_a_sentence, rt::def(&SIG__as_a_sentence, vec![], self::_as_a_sentence));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![], self::reply_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
