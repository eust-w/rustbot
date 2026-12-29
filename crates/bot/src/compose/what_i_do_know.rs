//! Generated from `bot/compose/what_i_do_know.py` by tools/py2rs.py.
//!
//! The half of an answer a person can have: the thing, what is known about it, where the rest lives.
//!
//! The composer's hedge is the same four words whatever was asked - "That's beyond what I know well,
//! sorry. Searching for it will turn up better sources than I can offer" - and it names nothing. A
//! person who has said what the thing is gets a line that would fit any message in the deck:
//!
//!     how much exercise does it need        (after "i got a puppy last week")
//!                                     "I don't know enough to answer that honestly. A search should
//!                                      sort you out quickly - and I'm happy to help with the rest"
//!     how often do i clean it               (after "i got a humidifier") the same hedge
//!     how long till i get used to them      (after "i got new glasses") the same hedge
//!
//! The rule is not "name the thing and send them to a website": a pointer on its own is not a reply,
//! because a person who is told "the maker's page has it" has learned nothing they did not already
//! know. STYLE.md's "Not knowing, honestly" gives the shape, and this file builds a reply of four
//! parts:
//!
//! 1. the part that cannot be checked, in a few words ("I can't check the schedule for that
//!    humidifier, sorry");
//! 2. **what the bot does know about that kind of thing** - the shape of the job, the usual first
//!    step, what being behind looks like (`BY_KIND`, then `GENERAL_BY_PART`);
//! 3. the one place that keeps the exact part, by kind (the maker's page, the label and the RHS, the
//!    optician, the paperwork, the venue's own page, the vet, the letter from the organisation);
//! 4. one question, so the turn keeps going.
//!
//! None of part 2 is a fact about one model: a habit of a whole kind of thing is not a made-up fact,
//! and a figure for a model nobody here has seen would be. The file knows where a kind of fact is
//! kept, and the shape of the job that produces it, so it can answer a kettle it has never heard of
//! without inventing anything.
//!
//! The thing itself comes from the reading in `memory["understood"]`, then from the phrase after
//! `my/our/the/a`, then - for a follow-up that says only "it" - from the words of the turn before. It
//! stands down on every line where the missing part is somebody's own knowledge instead: a person the
//! bot has never met (`only_they_know.py`), a body or a live crisis (#answers, #safety), food, cooking,
//! a purchase, a judgement put to it, and a line that names nothing at all.
//!
//! `bot/modules/greeting.py` asks this only where the composer's own reply is its hedge, so a line
//! with a card of its own never reaches it.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 120;
const K: u32 = 9528;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 10515;
    pub const G_fallback: u32 = 10516;
    pub const G_pick: u32 = 10517;
    pub const G_A_METHOD: u32 = 10518;
    pub const G_A_TIME: u32 = 10519;
    pub const G_A_PLACE: u32 = 10520;
    pub const G_A_FREQUENCY: u32 = 10521;
    pub const G_A_FIGURE: u32 = 10522;
    pub const G_A_REASON: u32 = 10523;
    pub const G_PART_WORD: u32 = 10524;
    pub const G_KINDS: u32 = 10525;
    pub const G_WHERE_IT_LIVES: u32 = 10526;
    pub const G_HOLDS: u32 = 10527;
    pub const G_COOKING: u32 = 10528;
    pub const G_A_PURCHASE: u32 = 10529;
    pub const G_MADE: u32 = 10530;
    pub const G_GENERAL_BY_PART: u32 = 10531;
    pub const G_BY_KIND: u32 = 10532;
    pub const G_TAIL: u32 = 10533;
    pub const G_A_PERSON: u32 = 10534;
    pub const G_NOT_A_THING: u32 = 10535;
    pub const G_GOT_IT: u32 = 10536;
    pub const G__parts_of: u32 = 10537;
    pub const G_ANIMAL_AS_A_SOURCE: u32 = 10538;
    pub const G__kind_of: u32 = 10539;
    pub const G_SINGULAR_BUT_ENDS_IN_S: u32 = 10540;
    pub const G_REFERS_BACK: u32 = 10541;
    pub const G_A_DETERMINER: u32 = 10542;
    pub const G__that: u32 = 10543;
    pub const G_A_BUYING_NOW: u32 = 10544;
    pub const G_NUTRITION: u32 = 10545;
    pub const G_MODIFIERS: u32 = 10546;
    pub const G_PARTICLES: u32 = 10547;
    pub const G__without_a_particle: u32 = 10548;
    pub const G__a_thing_from: u32 = 10549;
    pub const G_CORRECTION: u32 = 10550;
    pub const G__thing_named_in: u32 = 10551;
    pub const G__the_thing: u32 = 10552;
    pub const G_before_text_from: u32 = 10553;
    pub const G__the_line_before: u32 = 10554;
    pub const G_LIVING: u32 = 10555;
    pub const G_NOT_AN_OBJECT: u32 = 10556;
    pub const G_OWNED_ANYWAY: u32 = 10557;
    pub const G_ON_THE_BODY: u32 = 10558;
    pub const G_CLINICAL: u32 = 10559;
    pub const G_PART_OF_SOMETHING: u32 = 10560;
    pub const G__kind_from_the_owning_line: u32 = 10561;
    pub const G_BOUGHT_GENERAL: u32 = 10562;
    pub const G__known: u32 = 10563;
    pub const G_reply_for: u32 = 10564;
}


