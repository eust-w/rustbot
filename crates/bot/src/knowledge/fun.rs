//! Generated from `bot/knowledge/fun.py` by tools/py2rs.py.
//!
//! Entertaining on request: a riddle, a fun fact, a quiz question, a toast, a debate.
//!
//! "give me a riddle" and "tell me a fun fact" are the same ask as "tell me a joke": the line
//! wants an amusing thing to be said to it, not a fact looked up about a subject. `chat.py` keeps
//! the jokes, because a joke about a named subject has to be picked from the conversation; the
//! bot had nothing at all for a riddle or a fun fact, and those two lines got the search hedge.
//!
//! So this is a table, not a mechanism. Two entries, each a pool of ready-made replies; the pool
//! is handed over whole and `pick` chooses from it, which is what keeps a person asking for three
//! riddles in a row from getting the same one twice. Nothing here reads the line's subject: the
//! entries only fire on the shape of the ask, so a line that names a subject ("tell me facts about
//! dogs") is left to a module that knows about dogs.
//!
//! A riddle's answer goes in brackets right after the question. Given straight out, it is a riddle
//! the person can enjoy even if they do not want to guess; hidden behind a second turn, it would be
//! a question the bot cannot answer when they say "i give up".

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 185;
const K: u32 = 26326;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 15728;
    pub const G_pick: u32 = 15729;
    pub const G_loss: u32 = 15730;
    pub const G_entry: u32 = 15731;
    pub const G_ANIMAL_NOUNS: u32 = 15732;
    pub const G_ANSWERS: u32 = 15733;
    pub const G_ASKED: u32 = 15734;
    pub const G_SOLVE: u32 = 15735;
    pub const G_DOUBTED: u32 = 15736;
    pub const G_ABOUT: u32 = 15737;
    pub const G__ASK_WORDS: u32 = 15738;
    pub const G__the_line_is_only_the_ask: u32 = 15739;
    pub const G__something_to_hear: u32 = 15740;
    pub const G_TONGUE_TWISTERS: u32 = 15741;
    pub const G_RIDDLES: u32 = 15742;
    pub const G_FUN_FACTS: u32 = 15743;
    pub const G_QUESTIONS: u32 = 15744;
    pub const G_FACTS_ABOUT: u32 = 15745;
    pub const G__FACT_ASKS: u32 = 15746;
    pub const G__FACT_NOT: u32 = 15747;
    pub const G__said_here: u32 = 15748;
    pub const G__COUNTED: u32 = 15749;
    pub const G__the_line_does_not_state_the_fact: u32 = 15750;
    pub const G__a_fact_about: u32 = 15751;
    pub const G_QUIZ_ASK: u32 = 15752;
    pub const G_QUIZ_ME: u32 = 15753;
    pub const G_QUIZ_NOT_A_QUIZ: u32 = 15754;
    pub const G_THING_NAMED: u32 = 15755;
    pub const G_NAMING_ASKED: u32 = 15756;
    pub const G_BOAT_NAMES: u32 = 15757;
    pub const G_BAND_NAMES: u32 = 15758;
    pub const G_SHOP_NAMES: u32 = 15759;
    pub const G_TECH_NAMES: u32 = 15760;
    pub const G_PODCAST_NAMES: u32 = 15761;
    pub const G_GROUP_GAMES: u32 = 15762;
    pub const G_DRAWING_PROMPTS: u32 = 15763;
    pub const G_WRITING_PROMPTS: u32 = 15764;
    pub const G__the_thing_being_named: u32 = 15765;
    pub const G__the_game_the_line_names: u32 = 15766;
    pub const G__a_name_for_the_thing: u32 = 15767;
    pub const G__pool: u32 = 15768;
    pub const G_HOW_TO: u32 = 15769;
    pub const G_WEDDING_TOASTS: u32 = 15770;
    pub const G_BIRTHDAY_TOASTS: u32 = 15771;
    pub const G_RETIREMENT_TOASTS: u32 = 15772;
    pub const G_LEAVING_TOASTS: u32 = 15773;
    pub const G_PLAIN_TOASTS: u32 = 15774;
    pub const G_TOAST_OCCASIONS: u32 = 15775;
    pub const G__toast: u32 = 15776;
    pub const G_DEBATE_TOPICS: u32 = 15777;
    pub const G__the_person_is_the_one_quizzed: u32 = 15778;
    pub const G_SOMETHING_ASKED: u32 = 15779;
    pub const G_ENTRIES: u32 = 15780;
}


