//! Generated from `bot/memory/earlier.py` by tools/py2rs.py.
//!
//! One check for what the conversation already holds: is there a line of theirs that carried it?
//!
//! Two things in this bot depend on the same question, and both used to answer it anew each time it
//! came up:
//!
//! * a reply that claims the person has not said something ("You haven't told me how old she is"),
//!   and
//! * a recall ask ("how old did i say she was", "what size did i say") that has to find the value
//!   in the turns behind it.
//!
//! The claim is the worse of the two. `shes 7 going on 8` was answered "Got it", and a turn later
//! "how old did i say she was" was answered "You haven't told me how old she is" - a flat
//! contradiction of the line above it. `mtl-26` gave `shes called jane and shes marrying tom` and
//! was later told "You haven't told me your sister's name". The reader for the slot had found
//! nothing, and nothing checked whether the chat held a word for it before saying it did not.
//!
//! So the check lives here, once: `carried()` answers "which of their lines has a value of this
//! kind", and `put_right()` is the one gate every store reply goes through - if the reply denies a
//! thing the chat says, the line is handed back instead of the denial. The kinds are data
//! (`KINDS`), so a new kind is a line here rather than a rule in each module.
//!
//! The subject matters only when the claim names one. "You haven't told me how old your daughter is"
//! has to find a line about the daughter; "how old did i say she was" is a pronoun, and a pronoun
//! points at the line just said, so the latest line of that kind is the one it means.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 314;
const K: u32 = 57046;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 25110;
    pub const G_pick: u32 = 25111;
    pub const G_MONTHS: u32 = 25112;
    pub const G_DAYS: u32 = 25113;
    pub const G_UNITS: u32 = 25114;
    pub const G_KINDS: u32 = 25115;
    pub const G_ASKS: u32 = 25116;
    pub const G_CLAIM: u32 = 25117;
    pub const G_VALUE_WORDS: u32 = 25118;
    pub const G_PRONOUNS: u32 = 25119;
    pub const G_STOP: u32 = 25120;
    pub const G__a_word: u32 = 25121;
    pub const G_HAND_BACK: u32 = 25122;
    pub const G__turns: u32 = 25123;
    pub const G_said_lines: u32 = 25124;
    pub const G_kind_of: u32 = 25125;
    pub const G_A_RATE: u32 = 25126;
    pub const G_A_TIMED_KIND: u32 = 25127;
    pub const G_carries: u32 = 25128;
    pub const G__about: u32 = 25129;
    pub const G__said_words: u32 = 25130;
    pub const G__mentions: u32 = 25131;
    pub const G_kinds_for: u32 = 25132;
    pub const G_carried: u32 = 25133;
    pub const G__pointing_back: u32 = 25134;
    pub const G_carried_alone: u32 = 25135;
    pub const G_hand_back: u32 = 25136;
    pub const G_a_claim: u32 = 25137;
    pub const G_RECALL: u32 = 25138;
    pub const G__values: u32 = 25139;
    pub const G__the_line_the_ask_names: u32 = 25140;
    pub const G_gives_the_named_value: u32 = 25141;
    pub const G_another_line_was_asked_for: u32 = 25142;
    pub const G_HAND_BACKS: u32 = 25143;
    pub const G_a_misquoted_line: u32 = 25144;
    pub const G_answer_for: u32 = 25145;
    pub const G_QUESTION: u32 = 25146;
    pub const G_THEIR_OWN_WORDS: u32 = 25147;
    pub const G_their_own_words: u32 = 25148;
    pub const G_NOT_A_RECALL_ASK: u32 = 25149;
    pub const G_NOT_A_PLAIN_ASK: u32 = 25150;
    pub const G_from_the_line: u32 = 25151;
    pub const G_put_right: u32 = 25152;
}


/// A word that can be the subject of a claim: not a pronoun, not a verb of saying, and not a
/// contraction ("haven't" is the claim itself, not a thing it is about).
pub fn _a_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    return Ok(V::Bool((!rt::contains(&rt::g(n::G_STOP), &v_word)? && !rt::contains(&rt::g(n::G_PRONOUNS), &v_word)? && !rt::contains(&rt::g(n::G_VALUE_WORDS), &v_word)? && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))? && !rt::contains(&v_word, rt::k(K + 0 /* ' */))?)));
}
static SIG__a_word: rt::Sig = rt::Sig { name: "_a_word", params: &["word"], positional: 1, vararg: false, kwarg: false };