/// The part of the answer the line is after, by the first shape that matches.
pub fn _parts_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_name = V::Undef;
    let mut v_rule = V::Undef;
    'l2: for x1 in rt::iter(&V::tuple(vec![V::tuple(vec![rt::k(K + 0 /* method */).clone(), rt::g(n::G_A_METHOD)]), V::tuple(vec![rt::k(K + 1 /* time */).clone(), rt::g(n::G_A_TIME)]), V::tuple(vec![rt::k(K + 2 /* place */).clone(), rt::g(n::G_A_PLACE)]), V::tuple(vec![rt::k(K + 3 /* frequency */).clone(), rt::g(n::G_A_FREQUENCY)]), V::tuple(vec![rt::k(K + 4 /* figure */).clone(), rt::g(n::G_A_FIGURE)]), V::tuple(vec![rt::k(K + 5 /* reason */).clone(), rt::g(n::G_A_REASON)])]))? {
        let w3 = x1;
        let u3 = rt::unpack(&w3, 2)?;
        v_name = u3[0].clone();
        v_rule = u3[1].clone();
        if rt::truthy(&rt::method(&v_rule, "search", &[v_said.clone()], &[])?) {
            return Ok(v_name.clone());
        }
    }
    return Ok(rt::k(K + 6 /*  */).clone());
}
static SIG__parts_of: rt::Sig = rt::Sig { name: "_parts_of", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The kind of thing the line names, or "" when it names none of them.
pub fn _kind_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_kind = V::Undef;
    let mut v_rule = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G_ANIMAL_AS_A_SOURCE), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 6 /*  */).clone());
    }
    'l5: for x4 in rt::iter(&rt::g(n::G_KINDS))? {
        let w6 = x4;
        let u6 = rt::unpack(&w6, 2)?;
        v_kind = u6[0].clone();
        v_rule = u6[1].clone();
        if rt::truthy(&rt::method(&v_rule, "search", &[v_said.clone()], &[])?) {
            return Ok(v_kind.clone());
        }
    }
    return Ok(rt::k(K + 6 /*  */).clone());
}
static SIG__kind_of: rt::Sig = rt::Sig { name: "_kind_of", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The word to put in front of the thing, singular or plural, from how people say it.
pub fn _that(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    if (rt::truthy(&rt::method(&v_thing, "endswith", &[rt::k(K + 7 /* s */).clone()], &[])?) && !rt::contains(&rt::g(n::G_SINGULAR_BUT_ENDS_IN_S), &v_thing)?) {
        return Ok(rt::k(K + 8 /* those */).clone());
    }
    return Ok(rt::k(K + 9 /* that */).clone());
}
static SIG__that: rt::Sig = rt::Sig { name: "_that", params: &["thing"], positional: 1, vararg: false, kwarg: false };

pub fn _without_a_particle(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::split(&v_phrase)?;
    'l7: loop {
        if !(rt::truthy(&v_words) && rt::contains(&rt::g(n::G_PARTICLES), &rt::index(&v_words, &V::Int(-1))?)?) { break 'l7; }
        let _ = rt::method(&v_words, "pop", &[], &[])?;
    }
    return Ok(rt::method(rt::k(K + 10 /*   */), "join", &[v_words.clone()], &[])?);
}
static SIG__without_a_particle: rt::Sig = rt::Sig { name: "_without_a_particle", params: &["phrase"], positional: 1, vararg: false, kwarg: false };

/// The thing a person's own line names, by the words around it, or "".
///
/// The understanding engine knows the words it has been taught, and the things people bring to a
/// conversation are exactly the ones no list here has: a humidifier, a bread maker, a pair of
/// glasses. So the words of the line are read here instead - the last run of ordinary words that
/// is not a function word - and a run too short to be a thing is not one.
pub fn _a_thing_from(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_determiner_only = a[1].clone();
    let mut v_match = V::Undef;
    let mut v_words = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_word = V::Undef;
    let mut v_run = V::Undef;
    let mut v_best = V::Undef;
    'l9: for x8 in rt::iter(&rt::b(B::re_finditer, &[rt::k(K + 11).clone(), v_said.clone()], &[])?)? {
        v_match = x8;
        v_words = rt::split(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?;
        'l10: loop {
            if !(rt::truthy(&v_words) && rt::contains(&rt::g(n::G_MODIFIERS), &rt::index(&v_words, &V::Int(0))?)?) { break 'l10; }
            let _ = rt::method(&v_words, "pop", &[V::Int(0)], &[])?;
        }
        v_kept = V::list(vec![]);
        'l12: for x11 in rt::iter(&v_words)? {
            v_word = x11;
            if (rt::contains(&rt::g(n::G_MODIFIERS), &v_word)? || rt::contains(&rt::g(n::G_NOT_A_THING), &v_word)?) {
                break 'l12;
            }
            let _ = rt::method(&v_kept, "append", &[v_word.clone()], &[])?;
            if rt::eq(&V::int(rt::len(&v_kept)?), &V::Int(2)) {
                break 'l12;
            }
        }
        v_kept = rt::split(&self::_without_a_particle(&[rt::method(rt::k(K + 10 /*   */), "join", &[v_kept.clone()], &[])?])?)?;
        if rt::truthy(&v_kept) {
            return Ok(rt::method(rt::k(K + 10 /*   */), "join", &[v_kept.clone()], &[])?);
        }
    }
    if rt::truthy(&v_determiner_only) {
        return Ok(rt::k(K + 6 /*  */).clone());
    }
    v_words = rt::b(B::re_findall, &[rt::k(K + 12 /* [a-z][a-z'-]+ */).clone(), v_said.clone()], &[])?;
    v_run = V::list(vec![]);
    v_best = rt::k(K + 6 /*  */).clone();
    'l14: for x13 in rt::iter(&v_words)? {
        v_word = x13;
        if rt::contains(&rt::g(n::G_NOT_A_THING), &v_word)? {
            if rt::truthy(&v_run) {
                v_best = rt::method(rt::k(K + 10 /*   */), "join", &[rt::slice(&v_run, &V::Int(-2), &V::None, &V::None)?], &[])?;
                v_run = V::list(vec![]);
            }
            continue 'l14;
        }
        let _ = rt::method(&v_run, "append", &[v_word.clone()], &[])?;
    }
    if rt::truthy(&v_run) {
        v_best = rt::method(rt::k(K + 10 /*   */), "join", &[rt::slice(&v_run, &V::Int(-2), &V::None, &V::None)?], &[])?;
    }
    v_best = self::_without_a_particle(&[rt::strip(&v_best)?])?;
    if (rt::lt(&V::int(rt::len(&v_best)?), &V::Int(3))? || !{ let mut r15 = true;
    'g15: for x16 in rt::iter(&rt::split(&v_best)?)? {
    let v_word = x16;
    if !rt::truthy(&rt::method(&v_word, "isalpha", &[], &[])?) { r15 = false; break 'g15; }
    }
r15 }) {
        return Ok(rt::k(K + 6 /*  */).clone());
    }
    return Ok(v_best.clone());
}
static SIG__a_thing_from: rt::Sig = rt::Sig { name: "_a_thing_from", params: &["said", "determiner_only"], positional: 2, vararg: false, kwarg: false };

