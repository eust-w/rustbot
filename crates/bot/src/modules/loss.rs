//! Generated from `bot/modules/loss.py` by tools/py2rs.py.
//!
//! A death is never small talk, and never a topic a gift entry can win.
//!
//! "My dad died in march" used to get "Got it.", and "some days i can't get out of bed since my mum
//! died" got a present-buying answer, because a topic entry matched the word "mum". The reading and
//! the pools live in `bot/compose/loss.py`: plain sympathy for the user's own loss, what to say to
//! the person who had the loss, words for a condolence card, a normalising answer to a question
//! about grief, and company for a short follow-up ("it was really hard").
//!
//! This module is the speaker for those lines, so it says what it answers in two ways:
//!
//! * `ANSWERS = ("loss", "grief")` — the topics, like every other module;
//! * `ANSWERS_INSTEAD = ("loss", "grief")` — it answers *in place of* the topic entries. A topic
//!   entry matches a word or a topic id of the line ("mum", "cat", "card"), so on a bereavement
//!   line it answers a different question; the arbiter lets a declaring module answer instead, and
//!   the safety band still comes first;
//! * `DEFERS_TO = loss.acknowledges` — it stands back when another candidate's reply already
//!   acknowledges the death and knows something more about it.
//!
//! It proposes only a line it is sure of, so a false reading would take a turn — that is why the
//! read demands a person or a pet behind the death word (bot/compose/loss.py).

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 463;
const K: u32 = 69775;

/// Where this module keeps its names.
pub mod n {
    pub const G_fit: u32 = 35413;
    pub const G_loss: u32 = 35414;
    pub const G_pick: u32 = 35415;
    pub const G_understand: u32 = 35416;
    pub const G_PRIORITY: u32 = 35417;
    pub const G_ANSWERS: u32 = 35418;
    pub const G_ANSWERS_INSTEAD: u32 = 35419;
    pub const G_defers_to: u32 = 35420;
    pub const G_DEFERS_TO: u32 = 35421;
    pub const G_respond: u32 = 35422;
    pub const G__the_missing_said: u32 = 35423;
    pub const G__reading: u32 = 35424;
    pub const G__same: u32 = 35425;
    pub const G__options: u32 = 35426;
    pub const G__mood: u32 = 35427;
    pub const G__cues: u32 = 35428;
}