/// True when the line asks to be told something and names nothing itself.
///
/// The reading's clean text, not the words the conversation added: a follow-up that leans on the
/// last line is not this row's, because what it is asking about is in the other line.
pub fn _the_line_is_only_the_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clean = V::Undef;
    let mut v_words = V::Undef;
    v_clean = rt::str(&{ let o4 = rt::get(&{ let o6 = v_understood.clone(); if rt::truthy(&o6) { o6 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o4) { o4 } else { { let o1 = rt::get(&{ let o3 = v_understood.clone(); if rt::truthy(&o3) { o3 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* text */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } } } });
    v_words = V::list({ let mut l7: Vec<V> = Vec::new();
    for x8 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 3 /* [a-z']+ */).clone(), rt::lower(&v_clean)?], &[])?)? {
    let v_word = x8;
    if !!rt::contains(&rt::g(n::G__ASK_WORDS), &v_word)? { continue; }
    l7.push(v_word.clone());
    }
l7 });
    return Ok(V::Bool(!rt::truthy(&v_words)));
}
static SIG__the_line_is_only_the_ask: rt::Sig = rt::Sig { name: "_the_line_is_only_the_ask", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A fact or a riddle for a line that asked for something to hear, and nothing else.
///
/// "entertain me" and "amuse me" are the two that want something to join in with, so they get a
/// riddle; everything else in the row wants to be told something, so it gets a fact.
///
/// Nothing here is given to a chat where somebody has just died. The person may still want to be
/// taken out of themselves, but a fact about neutron stars read out two lines after "my mum died
/// last week" is the bot talking over them, and the turn belongs to whatever reads the grief.
pub fn _something_to_hear(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_earlier = V::Undef;
    let mut v_said = V::Undef;
    let mut v_text = V::Undef;
    if rt::truthy(&crate::compose::loss::dying_in_the_chat(&[v_memory.clone(), V::Int(6)])?) {
        return Ok(V::None);
    }
    'l11: for x9 in rt::iter(&rt::slice(&{ let o10 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o10) { o10 } else { V::list(vec![]) } }, &V::Int(-2), &V::None, &V::None)?)? {
        v_earlier = x9;
        v_said = if rt::isa(&v_earlier, &[B::dict]) { rt::get(&v_earlier, rt::k(K + 5 /* user */))? } else { V::None };
        if (rt::truthy(&v_said) && rt::truthy(&crate::compose::loss::reads_as_loss(&[v_said.clone(), V::None, V::Bool(false)])?)) {
            return Ok(V::None);
        }
    }
    v_text = rt::k(K + 0 /*  */).clone();
    if rt::isa(&v_reading, &[B::dict]) {
        v_text = rt::lower(&rt::str(&{ let o13 = rt::get(&v_reading, rt::k(K + 2 /* clean */))?; if rt::truthy(&o13) { o13 } else { { let o12 = rt::get(&v_reading, rt::k(K + 1 /* text */))?; if rt::truthy(&o12) { o12 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    }
    if (rt::contains(&v_text, rt::k(K + 6 /* entertain */))? || rt::contains(&v_text, rt::k(K + 7 /* amuse */))?) {
        return Ok(crate::compose::pick(&[rt::g(n::G_RIDDLES), v_memory.clone(), v_text.clone()])?);
    }
    return Ok(crate::compose::pick(&[rt::g(n::G_FUN_FACTS), v_memory.clone(), v_text.clone()])?);
}
static SIG__something_to_hear: rt::Sig = rt::Sig { name: "_something_to_hear", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// True when `word` is said in `clean` as a word, not inside a longer one.
pub fn _said_here(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_word = a[1].clone();
    return Ok(V::Bool(!rt::is_none(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 8 /* (?<![a-z]) */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 9 /* (?![a-z]) */))?, v_clean.clone()], &[])?)));
}
static SIG__said_here: rt::Sig = rt::Sig { name: "_said_here", params: &["clean", "word"], positional: 2, vararg: false, kwarg: false };

/// False when the line counts something out: that number has its own row.
pub fn _the_line_does_not_state_the_fact(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_clean = V::Undef;
    v_reading = if rt::isa(&v_reading, &[B::dict]) { v_reading.clone() } else { V::dict(rt::Dict::default()) };
    v_clean = rt::add(&rt::add(rt::k(K + 10 /*   */), &rt::lower(&rt::str(&{ let o16 = rt::get(&v_reading, rt::k(K + 2 /* clean */))?; if rt::truthy(&o16) { o16 } else { { let o15 = rt::get(&v_reading, rt::k(K + 1 /* text */))?; if rt::truthy(&o15) { o15 } else { rt::k(K + 0 /*  */).clone() } } } }))?)?, rt::k(K + 10 /*   */))?;
    return Ok(V::Bool(!{ let mut r17 = false;
    'g17: for x18 in rt::iter(&rt::g(n::G__COUNTED))? {
    let v_word = x18;
    if rt::truthy(&self::_said_here(&[v_clean.clone(), v_word.clone()])?) { r17 = true; break 'g17; }
    }
r17 }));
}
static SIG__the_line_does_not_state_the_fact: rt::Sig = rt::Sig { name: "_the_line_does_not_state_the_fact", params: &["reading"], positional: 1, vararg: false, kwarg: false };

/// A fact about the subject the line names, or None when it names none this table holds.
pub fn _a_fact_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v__subject = V::Undef;
    let mut v_words = V::Undef;
    let mut v_facts = V::Undef;
    v_reading = if rt::isa(&v_reading, &[B::dict]) { v_reading.clone() } else { V::dict(rt::Dict::default()) };
    v_clean = rt::add(&rt::add(rt::k(K + 10 /*   */), &rt::lower(&rt::str(&{ let o21 = rt::get(&v_reading, rt::k(K + 2 /* clean */))?; if rt::truthy(&o21) { o21 } else { { let o20 = rt::get(&v_reading, rt::k(K + 1 /* text */))?; if rt::truthy(&o20) { o20 } else { rt::k(K + 0 /*  */).clone() } } } }))?)?, rt::k(K + 10 /*   */))?;
    if !{ let mut r22 = false;
    'g22: for x23 in rt::iter(&rt::g(n::G__FACT_ASKS))? {
    let v_ask = x23;
    if rt::truthy(&self::_said_here(&[v_clean.clone(), v_ask.clone()])?) { r22 = true; break 'g22; }
    }
r22 } {
        return Ok(V::None);
    }
    if { let mut r24 = false;
    'g24: for x25 in rt::iter(&rt::g(n::G__FACT_NOT))? {
    let v_word = x25;
    if rt::truthy(&self::_said_here(&[v_clean.clone(), v_word.clone()])?) { r24 = true; break 'g24; }
    }
r24 } {
        return Ok(V::None);
    }
    'l27: for x26 in rt::iter(&rt::method(&rt::g(n::G_FACTS_ABOUT), "items", &[], &[])?)? {
        let w28 = x26;
        let u28 = rt::unpack(&w28, 2)?;
        v__subject = u28[0].clone();
        let w29 = u28[1].clone();
        let u29 = rt::unpack(&w29, 2)?;
        v_words = u29[0].clone();
        v_facts = u29[1].clone();
        if { let mut r30 = false;
        'g30: for x31 in rt::iter(&v_words)? {
        let v_word = x31;
        if rt::truthy(&self::_said_here(&[v_clean.clone(), v_word.clone()])?) { r30 = true; break 'g30; }
        }
r30 } {
            return Ok(crate::compose::pick(&[v_facts.clone(), v_memory.clone(), v_clean.clone()])?);
        }
    }
    return Ok(V::None);
}
static SIG__a_fact_about: rt::Sig = rt::Sig { name: "_a_fact_about", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// The thing of the ones above that the line names, longest phrase first.
pub fn _the_thing_being_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_best = V::Undef;
    let mut v_one = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 10 /*   */), &rt::str(&{ let o32 = rt::get(&{ let o34 = v_understood.clone(); if rt::truthy(&o34) { o34 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o32) { o32 } else { rt::k(K + 0 /*  */).clone() } }))?, rt::k(K + 10 /*   */))?;
    v_best = rt::k(K + 0 /*  */).clone();
    'l36: for x35 in rt::iter(&rt::g(n::G_THING_NAMED))? {
        v_one = x35;
        if (rt::gt(&V::int(rt::len(&v_one)?), &V::int(rt::len(&v_best)?))? && rt::contains(&rt::method(&v_text, "replace", &[rt::k(K + 11 /* 's */).clone(), rt::k(K + 0 /*  */).clone()], &[])?, &rt::add(&rt::add(rt::k(K + 10 /*   */), &v_one)?, rt::k(K + 10 /*   */))?)?) {
            v_best = v_one.clone();
        }
    }
    return Ok(v_best.clone());
}
static SIG__the_thing_being_named: rt::Sig = rt::Sig { name: "_the_thing_being_named", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The game the line names, or one of the pool when it names none.
///
/// "play two truths and a lie" is a request for that game, and a pool that only fires on the
/// shape of the ask answered it with the alphabet game.
pub fn _the_game_the_line_names(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_understood = V::Undef;
    let mut v_text = V::Undef;
    let mut v_marks = V::Undef;
    let mut v_line = V::Undef;
    let mut v_mark = V::Undef;
    let mut v_pool = V::Undef;
    v_understood = if rt::isa(&v_reading, &[B::dict]) { v_reading.clone() } else { V::dict(rt::Dict::default()) };
    v_text = rt::add(&rt::add(rt::k(K + 10 /*   */), &rt::str(&{ let o38 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o38) { o38 } else { rt::k(K + 0 /*  */).clone() } }))?, rt::k(K + 10 /*   */))?;
    'l40: for x39 in rt::iter(&V::tuple(vec![V::tuple(vec![rt::k(K + 12).clone(), rt::index(&rt::g(n::G_GROUP_GAMES), &V::Int(0))?]), V::tuple(vec![rt::k(K + 13).clone(), rt::index(&rt::g(n::G_GROUP_GAMES), &V::Int(1))?]), V::tuple(vec![rt::k(K + 14).clone(), rt::index(&rt::g(n::G_GROUP_GAMES), &V::Int(2))?]), V::tuple(vec![rt::k(K + 15).clone(), rt::index(&rt::g(n::G_GROUP_GAMES), &V::Int(3))?])]))? {
        let w41 = x39;
        let u41 = rt::unpack(&w41, 2)?;
        v_marks = u41[0].clone();
        v_line = u41[1].clone();
        'l43: for x42 in rt::iter(&v_marks)? {
            v_mark = x42;
            if rt::contains(&v_text, &v_mark)? {
                return Ok(v_line.clone());
            }
        }
    }
    v_pool = rt::g(n::G_GROUP_GAMES);
    if !{ let mut r44 = false;
    'g44: for x45 in rt::iter(rt::k(K + 16))? {
    let v_word = x45;
    if rt::contains(&v_text, &v_word)? { r44 = true; break 'g44; }
    }
r44 } {
        v_pool = rt::slice(&rt::g(n::G_GROUP_GAMES), &V::None, &V::Int(3), &V::None)?;
    }
    return Ok(crate::compose::pick(&[v_pool.clone(), v_memory.clone(), v_text.clone()])?);
}
static SIG__the_game_the_line_names: rt::Sig = rt::Sig { name: "_the_game_the_line_names", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// Three names and the rule they follow, for the thing the line names.
pub fn _a_name_for_the_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_understood = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_names = V::Undef;
    v_understood = if rt::isa(&v_reading, &[B::dict]) { v_reading.clone() } else { V::dict(rt::Dict::default()) };
    v_thing = self::_the_thing_being_named(&[v_understood.clone()])?;
    if rt::contains(rt::k(K + 17), &v_thing)? {
        let p47_0 = rt::k(K + 18 /* a boat */).clone();
        let p47_1 = rt::g(n::G_BOAT_NAMES);
        v_lead = p47_0;
        v_names = p47_1;
    } else {
        if rt::contains(rt::k(K + 19), &v_thing)? {
            let p48_0 = rt::k(K + 20 /* a band */).clone();
            let p48_1 = rt::g(n::G_BAND_NAMES);
            v_lead = p48_0;
            v_names = p48_1;
        } else {
            if rt::eq_str(&v_thing, "podcast") {
                let p49_0 = rt::k(K + 22 /* a podcast */).clone();
                let p49_1 = rt::g(n::G_PODCAST_NAMES);
                v_lead = p49_0;
                v_names = p49_1;
            } else {
                if rt::contains(rt::k(K + 23), &v_thing)? {
                    let p50_0 = rt::k(K + 24 /* a business */).clone();
                    let p50_1 = rt::g(n::G_SHOP_NAMES);
                    v_lead = p50_0;
                    v_names = p50_1;
                } else {
                    let p51_0 = rt::k(K + 25 /* it */).clone();
                    let p51_1 = rt::g(n::G_TECH_NAMES);
                    v_lead = p51_0;
                    v_names = p51_1;
                }
            }
        }
    }
    return Ok(rt::rem(rt::k(K + 26), &V::tuple(vec![rt::index(&v_names, &V::Int(0))?, rt::index(&v_names, &V::Int(1))?, rt::index(&v_names, &V::Int(2))?, rt::lower(&rt::index(&v_names, &V::Int(0))?)?]))?);
}
static SIG__a_name_for_the_thing: rt::Sig = rt::Sig { name: "_a_name_for_the_thing", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// A reply that chooses from a pool, seeded with the line.
///
/// Without the line, every first turn of every conversation chooses the same item - the seed is
/// the turn number - so "give me a riddle" and "tell me a fun fact" would open alike and a chat
/// of one riddle would always be the same riddle. With it, the choice moves with what was asked
/// and stays the same for the same words, which is what a comparison run needs.
pub fn _pool(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_options = a[0].clone();
    let mut v_choose = V::Undef;
    v_choose = { static SIG: rt::Sig = rt::Sig { name: "choose", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![V::Undef, V::None]; let v_options = v_options.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_text = V::Undef;
    v_text = rt::k(K + 0 /*  */).clone();
    if rt::isa(&v_reading, &[B::dict]) {
        v_text = rt::str(&{ let o53 = rt::get(&v_reading, rt::k(K + 1 /* text */))?; if rt::truthy(&o53) { o53 } else { { let o52 = rt::get(&v_reading, rt::k(K + 2 /* clean */))?; if rt::truthy(&o52) { o52 } else { rt::k(K + 0 /*  */).clone() } } } });
    }
    return Ok(crate::compose::pick(&[v_options.clone(), v_memory.clone(), v_text.clone()])?);
}) };
    return Ok(v_choose.clone());
}
static SIG__pool: rt::Sig = rt::Sig { name: "_pool", params: &["options"], positional: 1, vararg: false, kwarg: false };