/// The thing a line names, read the way the line means it.
///
/// A line that corrects itself means the second thing it says ("the seal is fine, i mean the
/// little round filter at the bottom"): read straight through, the first phrase is the one the
/// person has just ruled out, and a later question that only says "it" would keep pointing at a
/// thing they have already taken back.
pub fn _thing_named_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_mark = V::Undef;
    let mut v_corrected = V::Undef;
    v_text = rt::str(&{ let o17 = v_text.clone(); if rt::truthy(&o17) { o17 } else { rt::k(K + 6 /*  */).clone() } });
    v_mark = rt::method(&rt::g(n::G_CORRECTION), "search", &[v_text.clone()], &[])?;
    if rt::truthy(&v_mark) {
        v_corrected = self::_a_thing_from(&[rt::slice(&v_text, &rt::method(&v_mark, "end", &[], &[])?, &V::None, &V::None)?, V::Bool(true)])?;
        if rt::truthy(&v_corrected) {
            return Ok(v_corrected.clone());
        }
    }
    return Ok(self::_a_thing_from(&[v_text.clone(), V::Bool(false)])?);
}
static SIG__thing_named_in: rt::Sig = rt::Sig { name: "_thing_named_in", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The thing the line is about, said the way the person said it, or "".
///
/// The engine's own subject is used when it has one, because it has already weighed the whole
/// line; then the last noun it recorded; then the words of the person's own line, which is where a
/// thing no list here knows comes from. A follow-up that says only "it" takes the turn before,
/// because the person has not changed what they are talking about - and that is exactly when the
/// hedge names nothing.
pub fn _the_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_read = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_before = V::Undef;
    let mut v_before_text = V::Undef;
    let mut v_named_before = V::Undef;
    let mut v_back = V::Undef;
    let mut v_points_back = V::Undef;
    let mut v_mark = V::Undef;
    let mut v_corrected = V::Undef;
    let mut v_named_now = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_ent = V::Undef;
    let mut v_text = V::Undef;
    let mut v_named = V::Undef;
    v_before = self::_the_line_before(&[v_memory.clone()])?;
    v_before_text = if rt::isa(&v_before, &[B::dict]) { rt::str(&{ let o18 = rt::get(&{ let o20 = v_before.clone(); if rt::truthy(&o20) { o20 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 13 /* text */))?; if rt::truthy(&o18) { o18 } else { rt::k(K + 6 /*  */).clone() } }) } else { rt::k(K + 6 /*  */).clone() };
    v_named_before = if rt::truthy(&v_before_text) { self::_thing_named_in(&[v_before_text.clone()])? } else { rt::k(K + 6 /*  */).clone() };
    v_back = rt::method(&rt::g(n::G_REFERS_BACK), "search", &[v_said.clone()], &[])?;
    v_points_back = V::Bool((rt::truthy(&v_back) && !rt::truthy(&rt::method(&rt::g(n::G_A_DETERMINER), "search", &[rt::slice(&v_said, &V::None, &rt::method(&v_back, "start", &[], &[])?, &V::None)?], &[])?)));
    if (rt::truthy(&v_points_back) && rt::truthy(&v_named_before)) {
        return Ok(v_named_before.clone());
    }
    v_mark = rt::method(&rt::g(n::G_CORRECTION), "search", &[v_said.clone()], &[])?;
    if rt::truthy(&v_mark) {
        v_corrected = self::_a_thing_from(&[rt::slice(&v_said, &rt::method(&v_mark, "end", &[], &[])?, &V::None, &V::None)?, V::Bool(true)])?;
        if rt::truthy(&v_corrected) {
            return Ok(v_corrected.clone());
        }
    }
    v_named_now = self::_a_thing_from(&[v_said.clone(), V::Bool(true)])?;
    if rt::truthy(&v_named_now) {
        return Ok(v_named_now.clone());
    }
    if rt::isa(&v_read, &[B::dict]) {
        v_subject = rt::lower(&rt::strip(&rt::str(&{ let o21 = rt::get(&v_read, rt::k(K + 14 /* subject */))?; if rt::truthy(&o21) { o21 } else { rt::k(K + 6 /*  */).clone() } }))?)?;
        if (rt::truthy(&v_subject) && !rt::contains(&rt::g(n::G_NOT_A_THING), &v_subject)?) {
            return Ok(v_subject.clone());
        }
        'l24: for x22 in rt::iter(&{ let o23 = rt::get(&v_read, rt::k(K + 16 /* entities */))?; if rt::truthy(&o23) { o23 } else { rt::k(K + 15).clone() } })? {
            v_ent = x22;
            if !rt::isa(&v_ent, &[B::dict]) {
                continue 'l24;
            }
            v_text = rt::lower(&rt::strip(&rt::str(&{ let o25 = rt::get(&v_ent, rt::k(K + 13 /* text */))?; if rt::truthy(&o25) { o25 } else { rt::k(K + 6 /*  */).clone() } }))?)?;
            if (rt::truthy(&v_text) && !rt::contains(&rt::g(n::G_NOT_A_THING), &v_text)?) {
                return Ok(v_text.clone());
            }
        }
    }
    v_before = self::_the_line_before(&[v_memory.clone()])?;
    if rt::isa(&v_before, &[B::dict]) {
        v_subject = rt::lower(&rt::strip(&rt::str(&{ let o26 = rt::get(&v_before, rt::k(K + 14 /* subject */))?; if rt::truthy(&o26) { o26 } else { rt::k(K + 6 /*  */).clone() } }))?)?;
        if (rt::truthy(&v_subject) && !rt::contains(&rt::g(n::G_NOT_A_THING), &v_subject)?) {
            return Ok(v_subject.clone());
        }
        'l29: for x27 in rt::iter(&{ let o28 = rt::get(&v_before, rt::k(K + 16 /* entities */))?; if rt::truthy(&o28) { o28 } else { rt::k(K + 15).clone() } })? {
            v_ent = x27;
            if !rt::isa(&v_ent, &[B::dict]) {
                continue 'l29;
            }
            v_text = rt::lower(&rt::strip(&rt::str(&{ let o30 = rt::get(&v_ent, rt::k(K + 13 /* text */))?; if rt::truthy(&o30) { o30 } else { rt::k(K + 6 /*  */).clone() } }))?)?;
            if (rt::truthy(&v_text) && !rt::contains(&rt::g(n::G_NOT_A_THING), &v_text)?) {
                return Ok(v_text.clone());
            }
        }
        v_named = self::_thing_named_in(&[rt::str(&{ let o31 = rt::get(&v_before, rt::k(K + 13 /* text */))?; if rt::truthy(&o31) { o31 } else { rt::k(K + 6 /*  */).clone() } })])?;
        if rt::truthy(&v_named) {
            return Ok(v_named.clone());
        }
    }
    return Ok(rt::k(K + 6 /*  */).clone());
}
static SIG__the_thing: rt::Sig = rt::Sig { name: "_the_thing", params: &["read", "said", "memory"], positional: 3, vararg: false, kwarg: false };

