//! Generated from `bot/memory/favourite.py` by tools/py2rs.py.
//!
//! A favourite named in a line, and the ask for it back.
//!
//! "my favourite colour is green" is a fact about the person, and the conversation lane keeps
//! facts about the person. This one had no slot, so two things went wrong on the same line and
//! then on the next one:
//!
//! * the line was not kept at all. The composer still said it back ("Your favourite food is curry
//!   - noted."), so the chat recorded a favourite the store did not have. A colour was worse: the
//!   knowledge base found the word "green" and painted a wall ("White or cream lets green breathe,
//!   then pink, mustard or brown leather"), and the person's own line was answered with decorating
//!   advice;
//! * "what is my favourite colour" was then not a recall of anything, and the composer answered it
//!   with the paragraph it had just given ("Same as before: White or cream lets green breathe..."),
//!   which is the coldest shape the bot has: it repeats the thing that was wrong instead of
//!   saying the one word they asked for.
//!
//! The slot is the general one, so it covers every favourite people actually name - a colour, a
//! food, a film, a book, a team, a song, a place. Nothing here knows what any of those are: the
//! thing is the word after "favourite" and the value is whatever the person put after "is", which
//! is why "my favourite film is alien" and "my favourite colour is a dark green" both work.
//!
//! What counts as a value is deliberately narrow, because a wrong value is worse than no value:
//! the line has to be a statement (a "?" on the end passes), the value has to be a thing rather
//! than a clause, and a line that says what somebody *else* likes ("my mum's favourite colour is
//! green") is not the user's own and passes.
//!
//! Only the person's own favourite is read, in the shapes people type: "my favourite X is Y",
//! "my favourite X's Y", "my fav X is Y". The ask is the same thing read backwards - "what is my
//! favourite X", "whats my favourite X again", "do you know my favourite X", "what did i say my
//! favourite X was" - and it names the thing, so the answer is that one fact and not the whole
//! picture.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 317;
const K: u32 = 58341;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 26136;
    pub const G_LEAD: u32 = 26137;
    pub const G_SAYS: u32 = 26138;
    pub const G_SOMEONE_ELSE: u32 = 26139;
    pub const G_BEST_PERSON: u32 = 26140;
    pub const G_IS_MINE: u32 = 26141;
    pub const G_ASKS: u32 = 26142;
    pub const G_WHICH_IS: u32 = 26143;
    pub const G_CORRECTS: u32 = 26144;
    pub const G_PREFERS_NOW: u32 = 26145;
    pub const G_ASKS_ALL: u32 = 26146;
    pub const G_AN_ANSWER: u32 = 26147;
    pub const G_TAIL: u32 = 26148;
    pub const G_ACKNOWLEDGES: u32 = 26149;
    pub const G_NO_VALUE_PHRASES: u32 = 26150;
    pub const G_A_STATE: u32 = 26151;
    pub const G_AN_EVENT: u32 = 26152;
    pub const G_NO_VALUE: u32 = 26153;
    pub const G_A_CLAUSE: u32 = 26154;
    pub const G_NOT_A_THING: u32 = 26155;
    pub const G__plain: u32 = 26156;
    pub const G__a_value: u32 = 26157;
    pub const G_ASK_TAIL: u32 = 26158;
    pub const G__a_thing: u32 = 26159;
    pub const G_ASKS_SOMETHING: u32 = 26160;
    pub const G_STUCK: u32 = 26161;
    pub const G_SENTENCE_TOO: u32 = 26162;
    pub const G_A_QUESTION_AFTER: u32 = 26163;
    pub const G__clauses: u32 = 26164;
    pub const G_read: u32 = 26165;
    pub const G_asks_something_too: u32 = 26166;
    pub const G_asked: u32 = 26167;
    pub const G__singular: u32 = 26168;
    pub const G_asks_all: u32 = 26169;
    pub const G_prefers_now: u32 = 26170;
    pub const G_an_answer: u32 = 26171;
    pub const G_corrected: u32 = 26172;
    pub const G_kept: u32 = 26173;
    pub const G_the_favourites: u32 = 26174;
    pub const G_store: u32 = 26175;
    pub const G___all__: u32 = 26176;
    pub const G_KIN_APOSTROPHE: u32 = 26177;
    pub const G_MY_WORDS: u32 = 26178;
    pub const G_their_words: u32 = 26179;
    pub const G_watch: u32 = 26180;
}


pub fn _plain(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o1 = v_value.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    v_text = rt::method(&v_text, "strip", &[rt::k(K + 2 /*  \t,.;:!-— */).clone()], &[])?;
    v_text = rt::method(&rt::g(n::G_TAIL), "sub", &[rt::k(K + 1 /*  */).clone(), v_text.clone()], &[])?;
    return Ok(rt::method(&v_text, "strip", &[rt::k(K + 2 /*  \t,.;:!-— */).clone()], &[])?);
}
static SIG__plain: rt::Sig = rt::Sig { name: "_plain", params: &["value"], positional: 1, vararg: false, kwarg: false };