pub fn _turns(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    v_turns = rt::get(&{ let o2 = v_memory.clone(); if rt::truthy(&o2) { o2 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* turns */))?;
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(V::list(vec![]));
    }
    return Ok(V::list({ let mut l3: Vec<V> = Vec::new();
    for x4 in rt::iter(&v_turns)? {
    let v_turn = x4;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l3.push(v_turn.clone());
    }
l3 }));
}
static SIG__turns: rt::Sig = rt::Sig { name: "_turns", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// What the person said, oldest first, as (turn number, line).
///
/// The turn being answered is not in `memory["turns"]` yet, so this is the conversation so far.
/// Numbered from one because that is how the deck and the person talk about turns.
///
/// A question of theirs is not a line that says anything: asked `do i have a brother` after
/// `do i have any brothers or sisters`, handing the question back is worse than the store's
/// honest "you haven't told me about a brother yet". So an ask they typed is skipped here -
/// the bot's reply to it is a line they can be answered from, not their own question.
pub fn said_lines(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_number = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    v_said = V::list(vec![]);
    'l6: for x5 in rt::iter(&rt::b(B::enumerate, &[self::_turns(&[v_memory.clone()])?, V::Int(1)], &[])?)? {
        let w7 = x5;
        let u7 = rt::unpack(&w7, 2)?;
        v_number = u7[0].clone();
        v_turn = u7[1].clone();
        v_line = rt::strip(&rt::str(&{ let o8 = rt::get(&v_turn, rt::k(K + 3 /* user */))?; if rt::truthy(&o8) { o8 } else { rt::k(K + 2 /*  */).clone() } }))?;
        if (!rt::truthy(&v_line) || rt::truthy(&rt::method(&rt::g(n::G_QUESTION), "match", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&v_line, "endswith", &[rt::k(K + 4 /* ? */).clone()], &[])?)) {
            continue 'l6;
        }
        let _ = rt::method(&v_said, "append", &[V::tuple(vec![v_number.clone(), v_line.clone()])], &[])?;
    }
    return Ok(v_said.clone());
}
static SIG_said_lines: rt::Sig = rt::Sig { name: "said_lines", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The kind of value this line asks for, or None.
///
/// Read off the ask, not the subject: "how old did i say she was" and "what size did i say" are
/// the same question about different values, and the reader below is the same for both.
pub fn kind_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_kind = V::Undef;
    v_low = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o9 = v_text.clone(); if rt::truthy(&o9) { o9 } else { rt::k(K + 2 /*  */).clone() } }))?, "replace", &[rt::k(K + 6 /* ’ */).clone(), rt::k(K + 0 /* ' */).clone()], &[])?)?], &[])?;
    if !rt::truthy(&v_low) {
        return Ok(V::None);
    }
    'l11: for x10 in rt::iter(&rt::g(n::G_ASKS))? {
        let w12 = x10;
        let u12 = rt::unpack(&w12, 2)?;
        v_pattern = u12[0].clone();
        v_kind = u12[1].clone();
        if rt::truthy(&rt::method(&v_pattern, "search", &[v_low.clone()], &[])?) {
            return Ok(v_kind.clone());
        }
    }
    return Ok(V::None);
}
static SIG_kind_of: rt::Sig = rt::Sig { name: "kind_of", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether this line holds a value of that kind.
pub fn carries(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_kind = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_pattern = V::Undef;
    let mut v_said = V::Undef;
    v_pattern = rt::get(&rt::g(n::G_KINDS), &{ let o13 = v_kind.clone(); if rt::truthy(&o13) { o13 } else { rt::k(K + 2 /*  */).clone() } })?;
    if !rt::truthy(&v_pattern) {
        return Ok(V::Bool(false));
    }
    v_said = rt::str(&{ let o14 = v_line.clone(); if rt::truthy(&o14) { o14 } else { rt::k(K + 2 /*  */).clone() } });
    if rt::contains(&rt::g(n::G_A_TIMED_KIND), &v_kind)? {
        v_said = rt::method(&rt::g(n::G_A_RATE), "sub", &[rt::k(K + 5 /*   */).clone(), v_said.clone()], &[])?;
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&v_pattern, "search", &[v_said.clone()], &[])?)));
}
static SIG_carries: rt::Sig = rt::Sig { name: "carries", params: &["kind", "line"], positional: 2, vararg: false, kwarg: false };

/// The words a claim names as its subject, none of them pronouns.
pub fn _about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::b(B::re_findall, &[rt::k(K + 7 /* [a-z']+ */).clone(), rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o15 = v_text.clone(); if rt::truthy(&o15) { o15 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?], &[])?;
    return Ok(V::list({ let mut l16: Vec<V> = Vec::new();
    for x17 in rt::iter(&v_words)? {
    let v_word = x17;
    if !rt::truthy(&self::_a_word(&[v_word.clone()])?) { continue; }
    l16.push(v_word.clone());
    }
l16 }));
}
static SIG__about: rt::Sig = rt::Sig { name: "_about", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The words of a line that could name the thing it is about, longest first.
pub fn _said_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_out = V::Undef;
    let mut v_word = V::Undef;
    v_words = rt::b(B::re_findall, &[rt::k(K + 7 /* [a-z']+ */).clone(), rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o18 = v_text.clone(); if rt::truthy(&o18) { o18 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?], &[])?;
    v_out = V::list(vec![]);
    'l20: for x19 in rt::iter(&v_words)? {
        v_word = x19;
        if (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(1))? && !rt::contains(&rt::g(n::G_STOP), &v_word)? && !rt::contains(&rt::g(n::G_PRONOUNS), &v_word)? && !rt::contains(&rt::g(n::G_VALUE_WORDS), &v_word)? && !rt::contains(&v_word, rt::k(K + 0 /* ' */))? && !rt::contains(&v_out, &v_word)?) {
            let _ = rt::method(&v_out, "append", &[v_word.clone()], &[])?;
        }
    }
    return Ok(v_out.clone());
}
static SIG__said_words: rt::Sig = rt::Sig { name: "_said_words", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether the line mentions any of these words, in any of its forms.
///
/// "how often did i say i go" has to find "im going three times a week", so a plural, a
/// possessive and the -ing and -ed forms all count as the word itself. The word has to start a
/// new word, so "go" does not find "dog", and "a dog walk every day" is not about the gym.
pub fn _mentions(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_low = V::Undef;
    let mut v_word = V::Undef;
    v_low = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o21 = v_line.clone(); if rt::truthy(&o21) { o21 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?;
    'l23: for x22 in rt::iter(&v_words)? {
        v_word = x22;
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 8 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 9 /* (?:s|es|'s|ing|ed)?\\b */))?, v_low.clone()], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__mentions: rt::Sig = rt::Sig { name: "_mentions", params: &["line", "words"], positional: 2, vararg: false, kwarg: false };