/// The words of the person's previous line, or "".
pub fn before_text_from(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    return Ok(rt::str(&{ let o32 = rt::get(&{ let o34 = self::_the_line_before(&[v_memory.clone()])?; if rt::truthy(&o34) { o34 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 13 /* text */))?; if rt::truthy(&o32) { o32 } else { rt::k(K + 6 /*  */).clone() } }));
}
static SIG_before_text_from: rt::Sig = rt::Sig { name: "before_text_from", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The person's previous line, word for word, for a follow-up that names "it".
///
/// The store keeps the words of every turn (`turns`, with `user` and `bot`), and the reading of
/// the current line is on `understood`; the reading of an older line is not kept, so the words
/// themselves are what this file reads. That is enough: the thing is named in the line, and this
/// file only needs the name.
pub fn _the_line_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_now = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    v_now = rt::lower(&rt::strip(&rt::str(&{ let o35 = rt::get(&{ let o37 = rt::get(&v_memory, rt::k(K + 17 /* understood */))?; if rt::truthy(&o37) { o37 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 13 /* text */))?; if rt::truthy(&o35) { o35 } else { rt::k(K + 6 /*  */).clone() } }))?)?;
    v_turns = V::list({ let mut l38: Vec<V> = Vec::new();
    for x39 in rt::iter(&{ let o40 = rt::get(&v_memory, rt::k(K + 18 /* turns */))?; if rt::truthy(&o40) { o40 } else { V::list(vec![]) } })? {
    let v_t = x39;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l38.push(v_t.clone());
    }
l38 });
    'l42: for x41 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_turn = x41;
        v_said = rt::strip(&rt::str(&{ let o43 = rt::get(&v_turn, rt::k(K + 19 /* user */))?; if rt::truthy(&o43) { o43 } else { rt::k(K + 6 /*  */).clone() } }))?;
        if (rt::truthy(&v_said) && !rt::eq(&rt::lower(&v_said)?, &v_now)) {
            return Ok({ let mut d44 = rt::Dict::default();
rt::dict_put(&mut d44, rt::k(K + 13 /* text */).clone(), v_said.clone())?;
V::dict(d44) });
        }
    }
    return Ok(V::None);
}
static SIG__the_line_before: rt::Sig = rt::Sig { name: "_the_line_before", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The kind of thing, when the person's own line says they got it, or "".
///
/// A thing no list here knows still has a kind when the line that named it says it was bought or
/// arrived: whatever it is, the shop that sold it and the maker's page hold its model number, its
/// running cost and how to reset it.
pub fn _kind_from_the_owning_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_thing = a[1].clone();
    let mut v_said = a[2].clone();
    let mut v_sources = V::Undef;
    let mut v_source = V::Undef;
    let mut v_text = V::Undef;
    if !rt::truthy(&v_thing) {
        return Ok(rt::k(K + 6 /*  */).clone());
    }
    v_sources = V::list(vec![{ let o46 = rt::get(&{ let o48 = v_memory.clone(); if rt::truthy(&o48) { o48 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 17 /* understood */))?; if rt::truthy(&o46) { o46 } else { V::dict(rt::Dict::default()) } }, { let o50 = self::_the_line_before(&[v_memory.clone()])?; if rt::truthy(&o50) { o50 } else { V::dict(rt::Dict::default()) } }, { let mut d51 = rt::Dict::default();
rt::dict_put(&mut d51, rt::k(K + 13 /* text */).clone(), v_said.clone())?;
V::dict(d51) }]);
    'l53: for x52 in rt::iter(&v_sources)? {
        v_source = x52;
        v_text = if rt::isa(&v_source, &[B::dict]) { rt::lower(&rt::str(&{ let o54 = rt::get(&v_source, rt::k(K + 13 /* text */))?; if rt::truthy(&o54) { o54 } else { rt::k(K + 6 /*  */).clone() } }))? } else { rt::k(K + 6 /*  */).clone() };
        if !rt::contains(&v_text, &v_thing)? {
            continue 'l53;
        }
        if { let mut r55 = true;
        'g55: for x56 in rt::iter(&rt::split(&v_thing)?)? {
        let v_word = x56;
        if !rt::contains(&rt::g(n::G_NOT_AN_OBJECT), &v_word)? { r55 = false; break 'g55; }
        }
r55 } {
            continue 'l53;
        }
        if (rt::contains(&v_text, &rt::add(rt::k(K + 20 /* my  */), &v_thing)?)? || rt::contains(&v_text, &rt::add(rt::k(K + 21 /* our  */), &v_thing)?)? || rt::truthy(&rt::method(&rt::g(n::G_GOT_IT), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_OWNED_ANYWAY), "search", &[v_text.clone()], &[])?)) {
            if rt::truthy(&rt::method(&rt::g(n::G_LIVING), "search", &[v_thing.clone()], &[])?) {
                return Ok(rt::k(K + 22 /* living */).clone());
            }
            if rt::truthy(&rt::method(&rt::g(n::G_CLINICAL), "search", &[v_thing.clone()], &[])?) {
                return Ok(rt::k(K + 23 /* clinical */).clone());
            }
            if rt::truthy(&rt::method(&rt::g(n::G_ON_THE_BODY), "search", &[v_thing.clone()], &[])?) {
                return Ok(rt::k(K + 6 /*  */).clone());
            }
            return Ok(rt::k(K + 24 /* bought */).clone());
        }
    }
    return Ok(rt::k(K + 6 /*  */).clone());
}
static SIG__kind_from_the_owning_line: rt::Sig = rt::Sig { name: "_kind_from_the_owning_line", params: &["memory", "thing", "said"], positional: 3, vararg: false, kwarg: false };

