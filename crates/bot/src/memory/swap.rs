//! Generated from `bot/memory/swap.py` by tools/py2rs.py.
//!
//! A follow-up that only names a new thing: the same question, with that thing in it.
//!
//! "can you give me a dinner idea" ... "what about a dessert" is one question asked about two
//! things. The second line names no ask at all - just a thing and the words that say it is a
//! follow-up - so read on its own no entry fits it, and the bot shrugs ("I don't know enough to
//! answer that honestly") at a question it answers perfectly well when it is asked in full ("any
//! dessert ideas" gets a crumble). Said again as the earlier question with the earlier thing
//! swapped for the new one, it reaches the same entry.
//!
//! Which word is swapped is read off the conversation rather than guessed: the earlier question's
//! own content word that the answer just given took up is the thing being talked about ("dinner"
//! in "can you give me a dinner idea", taken up by "Ten-minute dinners: ..."), and that is the
//! word the new line replaces.
//!
//! Only a line that says nothing but "and X" / "what about X" is rewritten; a line with an ask of
//! its own, a pronoun ("what about it", "and that one") or a figure is left alone. The rewritten
//! line still has to reach an entry whose answer is about the new thing, which is the caller's
//! check: this module offers a reading, it does not answer.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 382;
const K: u32 = 63884;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 30406;
    pub const G_LEAD: u32 = 30407;
    pub const G_REPAIR: u32 = 30408;
    pub const G_TAKE_BACK: u32 = 30409;
    pub const G_A_COURTESY: u32 = 30410;
    pub const G_A_CLAUSE: u32 = 30411;
    pub const G__after_a_take_back: u32 = 30412;
    pub const G_THING: u32 = 30413;
    pub const G_ASKS_A_THING: u32 = 30414;
    pub const G_TAIL_OFF: u32 = 30415;
    pub const G_HEDGE_OFF: u32 = 30416;
    pub const G_DEICTIC: u32 = 30417;
    pub const G_STOP: u32 = 30418;
    pub const G_OPENERS: u32 = 30419;
    pub const G_ASK: u32 = 30420;
    pub const G__said: u32 = 30421;
    pub const G__stem: u32 = 30422;
    pub const G_thing: u32 = 30423;
    pub const G_PERSON_LEAD: u32 = 30424;
    pub const G_PERSON_FILLER: u32 = 30425;
    pub const G_someone: u32 = 30426;
    pub const G__earlier: u32 = 30427;
    pub const G_OWNER: u32 = 30428;
    pub const G__about: u32 = 30429;
    pub const G_OWNER_WORDS: u32 = 30430;
    pub const G__reads_as_a_question: u32 = 30431;
    pub const G__word: u32 = 30432;
    pub const G__replace: u32 = 30433;
    pub const G__spans: u32 = 30434;
    pub const G_is_repair: u32 = 30435;
    pub const G_candidates: u32 = 30436;
    pub const G_rewritten: u32 = 30437;
    pub const G__named_somebody: u32 = 30438;
    pub const G_rewritten_person: u32 = 30439;
    pub const G_names_person: u32 = 30440;
    pub const G_DETERMINER: u32 = 30441;
    pub const G_PREPOSITION: u32 = 30442;
    pub const G_PREPOSITION_TAIL: u32 = 30443;
    pub const G__the_preposition_of: u32 = 30444;
    pub const G__the_place_after_the_same_preposition: u32 = 30445;
    pub const G__a_second_place: u32 = 30446;
    pub const G_placed: u32 = 30447;
    pub const G__said_again: u32 = 30448;
    pub const G__brings_its_own_place: u32 = 30449;
    pub const G_names: u32 = 30450;
}


/// What a line says after its "no wait", or None when the line is not a take-back and a thing.
///
/// The rest has to be short and name no happening of its own, because the reading it is offered
/// is the last question with this thing swapped in: "no wait, a laptop" after "i need a new
/// phone" is that sentence about a laptop, while "no, the wifi is down" is news.
pub fn _after_a_take_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_lead = V::Undef;
    let mut v_rest = V::Undef;
    v_lead = rt::method(&rt::g(n::G_TAKE_BACK), "match", &[v_said.clone()], &[])?;
    if !rt::truthy(&v_lead) {
        return Ok(V::None);
    }
    v_rest = rt::method(&rt::method(&rt::g(n::G_TAIL_OFF), "sub", &[rt::k(K + 0 /*  */).clone(), rt::method(&rt::slice(&v_said, &rt::method(&v_lead, "end", &[], &[])?, &V::None, &V::None)?, "strip", &[rt::k(K + 1 /*  ?!., */).clone()], &[])?], &[])?, "strip", &[rt::k(K + 1 /*  ?!., */).clone()], &[])?;
    if (!rt::truthy(&v_rest) || rt::gt(&V::int(rt::len(&rt::split(&v_rest)?)?), &V::Int(3))? || rt::truthy(&rt::method(&rt::g(n::G_A_CLAUSE), "search", &[v_rest.clone()], &[])?)) {
        return Ok(V::None);
    }
    return Ok(v_rest.clone());
}
static SIG__after_a_take_back: rt::Sig = rt::Sig { name: "_after_a_take_back", params: &["said"], positional: 1, vararg: false, kwarg: false };

