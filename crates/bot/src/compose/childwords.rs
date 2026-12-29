//! Generated from `bot/compose/childwords.py` by tools/py2rs.py.
//!
//! The words for a child, asked for one turn after the death.
//!
//! `my husband died this morning and i have to tell the kids` is answered by the composer's pool for
//! the first hour (the condolence, then the one thing worth knowing). The person then asks the
//! follow-up every parent asks - "how do i tell a 4 year old", "what do i say to my son" - and
//! without this reading the line goes to whatever else matches the child in it: the card on screen
//! time ("Match the limit to the age: under two, video calls and the odd photo only"), the search
//! hedge, or the drafter that asks them to send the gist so it can be written up. None of those is
//! the words.
//!
//! Two callers need the same reading, which is why it lives here on its own:
//!
//! * bot/compose/fallback.py answers the ask from `THE_WORDS_FOR_A_CHILD`;
//! * bot/modules/arbiter.py gives it the turn over the card that matched the age, because a card
//!   about screen time answers how many hours and this turn is "what do i say".
//!
//! The reading is narrow on purpose: it needs the ask shape, a child named in the ask, and a death
//! in the thread the bot has just been condoled about. The same ask in an ordinary conversation
//! ("we are moving in june" / "how do i tell my son") keeps its card, and a line that names its own
//! subject ("how do i tell my son that i lost my job") keeps its own answer.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 17;
const K: u32 = 701;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 601;
    pub const G_A_CHILD_DIED: u32 = 602;
    pub const G_A_DEATH_IN_THE_LINE: u32 = 603;
    pub const G_A_SUICIDE_IN_THE_LINE: u32 = 604;
    pub const G_TELL_ASK: u32 = 605;
    pub const G_A_CHILD_IN_THE_ASK: u32 = 606;
    pub const G_TAIL_FILLER: u32 = 607;
    pub const G_TAIL_ABOUT_THE_ONE_WHO_DIED: u32 = 608;
    pub const G__A_PERSON_IN_THE_TAIL: u32 = 609;
    pub const G_A_DEATH_IN_THE_TAIL: u32 = 610;
    pub const G__the_tail_after_the_child: u32 = 611;
    pub const G__the_tail_is_about_the_death: u32 = 612;
    pub const G_THE_WORDS_FOR_A_CHILD: u32 = 613;
    pub const G_a_death_in_the_thread: u32 = 614;
    pub const G_asks_the_words_for_a_child: u32 = 615;
    pub const G__the_last_few_lines: u32 = 616;
}


/// The words after the last child named in the ask, or None when no child is named.
pub fn _the_tail_after_the_child(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_last = V::Undef;
    let mut v_match = V::Undef;
    v_last = V::None;
    'l2: for x1 in rt::iter(&rt::method(&rt::g(n::G_A_CHILD_IN_THE_ASK), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x1;
        v_last = v_match.clone();
    }
    if rt::is_none(&v_last) {
        return Ok(V::None);
    }
    return Ok(rt::slice(&v_text, &rt::method(&v_last, "end", &[], &[])?, &V::None, &V::None)?);
}
static SIG__the_tail_after_the_child: rt::Sig = rt::Sig { name: "_the_tail_after_the_child", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when what follows the child leaves the ask about the death, and not about something else.
pub fn _the_tail_is_about_the_death(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_tail = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    v_words = rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), { let o3 = v_tail.clone(); if rt::truthy(&o3) { o3 } else { rt::k(K + 1 /*  */).clone() } }], &[])?;
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_DEATH_IN_THE_TAIL), "search", &[v_tail.clone()], &[])?) {
        return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__A_PERSON_IN_THE_TAIL), "search", &[v_tail.clone()], &[])?)));
    }
    'l5: for x4 in rt::iter(&v_words)? {
        v_word = x4;
        if (rt::contains(&rt::g(n::G_TAIL_FILLER), &v_word)? || rt::contains(&rt::g(n::G_TAIL_ABOUT_THE_ONE_WHO_DIED), &v_word)?) {
            continue 'l5;
        }
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__the_tail_is_about_the_death: rt::Sig = rt::Sig { name: "_the_tail_is_about_the_death", params: &["tail"], positional: 1, vararg: false, kwarg: false };