/// Whether what follows "is" names a favourite rather than a clause or a shrug.
pub fn _a_value(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_low = V::Undef;
    v_text = self::_plain(&[v_value.clone()])?;
    if (!rt::truthy(&v_text) || rt::gt(&V::int(rt::len(&rt::split(&v_text)?)?), &V::Int(6))?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_low = rt::method(&rt::method(&rt::lower(&v_text)?, "replace", &[rt::k(K + 3 /* ' */).clone(), rt::k(K + 1 /*  */).clone()], &[])?, "replace", &[rt::k(K + 4 /* ’ */).clone(), rt::k(K + 1 /*  */).clone()], &[])?;
    if (rt::contains(&rt::g(n::G_NO_VALUE), &v_low)? || { let mut r2 = true;
    'g2: for x3 in rt::iter(&rt::split(&v_low)?)? {
    let v_word = x3;
    if !rt::contains(&rt::g(n::G_NO_VALUE), &v_word)? { r2 = false; break 'g2; }
    }
r2 }) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if { let mut r4 = false;
    'g4: for x5 in rt::iter(&rt::g(n::G_NO_VALUE_PHRASES))? {
    let v_phrase = x5;
    if (rt::eq(&v_low, &v_phrase) || rt::truthy(&rt::method(&v_low, "startswith", &[rt::add(&v_phrase, rt::k(K + 0 /*   */))?], &[])?)) { r4 = true; break 'g4; }
    }
r4 } {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_CLAUSE), "match", &[v_low.clone()], &[])?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if (rt::contains(&rt::g(n::G_A_STATE), &v_low)? && rt::eq(&V::int(rt::len(&rt::split(&v_low)?)?), &V::Int(1))) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_AN_EVENT), "search", &[v_low.clone()], &[])?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 5 /* [a-z0-9] */).clone(), v_low.clone()], &[])?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(v_text.clone());
}
static SIG__a_value: rt::Sig = rt::Sig { name: "_a_value", params: &["value"], positional: 1, vararg: false, kwarg: false };