pub fn _said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?);
}
static SIG__said: rt::Sig = rt::Sig { name: "_said", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _stem(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_end = V::Undef;
    v_word = rt::method(&v_word, "strip", &[rt::k(K + 3 /* ?.!,;: */).clone()], &[])?;
    'l3: for x2 in rt::iter(rt::k(K + 4))? {
        v_end = x2;
        if (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(4))? && rt::truthy(&rt::method(&v_word, "endswith", &[v_end.clone()], &[])?)) {
            return Ok(rt::slice(&v_word, &V::None, &rt::neg(&V::int(rt::len(&v_end)?))?, &V::None)?);
        }
    }
    return Ok(v_word.clone());
}
static SIG__stem: rt::Sig = rt::Sig { name: "_stem", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The new thing a follow-up names, or None: "what about a dessert" -> "dessert".
pub fn thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_repaired = V::Undef;
    let mut v_rest = V::Undef;
    let mut v__ = V::Undef;
    let mut v_hedged = V::Undef;
    let mut v_found = V::Undef;
    let mut v_name = V::Undef;
    let mut v_words = V::Undef;
    v_said = rt::method(&self::_said(&[v_text.clone()])?, "strip", &[rt::k(K + 5 /*  ?!. */).clone()], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    v_lead = rt::method(&rt::g(n::G_LEAD), "match", &[v_said.clone()], &[])?;
    v_repaired = V::Bool(false);
    if rt::truthy(&v_lead) {
        v_rest = rt::slice(&v_said, &rt::method(&v_lead, "end", &[], &[])?, &V::None, &V::None)?;
    } else {
        v_lead = rt::method(&rt::g(n::G_REPAIR), "match", &[v_said.clone()], &[])?;
        if rt::truthy(&v_lead) {
            v_rest = rt::slice(&v_said, &rt::method(&v_lead, "end", &[], &[])?, &V::None, &V::None)?;
            v_repaired = V::Bool(true);
        } else {
            v_rest = self::_after_a_take_back(&[v_said.clone()])?;
            if rt::is_none(&v_rest) {
                return Ok(V::None);
            }
        }
    }
    if (rt::truthy(&v_repaired) && rt::truthy(&rt::method(&rt::g(n::G_A_CLAUSE), "search", &[v_rest.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_rest = rt::method(&rt::method(&rt::g(n::G_TAIL_OFF), "sub", &[rt::k(K + 0 /*  */).clone(), rt::method(&v_rest, "strip", &[rt::k(K + 1 /*  ?!., */).clone()], &[])?], &[])?, "strip", &[rt::k(K + 1 /*  ?!., */).clone()], &[])?;
    'l5: for x4 in rt::iter(&rt::b(B::range, &[V::Int(3)], &[])?)? {
        v__ = x4;
        v_hedged = rt::method(&rt::method(&rt::g(n::G_HEDGE_OFF), "sub", &[rt::k(K + 0 /*  */).clone(), v_rest.clone()], &[])?, "strip", &[rt::k(K + 1 /*  ?!., */).clone()], &[])?;
        if rt::eq(&v_hedged, &v_rest) {
            break 'l5;
        }
        v_rest = v_hedged.clone();
    }
    if (!rt::truthy(&v_rest) || rt::gt(&V::int(rt::len(&rt::split(&v_rest)?)?), &V::Int(4))?) {
        return Ok(V::None);
    }
    v_found = rt::method(&rt::g(n::G_THING), "match", &[v_rest.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    v_name = rt::strip(&rt::method(&v_found, "group", &[V::Int(1)], &[])?)?;
    v_words = V::list({ let mut l6: Vec<V> = Vec::new();
    for x7 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 6 /* [ '] */).clone(), v_name.clone()], &[])?)? {
    let v_word = x7;
    if !rt::truthy(&v_word) { continue; }
    l6.push(v_word.clone());
    }
l6 });
    if (rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? && rt::contains(&rt::g(n::G_OWNER_WORDS), &rt::index(&v_words, &V::Int(0))?)?) {
        v_words = rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?;
        v_name = rt::method(rt::k(K + 2 /*   */), "join", &[v_words.clone()], &[])?;
    }
    if (!rt::truthy(&v_words) || rt::gt(&V::int(rt::len(&v_words)?), &V::Int(3))?) {
        return Ok(V::None);
    }
    if (rt::contains(&rt::g(n::G_DEICTIC), &v_name)? || rt::contains(&rt::g(n::G_DEICTIC), &rt::method(rt::k(K + 2 /*   */), "join", &[v_words.clone()], &[])?)?) {
        return Ok(V::None);
    }
    if { let mut r8 = false;
    'g8: for x9 in rt::iter(&v_words)? {
    let v_word = x9;
    if rt::contains(&rt::g(n::G_DEICTIC), &v_word)? { r8 = true; break 'g8; }
    }
r8 } {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ASKS_A_THING), "search", &[v_name.clone()], &[])?) {
        return Ok(V::None);
    }
    if { let mut r10 = true;
    'g10: for x11 in rt::iter(&v_words)? {
    let v_word = x11;
    if !rt::contains(&rt::g(n::G_STOP), &v_word)? { r10 = false; break 'g10; }
    }
r10 } {
        return Ok(V::None);
    }
    if { let mut r12 = true;
    'g12: for x13 in rt::iter(&v_words)? {
    let v_word = x13;
    if !(rt::contains(&rt::g(n::G_A_COURTESY), &v_word)? || rt::contains(&rt::g(n::G_STOP), &v_word)?) { r12 = false; break 'g12; }
    }
r12 } {
        return Ok(V::None);
    }
    return Ok(v_name.clone());
}
static SIG_thing: rt::Sig = rt::Sig { name: "thing", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The person a follow-up only names, or None: "what about my dad" -> "dad".
///
/// "and something for my brother", "what about my mum then" and "no i mean my sister" are the same
/// reading. A line that says anything else about them ("what about my dad's birthday", "how old
/// is my dad") is not this: it asks its own thing, and reading it as the earlier question would
/// throw that away.
pub fn someone(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_who = V::Undef;
    let mut v_left = V::Undef;
    let mut v_spare = V::Undef;
    let _ = rt::import_from(crate::memory::topics::ID, "person")?;
    v_said = rt::method(&self::_said(&[v_text.clone()])?, "strip", &[rt::k(K + 5 /*  ?!. */).clone()], &[])?;
    if (!rt::truthy(&v_said) || rt::gt(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(6))?) {
        return Ok(V::None);
    }
    v_lead = { let o14 = rt::method(&rt::g(n::G_PERSON_LEAD), "match", &[v_said.clone()], &[])?; if rt::truthy(&o14) { o14 } else { rt::method(&rt::g(n::G_REPAIR), "match", &[v_said.clone()], &[])? } };
    if !rt::truthy(&v_lead) {
        return Ok(V::None);
    }
    v_rest = rt::method(&rt::slice(&v_said, &rt::method(&v_lead, "end", &[], &[])?, &V::None, &V::None)?, "strip", &[rt::k(K + 1 /*  ?!., */).clone()], &[])?;
    v_who = crate::memory::topics::person(&[v_rest.clone()])?;
    if !rt::truthy(&v_who) {
        return Ok(V::None);
    }
    v_left = rt::b(B::re_sub, &[rt::k(K + 7 /* 's\\b */).clone(), rt::k(K + 0 /*  */).clone(), rt::b(B::re_sub, &[rt::add(&rt::add(rt::k(K + 8 /* \\b(?:my|our)\\s+ */), &rt::b(B::re_escape, &[v_who.clone()], &[])?)?, rt::k(K + 9 /* \\b */))?, rt::k(K + 2 /*   */).clone(), v_rest.clone()], &[])?], &[])?;
    v_spare = V::list({ let mut l15: Vec<V> = Vec::new();
    for x16 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 6 /* [ '] */).clone(), v_left.clone()], &[])?)? {
    let v_word = x16;
    if !(rt::truthy(&v_word) && !rt::contains(&rt::g(n::G_PERSON_FILLER), &v_word)? && !rt::contains(&rt::g(n::G_STOP), &v_word)?) { continue; }
    l15.push(v_word.clone());
    }
l15 });
    if rt::truthy(&v_spare) {
        return Ok(V::None);
    }
    return Ok(v_who.clone());
}
static SIG_someone: rt::Sig = rt::Sig { name: "someone", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The person's own questions before this line, newest first, with the answer each got.
///
/// *wide* takes statements as well as questions. A repair is the person saying the earlier line
/// got its subject wrong, so it can take back a statement too: "my tomato plants have yellow
/// leaves" ... "i meant my pepper plants". Nothing else asks for that, because a "what about X"
/// hanging off a statement is not a rewrite of it.
pub fn _earlier(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_n = a[2].clone();
    let mut v_wide = a[3].clone();
    let mut v_here = V::Undef;
    let mut v_found = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_question = V::Undef;
    let mut v_answer = V::Undef;
    let mut v_first = V::Undef;
    let _ = rt::import_from(crate::memory::ID, "recent")?;
    v_here = self::_said(&[v_text.clone()])?;
    v_found = V::list(vec![]);
    'l20: for x17 in rt::iter(&rt::b(B::reversed, &[V::list({ let mut l18: Vec<V> = Vec::new();
    for x19 in rt::iter(&crate::memory::recent(&[v_memory.clone(), rt::add(&v_n, &V::Int(2))?])?)? {
    let v_t = x19;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l18.push(v_t.clone());
    }
l18 })], &[])?)? {
        v_turn = x17;
        v_question = self::_said(&[rt::get(&v_turn, rt::k(K + 10 /* user */))?])?;
        if (rt::truthy(&v_question) && (rt::eq(&v_question, &v_here) || rt::eq(&v_question, &rt::method(&v_here, "rstrip", &[rt::k(K + 5 /*  ?!. */).clone()], &[])?))) {
            continue 'l20;
        }
        v_answer = self::_said(&[rt::get(&v_turn, rt::k(K + 11 /* bot */))?])?;
        if rt::lt(&V::int(rt::len(&rt::split(&v_question)?)?), &V::Int(3))? {
            continue 'l20;
        }
        v_first = rt::method(&rt::index(&rt::split(&v_question)?, &V::Int(0))?, "strip", &[rt::k(K + 12 /* ?,! */).clone()], &[])?;
        if (!rt::truthy(&v_wide) && !rt::contains(&v_question, rt::k(K + 13 /* ? */))? && !rt::contains(&rt::g(n::G_OPENERS), &v_first)? && !rt::contains(&rt::g(n::G_ASK), &v_first)?) {
            continue 'l20;
        }
        let _ = rt::method(&v_found, "append", &[V::tuple(vec![v_question.clone(), v_answer.clone()])], &[])?;
        if rt::ge(&V::int(rt::len(&v_found)?), &v_n)? {
            break 'l20;
        }
    }
    return Ok(v_found.clone());
}
static SIG__earlier: rt::Sig = rt::Sig { name: "_earlier", params: &["memory", "text", "n", "wide"], positional: 4, vararg: false, kwarg: false };