/// What this file can say about the kind of thing, before it says where the rest is.
///
/// A kind only speaks about itself. `BY_KIND` is the sharpest and always wins; then the machine
/// kinds, whose habits `GENERAL_BY_PART` describes; then `bought`, which may say only what is
/// true of anything a person came by. Everything else returns nothing, and the hedge stands.
pub fn _known(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_kind = a[0].clone();
    let mut v_part = a[1].clone();
    if rt::contains(&rt::g(n::G_BY_KIND), &V::tuple(vec![v_kind.clone(), v_part.clone()]))? {
        return Ok(rt::index(&rt::g(n::G_BY_KIND), &V::tuple(vec![v_kind.clone(), v_part.clone()]))?);
    }
    if rt::contains(&rt::g(n::G_MADE), &v_kind)? {
        return Ok({ let o57 = rt::get(&rt::g(n::G_GENERAL_BY_PART), &v_part)?; if rt::truthy(&o57) { o57 } else { rt::k(K + 15).clone() } });
    }
    if rt::eq_str(&v_kind, "bought") {
        return Ok({ let o58 = rt::get(&rt::g(n::G_BOUGHT_GENERAL), &v_part)?; if rt::truthy(&o58) { o58 } else { rt::k(K + 15).clone() } });
    }
    return Ok(rt::k(K + 15).clone());
}
static SIG__known: rt::Sig = rt::Sig { name: "_known", params: &["kind", "part"], positional: 2, vararg: false, kwarg: false };