/// The word(s) the favourite is of, kept lower-case, or "" when it names no thing.
pub fn _a_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    v_text = rt::lower(&rt::method(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o6 = v_thing.clone(); if rt::truthy(&o6) { o6 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?, "strip", &[rt::k(K + 6 /*  \t,.;:!- */).clone()], &[])?)?;
    if (!rt::truthy(&v_text) || rt::gt(&V::int(rt::len(&rt::split(&v_text)?)?), &V::Int(3))?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_words = V::list({ let mut l7: Vec<V> = Vec::new();
    for x8 in rt::iter(&rt::split(&v_text)?)? {
    let v_word = x8;
    if !!rt::contains(&rt::g(n::G_ASK_TAIL), &v_word)? { continue; }
    l7.push(v_word.clone());
    }
l7 });
    if !rt::truthy(&v_words) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[v_words.clone()], &[])?;
    if (rt::contains(&rt::g(n::G_ASK_TAIL), &rt::index(&v_words, &V::Int(0))?)? || rt::contains(rt::k(K + 7), &rt::index(&v_words, &V::Int(0))?)? || rt::contains(rt::k(K + 8), &rt::index(&v_words, &V::Int(0))?)?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(v_text.clone());
}
static SIG__a_thing: rt::Sig = rt::Sig { name: "_a_thing", params: &["thing"], positional: 1, vararg: false, kwarg: false };

/// Each clause of the line, then the whole line: a favourite said after a comma.
///
/// A clause is tried first so that a comma between two favourites does not run one value into
/// the next ("my favourite colour is green, my favourite food is curry" kept the food as part
/// of the colour). The whole line is last, for a value that has a comma of its own.
pub fn _clauses(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_out = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o9 = v_text.clone(); if rt::truthy(&o9) { o9 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    v_out = V::list({ let mut l10: Vec<V> = Vec::new();
    for x11 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 9 /* \\s*[,;]\\s*|\\s+[\\u2014-]\\s+ */).clone(), v_said.clone()], &[])?)? {
    let v_part = x11;
    l10.push(rt::strip(&v_part)?);
    }
l10 });
    v_out = V::list({ let mut l12: Vec<V> = Vec::new();
    for x13 in rt::iter(&v_out)? {
    let v_part = x13;
    if !rt::truthy(&v_part) { continue; }
    l12.push(v_part.clone());
    }
l12 });
    if rt::gt(&V::int(rt::len(&v_out)?), &V::Int(1))? {
        return Ok(rt::add(&v_out, &V::list(vec![v_said.clone()]))?);
    }
    return Ok(V::list(vec![v_said.clone()]));
}
static SIG__clauses: rt::Sig = rt::Sig { name: "_clauses", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The favourite a line states: {"thing": "colour", "value": "green"}, or None.
pub fn read(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_plain = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_before_the_question = V::Undef;
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_value = V::Undef;
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o14 = v_line.clone(); if rt::truthy(&o14) { o14 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    if (!rt::truthy(&v_text) || rt::contains(&v_text, rt::k(K + 10 /* ? */))?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::asked(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_SOMEONE_ELSE), "search", &[v_text.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_BEST_PERSON), "search", &[v_text.clone()], &[])?) {
        return Ok(V::None);
    }
    v_plain = rt::method(&rt::g(n::G_LEAD), "sub", &[rt::k(K + 1 /*  */).clone(), v_text.clone()], &[])?;
    v_parts = self::_clauses(&[v_plain.clone()])?;
    v_before_the_question = rt::strip(&rt::index(&rt::method(&rt::g(n::G_A_QUESTION_AFTER), "split", &[v_plain.clone()], &[])?, &V::Int(0))?)?;
    if (rt::truthy(&v_before_the_question) && !rt::eq(&v_before_the_question, &v_plain)) {
        v_parts = rt::add(&V::list(vec![v_before_the_question.clone()]), &v_parts)?;
    }
    'l16: for x15 in rt::iter(&v_parts)? {
        v_said = x15;
        v_found = { let o17 = rt::method(&rt::g(n::G_SAYS), "match", &[v_said.clone()], &[])?; if rt::truthy(&o17) { o17 } else { rt::method(&rt::g(n::G_IS_MINE), "match", &[v_said.clone()], &[])? } };
        if !rt::truthy(&v_found) {
            continue 'l16;
        }
        v_thing = self::_a_thing(&[rt::method(&v_found, "group", &[rt::k(K + 11 /* thing */).clone()], &[])?])?;
        v_value = self::_a_value(&[rt::method(&v_found, "group", &[rt::k(K + 12 /* value */).clone()], &[])?])?;
        if (rt::truthy(&v_thing) && rt::truthy(&v_value)) {
            return Ok({ let mut d18 = rt::Dict::default();
rt::dict_put(&mut d18, rt::k(K + 11 /* thing */).clone(), v_thing.clone())?;
rt::dict_put(&mut d18, rt::k(K + 12 /* value */).clone(), v_value.clone())?;
V::dict(d18) });
        }
    }
    return Ok(V::None);
}
static SIG_read: rt::Sig = rt::Sig { name: "read", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the line states a favourite and asks something else as well.
///
/// "my favourite genre is comedy, what should i watch" is one line doing two jobs: it is a fact
/// about the person and it is a request for a suggestion. The fact is kept either way - what the
/// store must not do is answer the line with the fact alone, leaving the question unanswered.
/// Only a clause other than the one that states the favourite counts, so a line whose question
/// is part of the value ("my favourite film is whatever is on") is not one of these.
pub fn asks_something_too(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_part = V::Undef;
    let mut v_plain = V::Undef;
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o19 = v_line.clone(); if rt::truthy(&o19) { o19 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_text) {
        return Ok(V::Bool(false));
    }
    v_parts = V::list({ let mut l20: Vec<V> = Vec::new();
    for x21 in rt::iter(&rt::method(&rt::g(n::G_SENTENCE_TOO), "split", &[rt::method(&rt::g(n::G_LEAD), "sub", &[rt::k(K + 1 /*  */).clone(), v_text.clone()], &[])?], &[])?)? {
    let v_part = x21;
    if !rt::truthy(&rt::strip(&v_part)?) { continue; }
    l20.push(rt::strip(&v_part)?);
    }
l20 });
    if rt::lt(&V::int(rt::len(&v_parts)?), &V::Int(2))? {
        return Ok(V::Bool(false));
    }
    'l23: for x22 in rt::iter(&v_parts)? {
        v_part = x22;
        v_plain = rt::strip(&rt::method(&rt::g(n::G_LEAD), "sub", &[rt::k(K + 1 /*  */).clone(), v_part.clone()], &[])?)?;
        if !rt::truthy(&v_plain) {
            continue 'l23;
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_SAYS), "match", &[v_plain.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_IS_MINE), "match", &[v_plain.clone()], &[])?)) {
            continue 'l23;
        }
        if (rt::contains(&v_plain, rt::k(K + 10 /* ? */))? || rt::truthy(&rt::method(&rt::g(n::G_ASKS_SOMETHING), "match", &[v_plain.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_STUCK), "search", &[v_plain.clone()], &[])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG_asks_something_too: rt::Sig = rt::Sig { name: "asks_something_too", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The thing a line asks their favourite of ("colour"), or None when it asks something else.
pub fn asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_low = V::Undef;
    let mut v_found = V::Undef;
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o24 = v_line.clone(); if rt::truthy(&o24) { o24 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_text) {
        return Ok(V::None);
    }
    v_low = rt::method(&rt::lower(&v_text)?, "replace", &[rt::k(K + 4 /* ’ */).clone(), rt::k(K + 3 /* ' */).clone()], &[])?;
    if (!rt::contains(&v_low, rt::k(K + 13 /* favourite */))? && !rt::contains(&v_low, rt::k(K + 14 /* favorite */))? && !rt::contains(&v_low, rt::k(K + 15 /*  fav */))?) {
        return Ok(V::None);
    }
    if (rt::contains(&v_low, rt::k(K + 16 /* your favourite */))? || rt::contains(&v_low, rt::k(K + 17 /* your favorite */))?) {
        return Ok(V::None);
    }
    v_found = rt::method(&rt::g(n::G_ASKS), "search", &[rt::method(&rt::g(n::G_LEAD), "sub", &[rt::k(K + 1 /*  */).clone(), v_text.clone()], &[])?], &[])?;
    if !rt::truthy(&v_found) {
        v_found = rt::method(&rt::g(n::G_WHICH_IS), "search", &[v_text.clone()], &[])?;
    }
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    return Ok({ let o25 = self::_a_thing(&[rt::method(&v_found, "group", &[rt::k(K + 11 /* thing */).clone()], &[])?])?; if rt::truthy(&o25) { o25 } else { V::None } });
}
static SIG_asked: rt::Sig = rt::Sig { name: "asked", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The thing with a plural "s" taken off, for "what are my favourite films".
pub fn _singular(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::str(&{ let o26 = v_thing.clone(); if rt::truthy(&o26) { o26 } else { rt::k(K + 1 /*  */).clone() } });
    if (rt::gt(&V::int(rt::len(&v_text)?), &V::Int(3))? && rt::truthy(&rt::method(&v_text, "endswith", &[rt::k(K + 18 /* s */).clone()], &[])?) && !rt::truthy(&rt::method(&v_text, "endswith", &[rt::k(K + 19 /* ss */).clone()], &[])?)) {
        return Ok(rt::slice(&v_text, &V::None, &V::Int(-1), &V::None)?);
    }
    return Ok(v_text.clone());
}
static SIG__singular: rt::Sig = rt::Sig { name: "_singular", params: &["thing"], positional: 1, vararg: false, kwarg: false };

/// Whether the line asks for every favourite at once ("what are my favourites").
pub fn asks_all(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_low = V::Undef;
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o27 = v_line.clone(); if rt::truthy(&o27) { o27 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_text) {
        return Ok(V::Bool(false));
    }
    v_low = rt::method(&rt::lower(&v_text)?, "replace", &[rt::k(K + 4 /* ’ */).clone(), rt::k(K + 3 /* ' */).clone()], &[])?;
    if (rt::contains(&v_low, rt::k(K + 16 /* your favourite */))? || rt::contains(&v_low, rt::k(K + 17 /* your favorite */))?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_ASKS_ALL), "search", &[v_low.clone()], &[])?)));
}
static SIG_asks_all: rt::Sig = rt::Sig { name: "asks_all", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The value a "i prefer X now" line puts in place of the favourite last named, or "".
pub fn prefers_now(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_found = V::Undef;
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o28 = v_line.clone(); if rt::truthy(&o28) { o28 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    if (!rt::truthy(&v_text) || rt::contains(&v_text, rt::k(K + 10 /* ? */))?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_found = rt::method(&rt::g(n::G_PREFERS_NOW), "match", &[rt::method(&rt::g(n::G_LEAD), "sub", &[rt::k(K + 1 /*  */).clone(), v_text.clone()], &[])?], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(self::_a_value(&[rt::method(&v_found, "group", &[rt::k(K + 12 /* value */).clone()], &[])?])?);
}
static SIG_prefers_now: rt::Sig = rt::Sig { name: "prefers_now", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The value somebody gives when the bot has just asked them for a favourite, or "".
pub fn an_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_thing = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_plain = V::Undef;
    let mut v_words = V::Undef;
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o29 = v_line.clone(); if rt::truthy(&o29) { o29 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    if (!rt::truthy(&v_text) || rt::contains(&v_text, rt::k(K + 10 /* ? */))? || !rt::truthy(&v_thing)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_plain = rt::method(&rt::g(n::G_LEAD), "sub", &[rt::k(K + 1 /*  */).clone(), v_text.clone()], &[])?;
    if !rt::truthy(&rt::method(&rt::g(n::G_AN_ANSWER), "match", &[v_plain.clone()], &[])?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_words = rt::split(&rt::method(&rt::method(&rt::method(&rt::lower(&v_plain)?, "replace", &[rt::k(K + 20 /* . */).clone(), rt::k(K + 1 /*  */).clone()], &[])?, "replace", &[rt::k(K + 21 /* ! */).clone(), rt::k(K + 1 /*  */).clone()], &[])?, "replace", &[rt::k(K + 22 /* , */).clone(), rt::k(K + 1 /*  */).clone()], &[])?)?;
    if (!rt::truthy(&v_words) || { let mut r30 = false;
    'g30: for x31 in rt::iter(&v_words)? {
    let v_word = x31;
    if (rt::contains(&rt::g(n::G_ASK_TAIL), &v_word)? || rt::contains(&rt::g(n::G_NOT_A_THING), &v_word)?) { r30 = true; break 'g30; }
    }
r30 }) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if { let mut r32 = true;
    'g32: for x33 in rt::iter(&v_words)? {
    let v_word = x33;
    if !(rt::contains(&rt::g(n::G_ACKNOWLEDGES), &v_word)? || rt::truthy(&rt::method(&v_word, "startswith", &[rt::k(K + 23 /* thank */).clone()], &[])?)) { r32 = false; break 'g32; }
    }
r32 } {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(self::_a_value(&[v_plain.clone()])?);
}
static SIG_an_answer: rt::Sig = rt::Sig { name: "an_answer", params: &["line", "thing"], positional: 2, vararg: false, kwarg: false };

/// The value a correction puts in place of a favourite just given, or "".
pub fn corrected(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_thing = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_found = V::Undef;
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o34 = v_line.clone(); if rt::truthy(&o34) { o34 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    if (!rt::truthy(&v_text) || rt::contains(&v_text, rt::k(K + 10 /* ? */))? || !rt::truthy(&v_thing)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_found = rt::method(&rt::g(n::G_CORRECTS), "match", &[v_text.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(self::_a_value(&[rt::method(&v_found, "group", &[rt::k(K + 12 /* value */).clone()], &[])?])?);
}
static SIG_corrected: rt::Sig = rt::Sig { name: "corrected", params: &["line", "thing"], positional: 2, vararg: false, kwarg: false };

/// The favourite on record for that thing, or "" when they have not said one.
pub fn kept(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_thing = a[1].clone();
    let mut v_held = V::Undef;
    let mut v_value = V::Undef;
    if (!rt::isa(&v_memory, &[B::dict]) || !rt::truthy(&v_thing)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_held = rt::get(&{ let o36 = rt::get(&v_memory, rt::k(K + 24 /* user */))?; if rt::truthy(&o36) { o36 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 25 /* favourites */))?;
    if !rt::isa(&v_held, &[B::dict]) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_value = rt::get(&v_held, &v_thing)?;
    if !rt::isa(&v_value, &[B::str]) {
        v_value = rt::get(&v_held, &self::_singular(&[v_thing.clone()])?)?;
    }
    return Ok(if rt::isa(&v_value, &[B::str]) { v_value.clone() } else { rt::k(K + 1 /*  */).clone() });
}
static SIG_kept: rt::Sig = rt::Sig { name: "kept", params: &["memory", "thing"], positional: 2, vararg: false, kwarg: false };

/// Every favourite on record, in the order they were given.
pub fn the_favourites(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_held = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::list(vec![]));
    }
    v_held = rt::get(&{ let o38 = rt::get(&v_memory, rt::k(K + 24 /* user */))?; if rt::truthy(&o38) { o38 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 25 /* favourites */))?;
    if !rt::isa(&v_held, &[B::dict]) {
        return Ok(V::list(vec![]));
    }
    return Ok(V::list({ let mut l39: Vec<V> = Vec::new();
    for x40 in rt::iter(&rt::method(&v_held, "items", &[], &[])?)? {
    let u41 = rt::unpack(&x40, 2)?;
    let v_thing = u41[0].clone();
    let v_value = u41[1].clone();
    if !rt::isa(&v_value, &[B::str]) { continue; }
    l39.push(V::tuple(vec![v_thing.clone(), v_value.clone()]));
    }
l39 }));
}
static SIG_the_favourites: rt::Sig = rt::Sig { name: "the_favourites", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Keep one favourite in the store, replacing the same thing said again.
pub fn store(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_found = a[1].clone();
    let mut v_thing = V::Undef;
    let mut v_value = V::Undef;
    let mut v_known = V::Undef;
    let mut v_held = V::Undef;
    if (!rt::isa(&v_memory, &[B::dict]) || !rt::isa(&v_found, &[B::dict])) {
        return Ok(V::None);
    }
    v_thing = rt::get(&v_found, rt::k(K + 11 /* thing */))?;
    v_value = rt::get(&v_found, rt::k(K + 12 /* value */))?;
    if (!rt::truthy(&v_thing) || !rt::truthy(&v_value)) {
        return Ok(V::None);
    }
    v_known = rt::method(&v_memory, "setdefault", &[rt::k(K + 24 /* user */).clone(), V::dict(rt::Dict::default())], &[])?;
    v_held = rt::get(&v_known, rt::k(K + 25 /* favourites */))?;
    if !rt::isa(&v_held, &[B::dict]) {
        v_held = V::dict(rt::Dict::default());
    }
    let w44 = v_value.clone();
    rt::set_index(&v_held, &v_thing, w44)?;
    let w45 = v_held.clone();
    rt::set_index(&v_known, rt::k(K + 25 /* favourites */), w45)?;
    Ok(V::None)
}
static SIG_store: rt::Sig = rt::Sig { name: "store", params: &["memory", "found"], positional: 2, vararg: false, kwarg: false };

/// The person's own words about themselves, said back: "my mums curry" -> "your mum's curry".
pub fn their_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_word = V::Undef;
    let mut v_low = V::Undef;
    let mut v_swapped = V::Undef;
    let mut v_tail = V::Undef;
    v_out = V::list(vec![]);
    'l48: for x46 in rt::iter(&rt::split(&rt::str(&{ let o47 = v_value.clone(); if rt::truthy(&o47) { o47 } else { rt::k(K + 1 /*  */).clone() } }))?)? {
        v_word = x46;
        v_low = rt::method(&rt::lower(&v_word)?, "strip", &[rt::k(K + 26 /* .,!? */).clone()], &[])?;
        v_swapped = rt::get(&rt::g(n::G_MY_WORDS), &v_low)?;
        if !rt::truthy(&v_swapped) {
            let _ = rt::method(&v_out, "append", &[v_word.clone()], &[])?;
            continue 'l48;
        }
        v_tail = rt::slice(&v_word, &V::int(rt::len(&v_low)?), &V::None, &V::None)?;
        let _ = rt::method(&v_out, "append", &[if rt::truthy(&rt::method(&rt::slice(&v_word, &V::None, &V::Int(1), &V::None)?, "isupper", &[], &[])?) { rt::add(&rt::method(&rt::slice(&v_swapped, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_swapped, &V::Int(1), &V::None, &V::None)?)? } else { v_swapped.clone() }], &[])?;
        if rt::truthy(&v_tail) {
            let mut y49 = rt::index(&v_out, &V::Int(-1))?;
            let z49 = v_tail.clone();
            rt::iadd(&mut y49, &z49)?;
            let w50 = y49;
            rt::set_index(&v_out, &V::Int(-1), w50)?;
        }
    }
    return Ok(rt::method(&rt::g(n::G_KIN_APOSTROPHE), "sub", &[rt::k(K + 27 /* \\1's */).clone(), rt::method(rt::k(K + 0 /*   */), "join", &[v_out.clone()], &[])?], &[])?);
}
static SIG_their_words: rt::Sig = rt::Sig { name: "their_words", params: &["value"], positional: 1, vararg: false, kwarg: false };

/// Keep the favourite a line names, answers, corrects or changes, and mark it for the reply.
///
/// Called from the `favourites` module's `observe` (bot/modules/favourites.py), which is the one
/// place a turn is read for a favourite: the reading is here, beside the slot it writes, so the
/// wording and the store stay in one file.
pub fn watch(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_pending = V::Undef;
    let mut v_answered = V::Undef;
    let mut v_recent = V::Undef;
    let mut v_put_right = V::Undef;
    let mut v_moved = V::Undef;
    let mut v_was = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_said = self::read(&[v_text.clone()])?;
    if !rt::truthy(&v_said) {
        v_pending = if rt::isa(&v_memory, &[B::dict]) { rt::method(&v_memory, "pop", &[rt::k(K + 28 /* favourite_asked */).clone(), V::None], &[])? } else { V::None };
        if (rt::isa(&v_pending, &[B::str]) && rt::truthy(&v_pending)) {
            v_answered = self::an_answer(&[v_text.clone(), v_pending.clone()])?;
            if rt::truthy(&v_answered) {
                v_said = { let mut d51 = rt::Dict::default();
rt::dict_put(&mut d51, rt::k(K + 11 /* thing */).clone(), v_pending.clone())?;
rt::dict_put(&mut d51, rt::k(K + 12 /* value */).clone(), v_answered.clone())?;
V::dict(d51) };
                let w52 = rt::b(B::dict, &[v_said.clone()], &[])?;
                rt::set_index(&v_memory, rt::k(K + 29 /* favourite_told */), w52)?;
            }
        }
    }
    if !rt::truthy(&v_said) {
        v_recent = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 30 /* favourite_recent */))? } else { V::None };
        if (rt::isa(&v_recent, &[B::dict]) && rt::truthy(&rt::get(&v_recent, rt::k(K + 11 /* thing */))?) && rt::eq(&rt::get(&v_recent, rt::k(K + 32 /* turn */))?, &rt::sub(&V::int(rt::len(&{ let o53 = rt::get(&v_memory, rt::k(K + 31 /* turns */))?; if rt::truthy(&o53) { o53 } else { V::list(vec![]) } })?), &V::Int(1))?)) {
            v_put_right = self::corrected(&[v_text.clone(), rt::index(&v_recent, rt::k(K + 11 /* thing */))?])?;
            if rt::truthy(&v_put_right) {
                v_said = { let mut d54 = rt::Dict::default();
rt::dict_put(&mut d54, rt::k(K + 11 /* thing */).clone(), rt::index(&v_recent, rt::k(K + 11 /* thing */))?)?;
rt::dict_put(&mut d54, rt::k(K + 12 /* value */).clone(), v_put_right.clone())?;
V::dict(d54) };
                let w55 = rt::b(B::dict, &[v_said.clone()], &[])?;
                rt::set_index(&v_memory, rt::k(K + 29 /* favourite_told */), w55)?;
            }
        }
    }
    if !rt::truthy(&v_said) {
        v_recent = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 30 /* favourite_recent */))? } else { V::None };
        if (rt::isa(&v_recent, &[B::dict]) && rt::truthy(&rt::get(&v_recent, rt::k(K + 11 /* thing */))?) && rt::le(&rt::sub(&V::int(rt::len(&{ let o56 = rt::get(&v_memory, rt::k(K + 31 /* turns */))?; if rt::truthy(&o56) { o56 } else { V::list(vec![]) } })?), &rt::b(B::int, &[{ let o57 = rt::get(&v_recent, rt::k(K + 32 /* turn */))?; if rt::truthy(&o57) { o57 } else { V::Int(0) } }], &[])?)?, &V::Int(2))?) {
            v_moved = self::prefers_now(&[v_text.clone()])?;
            if (rt::truthy(&v_moved) && !rt::eq(&v_moved, &self::kept(&[v_memory.clone(), rt::index(&v_recent, rt::k(K + 11 /* thing */))?])?)) {
                v_was = self::kept(&[v_memory.clone(), rt::index(&v_recent, rt::k(K + 11 /* thing */))?])?;
                v_said = { let mut d58 = rt::Dict::default();
rt::dict_put(&mut d58, rt::k(K + 11 /* thing */).clone(), rt::index(&v_recent, rt::k(K + 11 /* thing */))?)?;
rt::dict_put(&mut d58, rt::k(K + 12 /* value */).clone(), v_moved.clone())?;
V::dict(d58) };
                let w60 = { let mut d59 = rt::Dict::default();
rt::dict_put(&mut d59, rt::k(K + 11 /* thing */).clone(), rt::index(&v_recent, rt::k(K + 11 /* thing */))?)?;
rt::dict_put(&mut d59, rt::k(K + 12 /* value */).clone(), v_moved.clone())?;
rt::dict_put(&mut d59, rt::k(K + 33 /* was */).clone(), v_was.clone())?;
V::dict(d59) };
                rt::set_index(&v_memory, rt::k(K + 34 /* favourite_changed */), w60)?;
            }
        }
    }
    if rt::truthy(&v_said) {
        let _ = self::store(&[v_memory.clone(), v_said.clone()])?;
        if rt::isa(&v_memory, &[B::dict]) {
            let w63 = { let mut d61 = rt::Dict::default();
rt::dict_put(&mut d61, rt::k(K + 11 /* thing */).clone(), rt::index(&v_said, rt::k(K + 11 /* thing */))?)?;
rt::dict_put(&mut d61, rt::k(K + 32 /* turn */).clone(), V::int(rt::len(&{ let o62 = rt::get(&v_memory, rt::k(K + 31 /* turns */))?; if rt::truthy(&o62) { o62 } else { V::list(vec![]) } })?))?;
V::dict(d61) };
            rt::set_index(&v_memory, rt::k(K + 30 /* favourite_recent */), w63)?;
        }
    }
    Ok(V::None)
}
static SIG_watch: rt::Sig = rt::Sig { name: "watch", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_LEAD, rt::pattern(rt::k(K + 35), &V::Int(2))?);
    rt::gset(n::G_SAYS, rt::pattern(rt::k(K + 36), &V::Int(2))?);
    rt::gset(n::G_SOMEONE_ELSE, rt::pattern(rt::k(K + 37), &V::Int(2))?);
    rt::gset(n::G_BEST_PERSON, rt::pattern(rt::k(K + 38), &V::Int(2))?);
    rt::gset(n::G_IS_MINE, rt::pattern(rt::k(K + 39), &V::Int(2))?);
    rt::gset(n::G_ASKS, rt::pattern(rt::k(K + 40), &V::Int(2))?);
    rt::gset(n::G_WHICH_IS, rt::pattern(rt::k(K + 41), &V::Int(2))?);
    rt::gset(n::G_CORRECTS, rt::pattern(rt::k(K + 42), &V::Int(2))?);
    rt::gset(n::G_PREFERS_NOW, rt::pattern(rt::k(K + 43), &V::Int(2))?);
    rt::gset(n::G_ASKS_ALL, rt::pattern(rt::k(K + 44), &V::Int(2))?);
    rt::gset(n::G_AN_ANSWER, rt::pattern(rt::k(K + 45 /* ^\\s*[a-z0-9][a-z0-9'\\u2019 ,-]{0,40}\\s*[.!]?\\s*$ */), &V::Int(2))?);
    rt::gset(n::G_TAIL, rt::pattern(rt::k(K + 46), &V::Int(2))?);
    rt::gset(n::G_ACKNOWLEDGES, rt::b(B::frozenset, &[rt::split(rt::k(K + 47))?], &[])?);
    rt::gset(n::G_NO_VALUE_PHRASES, rt::k(K + 48).clone());
    rt::gset(n::G_A_STATE, rt::b(B::frozenset, &[rt::split(rt::k(K + 49))?], &[])?);
    rt::gset(n::G_AN_EVENT, rt::pattern(rt::k(K + 50), &V::Int(2))?);
    rt::gset(n::G_NO_VALUE, rt::b(B::frozenset, &[rt::split(rt::k(K + 51))?], &[])?);
    rt::gset(n::G_A_CLAUSE, rt::pattern(rt::k(K + 52 /* ^(?:to|when|if|that|because|so|how|why|what|whether)\\b */), &V::Int(2))?);
    rt::gset(n::G_NOT_A_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 53))?], &[])?);
    rt::gset(n::G__plain, rt::def(&SIG__plain, vec![], self::_plain));
    rt::gset(n::G__a_value, rt::def(&SIG__a_value, vec![], self::_a_value));
    rt::gset(n::G_ASK_TAIL, rt::b(B::frozenset, &[rt::split(rt::k(K + 54))?], &[])?);
    rt::gset(n::G__a_thing, rt::def(&SIG__a_thing, vec![], self::_a_thing));
    rt::gset(n::G_ASKS_SOMETHING, rt::pattern(rt::k(K + 55), &V::Int(2))?);
    rt::gset(n::G_STUCK, rt::pattern(rt::k(K + 56), &V::Int(2))?);
    rt::gset(n::G_SENTENCE_TOO, rt::pattern(rt::k(K + 57 /* \\s*[,;]\\s*|\\s+[\\u2014-]\\s*|[.!?]+\\s+ */), &V::Int(0))?);
    rt::gset(n::G_A_QUESTION_AFTER, rt::pattern(rt::k(K + 58), &V::Int(2))?);
    rt::gset(n::G__clauses, rt::def(&SIG__clauses, vec![], self::_clauses));
    rt::gset(n::G_read, rt::def(&SIG_read, vec![], self::read));
    rt::gset(n::G_asks_something_too, rt::def(&SIG_asks_something_too, vec![], self::asks_something_too));
    rt::gset(n::G_asked, rt::def(&SIG_asked, vec![], self::asked));
    rt::gset(n::G__singular, rt::def(&SIG__singular, vec![], self::_singular));
    rt::gset(n::G_asks_all, rt::def(&SIG_asks_all, vec![], self::asks_all));
    rt::gset(n::G_prefers_now, rt::def(&SIG_prefers_now, vec![], self::prefers_now));
    rt::gset(n::G_an_answer, rt::def(&SIG_an_answer, vec![], self::an_answer));
    rt::gset(n::G_corrected, rt::def(&SIG_corrected, vec![], self::corrected));
    rt::gset(n::G_kept, rt::def(&SIG_kept, vec![], self::kept));
    rt::gset(n::G_the_favourites, rt::def(&SIG_the_favourites, vec![], self::the_favourites));
    rt::gset(n::G_store, rt::def(&SIG_store, vec![], self::store));
    rt::gset(n::G___all__, rt::k(K + 59).clone());
    rt::gset(n::G_KIN_APOSTROPHE, rt::pattern(rt::k(K + 60), &V::Int(2))?);
    rt::gset(n::G_MY_WORDS, rt::k(K + 61).clone());
    rt::gset(n::G_their_words, rt::def(&SIG_their_words, vec![], self::their_words));
    rt::gset(n::G_watch, rt::def(&SIG_watch, vec![], self::watch));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