/// The thing an earlier line is asked about, or None: the chicken in "how long does a
/// chicken take to roast".
///
/// Read off the understanding of the earlier line rather than guessed from its words, because
/// the word an answer takes up is often the verb ("about 20 minutes per 500g" takes up "take"
/// and never says chicken), and a correction puts the new thing in place of the thing asked
/// about, not in place of the asking. A line with no subject of its own ("how do i get rid of
/// ants") has nothing to offer.
pub fn _about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_question = a[0].clone();
    let mut v_read = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_words = V::Undef;
    let _ = rt::import_from(crate::understanding::ID, "understand")?;
    let r21: Result<(), rt::Exc> = 't21: {
        v_read = rt::tr!('t21, crate::understanding::understand(&[v_question.clone(), V::dict(rt::Dict::default())]));
        Ok(())
    };
    if let Err(e21) = r21 {
        {
            return Ok(V::None);
        }
    }
    v_subject = self::_said(&[if rt::isa(&v_read, &[B::dict]) { rt::get(&{ let o24 = v_read.clone(); if rt::truthy(&o24) { o24 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 14 /* subject */))? } else { rt::k(K + 0 /*  */).clone() }])?;
    v_subject = rt::method(&v_subject, "strip", &[rt::k(K + 1 /*  ?!., */).clone()], &[])?;
    if (!rt::truthy(&v_subject) || rt::gt(&V::int(rt::len(&rt::split(&v_subject)?)?), &V::Int(3))?) {
        return Ok(V::None);
    }
    v_words = rt::split(&v_subject)?;
    'l25: loop {
        if !(rt::truthy(&v_words) && rt::contains(&rt::g(n::G_OWNER), &rt::index(&v_words, &V::Int(0))?)?) { break 'l25; }
        v_words = rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?;
    }
    if (!rt::truthy(&v_words) || { let mut r26 = true;
    'g26: for x27 in rt::iter(&v_words)? {
    let v_word = x27;
    if !rt::contains(&rt::g(n::G_STOP), &v_word)? { r26 = false; break 'g26; }
    }
r26 }) {
        return Ok(V::None);
    }
    return Ok(rt::method(rt::k(K + 2 /*   */), "join", &[v_words.clone()], &[])?);
}
static SIG__about: rt::Sig = rt::Sig { name: "_about", params: &["question"], positional: 1, vararg: false, kwarg: false };

/// True when the earlier line asks something of its own.
///
/// A line with a question mark, or one that opens with a question word ("whats the capital of
/// australia" has no question mark and is still a question), is a question. Anything else is a
/// statement, and a statement is read differently: see `rewritten`.
pub fn _reads_as_a_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_first = V::Undef;
    v_words = rt::split(&v_line)?;
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(false));
    }
    if rt::contains(&v_line, rt::k(K + 13 /* ? */))? {
        return Ok(V::Bool(true));
    }
    v_first = rt::method(&rt::index(&v_words, &V::Int(0))?, "strip", &[rt::k(K + 12 /* ?,! */).clone()], &[])?;
    return Ok(V::Bool((rt::contains(&rt::g(n::G_OPENERS), &v_first)? || rt::contains(&rt::g(n::G_ASK), &v_first)?)));
}
static SIG__reads_as_a_question: rt::Sig = rt::Sig { name: "_reads_as_a_question", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The earlier question's content word to swap: the one the answer took up (or, on the
/// second pass, its last content word), or None.
pub fn _word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_question = a[0].clone();
    let mut v_answer = a[1].clone();
    let mut v_new_words = a[2].clone();
    let mut v_taken_up = a[3].clone();
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    v_words = V::list({ let mut l28: Vec<V> = Vec::new();
    for x29 in rt::iter(&rt::split(&v_question)?)? {
    let v_w = x29;
    l28.push(rt::method(&v_w, "strip", &[rt::k(K + 3 /* ?.!,;: */).clone()], &[])?);
    }
l28 });
    'l31: for x30 in rt::iter(&rt::b(B::reversed, &[v_words.clone()], &[])?)? {
        v_word = x30;
        if (rt::contains(&rt::g(n::G_STOP), &v_word)? || rt::lt(&V::int(rt::len(&v_word)?), &V::Int(3))? || !rt::truthy(&rt::method(&v_word, "isalpha", &[], &[])?)) {
            continue 'l31;
        }
        if (rt::contains(&v_new_words, &v_word)? || rt::contains(&rt::g(n::G_DEICTIC), &v_word)? || rt::contains(&rt::g(n::G_ASK), &v_word)?) {
            continue 'l31;
        }
        if (rt::truthy(&v_taken_up) && !(rt::truthy(&self::_stem(&[v_word.clone()])?) && rt::contains(&v_answer, &self::_stem(&[v_word.clone()])?)?)) {
            continue 'l31;
        }
        return Ok(v_word.clone());
    }
    return Ok(V::None);
}
static SIG__word: rt::Sig = rt::Sig { name: "_word", params: &["question", "answer", "new_words", "taken_up"], positional: 4, vararg: false, kwarg: false };

/// The earlier question with *word* taken out and the new thing in its place.
pub fn _replace(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_question = a[0].clone();
    let mut v_word = a[1].clone();
    let mut v_new = a[2].clone();
    let mut v_found = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_rewritten = V::Undef;
    let mut v_head = V::Undef;
    v_found = rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 15 /* \\b(?:(a|an)\\s+)? */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 9 /* \\b */))?, v_question.clone(), V::Int(2)], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&v_found, "group", &[V::Int(1)], &[])?) {
        v_lead = if rt::contains(rt::k(K + 16 /* aeiou */), &rt::slice(&v_new, &V::None, &V::Int(1), &V::None)?)? { rt::k(K + 17 /* an  */).clone() } else { rt::k(K + 18 /* a  */).clone() };
    } else {
        v_lead = rt::k(K + 0 /*  */).clone();
    }
    v_rewritten = rt::add(&rt::add(&rt::add(&rt::slice(&v_question, &V::None, &rt::method(&v_found, "start", &[], &[])?, &V::None)?, &v_lead)?, &v_new)?, &rt::slice(&v_question, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?)?;
    v_rewritten = rt::b(B::re_sub, &[rt::k(K + 19 /* \\b(\\w+)\\s+\\1\\b */).clone(), rt::k(K + 20 /* \\1 */).clone(), v_rewritten.clone()], &[])?;
    if rt::eq(&v_rewritten, &v_question) {
        return Ok(V::None);
    }
    v_head = rt::lower(&rt::index(&rt::split(&v_new)?, &V::Int(-1))?)?;
    if (rt::gt(&V::int(rt::len(&rt::split(&v_new)?)?), &V::Int(1))? && rt::gt(&rt::method(&rt::lower(&v_rewritten)?, "count", &[v_head.clone()], &[])?, &V::Int(1))?) {
        return Ok(V::None);
    }
    return Ok(v_rewritten.clone());
}
static SIG__replace: rt::Sig = rt::Sig { name: "_replace", params: &["question", "word", "new"], positional: 3, vararg: false, kwarg: false };