/// The kinds a value asked for could be in, the likeliest first.
///
/// "how much" is a sum far more often than an amount, but it is an amount when the chat said the
/// thing in grams or litres: "i usually do 500g of mince for 4" then "and how much mince was that"
/// was handed the search hedge while the 500g was two turns up. A weight or a volume is a size,
/// so the money kind is followed by the size kind and nothing else changes.
pub fn kinds_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_kind = a[0].clone();
    let mut v_ask = a[1].clone();
    if (rt::eq_str(&v_kind, "money") && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 11 /* \\bhow much\\b */).clone(), rt::str(&{ let o24 = v_ask.clone(); if rt::truthy(&o24) { o24 } else { rt::k(K + 2 /*  */).clone() } }), V::Int(2)], &[])?)) {
        return Ok(rt::k(K + 12).clone());
    }
    return Ok(V::tuple(vec![v_kind.clone()]));
}
static SIG_kinds_for: rt::Sig = rt::Sig { name: "kinds_for", params: &["kind", "ask"], positional: 2, vararg: false, kwarg: false };

/// The latest line of theirs that carried a value of this kind, or None.
///
/// `about` is the subject a claim named: a line has to mention it, else nothing of that kind
/// counts. `prefer` is what the ask itself named ("what size did i say the chicken was" is about
/// the chicken): a line that says one of those words wins over one that only carries the value,
/// so a chat that has said both "three times a week" and "every day" answers the gym question
/// with the gym line. `after` leaves out the lines before a turn, which is how a pronoun is
/// followed back to what it points at.
pub fn carried(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_kind = a[1].clone();
    let mut v_about = a[2].clone();
    let mut v_window = a[3].clone();
    let mut v_prefer = a[4].clone();
    let mut v_after = a[5].clone();
    let mut v_lines = V::Undef;
    let mut v_hits = V::Undef;
    let mut v_number = V::Undef;
    let mut v_line = V::Undef;
    let mut v_best = V::Undef;
    let mut v_best_number = V::Undef;
    let mut v_best_line = V::Undef;
    let mut v_score = V::Undef;
    v_lines = self::said_lines(&[v_memory.clone()])?;
    if rt::truthy(&v_window) {
        v_lines = rt::slice(&v_lines, &rt::neg(&v_window)?, &V::None, &V::None)?;
    }
    if rt::truthy(&v_after) {
        v_lines = V::list({ let mut l25: Vec<V> = Vec::new();
        for x26 in rt::iter(&v_lines)? {
        let v_pair = x26;
        if !rt::gt(&rt::index(&v_pair, &V::Int(0))?, &v_after)? { continue; }
        l25.push(v_pair.clone());
        }
l25 });
    }
    v_hits = V::list({ let mut l27: Vec<V> = Vec::new();
    for x28 in rt::iter(&v_lines)? {
    let u29 = rt::unpack(&x28, 2)?;
    let v_number = u29[0].clone();
    let v_line = u29[1].clone();
    if !rt::truthy(&self::carries(&[v_kind.clone(), v_line.clone()])?) { continue; }
    l27.push(V::tuple(vec![v_number.clone(), v_line.clone()]));
    }
l27 });
    if !rt::truthy(&v_hits) {
        return Ok(V::None);
    }
    if rt::truthy(&v_about) {
        'l31: for x30 in rt::iter(&rt::b(B::reversed, &[v_hits.clone()], &[])?)? {
            let w32 = x30;
            let u32 = rt::unpack(&w32, 2)?;
            v_number = u32[0].clone();
            v_line = u32[1].clone();
            if rt::truthy(&self::_mentions(&[v_line.clone(), v_about.clone()])?) {
                return Ok(V::tuple(vec![v_number.clone(), v_line.clone()]));
            }
        }
    }
    if rt::truthy(&v_prefer) {
        let p33_0 = V::Int(0);
        let p33_1 = V::None;
        let p33_2 = V::None;
        v_best = p33_0;
        v_best_number = p33_1;
        v_best_line = p33_2;
        'l35: for x34 in rt::iter(&v_hits)? {
            let w36 = x34;
            let u36 = rt::unpack(&w36, 2)?;
            v_number = u36[0].clone();
            v_line = u36[1].clone();
            v_score = rt::b(B::sum, &[rt::generator({ let mut l37: Vec<V> = Vec::new();
            for x38 in rt::iter(&v_prefer)? {
            let v_word = x38;
            if !rt::truthy(&self::_mentions(&[v_line.clone(), V::tuple(vec![v_word.clone()])])?) { continue; }
            l37.push(V::Int(1));
            }
l37 })], &[])?;
            if rt::ge(&v_score, &v_best)? {
                let p39_0 = v_score.clone();
                let p39_1 = v_number.clone();
                let p39_2 = v_line.clone();
                v_best = p39_0;
                v_best_number = p39_1;
                v_best_line = p39_2;
            }
        }
        if rt::truthy(&v_best) {
            return Ok(V::tuple(vec![v_best_number.clone(), v_best_line.clone()]));
        }
    }
    if rt::truthy(&v_about) {
        return Ok(V::None);
    }
    return Ok(rt::index(&v_hits, &V::Int(-1))?);
}
static SIG_carried: rt::Sig = rt::Sig { name: "carried", params: &["memory", "kind", "about", "window", "prefer", "after"], positional: 6, vararg: false, kwarg: false };

/// Whether a line of the chat names what the ask names, so the ask is pointing at it.
///
/// "back to the bedroom, what size was it again" names the bedroom and the chat has the bedroom,
/// so the one size line in the chat is what it means. "and remind me where we said wed stay"
/// names staying and the chat never said it, so the one place line in the chat is not that.
pub fn _pointing_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_about = a[1].clone();
    if !rt::truthy(&v_about) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r40 = false;
    'g40: for x41 in rt::iter(&self::said_lines(&[v_memory.clone()])?)? {
    let u42 = rt::unpack(&x41, 2)?;
    let v__ = u42[0].clone();
    let v_line = u42[1].clone();
    if rt::truthy(&self::_mentions(&[v_line.clone(), v_about.clone()])?) { r40 = true; break 'g40; }
    }
r40 }));
}
static SIG__pointing_back: rt::Sig = rt::Sig { name: "_pointing_back", params: &["memory", "about"], positional: 2, vararg: false, kwarg: false };