/// What is known about the thing, where the rest of it lives, and one question - or None.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_reply = a[2].clone();
    let mut v_said = V::Undef;
    let mut v_read = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_before = V::Undef;
    let mut v_part = V::Undef;
    let mut v_where = V::Undef;
    let mut v_knowns = V::Undef;
    let mut v_word = V::Undef;
    let mut v_tails = V::Undef;
    let mut v_options = V::Undef;
    if !rt::truthy(&rt::call(&rt::g(crate::compose::fallback::n::G_is_a_hedge), &[v_reply.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&crate::compose::fallback::in_a_safety_thread(&[{ let o60 = v_memory.clone(); if rt::truthy(&o60) { o60 } else { V::dict(rt::Dict::default()) } }])?) {
        return Ok(V::None);
    }
    v_said = rt::lower(&rt::str(&{ let o61 = v_text.clone(); if rt::truthy(&o61) { o61 } else { rt::k(K + 6 /*  */).clone() } }))?;
    if !rt::truthy(&rt::strip(&v_said)?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_PERSON), "search", &[v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&crate::compose::fallback::_thread_is_about_the_body(&[{ let o63 = v_memory.clone(); if rt::truthy(&o63) { o63 } else { V::dict(rt::Dict::default()) } }, V::Int(4)])?) {
        return Ok(V::None);
    }
    v_read = if rt::isa(&v_memory, &[B::dict]) { rt::get(&{ let o65 = v_memory.clone(); if rt::truthy(&o65) { o65 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 17 /* understood */))? } else { V::None };
    v_read = if rt::isa(&v_read, &[B::dict]) { v_read.clone() } else { V::dict(rt::Dict::default()) };
    if (rt::truthy(&rt::method(&rt::g(n::G_COOKING), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_PURCHASE), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NUTRITION), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_BUYING_NOW), "search", &[self::before_text_from(&[{ let o68 = v_memory.clone(); if rt::truthy(&o68) { o68 } else { V::dict(rt::Dict::default()) } }])?], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ANIMAL_AS_A_SOURCE), "search", &[v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    v_thing = self::_the_thing(&[v_read.clone(), v_said.clone(), { let o70 = v_memory.clone(); if rt::truthy(&o70) { o70 } else { V::dict(rt::Dict::default()) } }])?;
    if !rt::truthy(&v_thing) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ANIMAL_AS_A_SOURCE), "search", &[v_thing.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_PERSON), "search", &[v_thing.clone()], &[])?) {
        return Ok(V::None);
    }
    v_kind = if { let mut r71 = true;
    'g71: for x72 in rt::iter(&rt::split(&v_thing)?)? {
    let v_word = x72;
    if !rt::contains(&rt::g(n::G_PART_OF_SOMETHING), &v_word)? { r71 = false; break 'g71; }
    }
r71 } { rt::k(K + 25 /* part */).clone() } else { rt::k(K + 6 /*  */).clone() };
    v_kind = { let o74 = v_kind.clone(); if rt::truthy(&o74) { o74 } else { { let o73 = self::_kind_of(&[v_said.clone()])?; if rt::truthy(&o73) { o73 } else { self::_kind_of(&[v_thing.clone()])? } } } };
    if !rt::truthy(&v_kind) {
        v_before = { let o76 = self::_the_line_before(&[{ let o78 = v_memory.clone(); if rt::truthy(&o78) { o78 } else { V::dict(rt::Dict::default()) } }])?; if rt::truthy(&o76) { o76 } else { V::dict(rt::Dict::default()) } };
        v_kind = self::_kind_of(&[rt::str(&{ let o79 = rt::get(&rt::method(&{ let o81 = v_memory.clone(); if rt::truthy(&o81) { o81 } else { V::dict(rt::Dict::default()) } }, "get", &[rt::k(K + 17 /* understood */).clone(), V::dict(rt::Dict::default())], &[])?, rt::k(K + 13 /* text */))?; if rt::truthy(&o79) { o79 } else { rt::k(K + 6 /*  */).clone() } })])?;
        if !rt::truthy(&v_kind) {
            v_kind = self::_kind_of(&[rt::str(&{ let o83 = rt::get(&v_before, rt::k(K + 13 /* text */))?; if rt::truthy(&o83) { o83 } else { rt::k(K + 6 /*  */).clone() } })])?;
        }
    }
    if !rt::truthy(&v_kind) {
        v_kind = self::_kind_from_the_owning_line(&[{ let o85 = v_memory.clone(); if rt::truthy(&o85) { o85 } else { V::dict(rt::Dict::default()) } }, v_thing.clone(), v_said.clone()])?;
    }
    if !rt::truthy(&v_kind) {
        return Ok(V::None);
    }
    v_part = self::_parts_of(&[v_said.clone()])?;
    if !rt::truthy(&v_part) {
        return Ok(V::None);
    }
    if !rt::contains(&rt::method(&rt::g(n::G_HOLDS), "get", &[v_kind.clone(), rt::b(B::frozenset, &[], &[])?], &[])?, &v_part)? {
        return Ok(V::None);
    }
    v_where = rt::get(&rt::g(n::G_WHERE_IT_LIVES), &v_kind)?;
    v_knowns = self::_known(&[v_kind.clone(), v_part.clone()])?;
    v_word = rt::get(&rt::g(n::G_PART_WORD), &v_part)?;
    v_tails = rt::get(&rt::g(n::G_TAIL), &v_part)?;
    if (!rt::truthy(&v_where) || !rt::truthy(&v_knowns) || !rt::truthy(&v_word) || !rt::truthy(&v_tails)) {
        return Ok(V::None);
    }
    v_options = V::tuple({ let mut l86: Vec<V> = Vec::new();
    for x87 in rt::iter(&v_knowns)? {
    let v_known = x87;
    for x88 in rt::iter(&v_tails)? {
    let v_tail = x88;
    l86.push(rt::method(rt::k(K + 26), "format", &[], &[("word", v_word.clone()), ("dem", self::_that(&[v_thing.clone()])?), ("thing", v_thing.clone()), ("known", v_known.clone()), ("where", v_where.clone()), ("tail", v_tail.clone())])?);
    }
    }
l86 });
    return Ok(crate::compose::pick(&[v_options.clone(), v_read.clone(), v_said.clone()])?);
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["text", "memory", "reply"], positional: 3, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_fallback, rt::import_from(crate::compose::ID, "fallback")?);
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_A_METHOD, rt::pattern(rt::k(K + 27), &V::Int(0))?);
    rt::gset(n::G_A_TIME, rt::pattern(rt::k(K + 28), &V::Int(0))?);
    rt::gset(n::G_A_PLACE, rt::pattern(rt::k(K + 29 /* \\bwhere\\b */), &V::Int(0))?);
    rt::gset(n::G_A_FREQUENCY, rt::pattern(rt::k(K + 30 /* \\bhow (?:often|frequently)\\b|\\bhow many times\\b */), &V::Int(0))?);
    rt::gset(n::G_A_FIGURE, rt::pattern(rt::k(K + 31), &V::Int(0))?);
    rt::gset(n::G_A_REASON, rt::pattern(rt::k(K + 32 /* \\bwhy\\b */), &V::Int(0))?);
    rt::gset(n::G_PART_WORD, rt::k(K + 33).clone());
    rt::gset(n::G_KINDS, V::tuple(vec![V::tuple(vec![rt::k(K + 23 /* clinical */).clone(), rt::pattern(rt::k(K + 34), &V::Int(0))?]), V::tuple(vec![rt::k(K + 35 /* animal */).clone(), rt::pattern(rt::k(K + 36), &V::Int(0))?]), V::tuple(vec![rt::k(K + 37 /* plant */).clone(), rt::pattern(rt::k(K + 38), &V::Int(0))?]), V::tuple(vec![rt::k(K + 39 /* appliance */).clone(), rt::pattern(rt::k(K + 40), &V::Int(0))?]), V::tuple(vec![rt::k(K + 41 /* device */).clone(), rt::pattern(rt::k(K + 42), &V::Int(0))?]), V::tuple(vec![rt::k(K + 43 /* paper */).clone(), rt::pattern(rt::k(K + 44), &V::Int(0))?]), V::tuple(vec![rt::k(K + 2 /* place */).clone(), rt::pattern(rt::k(K + 45), &V::Int(0))?]), V::tuple(vec![rt::k(K + 46 /* eyewear */).clone(), rt::pattern(rt::k(K + 47), &V::Int(0))?]), V::tuple(vec![rt::k(K + 48 /* service */).clone(), rt::pattern(rt::k(K + 49), &V::Int(0))?])]));
    rt::gset(n::G_WHERE_IT_LIVES, rt::k(K + 50).clone());
    rt::gset(n::G_HOLDS, { let mut d89 = rt::Dict::default();
rt::dict_put(&mut d89, rt::k(K + 35 /* animal */).clone(), rt::b(B::frozenset, &[rt::k(K + 51).clone()], &[])?)?;
rt::dict_put(&mut d89, rt::k(K + 25 /* part */).clone(), rt::b(B::frozenset, &[rt::k(K + 52).clone()], &[])?)?;
rt::dict_put(&mut d89, rt::k(K + 37 /* plant */).clone(), rt::b(B::frozenset, &[rt::k(K + 53).clone()], &[])?)?;
rt::dict_put(&mut d89, rt::k(K + 39 /* appliance */).clone(), rt::b(B::frozenset, &[rt::k(K + 51).clone()], &[])?)?;
rt::dict_put(&mut d89, rt::k(K + 41 /* device */).clone(), rt::b(B::frozenset, &[rt::k(K + 51).clone()], &[])?)?;
rt::dict_put(&mut d89, rt::k(K + 43 /* paper */).clone(), rt::b(B::frozenset, &[rt::k(K + 54).clone()], &[])?)?;
rt::dict_put(&mut d89, rt::k(K + 2 /* place */).clone(), rt::b(B::frozenset, &[rt::k(K + 55).clone()], &[])?)?;
rt::dict_put(&mut d89, rt::k(K + 46 /* eyewear */).clone(), rt::b(B::frozenset, &[rt::k(K + 53).clone()], &[])?)?;
rt::dict_put(&mut d89, rt::k(K + 48 /* service */).clone(), rt::b(B::frozenset, &[rt::k(K + 56).clone()], &[])?)?;
rt::dict_put(&mut d89, rt::k(K + 24 /* bought */).clone(), rt::b(B::frozenset, &[rt::k(K + 51).clone()], &[])?)?;
rt::dict_put(&mut d89, rt::k(K + 22 /* living */).clone(), rt::b(B::frozenset, &[rt::k(K + 57).clone()], &[])?)?;
rt::dict_put(&mut d89, rt::k(K + 23 /* clinical */).clone(), rt::b(B::frozenset, &[rt::k(K + 57).clone()], &[])?)?;
V::dict(d89) });
    rt::gset(n::G_COOKING, rt::pattern(rt::k(K + 58), &V::Int(0))?);
    rt::gset(n::G_A_PURCHASE, rt::pattern(rt::k(K + 59), &V::Int(0))?);
    rt::gset(n::G_MADE, rt::b(B::frozenset, &[rt::k(K + 60).clone()], &[])?);
    rt::gset(n::G_GENERAL_BY_PART, rt::k(K + 61).clone());
    rt::gset(n::G_BY_KIND, rt::k(K + 62).clone());
    rt::gset(n::G_TAIL, rt::k(K + 63).clone());
    rt::gset(n::G_A_PERSON, rt::pattern(rt::k(K + 64), &V::Int(0))?);
    rt::gset(n::G_NOT_A_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 65))?], &[])?);
    rt::gset(n::G_GOT_IT, rt::pattern(rt::k(K + 66), &V::Int(0))?);
    rt::gset(n::G__parts_of, rt::def(&SIG__parts_of, vec![], self::_parts_of));
    rt::gset(n::G_ANIMAL_AS_A_SOURCE, rt::pattern(rt::k(K + 67), &V::Int(0))?);
    rt::gset(n::G__kind_of, rt::def(&SIG__kind_of, vec![], self::_kind_of));
    rt::gset(n::G_SINGULAR_BUT_ENDS_IN_S, rt::b(B::frozenset, &[rt::split(rt::k(K + 68))?], &[])?);
    rt::gset(n::G_REFERS_BACK, rt::pattern(rt::k(K + 69), &V::Int(0))?);
    rt::gset(n::G_A_DETERMINER, rt::pattern(rt::k(K + 70 /* \\b(?:my|our|the|this|these|a|an)\\s+[a-z] */), &V::Int(0))?);
    rt::gset(n::G__that, rt::def(&SIG__that, vec![], self::_that));
    rt::gset(n::G_A_BUYING_NOW, rt::pattern(rt::k(K + 71), &V::Int(0))?);
    rt::gset(n::G_NUTRITION, rt::pattern(rt::k(K + 72), &V::Int(0))?);
    rt::gset(n::G_MODIFIERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 73))?], &[])?);
    rt::gset(n::G_PARTICLES, rt::b(B::frozenset, &[rt::split(rt::k(K + 74))?], &[])?);
    rt::gset(n::G__without_a_particle, rt::def(&SIG__without_a_particle, vec![], self::_without_a_particle));
    rt::gset(n::G__a_thing_from, rt::def(&SIG__a_thing_from, vec![V::Undef, V::Bool(false)], self::_a_thing_from));
    rt::gset(n::G_CORRECTION, rt::pattern(rt::k(K + 75), &V::Int(0))?);
    rt::gset(n::G__thing_named_in, rt::def(&SIG__thing_named_in, vec![], self::_thing_named_in));
    rt::gset(n::G__the_thing, rt::def(&SIG__the_thing, vec![], self::_the_thing));
    rt::gset(n::G_before_text_from, rt::def(&SIG_before_text_from, vec![], self::before_text_from));
    rt::gset(n::G__the_line_before, rt::def(&SIG__the_line_before, vec![], self::_the_line_before));
    rt::gset(n::G_LIVING, rt::pattern(rt::k(K + 76), &V::Int(0))?);
    rt::gset(n::G_NOT_AN_OBJECT, rt::b(B::frozenset, &[rt::split(rt::k(K + 77))?], &[])?);
    rt::gset(n::G_OWNED_ANYWAY, rt::pattern(rt::k(K + 78), &V::Int(0))?);
    rt::gset(n::G_ON_THE_BODY, rt::pattern(rt::k(K + 79), &V::Int(0))?);
    rt::gset(n::G_CLINICAL, rt::pattern(rt::k(K + 80), &V::Int(0))?);
    rt::gset(n::G_PART_OF_SOMETHING, rt::b(B::frozenset, &[rt::split(rt::k(K + 81))?], &[])?);
    rt::gset(n::G__kind_from_the_owning_line, rt::def(&SIG__kind_from_the_owning_line, vec![V::Undef, V::Undef, rt::k(K + 6 /*  */).clone()], self::_kind_from_the_owning_line));
    rt::gset(n::G_BOUGHT_GENERAL, rt::k(K + 82).clone());
    rt::gset(n::G__known, rt::def(&SIG__known, vec![], self::_known));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![V::Undef, V::None, rt::k(K + 6 /*  */).clone()], self::reply_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