/// The stretches of the earlier question a new thing could take the place of.
///
/// The thing asked about is often more than its head word: "how do i clean a stainless steel
/// pan" asked about cast iron is that question with "stainless steel" put right, and "how
/// much does a boiler service cost" asked about a gas safety check is "how much does a gas
/// safety check cost", with the "service" gone. So the words around the subject are offered
/// too, longest first, because a longer stretch leaves less of the old thing behind.
pub fn _spans(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_question = a[0].clone();
    let mut v_subject = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_at = V::Undef;
    let mut v_may_be_it = V::Undef;
    let mut v_spans = V::Undef;
    let mut v_back = V::Undef;
    let mut v_found = V::Undef;
    let mut v_out = V::Undef;
    let mut v_span = V::Undef;
    v_words = V::list({ let mut l32: Vec<V> = Vec::new();
    for x33 in rt::iter(&rt::split(&v_question)?)? {
    let v_w = x33;
    l32.push(rt::method(&v_w, "strip", &[rt::k(K + 3 /* ?.!,;: */).clone()], &[])?);
    }
l32 });
    if (rt::contains(&v_subject, rt::k(K + 2 /*   */))? || !rt::contains(&v_words, &v_subject)?) {
        return Ok(V::list(vec![v_subject.clone()]));
    }
    v_at = rt::method(&v_words, "index", &[v_subject.clone()], &[])?;
    v_may_be_it = { static SIG: rt::Sig = rt::Sig { name: "may_be_it", params: &["word"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    return Ok({ let o37 = V::Bool(rt::truthy(&v_word)); if !rt::truthy(&o37) { o37 } else { { let o36 = rt::method(&v_word, "isalpha", &[], &[])?; if !rt::truthy(&o36) { o36 } else { { let o35 = V::Bool(!rt::contains(&rt::g(n::G_STOP), &v_word)?); if !rt::truthy(&o35) { o35 } else { { let o34 = V::Bool(!rt::contains(&rt::g(n::G_DEICTIC), &v_word)?); if !rt::truthy(&o34) { o34 } else { V::Bool(!rt::contains(&rt::g(n::G_ASK), &v_word)?) } } } } } } } });
}) };
    v_spans = V::list(vec![]);
    'l39: for x38 in rt::iter(rt::k(K + 21))? {
        v_back = x38;
        if (rt::ge(&rt::sub(&v_at, &v_back)?, &V::Int(0))? && { let mut r40 = true;
        'g40: for x41 in rt::iter(&rt::slice(&v_words, &rt::sub(&v_at, &v_back)?, &v_at, &V::None)?)? {
        let v_w = x41;
        if !rt::truthy(&rt::call(&v_may_be_it.clone(), &[v_w.clone()], &[])?) { r40 = false; break 'g40; }
        }
r40 }) {
            let _ = rt::method(&v_spans, "append", &[rt::method(rt::k(K + 2 /*   */), "join", &[rt::slice(&v_words, &rt::sub(&v_at, &v_back)?, &rt::add(&v_at, &V::Int(1))?, &V::None)?], &[])?], &[])?;
        }
    }
    if (rt::lt(&rt::add(&v_at, &V::Int(1))?, &V::int(rt::len(&v_words)?))? && rt::truthy(&rt::call(&v_may_be_it.clone(), &[rt::index(&v_words, &rt::add(&v_at, &V::Int(1))?)?], &[])?)) {
        let _ = rt::method(&v_spans, "append", &[rt::method(rt::k(K + 2 /*   */), "join", &[rt::slice(&v_words, &v_at, &rt::add(&v_at, &V::Int(2))?, &V::None)?], &[])?], &[])?;
    }
    let _ = rt::method(&v_spans, "append", &[v_subject.clone()], &[])?;
    'l43: for x42 in rt::iter(rt::k(K + 21))? {
        v_back = x42;
        if (rt::ge(&rt::sub(&v_at, &v_back)?, &V::Int(0))? && { let mut r44 = true;
        'g44: for x45 in rt::iter(&rt::slice(&v_words, &rt::sub(&v_at, &v_back)?, &v_at, &V::None)?)? {
        let v_w = x45;
        if !rt::truthy(&rt::call(&v_may_be_it.clone(), &[v_w.clone()], &[])?) { r44 = false; break 'g44; }
        }
r44 }) {
            let _ = rt::method(&v_spans, "append", &[rt::method(rt::k(K + 2 /*   */), "join", &[rt::slice(&v_words, &rt::sub(&v_at, &v_back)?, &v_at, &V::None)?], &[])?], &[])?;
        }
    }
    let p46_0 = rt::b(B::set, &[], &[])?;
    let p46_1 = V::list(vec![]);
    v_found = p46_0;
    v_out = p46_1;
    'l48: for x47 in rt::iter(&v_spans)? {
        v_span = x47;
        if (rt::truthy(&v_span) && !rt::contains(&v_found, &v_span)?) {
            let _ = rt::method(&v_found, "add", &[v_span.clone()], &[])?;
            let _ = rt::method(&v_out, "append", &[v_span.clone()], &[])?;
        }
    }
    return Ok(v_out.clone());
}
static SIG__spans: rt::Sig = rt::Sig { name: "_spans", params: &["question", "subject"], positional: 2, vararg: false, kwarg: false };

/// True when the line takes back the thing it named: "i meant a turkey", "no wait, duck".
pub fn is_repair(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(&self::_said(&[v_text.clone()])?, "strip", &[rt::k(K + 5 /*  ?!. */).clone()], &[])?;
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_REPAIR), "match", &[v_said.clone()], &[])?) || !rt::is_none(&self::_after_a_take_back(&[v_said.clone()])?))));
}
static SIG_is_repair: rt::Sig = rt::Sig { name: "is_repair", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The lines this one could be read as, best first, each with the word it replaced.
///
/// A follow-up that only names a new thing is the earlier question with that thing in it, and
/// the earlier question is not always about the word its answer took up: "how long does a
/// chicken take to roast" is answered with "20 minutes per 500g plus 20", which takes up
/// "take" and never says chicken, so "i meant a turkey" was swapped into "how long does a
/// chicken turkey to roast" and reached nothing. The thing the earlier line is asked about is
/// tried first, then the word the older reading picked, then its last content word - and the
/// caller holds every reading to an entry whose answer is about the new thing, so a swap the
/// conversation does not support costs a shrug, not a wrong answer.
pub fn candidates(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_most = a[2].clone();
    let mut v_new = V::Undef;
    let mut v_repaired = V::Undef;
    let mut v_new_words = V::Undef;
    let mut v_place = V::Undef;
    let mut v_found = V::Undef;
    let mut v_question = V::Undef;
    let mut v_answer = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_words = V::Undef;
    let mut v_had = V::Undef;
    let mut v_word = V::Undef;
    let mut v_line = V::Undef;
    v_new = self::thing(&[v_text.clone()])?;
    if !rt::truthy(&v_new) {
        return Ok(V::list(vec![]));
    }
    v_repaired = self::is_repair(&[v_text.clone()])?;
    v_new_words = rt::b(B::set, &[rt::b(B::re_split, &[rt::k(K + 6 /* [ '] */).clone(), v_new.clone()], &[])?], &[])?;
    v_place = V::Bool(rt::truthy(&self::_the_preposition_of(&[v_new.clone()])?));
    v_found = V::list(vec![]);
    'l50: for x49 in rt::iter(&self::_earlier(&[v_memory.clone(), v_text.clone(), V::Int(4), v_repaired.clone()])?)? {
        let w51 = x49;
        let u51 = rt::unpack(&w51, 2)?;
        v_question = u51[0].clone();
        v_answer = u51[1].clone();
        v_subject = self::_about(&[v_question.clone()])?;
        v_words = V::list(vec![]);
        if rt::truthy(&v_place) {
            v_had = self::_the_place_after_the_same_preposition(&[v_question.clone(), v_new.clone()])?;
            if rt::truthy(&v_had) {
                let _ = rt::method(&v_words, "append", &[v_had.clone()], &[])?;
            }
        }
        let z52 = if rt::truthy(&v_subject) { self::_spans(&[v_question.clone(), v_subject.clone()])? } else { V::list(vec![]) };
        rt::iadd(&mut v_words, &z52)?;
        let z53 = V::list(vec![self::_word(&[v_question.clone(), v_answer.clone(), v_new_words.clone(), V::Bool(true)])?, self::_word(&[v_question.clone(), v_answer.clone(), v_new_words.clone(), V::Bool(false)])?]);
        rt::iadd(&mut v_words, &z53)?;
        'l55: for x54 in rt::iter(&v_words)? {
            v_word = x54;
            if !rt::truthy(&v_word) {
                continue 'l55;
            }
            v_line = if rt::truthy(&v_place) { self::placed(&[v_question.clone(), v_word.clone(), v_new.clone()])? } else { self::_replace(&[v_question.clone(), v_word.clone(), v_new.clone()])? };
            if (!rt::truthy(&v_line) || rt::truthy(&self::_a_second_place(&[v_question.clone(), v_line.clone(), v_new.clone()])?)) {
                continue 'l55;
            }
            if { let mut r56 = false;
            'g56: for x57 in rt::iter(&v_found)? {
            let u58 = rt::unpack(&x57, 2)?;
            let v_had = u58[0].clone();
            let v__old = u58[1].clone();
            if rt::eq(&v_line, &v_had) { r56 = true; break 'g56; }
            }
r56 } {
                continue 'l55;
            }
            let _ = rt::method(&v_found, "append", &[V::tuple(vec![v_line.clone(), v_word.clone()])], &[])?;
            if rt::ge(&V::int(rt::len(&v_found)?), &v_most)? {
                return Ok(v_found.clone());
            }
        }
    }
    return Ok(v_found.clone());
}
static SIG_candidates: rt::Sig = rt::Sig { name: "candidates", params: &["text", "memory", "most"], positional: 3, vararg: false, kwarg: false };