/// True when the person said a death in one of their last few lines.
///
/// The bot's own last line is not enough to go on: the condolence for "my mum died yesterday"
/// comes from another module's pool (bot/compose/loss.py, LOSS_REPLIES), so a death said one
/// turn ago reads as no thread at all when only the composer's own pools are checked, and the
/// ask after it went to the search hedge. The person's own lines say what the conversation is
/// about, and two asks in a row ("how do i tell a 4 year old", then "what about my son") both
/// still have the death behind them.
pub fn a_death_in_the_thread(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_look_back = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    v_turns = V::list({ let mut l6: Vec<V> = Vec::new();
    for x7 in rt::iter(&{ let o8 = rt::get(&v_memory, rt::k(K + 2 /* turns */))?; if rt::truthy(&o8) { o8 } else { V::list(vec![]) } })? {
    let v_t = x7;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l6.push(v_t.clone());
    }
l6 });
    'l10: for x9 in rt::iter(&rt::slice(&v_turns, &rt::neg(&v_look_back)?, &V::None, &V::None)?)? {
        v_turn = x9;
        v_said = rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o11 = rt::get(&v_turn, rt::k(K + 4 /* user */))?; if rt::truthy(&o11) { o11 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
        if (rt::truthy(&v_said) && rt::truthy(&rt::method(&rt::g(n::G_A_DEATH_IN_THE_LINE), "search", &[v_said.clone()], &[])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG_a_death_in_the_thread: rt::Sig = rt::Sig { name: "a_death_in_the_thread", params: &["memory", "look_back"], positional: 2, vararg: false, kwarg: false };

/// A how-do-I-tell ask about a child, in a thread where somebody has died.
///
/// Narrow on purpose. Both halves are needed: the ask shape and the thread. A line inside a
/// loss thread that is not this ask keeps its own answer, and this ask outside a loss thread is
/// an everyday how-to. A suicide among the people they know is left to the safety readings, and
/// a line whose speaker names the child who died is not the same telling ("my son died and I
/// have to tell my daughter" is the condolence's turn, which the readings above already give).
pub fn asks_the_words_for_a_child(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_thread = V::Undef;
    let mut v_tail = V::Undef;
    v_text = rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o12 = v_clean.clone(); if rt::truthy(&o12) { o12 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_text) {
        return Ok(V::Bool(false));
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G_TELL_ASK), "search", &[v_text.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_A_CHILD_IN_THE_ASK), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    let r13: Result<(), rt::Exc> = 't13: {
        if !rt::truthy(&rt::tr!('t13, self::a_death_in_the_thread(&[v_memory.clone(), V::Int(3)]))) {
            return Ok(V::Bool(false));
        }
        v_thread = rt::tr!('t13, self::_the_last_few_lines(&[v_memory.clone(), V::Int(4)]));
        Ok(())
    };
    if let Err(e13) = r13 {
        {
            return Ok(V::Bool(false));
        }
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_SUICIDE_IN_THE_LINE), "search", &[v_thread.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_SUICIDE_IN_THE_LINE), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_CHILD_DIED), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_tail = self::_the_tail_after_the_child(&[v_text.clone()])?;
    if (rt::is_none(&v_tail) || !rt::truthy(&self::_the_tail_is_about_the_death(&[v_tail.clone()])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG_asks_the_words_for_a_child: rt::Sig = rt::Sig { name: "asks_the_words_for_a_child", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// The recent lines of the conversation, the person's and the bot's, as one string.
pub fn _the_last_few_lines(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_look_back = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_lines = V::Undef;
    let mut v_turn = V::Undef;
    v_turns = V::list({ let mut l14: Vec<V> = Vec::new();
    for x15 in rt::iter(&{ let o16 = rt::get(&v_memory, rt::k(K + 2 /* turns */))?; if rt::truthy(&o16) { o16 } else { V::list(vec![]) } })? {
    let v_t = x15;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l14.push(v_t.clone());
    }
l14 });
    v_lines = V::list(vec![]);
    'l18: for x17 in rt::iter(&rt::slice(&v_turns, &rt::neg(&v_look_back)?, &V::None, &V::None)?)? {
        v_turn = x17;
        let _ = rt::method(&v_lines, "append", &[rt::str(&{ let o19 = rt::get(&v_turn, rt::k(K + 4 /* user */))?; if rt::truthy(&o19) { o19 } else { rt::k(K + 1 /*  */).clone() } })], &[])?;
        let _ = rt::method(&v_lines, "append", &[rt::str(&{ let o20 = rt::get(&v_turn, rt::k(K + 5 /* bot */))?; if rt::truthy(&o20) { o20 } else { rt::k(K + 1 /*  */).clone() } })], &[])?;
    }
    return Ok(rt::lower(&rt::method(rt::k(K + 3 /*   */), "join", &[v_lines.clone()], &[])?)?);
}
static SIG__the_last_few_lines: rt::Sig = rt::Sig { name: "_the_last_few_lines", params: &["memory", "look_back"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_A_CHILD_DIED, rt::import_from(crate::compose::fallback::ID, "A_CHILD_DIED")?);
    rt::gset(n::G_A_DEATH_IN_THE_LINE, rt::import_from(crate::compose::fallback::ID, "A_DEATH_IN_THE_LINE")?);
    rt::gset(n::G_A_SUICIDE_IN_THE_LINE, rt::import_from(crate::compose::fallback::ID, "A_SUICIDE_IN_THE_LINE")?);
    rt::gset(n::G_TELL_ASK, rt::pattern(rt::k(K + 6), &V::Int(0))?);
    rt::gset(n::G_A_CHILD_IN_THE_ASK, rt::pattern(rt::k(K + 7), &V::Int(0))?);
    rt::gset(n::G_TAIL_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 8))?], &[])?);
    rt::gset(n::G_TAIL_ABOUT_THE_ONE_WHO_DIED, rt::b(B::frozenset, &[rt::split(rt::k(K + 9))?], &[])?);
    rt::gset(n::G__A_PERSON_IN_THE_TAIL, rt::pattern(rt::k(K + 10), &V::Int(0))?);
    rt::gset(n::G_A_DEATH_IN_THE_TAIL, rt::pattern(rt::k(K + 11), &V::Int(0))?);
    rt::gset(n::G__the_tail_after_the_child, rt::def(&SIG__the_tail_after_the_child, vec![], self::_the_tail_after_the_child));
    rt::gset(n::G__the_tail_is_about_the_death, rt::def(&SIG__the_tail_is_about_the_death, vec![], self::_the_tail_is_about_the_death));
    rt::gset(n::G_THE_WORDS_FOR_A_CHILD, rt::k(K + 12).clone());
    rt::gset(n::G_a_death_in_the_thread, rt::def(&SIG_a_death_in_the_thread, vec![V::Undef, V::Int(3)], self::a_death_in_the_thread));
    rt::gset(n::G_asks_the_words_for_a_child, rt::def(&SIG_asks_the_words_for_a_child, vec![], self::asks_the_words_for_a_child));
    rt::gset(n::G__the_last_few_lines, rt::def(&SIG__the_last_few_lines, vec![V::Undef, V::Int(4)], self::_the_last_few_lines));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