/// The one line of the chat that carries a value of this kind, when there is exactly one.
///
/// A chat that has said one size and nothing else has answered "what size was it again" whatever
/// the ask calls the thing - the wallpaper chat's "back to the bedroom, what size was it again" is
/// about the 3 metres by 4 it gave a few turns before. Two values of the kind and there is nothing
/// to hand back, so nothing is guessed.
pub fn carried_alone(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_kind = a[1].clone();
    let mut v_hits = V::Undef;
    v_hits = V::list({ let mut l43: Vec<V> = Vec::new();
    for x44 in rt::iter(&self::said_lines(&[v_memory.clone()])?)? {
    let u45 = rt::unpack(&x44, 2)?;
    let v__ = u45[0].clone();
    let v_line = u45[1].clone();
    if !rt::truthy(&self::carries(&[v_kind.clone(), v_line.clone()])?) { continue; }
    l43.push(v_line.clone());
    }
l43 });
    return Ok(if rt::eq(&V::int(rt::len(&v_hits)?), &V::Int(1)) { rt::index(&v_hits, &V::Int(0))? } else { V::None });
}
static SIG_carried_alone: rt::Sig = rt::Sig { name: "carried_alone", params: &["memory", "kind"], positional: 2, vararg: false, kwarg: false };

/// Their own line, quoted, in the plainest words there are for it.
pub fn hand_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_text = a[2].clone();
    let mut v_low = V::Undef;
    v_low = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::str(&{ let o46 = v_line.clone(); if rt::truthy(&o46) { o46 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_low) {
        return Ok(V::None);
    }
    return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_HAND_BACK), { let o48 = v_memory.clone(); if rt::truthy(&o48) { o48 } else { V::dict(rt::Dict::default()) } }, rt::add(&rt::add(&v_low, rt::k(K + 5 /*   */))?, &rt::str(&{ let o49 = v_text.clone(); if rt::truthy(&o49) { o49 } else { rt::k(K + 2 /*  */).clone() } }))?])?, "format", &[], &[("line", v_low.clone())])?);
}
static SIG_hand_back: rt::Sig = rt::Sig { name: "hand_back", params: &["line", "memory", "text"], positional: 3, vararg: false, kwarg: false };

/// The part of a reply that claims the person never said something, or None.
pub fn a_claim(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_found = V::Undef;
    v_found = rt::method(&rt::g(n::G_CLAIM), "search", &[rt::str(&{ let o50 = v_reply.clone(); if rt::truthy(&o50) { o50 } else { rt::k(K + 2 /*  */).clone() } })], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    return Ok(rt::slice(&rt::str(&v_reply), &rt::method(&v_found, "start", &[], &[])?, &V::None, &V::None)?);
}
static SIG_a_claim: rt::Sig = rt::Sig { name: "a_claim", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// The values of a kind one line carries, as plain words, for telling two lines apart.
pub fn _values(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_kind = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_pattern = V::Undef;
    let mut v_low = V::Undef;
    let mut v_out = V::Undef;
    let mut v_match = V::Undef;
    let mut v_piece = V::Undef;
    v_pattern = rt::get(&rt::g(n::G_KINDS), &rt::str(&{ let o51 = v_kind.clone(); if rt::truthy(&o51) { o51 } else { rt::k(K + 2 /*  */).clone() } }))?;
    if rt::is_none(&v_pattern) {
        return Ok(rt::b(B::set, &[], &[])?);
    }
    v_low = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o52 = v_text.clone(); if rt::truthy(&o52) { o52 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?;
    v_out = rt::b(B::set, &[], &[])?;
    'l54: for x53 in rt::iter(&rt::method(&v_pattern, "finditer", &[v_low.clone()], &[])?)? {
        v_match = x53;
        v_piece = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::b(B::re_sub, &[rt::k(K + 13 /* [^a-z0-9. ] */).clone(), rt::k(K + 5 /*   */).clone(), rt::method(&v_match, "group", &[V::Int(0)], &[])?], &[])?)?], &[])?;
        if rt::truthy(&v_piece) {
            let _ = rt::method(&v_out, "add", &[v_piece.clone()], &[])?;
        }
    }
    return Ok(v_out.clone());
}
static SIG__values: rt::Sig = rt::Sig { name: "_values", params: &["kind", "text"], positional: 2, vararg: false, kwarg: false };

/// The line a recall ask means, when it names the thing that line is about.
///
/// `how often did i say i go` names the gym, so the dog walk said after it is not the line meant.
/// Only an ask about their own words or habit can name a line this way; every other line is the
/// store's to answer as it likes, and None says so.
pub fn _the_line_the_ask_names(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_low = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_named = V::Undef;
    v_low = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o55 = v_text.clone(); if rt::truthy(&o55) { o55 } else { rt::k(K + 2 /*  */).clone() } }))?, "replace", &[rt::k(K + 6 /* ’ */).clone(), rt::k(K + 0 /* ' */).clone()], &[])?)?], &[])?;
    if !(rt::truthy(&rt::method(&rt::g(n::G_RECALL), "search", &[v_low.clone()], &[])?) || rt::truthy(&self::their_own_words(&[v_low.clone()])?)) {
        return Ok(rt::k(K + 14).clone());
    }
    v_kind = self::kind_of(&[v_low.clone()])?;
    v_named = self::_said_words(&[v_low.clone()])?;
    if (!rt::truthy(&v_kind) || !rt::truthy(&v_named)) {
        return Ok(V::tuple(vec![V::None, v_named.clone(), V::None]));
    }
    return Ok(V::tuple(vec![v_kind.clone(), v_named.clone(), self::carried(&[v_memory.clone(), v_kind.clone(), rt::k(K + 15).clone(), V::None, v_named.clone(), V::Int(0)])?]));
}
static SIG__the_line_the_ask_names: rt::Sig = rt::Sig { name: "_the_line_the_ask_names", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the reply gives the value of the line the ask names, not another line's value.
pub fn gives_the_named_value(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_reply = a[2].clone();
    let mut v_kind = V::Undef;
    let mut v_named = V::Undef;
    let mut v_found = V::Undef;
    let w56 = self::_the_line_the_ask_names(&[v_text.clone(), v_memory.clone()])?;
    let u56 = rt::unpack(&w56, 3)?;
    v_kind = u56[0].clone();
    v_named = u56[1].clone();
    v_found = u56[2].clone();
    if !rt::truthy(&v_found) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::meets(&self::_values(&[v_kind.clone(), v_reply.clone()])?, &self::_values(&[v_kind.clone(), rt::index(&v_found, &V::Int(1))?])?)?));
}
static SIG_gives_the_named_value: rt::Sig = rt::Sig { name: "gives_the_named_value", params: &["text", "memory", "reply"], positional: 3, vararg: false, kwarg: false };