/// The line read as the earlier question with the earlier thing swapped, or None.
///
/// Returns the rewritten question and the word it replaced: the caller needs the replaced word
/// to tell an answer about the new thing from the old answer said again.
pub fn rewritten(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_new = V::Undef;
    let mut v_new_words = V::Undef;
    let mut v_earlier = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_told = V::Undef;
    let mut v_taken_up = V::Undef;
    let mut v_question = V::Undef;
    let mut v_answer = V::Undef;
    let mut v_swap = V::Undef;
    let mut v_candidate = V::Undef;
    let mut v_in_between = V::Undef;
    let mut v_head = V::Undef;
    let mut v_subject = V::Undef;
    v_new = self::thing(&[v_text.clone()])?;
    if !rt::truthy(&v_new) {
        return Ok(V::None);
    }
    v_new_words = rt::b(B::set, &[rt::b(B::re_split, &[rt::k(K + 6 /* [ '] */).clone(), v_new.clone()], &[])?], &[])?;
    v_earlier = self::_earlier(&[v_memory.clone(), v_text.clone(), V::Int(4), V::Bool(true)])?;
    v_asked = V::list({ let mut l59: Vec<V> = Vec::new();
    for x60 in rt::iter(&v_earlier)? {
    let u61 = rt::unpack(&x60, 2)?;
    let v_line = u61[0].clone();
    let v_answer = u61[1].clone();
    if !rt::truthy(&self::_reads_as_a_question(&[v_line.clone()])?) { continue; }
    l59.push(V::tuple(vec![v_line.clone(), v_answer.clone()]));
    }
l59 });
    v_told = V::list({ let mut l62: Vec<V> = Vec::new();
    for x63 in rt::iter(&v_earlier)? {
    let u64 = rt::unpack(&x63, 2)?;
    let v_line = u64[0].clone();
    let v_answer = u64[1].clone();
    if !!rt::truthy(&self::_reads_as_a_question(&[v_line.clone()])?) { continue; }
    l62.push(V::tuple(vec![v_line.clone(), v_answer.clone()]));
    }
l62 });
    'l66: for x65 in rt::iter(rt::k(K + 22))? {
        v_taken_up = x65;
        'l68: for x67 in rt::iter(&v_asked)? {
            let w69 = x67;
            let u69 = rt::unpack(&w69, 2)?;
            v_question = u69[0].clone();
            v_answer = u69[1].clone();
            if !rt::truthy(&v_answer) {
                continue 'l68;
            }
            v_swap = self::_word(&[v_question.clone(), v_answer.clone(), v_new_words.clone(), v_taken_up.clone()])?;
            if !rt::truthy(&v_swap) {
                continue 'l68;
            }
            v_candidate = self::placed(&[v_question.clone(), v_swap.clone(), v_new.clone()])?;
            if (rt::truthy(&v_candidate) && !rt::eq(&v_candidate, &v_question)) {
                return Ok(V::tuple(vec![v_candidate.clone(), v_swap.clone()]));
            }
        }
    }
    v_in_between = if rt::truthy(&v_earlier) { self::thing(&[rt::index(&rt::index(&v_earlier, &V::Int(0))?, &V::Int(0))?])? } else { V::None };
    v_head = if rt::gt(&V::int(rt::len(&rt::split(&v_new)?)?), &V::Int(1))? { rt::lower(&rt::method(&rt::index(&rt::split(&v_new)?, &V::Int(-1))?, "strip", &[rt::k(K + 3 /* ?.!,;: */).clone()], &[])?)? } else { rt::k(K + 0 /*  */).clone() };
    if (rt::truthy(&v_in_between) && !rt::contains(&rt::split(&v_in_between)?, &v_head)?) {
        return Ok(V::None);
    }
    'l71: for x70 in rt::iter(&v_told)? {
        let w72 = x70;
        let u72 = rt::unpack(&w72, 2)?;
        v_question = u72[0].clone();
        v_answer = u72[1].clone();
        if !rt::truthy(&v_answer) {
            continue 'l71;
        }
        v_subject = self::_about(&[v_question.clone()])?;
        'l74: for x73 in rt::iter(&if rt::truthy(&v_subject) { self::_spans(&[v_question.clone(), v_subject.clone()])? } else { V::list(vec![]) })? {
            v_swap = x73;
            v_candidate = self::placed(&[v_question.clone(), v_swap.clone(), v_new.clone()])?;
            if (rt::truthy(&v_candidate) && !rt::eq(&v_candidate, &v_question)) {
                return Ok(V::tuple(vec![v_candidate.clone(), v_swap.clone()]));
            }
        }
    }
    return Ok(V::None);
}
static SIG_rewritten: rt::Sig = rt::Sig { name: "rewritten", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The person's own lines before this one that name somebody, newest first, with the answer.
///
/// A statement counts here where the thing swap asks for a question: "I'm buying a gift for my
/// sister" ... "what about my brother" is one question about two people even though the first
/// line was not phrased as one. Nothing is guessed from it - the rewritten line still has to
/// reach an entry, and the answer still has to be about the new person.
pub fn _named_somebody(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_n = a[2].clone();
    let mut v_here = V::Undef;
    let mut v_found = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    let _ = rt::import_from(crate::memory::ID, "recent")?;
    v_here = self::_said(&[v_text.clone()])?;
    v_found = V::list(vec![]);
    'l78: for x75 in rt::iter(&rt::b(B::reversed, &[V::list({ let mut l76: Vec<V> = Vec::new();
    for x77 in rt::iter(&crate::memory::recent(&[v_memory.clone(), rt::add(&v_n, &V::Int(2))?])?)? {
    let v_t = x77;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l76.push(v_t.clone());
    }
l76 })], &[])?)? {
        v_turn = x75;
        v_line = self::_said(&[rt::get(&v_turn, rt::k(K + 10 /* user */))?])?;
        if (!rt::truthy(&v_line) || rt::eq(&v_line, &v_here) || rt::eq(&v_line, &rt::method(&v_here, "rstrip", &[rt::k(K + 5 /*  ?!. */).clone()], &[])?)) {
            continue 'l78;
        }
        if rt::lt(&V::int(rt::len(&rt::split(&v_line)?)?), &V::Int(3))? {
            continue 'l78;
        }
        let _ = rt::method(&v_found, "append", &[V::tuple(vec![v_line.clone(), self::_said(&[rt::get(&v_turn, rt::k(K + 11 /* bot */))?])?])], &[])?;
        if rt::ge(&V::int(rt::len(&v_found)?), &v_n)? {
            break 'l78;
        }
    }
    return Ok(v_found.clone());
}
static SIG__named_somebody: rt::Sig = rt::Sig { name: "_named_somebody", params: &["memory", "text", "n"], positional: 3, vararg: false, kwarg: false };