/// True when the entry's reply should keep the turn.
///
/// Five things have to hold: the entry says the sad thing itself, the death in the line is a
/// pet's ("my aunt died and her dog needs a home" is not the pets entry's line), the line asks
/// what to do rather than how the person feels ("my cat died and i keep crying"), something is
/// asked at all ("my dog died" on its own is a person who needs to be met, not a request for the
/// cremation card), and the ask is one the entry answers ("can we bury him at home", not "when
/// should i get another one"). The last two are separate because a line can ask for a decision
/// the card has no answer to, and a hamster does not get a paw print for "is it my fault".
pub fn defers_to(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_want = V::Undef;
    if (rt::truthy(&crate::compose::loss::acknowledges(&[v_reply.clone()])?) && rt::truthy(&crate::compose::loss::a_pet_died(&[v_line.clone()])?) && !rt::truthy(&crate::compose::loss::names_a_feeling(&[v_line.clone()])?) && rt::truthy(&crate::compose::loss::asks_for_a_decision(&[v_line.clone()])?) && rt::truthy(&crate::compose::loss::asks_about_the_remains(&[v_line.clone(), V::None])?)) {
        return Ok(V::Bool(true));
    }
    if (!rt::truthy(&crate::compose::loss::asks_the_administration(&[v_line.clone()])?) || rt::truthy(&crate::compose::loss::names_a_feeling(&[v_line.clone()])?)) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&crate::compose::loss::is_about_the_paperwork(&[v_reply.clone(), v_line.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_want = crate::compose::fit::wants(&[crate::understanding::understand(&[v_line.clone(), V::None])?, V::None])?;
    return Ok(V::Bool((rt::truthy(&v_want) && rt::truthy(&rt::call(&rt::g(crate::compose::fit::n::G_gives), &[v_reply.clone(), v_want.clone(), v_line.clone()], &[])?))));
}
static SIG_defers_to: rt::Sig = rt::Sig { name: "defers_to", params: &["reply", "line"], positional: 2, vararg: false, kwarg: false };

/// The reply a death asks for, or None when this is an ordinary line.
///
/// A follow-up ("it was really hard", "what do i even say to him") is read the same way while
/// the bot's own last replies were about the loss; a change of subject ends it.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_understood = V::Undef;
    let mut v_clean = V::Undef;
    let mut v_words = V::Undef;
    let mut v_options = V::Undef;
    let mut v_reply = V::Undef;
    v_understood = self::_reading(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&rt::get(&v_understood, rt::k(K + 0 /* about_bot */))?) {
        return Ok(V::None);
    }
    v_clean = rt::get(&v_understood, rt::k(K + 1 /* clean */))?;
    v_words = rt::get(&v_understood, rt::k(K + 2 /* words */))?;
    if !rt::isa(&v_words, &[B::list]) {
        v_words = V::None;
    }
    v_options = self::_options(&[v_text.clone(), v_memory.clone(), v_clean.clone(), v_understood.clone(), v_words.clone()])?;
    if !rt::truthy(&v_options) {
        return Ok(V::None);
    }
    v_reply = crate::compose::pick(&[v_options.clone(), v_memory.clone(), v_text.clone()])?;
    let _ = self::_the_missing_said(&[v_memory.clone(), v_reply.clone()])?;
    return Ok(v_reply.clone());
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Note that the missing was met, for the turn after it (bot/memory/ack.py).
///
/// Written where the reply is chosen, so it lands in this module's copy of the memory: the
/// arbiter keeps the copy of the module whose reply the person got, and a note made by a module
/// that lost is thrown away with its copy. Without it the line after "i miss my mum" ("sorry i
/// meant my nan") lost the reason a friend answers it warmly - the engine reads the missing as
/// news, so bot/memory/ack.py's `_after_a_feeling` was the only thing that could tell, and the
/// note bot/modules/chat.py writes for its own heavy pools never landed.
pub fn _the_missing_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reply = a[1].clone();
    let mut v_turns = V::Undef;
    if (!rt::isa(&v_memory, &[B::dict]) || !rt::contains(&rt::g(crate::compose::loss::n::G_MISS_REPLIES), &v_reply)?) {
        return Ok(V::None);
    }
    v_turns = rt::get(&v_memory, rt::k(K + 3 /* turns */))?;
    let w2 = { let mut d1 = rt::Dict::default();
rt::dict_put(&mut d1, rt::k(K + 4 /* feeling */).clone(), rt::k(K + 5 /* missing */).clone())?;
rt::dict_put(&mut d1, rt::k(K + 6 /* turn */).clone(), if rt::isa(&v_turns, &[B::list]) { V::int(rt::len(&v_turns)?) } else { V::Int(0) })?;
V::dict(d1) };
    rt::set_index(&v_memory, rt::k(K + 7 /* heavy_reply */), w2)?;
    Ok(V::None)
}
static SIG__the_missing_said: rt::Sig = rt::Sig { name: "_the_missing_said", params: &["memory", "reply"], positional: 2, vararg: false, kwarg: false };

/// The understanding engine's reading of *this* line.
///
/// `memory["understood"]` is written by the observer before the modules run, so it is this
/// line; a module called on its own (a test, another module) may be handed a memory that is
/// still on the line before, so the reading is taken again when it does not match.
pub fn _reading(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_stored = V::Undef;
    let mut v_read = V::Undef;
    v_stored = rt::get(&v_memory, rt::k(K + 8 /* understood */))?;
    if (rt::isa(&v_stored, &[B::dict]) && rt::truthy(&self::_same(&[rt::get(&v_stored, rt::k(K + 1 /* clean */))?, v_text.clone()])?)) {
        return Ok(v_stored.clone());
    }
    let r3: Result<(), rt::Exc> = 't3: {
        v_read = rt::tr!('t3, crate::understanding::understand(&[v_text.clone(), v_memory.clone()]));
        Ok(())
    };
    if let Err(e3) = r3 {
        {
            return Ok(V::dict(rt::Dict::default()));
        }
    }
    return Ok(if rt::isa(&v_read, &[B::dict]) { v_read.clone() } else { V::dict(rt::Dict::default()) });
}
static SIG__reading: rt::Sig = rt::Sig { name: "_reading", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the stored reading is of this line (the words, not the punctuation).
pub fn _same(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_stored = a[0].clone();
    let mut v_text = a[1].clone();
    if (!rt::isa(&v_stored, &[B::str]) || !rt::truthy(&rt::strip(&v_stored)?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::eq(&rt::method(rt::k(K + 9 /*   */), "join", &[crate::compose::loss::words_of(&[v_stored.clone()])?], &[])?, &rt::method(rt::k(K + 9 /*   */), "join", &[crate::compose::loss::words_of(&[v_text.clone()])?], &[])?)));
}
static SIG__same: rt::Sig = rt::Sig { name: "_same", params: &["stored", "text"], positional: 2, vararg: false, kwarg: false };

pub fn _options(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = a[2].clone();
    let mut v_understood = a[3].clone();
    let mut v_words = a[4].clone();
    let r6: Result<(), rt::Exc> = 't6: {
        if rt::is_none(&v_words) {
            v_words = rt::tr!('t6, crate::compose::loss::words_of(&[v_text.clone()]));
        }
        return Ok(rt::tr!('t6, crate::compose::loss::reply_for(&[v_text.clone(), v_memory.clone(), v_clean.clone(), rt::tr!('t6, rt::get(&v_understood, rt::k(K + 10 /* topics */))), rt::tr!('t6, self::_mood(&[v_words.clone()]))])));
        Ok(())
    };
    if let Err(e6) = r6 {
        {
            return Ok(V::None);
        }
    }
    unreachable!();
}
static SIG__options: rt::Sig = rt::Sig { name: "_options", params: &["text", "memory", "clean", "understood", "words"], positional: 5, vararg: false, kwarg: false };

/// 'negative' for a hard follow-up ("it was awful"), so it gets company, not a stock ack.
pub fn _mood(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_cues = V::Undef;
    let r7: Result<(), rt::Exc> = 't7: {
        v_cues = rt::tr!('t7, self::_cues(&[]));
        if rt::tr!('t7, rt::meets(&rt::tr!('t7, rt::b(B::set, &[v_words.clone()], &[])), &v_cues)) {
            return Ok(rt::k(K + 11 /* negative */).clone());
        }
        Ok(())
    };
    if let Err(e7) = r7 {
        {
        }
    }
    return Ok(V::None);
}
static SIG__mood: rt::Sig = rt::Sig { name: "_mood", params: &["words"], positional: 1, vararg: false, kwarg: false };

pub fn _cues(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let _ = rt::import_from(crate::compose::fallback::ID, "NEGATIVE_CUES")?;
    return Ok(rt::g(crate::compose::fallback::n::G_NEGATIVE_CUES));
}
static SIG__cues: rt::Sig = rt::Sig { name: "_cues", params: &[], positional: 0, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_fit, rt::import_from(crate::compose::ID, "fit")?);
    rt::gset(n::G_loss, rt::import_from(crate::compose::ID, "loss")?);
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_understand, rt::import_from(crate::understanding::ID, "understand")?);
    rt::gset(n::G_PRIORITY, V::Int(2000));
    rt::gset(n::G_ANSWERS, rt::k(K + 12).clone());
    rt::gset(n::G_ANSWERS_INSTEAD, rt::k(K + 12).clone());
    rt::gset(n::G_defers_to, rt::def(&SIG_defers_to, vec![], self::defers_to));
    rt::gset(n::G_DEFERS_TO, rt::g(n::G_defers_to));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    rt::gset(n::G__the_missing_said, rt::def(&SIG__the_missing_said, vec![], self::_the_missing_said));
    rt::gset(n::G__reading, rt::def(&SIG__reading, vec![], self::_reading));
    rt::gset(n::G__same, rt::def(&SIG__same, vec![], self::_same));
    rt::gset(n::G__options, rt::def(&SIG__options, vec![], self::_options));
    rt::gset(n::G__mood, rt::def(&SIG__mood, vec![], self::_mood));
    rt::gset(n::G__cues, rt::def(&SIG__cues, vec![], self::_cues));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