/// True when a recall ask that names something was answered from a different line.
///
/// A recall ask says which line it means: `how often did i say i go` is about the gym, not about
/// the dog walk said after it. The store answered that line with "You also walk the dog every
/// day." - a line of the right kind, and not the one the ask named - so a reply that hands back
/// the line the ask names is the answer to the question that was asked. A reply that gives the
/// value the named line gives is answering from that line, however few of its words it repeats:
/// `and when does he start again` was answered "In September." and that is the same September.
pub fn another_line_was_asked_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_reply = a[2].clone();
    let mut v_kind = V::Undef;
    let mut v_named = V::Undef;
    let mut v_found = V::Undef;
    let w57 = self::_the_line_the_ask_names(&[v_text.clone(), v_memory.clone()])?;
    let u57 = rt::unpack(&w57, 3)?;
    v_kind = u57[0].clone();
    v_named = u57[1].clone();
    v_found = u57[2].clone();
    if !rt::truthy(&v_found) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_mentions(&[rt::str(&{ let o58 = v_reply.clone(); if rt::truthy(&o58) { o58 } else { rt::k(K + 2 /*  */).clone() } }), v_named.clone()])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&self::gives_the_named_value(&[v_text.clone(), v_memory.clone(), v_reply.clone()])?)));
}
static SIG_another_line_was_asked_for: rt::Sig = rt::Sig { name: "another_line_was_asked_for", params: &["text", "memory", "reply"], positional: 3, vararg: false, kwarg: false };

/// The line to hand back when the reply quotes a line that does not carry what was asked.
///
/// `what day did i say my appointment was` was answered "You said: "i finally got my hospital
/// appointment through"" - a real line of theirs, quoted back, with no day in it at all, while
/// `its on the 12th of march at half nine` sat two turns up. A quotation is only an answer when
/// the line it quotes carries the kind of value the ask is asking about; when another line does,
/// that line is the answer and this returns it.
pub fn a_misquoted_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_ask = a[2].clone();
    let mut v_text = V::Undef;
    let mut v_quoted = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_found = V::Undef;
    v_text = rt::str(&{ let o59 = v_reply.clone(); if rt::truthy(&o59) { o59 } else { rt::k(K + 2 /*  */).clone() } });
    if !rt::truthy(&rt::method(&rt::g(n::G_HAND_BACKS), "match", &[v_text.clone()], &[])?) {
        return Ok(V::None);
    }
    v_quoted = rt::b(B::re_search, &[rt::k(K + 16 /* \"([^\"]{2,300})\" */).clone(), v_text.clone()], &[])?;
    v_kind = self::kind_of(&[v_ask.clone()])?;
    if (!rt::truthy(&v_quoted) || !rt::truthy(&v_kind)) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_values(&[v_kind.clone(), rt::method(&v_quoted, "group", &[V::Int(1)], &[])?])?) {
        return Ok(V::None);
    }
    v_found = self::carried(&[v_memory.clone(), v_kind.clone(), rt::default(n::G_carried, 2), V::None, rt::default(n::G_carried, 4), V::Int(0)])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    if rt::eq(&rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::index(&v_found, &V::Int(1))?)?)?], &[])?, &rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::method(&v_quoted, "group", &[V::Int(1)], &[])?)?)?], &[])?) {
        return Ok(V::None);
    }
    return Ok(self::hand_back(&[rt::index(&v_found, &V::Int(1))?, v_memory.clone(), { let o60 = self::a_claim(&[v_text.clone()])?; if rt::truthy(&o60) { o60 } else { rt::k(K + 2 /*  */).clone() } }])?);
}
static SIG_a_misquoted_line: rt::Sig = rt::Sig { name: "a_misquoted_line", params: &["reply", "memory", "ask"], positional: 3, vararg: false, kwarg: false };