/// The line read as the earlier question with the earlier person swapped, or None.
///
/// "What should I get my mum for her birthday" ... "what about my dad" is that question about
/// the dad, and asked in full it reaches the entry that answers it. The earlier question has to
/// name somebody of its own: with no person in it ("how do i stop my cat scratching the sofa")
/// there is nothing to put the new one in place of, and the line keeps whatever reading it has.
///
/// Returns the rewritten question and the person it replaced.
pub fn rewritten_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_who = V::Undef;
    let mut v_question = V::Undef;
    let mut v__answer = V::Undef;
    let mut v_old = V::Undef;
    let mut v_named = V::Undef;
    let mut v_found = V::Undef;
    let mut v_candidate = V::Undef;
    let _ = rt::import_from(crate::memory::topics::ID, "person")?;
    v_who = self::someone(&[v_text.clone()])?;
    if !rt::truthy(&v_who) {
        return Ok(V::None);
    }
    'l80: for x79 in rt::iter(&self::_named_somebody(&[v_memory.clone(), v_text.clone(), V::Int(4)])?)? {
        let w81 = x79;
        let u81 = rt::unpack(&w81, 2)?;
        v_question = u81[0].clone();
        v__answer = u81[1].clone();
        v_old = crate::memory::topics::person(&[v_question.clone()])?;
        if (!rt::truthy(&v_old) || rt::eq(&v_old, &v_who)) {
            continue 'l80;
        }
        v_named = rt::b(B::re_compile, &[rt::add(&rt::add(rt::k(K + 23 /* \\b(my|our)\\s+ */), &rt::b(B::re_escape, &[v_old.clone()], &[])?)?, rt::k(K + 9 /* \\b */))?, V::Int(2)], &[])?;
        v_found = rt::method(&v_named, "search", &[v_question.clone()], &[])?;
        if !rt::truthy(&v_found) {
            continue 'l80;
        }
        v_candidate = rt::method(&v_named, "sub", &[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["m"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_who = v_who.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v_m = a[0].clone();
        Ok(rt::add(&rt::add(&rt::method(&v_m, "group", &[V::Int(1)], &[])?, rt::k(K + 2 /*   */))?, &v_who)?)
}) }, v_question.clone()], &[("count", V::Int(1))])?;
        if !rt::eq(&v_candidate, &v_question) {
            return Ok(V::tuple(vec![v_candidate.clone(), v_old.clone()]));
        }
    }
    return Ok(V::None);
}
static SIG_rewritten_person: rt::Sig = rt::Sig { name: "rewritten_person", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when an answer to the rewritten question is about the new person, not the old one.
///
/// A gift answer names neither "mum" nor "dad" ("Go consumable and a notch better than he'd
/// buy himself"), so there is no word to look for. What can be said is what must not happen: the
/// old person's name in the new answer, or the answer just given handed over again as if it were
/// about somebody else.
pub fn names_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_old = a[0].clone();
    let mut v_answer = a[1].clone();
    let mut v_text = a[2].clone();
    let mut v_last = a[3].clone();
    let mut v_who = V::Undef;
    let mut v_said = V::Undef;
    v_who = self::someone(&[v_text.clone()])?;
    v_said = self::_said(&[v_answer.clone()])?;
    if (!rt::truthy(&v_who) || !rt::truthy(&v_said)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&v_old) && rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 9 /* \\b */), &rt::b(B::re_escape, &[v_old.clone()], &[])?)?, rt::k(K + 9 /* \\b */))?, v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((!rt::truthy(&v_last) || !rt::eq(&v_said, &self::_said(&[v_last.clone()])?))));
}
static SIG_names_person: rt::Sig = rt::Sig { name: "names_person", params: &["old", "answer", "text", "last"], positional: 4, vararg: false, kwarg: false };

/// The preposition a new thing arrives with ("from birmingham" -> "from"), or "".
pub fn _the_preposition_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_new = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_head = V::Undef;
    v_words = rt::split(&rt::str(&{ let o82 = v_new.clone(); if rt::truthy(&o82) { o82 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if !rt::truthy(&v_words) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_head = rt::lower(&rt::method(&rt::index(&v_words, &V::Int(0))?, "strip", &[rt::k(K + 3 /* ?.!,;: */).clone()], &[])?)?;
    return Ok(if rt::contains(&rt::g(n::G_PREPOSITION), &v_head)? { v_head.clone() } else { rt::k(K + 0 /*  */).clone() });
}
static SIG__the_preposition_of: rt::Sig = rt::Sig { name: "_the_preposition_of", params: &["new"], positional: 1, vararg: false, kwarg: false };

/// The earlier question's place, said with the preposition the new thing brings, or None.
///
/// "whats a good day trip from manchester" corrected to "sorry, i meant from birmingham" is the
/// same question about the other place, so the word to swap is Manchester and the preposition
/// goes with it. Only the phrase right after that same preposition is offered: the place is what
/// the new one takes the place of, and a question with no such phrase has nothing to put it in.
pub fn _the_place_after_the_same_preposition(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_question = a[0].clone();
    let mut v_new = a[1].clone();
    let mut v_head = V::Undef;
    let mut v_said = V::Undef;
    let mut v_at = V::Undef;
    let mut v_word = V::Undef;
    let mut v_after = V::Undef;
    let mut v_span = V::Undef;
    let mut v_follow = V::Undef;
    let mut v_bare = V::Undef;
    v_head = self::_the_preposition_of(&[v_new.clone()])?;
    if !rt::truthy(&v_head) {
        return Ok(V::None);
    }
    v_said = rt::split(&v_question)?;
    'l84: for x83 in rt::iter(&rt::b(B::enumerate, &[v_said.clone()], &[])?)? {
        let w85 = x83;
        let u85 = rt::unpack(&w85, 2)?;
        v_at = u85[0].clone();
        v_word = u85[1].clone();
        if !rt::eq(&rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 3 /* ?.!,;: */).clone()], &[])?)?, &v_head) {
            continue 'l84;
        }
        v_after = rt::add(&v_at, &V::Int(1))?;
        'l86: loop {
            if !(rt::lt(&v_after, &V::int(rt::len(&v_said)?))? && rt::contains(&rt::g(n::G_DETERMINER), &rt::lower(&rt::method(&rt::index(&v_said, &v_after)?, "strip", &[rt::k(K + 3 /* ?.!,;: */).clone()], &[])?)?)?) { break 'l86; }
            let z87 = V::Int(1);
            rt::iadd(&mut v_after, &z87)?;
        }
        v_span = V::list(vec![]);
        'l89: for x88 in rt::iter(&rt::slice(&v_said, &v_after, &V::None, &V::None)?)? {
            v_follow = x88;
            v_bare = rt::method(&v_follow, "strip", &[rt::k(K + 3 /* ?.!,;: */).clone()], &[])?;
            if (!rt::truthy(&rt::method(&v_bare, "isalpha", &[], &[])?) || rt::contains(&rt::g(n::G_STOP), &rt::lower(&v_bare)?)? || rt::contains(&rt::g(n::G_PREPOSITION), &rt::lower(&v_bare)?)?) {
                break 'l89;
            }
            let _ = rt::method(&v_span, "append", &[v_bare.clone()], &[])?;
            if rt::eq(&V::int(rt::len(&v_span)?), &V::Int(2)) {
                break 'l89;
            }
        }
        if rt::truthy(&v_span) {
            return Ok(rt::method(rt::k(K + 2 /*   */), "join", &[v_span.clone()], &[])?);
        }
    }
    return Ok(V::None);
}
static SIG__the_place_after_the_same_preposition: rt::Sig = rt::Sig { name: "_the_place_after_the_same_preposition", params: &["question", "new"], positional: 2, vararg: false, kwarg: false };