/// The toast for the occasion the line names, or a plain one when it names none.
pub fn _toast(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_joined = V::Undef;
    let mut v__ = V::Undef;
    let mut v_occasion_words = V::Undef;
    let mut v_pool = V::Undef;
    v_words = V::list({ let mut l54: Vec<V> = Vec::new();
    for x55 in rt::iter(&{ let o56 = rt::get(&v_understood, rt::k(K + 27 /* words */))?; if rt::truthy(&o56) { o56 } else { V::list(vec![]) } })? {
    let v_word = x55;
    l54.push(rt::lower(&rt::str(&v_word))?);
    }
l54 });
    v_joined = rt::method(rt::k(K + 10 /*   */), "join", &[v_words.clone()], &[])?;
    'l58: for x57 in rt::iter(&rt::g(n::G_TOAST_OCCASIONS))? {
        let w59 = x57;
        let u59 = rt::unpack(&w59, 3)?;
        v__ = u59[0].clone();
        v_occasion_words = u59[1].clone();
        v_pool = u59[2].clone();
        if { let mut r60 = false;
        'g60: for x61 in rt::iter(&v_occasion_words)? {
        let v_word = x61;
        if rt::contains(&v_joined, &v_word)? { r60 = true; break 'g60; }
        }
r60 } {
            return Ok(crate::compose::pick(&[v_pool.clone(), v_memory.clone(), v_joined.clone()])?);
        }
    }
    return Ok(crate::compose::pick(&[rt::g(n::G_PLAIN_TOASTS), v_memory.clone(), v_joined.clone()])?);
}
static SIG__toast: rt::Sig = rt::Sig { name: "_toast", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The row answers only when the line asks for a question to answer.
///
/// The key words alone find "a question" and "me" in a line about somebody else: "she gave me a
/// question to answer", "he asked me a question", "my daughter asked me a question" all carry
/// them, and the person had said nothing about wanting to be quizzed. The reading says which
/// way round it is (`wants_a_quiz`: the hand-over verb opens the line, or stands behind nothing
/// but a modal or a courtesy), so a third person handing a question over gets its own answer
/// back and the ask still gets a question.
pub fn _the_person_is_the_one_quizzed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::get(&v_understood, rt::k(K + 28 /* wants_a_quiz */))?)));
}
static SIG__the_person_is_the_one_quizzed: rt::Sig = rt::Sig { name: "_the_person_is_the_one_quizzed", params: &["understood"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_loss, rt::import_from(crate::compose::ID, "loss")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANIMAL_NOUNS, rt::import_from(crate::knowledge::pets::ID, "ANIMAL_NOUNS")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 29).clone());
    rt::gset(n::G_ASKED, rt::k(K + 30).clone());
    rt::gset(n::G_SOLVE, rt::k(K + 31).clone());
    rt::gset(n::G_DOUBTED, rt::k(K + 32).clone());
    rt::gset(n::G_ABOUT, rt::k(K + 33).clone());
    rt::gset(n::G__ASK_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 34))?], &[])?);
    rt::gset(n::G__the_line_is_only_the_ask, rt::def(&SIG__the_line_is_only_the_ask, vec![], self::_the_line_is_only_the_ask));
    rt::gset(n::G__something_to_hear, rt::def(&SIG__something_to_hear, vec![V::Undef, V::None], self::_something_to_hear));
    rt::gset(n::G_TONGUE_TWISTERS, rt::k(K + 35).clone());
    rt::gset(n::G_RIDDLES, rt::k(K + 36).clone());
    rt::gset(n::G_FUN_FACTS, rt::k(K + 37).clone());
    rt::gset(n::G_QUESTIONS, rt::k(K + 38).clone());
    rt::gset(n::G_FACTS_ABOUT, rt::k(K + 39).clone());
    rt::gset(n::G__FACT_ASKS, rt::k(K + 40).clone());
    rt::gset(n::G__FACT_NOT, rt::k(K + 41).clone());
    rt::gset(n::G__said_here, rt::def(&SIG__said_here, vec![], self::_said_here));
    rt::gset(n::G__COUNTED, rt::k(K + 42).clone());
    rt::gset(n::G__the_line_does_not_state_the_fact, rt::def(&SIG__the_line_does_not_state_the_fact, vec![], self::_the_line_does_not_state_the_fact));
    rt::gset(n::G__a_fact_about, rt::def(&SIG__a_fact_about, vec![], self::_a_fact_about));
    rt::gset(n::G_QUIZ_ASK, rt::k(K + 43).clone());
    rt::gset(n::G_QUIZ_ME, rt::k(K + 44).clone());
    rt::gset(n::G_QUIZ_NOT_A_QUIZ, rt::k(K + 45).clone());
    rt::gset(n::G_THING_NAMED, rt::k(K + 46).clone());
    rt::gset(n::G_NAMING_ASKED, rt::k(K + 47).clone());
    rt::gset(n::G_BOAT_NAMES, rt::k(K + 48).clone());
    rt::gset(n::G_BAND_NAMES, rt::k(K + 49).clone());
    rt::gset(n::G_SHOP_NAMES, rt::k(K + 50).clone());
    rt::gset(n::G_TECH_NAMES, rt::k(K + 51).clone());
    rt::gset(n::G_PODCAST_NAMES, rt::k(K + 52).clone());
    rt::gset(n::G_GROUP_GAMES, rt::k(K + 53).clone());
    rt::gset(n::G_DRAWING_PROMPTS, rt::k(K + 54).clone());
    rt::gset(n::G_WRITING_PROMPTS, rt::k(K + 55).clone());
    rt::gset(n::G__the_thing_being_named, rt::def(&SIG__the_thing_being_named, vec![], self::_the_thing_being_named));
    rt::gset(n::G__the_game_the_line_names, rt::def(&SIG__the_game_the_line_names, vec![V::Undef, V::None], self::_the_game_the_line_names));
    rt::gset(n::G__a_name_for_the_thing, rt::def(&SIG__a_name_for_the_thing, vec![V::Undef, V::None], self::_a_name_for_the_thing));
    rt::gset(n::G__pool, rt::def(&SIG__pool, vec![], self::_pool));
    rt::gset(n::G_HOW_TO, rt::k(K + 56).clone());
    rt::gset(n::G_WEDDING_TOASTS, rt::k(K + 57).clone());
    rt::gset(n::G_BIRTHDAY_TOASTS, rt::k(K + 58).clone());
    rt::gset(n::G_RETIREMENT_TOASTS, rt::k(K + 59).clone());
    rt::gset(n::G_LEAVING_TOASTS, rt::k(K + 60).clone());
    rt::gset(n::G_PLAIN_TOASTS, rt::k(K + 61).clone());
    rt::gset(n::G_TOAST_OCCASIONS, V::tuple(vec![V::tuple(vec![rt::k(K + 62 /* wedding */).clone(), rt::k(K + 63).clone(), rt::g_checked(n::G_WEDDING_TOASTS, "WEDDING_TOASTS")?]), V::tuple(vec![rt::k(K + 64 /* birthday */).clone(), rt::k(K + 65).clone(), rt::g_checked(n::G_BIRTHDAY_TOASTS, "BIRTHDAY_TOASTS")?]), V::tuple(vec![rt::k(K + 66 /* retirement */).clone(), rt::k(K + 67).clone(), rt::g_checked(n::G_RETIREMENT_TOASTS, "RETIREMENT_TOASTS")?]), V::tuple(vec![rt::k(K + 68 /* leaving */).clone(), rt::k(K + 69).clone(), rt::g_checked(n::G_LEAVING_TOASTS, "LEAVING_TOASTS")?])]));
    rt::gset(n::G__toast, rt::def(&SIG__toast, vec![], self::_toast));
    rt::gset(n::G_DEBATE_TOPICS, rt::k(K + 70).clone());
    rt::gset(n::G__the_person_is_the_one_quizzed, rt::def(&SIG__the_person_is_the_one_quizzed, vec![], self::_the_person_is_the_one_quizzed));
    rt::gset(n::G_SOMETHING_ASKED, rt::k(K + 71).clone());
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 72 /* toast */).clone(), V::tuple(vec![rt::k(K + 73).clone(), rt::add(&rt::g_checked(n::G_ASKED, "ASKED")?, rt::k(K + 74))?]), rt::g(n::G__toast), rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_HOW_TO, "HOW_TO")?, rt::k(K + 75))?, &rt::g_checked(n::G_ANIMAL_NOUNS, "ANIMAL_NOUNS")?)?, rt::k(K + 76))?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 77 /* raise-a-toast */).clone(), rt::k(K + 78).clone(), rt::g(n::G__toast), rt::k(K + 79).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 80 /* debate-topic */).clone(), V::tuple(vec![rt::k(K + 81).clone(), rt::add(&rt::g_checked(n::G_ASKED, "ASKED")?, rt::k(K + 82))?]), self::_pool(&[rt::g_checked(n::G_DEBATE_TOPICS, "DEBATE_TOPICS")?])?, rt::add(&rt::g_checked(n::G_HOW_TO, "HOW_TO")?, rt::k(K + 83))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 84 /* riddle */).clone(), V::tuple(vec![rt::k(K + 85).clone(), rt::add(&rt::g_checked(n::G_ASKED, "ASKED")?, rt::k(K + 86))?]), self::_pool(&[rt::g_checked(n::G_RIDDLES, "RIDDLES")?])?, rt::add(&rt::g_checked(n::G_SOLVE, "SOLVE")?, &rt::g_checked(n::G_ABOUT, "ABOUT")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 87 /* tongue-twister */).clone(), V::tuple(vec![rt::k(K + 88).clone(), rt::add(&rt::g_checked(n::G_ASKED, "ASKED")?, rt::k(K + 89))?]), self::_pool(&[rt::g_checked(n::G_TONGUE_TWISTERS, "TONGUE_TWISTERS")?])?, rt::add(&rt::add(&rt::g_checked(n::G_SOLVE, "SOLVE")?, &rt::g_checked(n::G_ABOUT, "ABOUT")?)?, rt::k(K + 90))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 91 /* fact-about-a-thing */).clone(), V::tuple(vec![V::tuple({ let mut l62: Vec<V> = Vec::new();
    for x63 in rt::iter(&rt::method(&rt::g_checked(n::G_FACTS_ABOUT, "FACTS_ABOUT")?, "values", &[], &[])?)? {
    let u64 = rt::unpack(&x63, 2)?;
    let v_words = u64[0].clone();
    let v__facts = u64[1].clone();
    for x65 in rt::iter(&v_words)? {
    let v_word = x65;
    l62.push(v_word.clone());
    }
    }
l62 }), rt::g_checked(n::G__FACT_ASKS, "_FACT_ASKS")?]), rt::g(n::G__a_fact_about), rt::g_checked(n::G__FACT_NOT, "_FACT_NOT")?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_line_does_not_state_the_fact), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 92 /* fun-fact */).clone(), V::tuple(vec![rt::k(K + 93).clone(), rt::add(&rt::g_checked(n::G_ASKED, "ASKED")?, rt::k(K + 94))?]), self::_pool(&[rt::g_checked(n::G_FUN_FACTS, "FUN_FACTS")?])?, rt::add(&rt::g_checked(n::G_ABOUT, "ABOUT")?, &rt::g_checked(n::G_DOUBTED, "DOUBTED")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 95 /* something-to-hear */).clone(), V::tuple(vec![rt::g_checked(n::G_SOMETHING_ASKED, "SOMETHING_ASKED")?, rt::add(&rt::g_checked(n::G_ASKED, "ASKED")?, &rt::g_checked(n::G_SOMETHING_ASKED, "SOMETHING_ASKED")?)?]), rt::g(n::G__something_to_hear), rt::add(&rt::g_checked(n::G_ABOUT, "ABOUT")?, &rt::g_checked(n::G_DOUBTED, "DOUBTED")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_line_is_only_the_ask), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 96 /* quiz-question */).clone(), V::tuple(vec![rt::g_checked(n::G_QUIZ_ASK, "QUIZ_ASK")?, rt::g_checked(n::G_QUIZ_ME, "QUIZ_ME")?]), self::_pool(&[rt::g_checked(n::G_QUESTIONS, "QUESTIONS")?])?, rt::g_checked(n::G_QUIZ_NOT_A_QUIZ, "QUIZ_NOT_A_QUIZ")?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_person_is_the_one_quizzed), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 97 /* quiz-night */).clone(), rt::k(K + 98).clone(), rt::k(K + 99).clone(), rt::k(K + 100).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 101 /* name-a-thing */).clone(), V::tuple(vec![rt::g_checked(n::G_THING_NAMED, "THING_NAMED")?, rt::g_checked(n::G_NAMING_ASKED, "NAMING_ASKED")?]), rt::g(n::G__a_name_for_the_thing), rt::k(K + 102).clone(), V::Int(0), rt::add(&rt::g_checked(n::G_THING_NAMED, "THING_NAMED")?, rt::k(K + 103))?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 104 /* group-game */).clone(), V::tuple(vec![rt::k(K + 105).clone(), rt::add(&rt::g_checked(n::G_ASKED, "ASKED")?, rt::k(K + 106))?]), rt::g(n::G__the_game_the_line_names), rt::add(&rt::g_checked(n::G_HOW_TO, "HOW_TO")?, rt::k(K + 107))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 108 /* drawing-prompt */).clone(), V::tuple(vec![rt::k(K + 109).clone(), rt::add(&rt::g_checked(n::G_ASKED, "ASKED")?, rt::k(K + 110))?]), self::_pool(&[rt::g_checked(n::G_DRAWING_PROMPTS, "DRAWING_PROMPTS")?])?, rt::add(&rt::g_checked(n::G_HOW_TO, "HOW_TO")?, rt::k(K + 111))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 112 /* writing-prompt */).clone(), V::tuple(vec![rt::k(K + 113).clone(), rt::add(&rt::g_checked(n::G_ASKED, "ASKED")?, rt::k(K + 114))?]), self::_pool(&[rt::g_checked(n::G_WRITING_PROMPTS, "WRITING_PROMPTS")?])?, rt::add(&rt::g_checked(n::G_HOW_TO, "HOW_TO")?, rt::k(K + 115))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    Ok(())
}