/// A recall ask nothing else answered: their own line, handed back, when it carries the value.
///
/// "what size did i say", "when did i say we fly" and "how often did i say i go" were handed to
/// the search hedge while the size, the date and the number of times were in the line above.
/// This is the same check as `put_right`, asked from the other side: the kind comes from the ask,
/// and the line comes from the chat.
pub fn answer_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_low = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_about = V::Undef;
    let mut v_named = V::Undef;
    let mut v_found = V::Undef;
    let mut v_alone = V::Undef;
    v_low = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o61 = v_text.clone(); if rt::truthy(&o61) { o61 } else { rt::k(K + 2 /*  */).clone() } }))?, "replace", &[rt::k(K + 6 /* ’ */).clone(), rt::k(K + 0 /* ' */).clone()], &[])?)?], &[])?;
    if (!rt::truthy(&v_low) || !rt::truthy(&rt::method(&rt::g(n::G_RECALL), "search", &[v_low.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_kind = self::kind_of(&[v_low.clone()])?;
    if !rt::truthy(&v_kind) {
        return Ok(V::None);
    }
    v_about = self::_about(&[v_low.clone()])?;
    v_named = self::_said_words(&[v_low.clone()])?;
    v_found = if rt::truthy(&v_about) { self::carried(&[v_memory.clone(), v_kind.clone(), v_about.clone(), V::None, rt::default(n::G_carried, 4), V::Int(0)])? } else { { let o62 = self::carried(&[v_memory.clone(), v_kind.clone(), rt::k(K + 15).clone(), V::None, v_named.clone(), V::Int(0)])?; if rt::truthy(&o62) { o62 } else { if rt::truthy(&v_named) { V::None } else { self::carried(&[v_memory.clone(), v_kind.clone(), rt::k(K + 15).clone(), V::Int(3), rt::default(n::G_carried, 4), V::Int(0)])? } } } };
    if (!rt::truthy(&v_found) && (!rt::truthy(&v_named) || rt::truthy(&self::_pointing_back(&[v_memory.clone(), v_about.clone()])?))) {
        v_alone = self::carried_alone(&[v_memory.clone(), v_kind.clone()])?;
        v_found = if rt::truthy(&v_alone) { V::tuple(vec![V::int(rt::len(&self::said_lines(&[v_memory.clone()])?)?), v_alone.clone()]) } else { V::None };
    }
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    return Ok(self::hand_back(&[rt::index(&v_found, &V::Int(1))?, v_memory.clone(), v_low.clone()])?);
}
static SIG_answer_for: rt::Sig = rt::Sig { name: "answer_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the ask is about something the person themselves said or does.
pub fn their_own_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_THEIR_OWN_WORDS), "search", &[rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o63 = v_text.clone(); if rt::truthy(&o63) { o63 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?], &[])?)));
}
static SIG_their_own_words: rt::Sig = rt::Sig { name: "their_own_words", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The answer a line of theirs holds for this question, when nothing else had one.
///
/// `remind me how old she is` and `how old is she`, two turns after "shes 7 going on 8", were both
/// handed the search hedge: the store's slot reader files an age only when it is told whose it is
/// ("my daughter is 6"), and nothing read the figure that was on the screen. The kind is read
/// from the question and the line from the chat, exactly as `answer_for` does it; the difference
/// is only that no recall cue is needed, because the caller has already found that nothing else
/// answered.
pub fn from_the_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_low = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_about = V::Undef;
    let mut v_named = V::Undef;
    let mut v_found = V::Undef;
    let mut v_alone = V::Undef;
    v_low = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o64 = v_text.clone(); if rt::truthy(&o64) { o64 } else { rt::k(K + 2 /*  */).clone() } }))?, "replace", &[rt::k(K + 6 /* ’ */).clone(), rt::k(K + 0 /* ' */).clone()], &[])?)?], &[])?;
    if (!rt::truthy(&v_low) || !rt::truthy(&rt::method(&rt::g(n::G_QUESTION), "match", &[v_low.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_kind = self::kind_of(&[v_low.clone()])?;
    if (!rt::truthy(&v_kind) || rt::contains(&rt::g(n::G_NOT_A_PLAIN_ASK), &v_kind)?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_NOT_A_RECALL_ASK), "search", &[v_low.clone()], &[])?) {
        return Ok(V::None);
    }
    v_about = self::_about(&[v_low.clone()])?;
    v_named = self::_said_words(&[v_low.clone()])?;
    v_found = V::None;
    'l66: for x65 in rt::iter(&self::kinds_for(&[v_kind.clone(), v_low.clone()])?)? {
        v_kind = x65;
        v_found = if rt::truthy(&v_about) { self::carried(&[v_memory.clone(), v_kind.clone(), v_about.clone(), V::None, rt::default(n::G_carried, 4), V::Int(0)])? } else { { let o67 = self::carried(&[v_memory.clone(), v_kind.clone(), rt::k(K + 15).clone(), V::None, v_named.clone(), V::Int(0)])?; if rt::truthy(&o67) { o67 } else { if rt::truthy(&v_named) { V::None } else { self::carried(&[v_memory.clone(), v_kind.clone(), rt::k(K + 15).clone(), V::Int(3), rt::default(n::G_carried, 4), V::Int(0)])? } } } };
        if rt::truthy(&v_found) {
            break 'l66;
        }
        if (!rt::truthy(&v_named) || rt::truthy(&self::_pointing_back(&[v_memory.clone(), v_about.clone()])?)) {
            v_alone = self::carried_alone(&[v_memory.clone(), v_kind.clone()])?;
            v_found = if rt::truthy(&v_alone) { V::tuple(vec![V::int(rt::len(&self::said_lines(&[v_memory.clone()])?)?), v_alone.clone()]) } else { V::None };
            if rt::truthy(&v_found) {
                break 'l66;
            }
        }
    }
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    return Ok(self::hand_back(&[rt::index(&v_found, &V::Int(1))?, v_memory.clone(), v_low.clone()])?);
}
static SIG_from_the_line: rt::Sig = rt::Sig { name: "from_the_line", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The reply with a false claim of not knowing replaced by their own line, or None.
///
/// One gate, and it is the whole rule: a reply may say the bot does not know a thing only if no
/// line of theirs carries it. When one does, the line is handed back - it cannot contradict the
/// conversation, and it is the answer they asked for. A claim with nothing behind it in the
/// chat is left exactly as it was, because then it is true.
pub fn put_right(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_ask = a[2].clone();
    let mut v_claim = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_kinds = V::Undef;
    let mut v_named = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_named_here = V::Undef;
    let mut v_window = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_found = V::Undef;
    let mut v_introduced = V::Undef;
    let mut v_number = V::Undef;
    let mut v_line = V::Undef;
    v_claim = self::a_claim(&[v_reply.clone()])?;
    if !rt::truthy(&v_claim) {
        return Ok(V::None);
    }
    v_asked = { let o68 = self::kind_of(&[v_claim.clone()])?; if rt::truthy(&o68) { o68 } else { self::kind_of(&[v_ask.clone()])? } };
    v_kinds = if rt::truthy(&v_asked) { V::tuple(vec![v_asked.clone()]) } else { rt::k(K + 17).clone() };
    v_named = self::_about(&[v_claim.clone()])?;
    v_subject = { let o69 = v_named.clone(); if rt::truthy(&o69) { o69 } else { self::_about(&[v_ask.clone()])? } };
    v_named_here = { let o71 = V::Bool(rt::truthy(&v_named)); if !rt::truthy(&o71) { o71 } else { self::_mentions(&[rt::str(&{ let o70 = v_ask.clone(); if rt::truthy(&o70) { o70 } else { rt::k(K + 2 /*  */).clone() } }), v_named.clone()])? } };
    v_window = if rt::truthy(&v_subject) { V::None } else { V::Int(3) };
    'l73: for x72 in rt::iter(&v_kinds)? {
        v_kind = x72;
        v_found = self::carried(&[v_memory.clone(), v_kind.clone(), v_subject.clone(), v_window.clone(), rt::default(n::G_carried, 4), V::Int(0)])?;
        if rt::truthy(&v_found) {
            return Ok(self::hand_back(&[rt::index(&v_found, &V::Int(1))?, v_memory.clone(), v_claim.clone()])?);
        }
        if (rt::truthy(&v_subject) && !rt::truthy(&v_named)) {
            v_found = self::carried(&[v_memory.clone(), v_kind.clone(), rt::k(K + 15).clone(), V::Int(3), rt::default(n::G_carried, 4), V::Int(0)])?;
            if rt::truthy(&v_found) {
                return Ok(self::hand_back(&[rt::index(&v_found, &V::Int(1))?, v_memory.clone(), v_claim.clone()])?);
            }
        } else {
            if rt::truthy(&v_named) {
                v_introduced = V::list({ let mut l74: Vec<V> = Vec::new();
                for x75 in rt::iter(&self::said_lines(&[v_memory.clone()])?)? {
                let u76 = rt::unpack(&x75, 2)?;
                let v_number = u76[0].clone();
                let v_line = u76[1].clone();
                if !rt::truthy(&self::_mentions(&[v_line.clone(), v_named.clone()])?) { continue; }
                l74.push(v_number.clone());
                }
l74 });
                v_found = self::carried(&[v_memory.clone(), v_kind.clone(), rt::k(K + 18).clone(), V::None, rt::default(n::G_carried, 4), if rt::truthy(&v_named_here) { rt::b(B::max, &[{ let o77 = v_introduced.clone(); if rt::truthy(&o77) { o77 } else { V::list(vec![V::Int(0)]) } }], &[])? } else { V::Int(0) }])?;
                if rt::truthy(&v_found) {
                    return Ok(self::hand_back(&[rt::index(&v_found, &V::Int(1))?, v_memory.clone(), v_claim.clone()])?);
                }
            }
        }
    }
    if (rt::truthy(&v_named) && !rt::truthy(&v_asked)) {
        'l79: for x78 in rt::iter(&rt::b(B::reversed, &[self::said_lines(&[v_memory.clone()])?], &[])?)? {
            let w80 = x78;
            let u80 = rt::unpack(&w80, 2)?;
            v_number = u80[0].clone();
            v_line = u80[1].clone();
            if rt::truthy(&self::_mentions(&[v_line.clone(), v_named.clone()])?) {
                return Ok(self::hand_back(&[v_line.clone(), v_memory.clone(), v_claim.clone()])?);
            }
        }
    }
    return Ok(V::None);
}
static SIG_put_right: rt::Sig = rt::Sig { name: "put_right", params: &["reply", "memory", "ask"], positional: 3, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_MONTHS, rt::k(K + 19).clone());
    rt::gset(n::G_DAYS, rt::k(K + 20).clone());
    rt::gset(n::G_UNITS, rt::k(K + 21).clone());
    rt::gset(n::G_KINDS, { let mut d81 = rt::Dict::default();
rt::dict_put(&mut d81, rt::k(K + 22 /* age */).clone(), rt::pattern(rt::k(K + 23), &V::Int(2))?)?;
rt::dict_put(&mut d81, rt::k(K + 24 /* name */).clone(), rt::pattern(rt::k(K + 25 /* \\b(?:called|named|calls|name(?:'s| is| was)?)\\s+[a-z] */), &V::Int(2))?)?;
rt::dict_put(&mut d81, rt::k(K + 26 /* when */).clone(), rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 27 /* \\b(?: */), &rt::g_checked(n::G_MONTHS, "MONTHS")?)?, rt::k(K + 28 /* | */))?, &rt::g_checked(n::G_DAYS, "DAYS")?)?, rt::k(K + 29))?, &V::Int(2))?)?;
rt::dict_put(&mut d81, rt::k(K + 30 /* size */).clone(), rt::pattern(&rt::add(&rt::add(rt::k(K + 31 /* \\b(?:\\d+(?:\\.\\d+)?\\s*(?: */), &rt::g_checked(n::G_UNITS, "UNITS")?)?, rt::k(K + 32 /* )|size\\s+\\d+|\\d+\\s*(?:by|x)\\s*\\d+) */))?, &V::Int(2))?)?;
rt::dict_put(&mut d81, rt::k(K + 33 /* often */).clone(), rt::pattern(rt::k(K + 34), &V::Int(2))?)?;
rt::dict_put(&mut d81, rt::k(K + 10 /* money */).clone(), rt::pattern(rt::k(K + 35), &V::Int(2))?)?;
rt::dict_put(&mut d81, rt::k(K + 36 /* duration */).clone(), rt::pattern(rt::k(K + 37), &V::Int(2))?)?;
rt::dict_put(&mut d81, rt::k(K + 38 /* count */).clone(), rt::pattern(rt::k(K + 39), &V::Int(2))?)?;
rt::dict_put(&mut d81, rt::k(K + 40 /* place */).clone(), rt::pattern(rt::k(K + 41 /* \\b(?:in|at|to|from|live|living|moved)\\s+[A-Za-z][a-z]{2,} */), &V::Int(2))?)?;
V::dict(d81) });
    rt::gset(n::G_ASKS, V::tuple(vec![V::tuple(vec![rt::pattern(rt::k(K + 42 /* \\bhow old\\b|\\bage\\b|\\bhow many years\\b */), &V::Int(0))?, rt::k(K + 22 /* age */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 43), &V::Int(0))?, rt::k(K + 24 /* name */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 44), &V::Int(0))?, rt::k(K + 26 /* when */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 45 /* \\bhow often\\b|\\bhow many times\\b */), &V::Int(0))?, rt::k(K + 33 /* often */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 46), &V::Int(0))?, rt::k(K + 30 /* size */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 47), &V::Int(0))?, rt::k(K + 10 /* money */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 48), &V::Int(0))?, rt::k(K + 36 /* duration */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 49 /* \\bhow many\\b|\\bhow many of\\b */), &V::Int(0))?, rt::k(K + 38 /* count */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 50 /* \\bwhere\\b */), &V::Int(0))?, rt::k(K + 40 /* place */).clone()])]));
    rt::gset(n::G_CLAIM, rt::pattern(rt::k(K + 51), &V::Int(2))?);
    rt::gset(n::G_VALUE_WORDS, rt::b(B::frozenset, &[rt::k(K + 52).clone()], &[])?);
    rt::gset(n::G_PRONOUNS, rt::b(B::frozenset, &[rt::k(K + 53).clone()], &[])?);
    rt::gset(n::G_STOP, rt::b(B::frozenset, &[rt::k(K + 54).clone()], &[])?);
    rt::gset(n::G__a_word, rt::def(&SIG__a_word, vec![], self::_a_word));
    rt::gset(n::G_HAND_BACK, rt::k(K + 55).clone());
    rt::gset(n::G__turns, rt::def(&SIG__turns, vec![], self::_turns));
    rt::gset(n::G_said_lines, rt::def(&SIG_said_lines, vec![], self::said_lines));
    rt::gset(n::G_kind_of, rt::def(&SIG_kind_of, vec![], self::kind_of));
    rt::gset(n::G_A_RATE, rt::pattern(rt::k(K + 56), &V::Int(2))?);
    rt::gset(n::G_A_TIMED_KIND, rt::k(K + 57).clone());
    rt::gset(n::G_carries, rt::def(&SIG_carries, vec![], self::carries));
    rt::gset(n::G__about, rt::def(&SIG__about, vec![], self::_about));
    rt::gset(n::G__said_words, rt::def(&SIG__said_words, vec![], self::_said_words));
    rt::gset(n::G__mentions, rt::def(&SIG__mentions, vec![], self::_mentions));
    rt::gset(n::G_kinds_for, rt::def(&SIG_kinds_for, vec![], self::kinds_for));
    rt::gset(n::G_carried, rt::def(&SIG_carried, vec![V::Undef, V::Undef, rt::k(K + 15).clone(), V::None, rt::k(K + 15).clone(), V::Int(0)], self::carried));
    rt::gset(n::G__pointing_back, rt::def(&SIG__pointing_back, vec![], self::_pointing_back));
    rt::gset(n::G_carried_alone, rt::def(&SIG_carried_alone, vec![], self::carried_alone));
    rt::gset(n::G_hand_back, rt::def(&SIG_hand_back, vec![V::Undef, V::None, rt::k(K + 2 /*  */).clone()], self::hand_back));
    rt::gset(n::G_a_claim, rt::def(&SIG_a_claim, vec![], self::a_claim));
    rt::gset(n::G_RECALL, rt::pattern(rt::k(K + 58), &V::Int(2))?);
    rt::gset(n::G__values, rt::def(&SIG__values, vec![], self::_values));
    rt::gset(n::G__the_line_the_ask_names, rt::def(&SIG__the_line_the_ask_names, vec![], self::_the_line_the_ask_names));
    rt::gset(n::G_gives_the_named_value, rt::def(&SIG_gives_the_named_value, vec![], self::gives_the_named_value));
    rt::gset(n::G_another_line_was_asked_for, rt::def(&SIG_another_line_was_asked_for, vec![], self::another_line_was_asked_for));
    rt::gset(n::G_HAND_BACKS, rt::pattern(rt::k(K + 59 /* ^(?:You said|That one you did say|You told me)\\b */), &V::Int(2))?);
    rt::gset(n::G_a_misquoted_line, rt::def(&SIG_a_misquoted_line, vec![V::Undef, V::Undef, rt::k(K + 2 /*  */).clone()], self::a_misquoted_line));
    rt::gset(n::G_answer_for, rt::def(&SIG_answer_for, vec![], self::answer_for));
    rt::gset(n::G_QUESTION, rt::pattern(rt::k(K + 60), &V::Int(2))?);
    rt::gset(n::G_THEIR_OWN_WORDS, rt::pattern(rt::k(K + 61), &V::Int(2))?);
    rt::gset(n::G_their_own_words, rt::def(&SIG_their_own_words, vec![], self::their_own_words));
    rt::gset(n::G_NOT_A_RECALL_ASK, rt::pattern(rt::k(K + 62), &V::Int(2))?);
    rt::gset(n::G_NOT_A_PLAIN_ASK, rt::k(K + 63).clone());
    rt::gset(n::G_from_the_line, rt::def(&SIG_from_the_line, vec![], self::from_the_line));
    rt::gset(n::G_put_right, rt::def(&SIG_put_right, vec![V::Undef, V::Undef, rt::k(K + 2 /*  */).clone()], self::put_right));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