/// True when a reading hangs a second place on the earlier question with the same preposition.
///
/// "from ... from ..." and "in the in the freezer" are sentences nobody writes: a place that
/// brings its own preposition takes the old place's place. The reading is not the question the
/// person meant, so it is dropped rather than offered to the entries.
pub fn _a_second_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_question = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_new = a[2].clone();
    let mut v_head = V::Undef;
    let mut v_count = V::Undef;
    v_head = self::_the_preposition_of(&[v_new.clone()])?;
    if !rt::truthy(&v_head) {
        return Ok(V::Bool(false));
    }
    v_count = { static SIG: rt::Sig = rt::Sig { name: "count", params: &["text"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_head = v_head.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::b(B::sum, &[rt::generator({ let mut l90: Vec<V> = Vec::new();
    for x91 in rt::iter(&rt::split(&rt::str(&{ let o92 = v_text.clone(); if rt::truthy(&o92) { o92 } else { rt::k(K + 0 /*  */).clone() } }))?)? {
    let v_word = x91;
    if !rt::eq(&rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 3 /* ?.!,;: */).clone()], &[])?)?, &v_head) { continue; }
    l90.push(V::Int(1));
    }
l90 })], &[])?);
}) };
    return Ok(V::Bool(rt::gt(&rt::call(&v_count.clone(), &[v_line.clone()], &[])?, &rt::call(&v_count.clone(), &[v_question.clone()], &[])?)?));
}
static SIG__a_second_place: rt::Sig = rt::Sig { name: "_a_second_place", params: &["question", "line", "new"], positional: 3, vararg: false, kwarg: false };

/// The earlier question with the old thing taken out and the new one in its place, or None.
///
/// A new thing that carries its own preposition ("and in the freezer too", "what about under the
/// sink") goes where the old place was whole: the preposition in front of the old thing, any
/// "my"/"the" in between, and the thing itself come out together, so the question is asked again
/// as "the smell in my freezer" or "the smell under the sink". Where the earlier question has no
/// preposition in front of the thing ("how do i clean the oven") there is no place to put the
/// new one, and None is returned: a hedge, not "the smell in my under the sink".
pub fn placed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_question = a[0].clone();
    let mut v_old = a[1].clone();
    let mut v_new = a[2].clone();
    let mut v_words = V::Undef;
    let mut v_new_words = V::Undef;
    let mut v_at = V::Undef;
    let mut v_head = V::Undef;
    let mut v_start = V::Undef;
    let mut v_rewritten = V::Undef;
    v_words = rt::split(&v_question)?;
    v_new_words = rt::split(&v_new)?;
    v_at = 'n93: {     for x94 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
    let u95 = rt::unpack(&x94, 2)?;
    let v_i = u95[0].clone();
    let v_word = u95[1].clone();
    if !rt::eq(&rt::method(&v_word, "strip", &[rt::k(K + 3 /* ?.!,;: */).clone()], &[])?, &v_old) { continue; }
    break 'n93 v_i.clone();
    }
V::None };
    if (rt::is_none(&v_at) || !rt::truthy(&v_new_words)) {
        return Ok(V::None);
    }
    v_head = rt::lower(&rt::method(&rt::index(&v_new_words, &V::Int(0))?, "strip", &[rt::k(K + 3 /* ?.!,;: */).clone()], &[])?)?;
    if (rt::contains(&rt::g(n::G_PREPOSITION), &v_head)? || rt::contains(&rt::g(n::G_PREPOSITION_TAIL), &v_head)?) {
        v_start = v_at.clone();
        'l96: loop {
            if !(rt::gt(&v_start, &V::Int(0))? && rt::contains(&rt::g(n::G_DETERMINER), &rt::lower(&rt::method(&rt::index(&v_words, &rt::sub(&v_start, &V::Int(1))?)?, "strip", &[rt::k(K + 3 /* ?.!,;: */).clone()], &[])?)?)?) { break 'l96; }
            let z97 = V::Int(1);
            rt::isub(&mut v_start, &z97)?;
        }
        if (rt::eq(&v_start, &V::Int(0)) || !rt::contains(&rt::g(n::G_PREPOSITION), &rt::lower(&rt::method(&rt::index(&v_words, &rt::sub(&v_start, &V::Int(1))?)?, "strip", &[rt::k(K + 3 /* ?.!,;: */).clone()], &[])?)?)?) {
            return Ok(rt::method(rt::k(K + 2 /*   */), "join", &[rt::add(&rt::add(&rt::slice(&v_words, &V::None, &v_start, &V::None)?, &v_new_words)?, &rt::slice(&v_words, &rt::add(&v_at, &V::Int(1))?, &V::None, &V::None)?)?], &[])?);
        }
        let z98 = V::Int(1);
        rt::isub(&mut v_start, &z98)?;
        if (rt::gt(&v_start, &V::Int(0))? && rt::contains(&rt::g(n::G_PREPOSITION_TAIL), &rt::lower(&rt::method(&rt::index(&v_words, &rt::sub(&v_start, &V::Int(1))?)?, "strip", &[rt::k(K + 3 /* ?.!,;: */).clone()], &[])?)?)?) {
            let z99 = V::Int(1);
            rt::isub(&mut v_start, &z99)?;
        }
        return Ok(rt::method(rt::k(K + 2 /*   */), "join", &[rt::add(&rt::add(&rt::slice(&v_words, &V::None, &v_start, &V::None)?, &v_new_words)?, &rt::slice(&v_words, &rt::add(&v_at, &V::Int(1))?, &V::None, &V::None)?)?], &[])?);
    }
    v_rewritten = rt::method(&v_question, "replace", &[v_old.clone(), v_new.clone(), V::Int(1)], &[])?;
    v_head = rt::lower(&rt::method(&rt::index(&v_new_words, &V::Int(-1))?, "strip", &[rt::k(K + 3 /* ?.!,;: */).clone()], &[])?)?;
    if (rt::gt(&V::int(rt::len(&v_new_words)?), &V::Int(1))? && rt::gt(&rt::method(&rt::lower(&v_rewritten)?, "count", &[v_head.clone()], &[])?, &V::Int(1))?) {
        return Ok(V::None);
    }
    return Ok(v_rewritten.clone());
}
static SIG_placed: rt::Sig = rt::Sig { name: "placed", params: &["question", "old", "new"], positional: 3, vararg: false, kwarg: false };

/// True when this answer is the one just given, word for word.
///
/// A follow-up that hands back the paragraph it just gave is the one reply worse than a hedge.
/// The fridge entry is keyed on "smell" and says nothing about either place, so the rewritten
/// freezer question reaches it and the fridge paragraph comes back whole.
pub fn _said_again(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_turns = rt::get(&v_memory, rt::k(K + 24 /* turns */))?;
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns) || !rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict])) {
        return Ok(V::Bool(false));
    }
    v_last = rt::str(&{ let o100 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 11 /* bot */))?; if rt::truthy(&o100) { o100 } else { rt::k(K + 0 /*  */).clone() } });
    if !rt::truthy(&rt::strip(&v_last)?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::eq(&rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o101 = v_answer.clone(); if rt::truthy(&o101) { o101 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?, &rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::lower(&v_last)?)?], &[])?)));
}
static SIG__said_again: rt::Sig = rt::Sig { name: "_said_again", params: &["answer", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the new thing is a place said with its own preposition ("under the sink").
pub fn _brings_its_own_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_new = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::split(&rt::str(&{ let o102 = v_new.clone(); if rt::truthy(&o102) { o102 } else { rt::k(K + 0 /*  */).clone() } }))?;
    return Ok(V::Bool((rt::truthy(&v_words) && rt::contains(&rt::g(n::G_PREPOSITION), &rt::lower(&rt::method(&rt::index(&v_words, &V::Int(0))?, "strip", &[rt::k(K + 3 /* ?.!,;: */).clone()], &[])?)?)?)));
}
static SIG__brings_its_own_place: rt::Sig = rt::Sig { name: "_brings_its_own_place", params: &["new"], positional: 1, vararg: false, kwarg: false };

/// True when an answer to the rewritten question is about the new thing, not the old one.
///
/// "can you give me a dessert idea" reaches the crumble, and the crumble is not about dinners:
/// an answer that still talks about the thing the line replaced is the earlier answer said
/// again ("how long do i roast a dessert for" reaches the chicken entry and talks chicken), and
/// handing that over is worse than not answering. An answer that names neither is taken, since
/// the entry was reached by a question about the new thing.
///
/// A place that brings its own preposition is the one case where naming neither is not enough.
/// The rewritten question ("how do i get rid of the smell in the shed") reaches entries on a
/// reading of a line nobody wrote, and "the smell in the shed" reaches the weight-loss entry and
/// gets "fill up on protein and fibre first" - an answer about nothing the person asked. So for
/// a place the answer also has to be about the question: one of its own subject words
/// ("smell" for the smell in the shed's sink) has to be in what comes back, or the line keeps
/// its hedge.
pub fn names(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_old = a[0].clone();
    let mut v_answer = a[1].clone();
    let mut v_text = a[2].clone();
    let mut v_memory = a[3].clone();
    let mut v_question = a[4].clone();
    let mut v_new = V::Undef;
    let mut v_said = V::Undef;
    let mut v_fresh = V::Undef;
    let mut v_asked = V::Undef;
    v_new = self::thing(&[v_text.clone()])?;
    v_said = self::_said(&[v_answer.clone()])?;
    if (!rt::truthy(&v_new) || !rt::truthy(&v_said)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_said_again(&[v_answer.clone(), v_memory.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_fresh = V::list({ let mut l103: Vec<V> = Vec::new();
    for x104 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 6 /* [ '] */).clone(), v_new.clone()], &[])?)? {
    let v_word = x104;
    if !(rt::truthy(&v_word) && !rt::contains(&rt::g(n::G_STOP), &v_word)?) { continue; }
    l103.push(v_word.clone());
    }
l103 });
    if { let mut r105 = false;
    'g105: for x106 in rt::iter(&v_fresh)? {
    let v_word = x106;
    if rt::contains(&v_said, &self::_stem(&[v_word.clone()])?)? { r105 = true; break 'g105; }
    }
r105 } {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&self::_brings_its_own_place(&[v_new.clone()])?) {
        v_asked = V::list({ let mut l107: Vec<V> = Vec::new();
        for x108 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 6 /* [ '] */).clone(), self::_said(&[v_question.clone()])?], &[])?)? {
        let v_word = x108;
        if !(rt::truthy(&v_word) && !rt::contains(&rt::g(n::G_STOP), &v_word)?) { continue; }
        l107.push(v_word.clone());
        }
l107 });
        return Ok(V::Bool({ let mut r109 = false;
        'g109: for x110 in rt::iter(&v_asked)? {
        let v_word = x110;
        if rt::contains(&v_said, &self::_stem(&[v_word.clone()])?)? { r109 = true; break 'g109; }
        }
r109 }));
    }
    return Ok(V::Bool(!rt::contains(&v_said, &self::_stem(&[{ let o111 = v_old.clone(); if rt::truthy(&o111) { o111 } else { rt::k(K + 0 /*  */).clone() } }])?)?));
}
static SIG_names: rt::Sig = rt::Sig { name: "names", params: &["old", "answer", "text", "memory", "question"], positional: 5, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_LEAD, rt::pattern(rt::k(K + 25), &V::Int(2))?);
    rt::gset(n::G_REPAIR, rt::pattern(rt::k(K + 26), &V::Int(2))?);
    rt::gset(n::G_TAKE_BACK, rt::pattern(rt::k(K + 27), &V::Int(2))?);
    rt::gset(n::G_A_COURTESY, rt::b(B::frozenset, &[rt::split(rt::k(K + 28))?], &[])?);
    rt::gset(n::G_A_CLAUSE, rt::pattern(rt::k(K + 29), &V::Int(2))?);
    rt::gset(n::G__after_a_take_back, rt::def(&SIG__after_a_take_back, vec![], self::_after_a_take_back));
    rt::gset(n::G_THING, rt::pattern(rt::k(K + 30 /* ^(?:(?:a|an|the|some|any|another)\\s+)?([a-z][a-z' -]{0,24})$ */), &V::Int(2))?);
    rt::gset(n::G_ASKS_A_THING, rt::pattern(rt::k(K + 31), &V::Int(2))?);
    rt::gset(n::G_TAIL_OFF, rt::pattern(rt::k(K + 32), &V::Int(2))?);
    rt::gset(n::G_HEDGE_OFF, rt::pattern(rt::k(K + 33), &V::Int(2))?);
    rt::gset(n::G_DEICTIC, rt::b(B::frozenset, &[rt::k(K + 34).clone()], &[])?);
    rt::gset(n::G_STOP, rt::b(B::frozenset, &[rt::k(K + 35).clone()], &[])?);
    rt::gset(n::G_OPENERS, rt::k(K + 36).clone());
    rt::gset(n::G_ASK, rt::b(B::frozenset, &[rt::k(K + 37).clone()], &[])?);
    rt::gset(n::G__said, rt::def(&SIG__said, vec![], self::_said));
    rt::gset(n::G__stem, rt::def(&SIG__stem, vec![], self::_stem));
    rt::gset(n::G_thing, rt::def(&SIG_thing, vec![], self::thing));
    rt::gset(n::G_PERSON_LEAD, rt::pattern(rt::k(K + 38), &V::Int(2))?);
    rt::gset(n::G_PERSON_FILLER, rt::b(B::frozenset, &[rt::k(K + 39).clone()], &[])?);
    rt::gset(n::G_someone, rt::def(&SIG_someone, vec![], self::someone));
    rt::gset(n::G__earlier, rt::def(&SIG__earlier, vec![V::Undef, V::Undef, V::Int(4), V::Bool(false)], self::_earlier));
    rt::gset(n::G_OWNER, rt::b(B::frozenset, &[rt::k(K + 40).clone()], &[])?);
    rt::gset(n::G__about, rt::def(&SIG__about, vec![], self::_about));
    rt::gset(n::G_OWNER_WORDS, rt::b(B::frozenset, &[rt::k(K + 41).clone()], &[])?);
    rt::gset(n::G__reads_as_a_question, rt::def(&SIG__reads_as_a_question, vec![], self::_reads_as_a_question));
    rt::gset(n::G__word, rt::def(&SIG__word, vec![], self::_word));
    rt::gset(n::G__replace, rt::def(&SIG__replace, vec![], self::_replace));
    rt::gset(n::G__spans, rt::def(&SIG__spans, vec![], self::_spans));
    rt::gset(n::G_is_repair, rt::def(&SIG_is_repair, vec![], self::is_repair));
    rt::gset(n::G_candidates, rt::def(&SIG_candidates, vec![V::Undef, V::Undef, V::Int(3)], self::candidates));
    rt::gset(n::G_rewritten, rt::def(&SIG_rewritten, vec![], self::rewritten));
    rt::gset(n::G__named_somebody, rt::def(&SIG__named_somebody, vec![V::Undef, V::Undef, V::Int(4)], self::_named_somebody));
    rt::gset(n::G_rewritten_person, rt::def(&SIG_rewritten_person, vec![], self::rewritten_person));
    rt::gset(n::G_names_person, rt::def(&SIG_names_person, vec![V::Undef, V::Undef, V::Undef, rt::k(K + 0 /*  */).clone()], self::names_person));
    rt::gset(n::G_DETERMINER, rt::b(B::frozenset, &[rt::split(rt::k(K + 42))?], &[])?);
    rt::gset(n::G_PREPOSITION, rt::b(B::frozenset, &[rt::split(rt::k(K + 43))?], &[])?);
    rt::gset(n::G_PREPOSITION_TAIL, rt::b(B::frozenset, &[rt::split(rt::k(K + 44))?], &[])?);
    rt::gset(n::G__the_preposition_of, rt::def(&SIG__the_preposition_of, vec![], self::_the_preposition_of));
    rt::gset(n::G__the_place_after_the_same_preposition, rt::def(&SIG__the_place_after_the_same_preposition, vec![], self::_the_place_after_the_same_preposition));
    rt::gset(n::G__a_second_place, rt::def(&SIG__a_second_place, vec![], self::_a_second_place));
    rt::gset(n::G_placed, rt::def(&SIG_placed, vec![], self::placed));
    rt::gset(n::G__said_again, rt::def(&SIG__said_again, vec![], self::_said_again));
    rt::gset(n::G__brings_its_own_place, rt::def(&SIG__brings_its_own_place, vec![], self::_brings_its_own_place));
    rt::gset(n::G_names, rt::def(&SIG_names, vec![V::Undef, V::Undef, V::Undef, V::None, V::None], self::names));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
