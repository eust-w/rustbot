//! Generated from `bot/modules/said_fact_back.py` by tools/py2rs.py.
//!
//! Is there a line of theirs that carries what this turn is about? One check, every reply.
//!
//! Two failures look different and are the same fault. `shes 7 going on 8` was answered "Got it", and
//! the next turn `how old did i say she was` was answered **"You haven't told me how old she is"** -
//! the chat said it, and the store's own reader for that slot found nothing, so the store wrote a
//! denial over the top of it. On the other side `what size did i say` after `its a 2kg chicken`,
//! `when did i say we fly` after `we fly on the 14th` and `how often did i say i go` after `i go to
//! the gym three times a week` were handed the search hedge, with the answer in the line above.
//!
//! One question decides all of them: **which of their lines carries a value of the kind being asked
//! about?** It lives in `bot/memory/earlier.py`, once, and the kinds it knows are data rather than
//! rules in each reader: an age, a name, a day, a size, a sum, how often, a length, a count, a place.
//!
//! `bot/modules/said_back.py` (priority 350) already asks the same question of the shapes people use
//! to ask for something said earlier (`bot/memory/lineback.py`). This module is the same check at the
//! funnel, where it can also see the reply the store was about to send:
//!
//! * a reply that claims the person never said a thing, while a line of theirs carries it, is
//!   replaced by their line handed back: "You told me: \"shes 7 going on 8\".";
//! * a recall ask with nothing behind it ("what size did i say") is answered from the line that
//!   carried the value;
//! * anything else is a pass (None): the store's own answer stands word for word, and a line it
//!   answers stays with whichever module answers it today.
//!
//! The reply speaks for the store, so it declares the store's own topics (`ANSWERS`, read from
//! `bot/memory/store_lines.py`): on a line about the family or a pet the routing lane would otherwise
//! lift the store's candidate over this one by its topic, and the store's candidate is the denial
//! this module exists to replace.
//!
//! Nothing is claimed that the chat does not hold: when no line carries the value, the store's reply
//! stands exactly as it was, denial included, because then the denial is true.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 485;
const K: u32 = 73095;

/// Where this module keeps its names.
pub mod n {
    pub const G_earlier: u32 = 38816;
    pub const G_lineback: u32 = 38817;
    pub const G_ANSWERS: u32 = 38818;
    pub const G_PRIORITY: u32 = 38819;
    pub const G_observe: u32 = 38820;
    pub const G__the_store_would_say: u32 = 38821;
    pub const G__nothing_to_give: u32 = 38822;
    pub const G__someone_answers_it: u32 = 38823;
    pub const G__another_module_gives_the_value: u32 = 38824;
    pub const G__said_back_already: u32 = 38825;
    pub const G_TAKES_AS_IT_COMES: u32 = 38826;
    pub const G_respond: u32 = 38827;
}


/// Nothing is kept here: the check reads the turns, it does not add to them.
pub fn observe(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    return Ok(V::None);
}
static SIG_observe: rt::Sig = rt::Sig { name: "observe", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// What the memory store answers this line, on this module's memory (so its notes are kept).
pub fn _the_store_would_say(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let _ = rt::import_from(crate::modules::ID, "memory_store")?;
    let r1: Result<(), rt::Exc> = 't1: {
        return Ok(rt::tr!('t1, crate::modules::memory_store::respond(&[v_text.clone(), v_memory.clone()])));
        Ok(())
    };
    if let Err(e1) = r1 {
        {
            return Ok(V::None);
        }
    }
    unreachable!();
}
static SIG__the_store_would_say: rt::Sig = rt::Sig { name: "_the_store_would_say", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True for the two replies that carry no answer: the search hedge and the hand-off.
pub fn _nothing_to_give(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let _ = rt::import_from(crate::compose::ID, "fallback")?;
    let _ = rt::import_from(crate::compose::ID, "fit")?;
    let r2: Result<(), rt::Exc> = 't2: {
        return Ok(V::Bool((rt::truthy(&rt::tr!('t2, rt::call(&rt::g(crate::compose::fallback::n::G_is_a_hedge), &[v_reply.clone()], &[]))) || rt::truthy(&rt::tr!('t2, crate::compose::fit::is_a_punt(&[v_reply.clone()]))))));
        Ok(())
    };
    if let Err(e2) = r2 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__nothing_to_give: rt::Sig = rt::Sig { name: "_nothing_to_give", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// Whether the knowledge base has a reply of its own for this line.
///
/// The store this module reads is only the pets-and-family one, so it has nothing to say about
/// most lines - and a module that took that silence as "nobody can answer this" talked over the
/// knowledge base on every question that carried a value of some kind: "how often should i be
/// checking the gauge" was told "You told me: "our boiler keeps dropping to zero on the gauge""
/// instead of the boiler answer, and "how many portions do i need for 6 people" was handed the
/// guest line instead of the 1.8 kg. A real answer always outranks a quotation of an earlier line,
/// so this module only speaks where the knowledge base has nothing (a search hedge, a hand-off,
/// or a false "you never said").
pub fn _someone_answers_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let _ = rt::import_from(crate::modules::ID, "answers")?;
    let r3: Result<(), rt::Exc> = 't3: {
        v_said = rt::tr!('t3, rt::call(&rt::g(crate::modules::answers::n::G_respond), &[v_text.clone(), v_memory.clone()], &[]));
        Ok(())
    };
    if let Err(e3) = r3 {
        {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool((rt::isa(&v_said, &[B::str]) && rt::truthy(&rt::strip(&v_said)?))));
}
static SIG__someone_answers_it: rt::Sig = rt::Sig { name: "_someone_answers_it", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether a module that answers these shapes with the value itself already has an answer.
///
/// `attribute_said_again` answers "did i say when we were going" with "You said October." - the
/// value alone, which is the answer a person wants. (`memory_store` said "No - that's on the
/// Saturday.", reading the ask's "when" off the wrong line.) Where that module has the value, its
/// answer is better than a quotation of the whole line, so this one passes.
pub fn _another_module_gives_the_value(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let r4: Result<(), rt::Exc> = 't4: {
        let _ = rt::tr!('t4, rt::import_from(crate::modules::ID, "attribute_said_again"));
        v_said = rt::tr!('t4, crate::modules::attribute_said_again::respond(&[v_text.clone(), v_memory.clone()]));
        Ok(())
    };
    if let Err(e4) = r4 {
        {
            return Ok(V::Bool(false));
        }
    }
    if !(rt::isa(&v_said, &[B::str]) && rt::truthy(&rt::strip(&v_said)?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&crate::memory::earlier::gives_the_named_value(&[v_text.clone(), v_memory.clone(), v_said.clone()])?)));
}
static SIG__another_module_gives_the_value: rt::Sig = rt::Sig { name: "_another_module_gives_the_value", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the module that owns the ask-for-it-again shapes has an answer for this line.
///
/// It is below this one (350 against 7050), so its reply is not in the running when this module
/// speaks. Asking it first keeps every line it answers today answering exactly the same way.
pub fn _said_back_already(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let r5: Result<(), rt::Exc> = 't5: {
        return Ok(V::Bool(rt::truthy(&rt::tr!('t5, crate::memory::lineback::reply_for(&[v_text.clone(), v_memory.clone()])))));
        Ok(())
    };
    if let Err(e5) = r5 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__said_back_already: rt::Sig = rt::Sig { name: "_said_back_already", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The store claims a recall ask as its own, which is right until it denies their own line.
///
/// `memory_store` declares that it answers a recall ask as it comes ("what did i say her names
/// age was"), and on a line like that the arbiter hands it the turn before PRIORITY is read: the
/// store's reader is the one that knows the line is a recall at all. So a reply that hands their
/// line back still lost the turn, and the denial was what the person got. This module takes the
/// turn only where it has read the whole line against their own words: the ask is a recall ask
/// (`did i say`, `remind me`, `what was`) and the store's own answer to it contradicts a line of
/// theirs. Everywhere else it says no, and the store's answer stands as it always did.
pub fn TAKES_AS_IT_COMES(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_theirs = V::Undef;
    let mut v_put = V::Undef;
    if (!rt::isa(&v_text, &[B::str]) || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&rt::method(&rt::g(crate::memory::earlier::n::G_RECALL), "search", &[rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&v_text)?)?], &[])?], &[])?) {
        return Ok(V::Bool(false));
    }
    v_theirs = self::_the_store_would_say(&[v_text.clone(), v_memory.clone()])?;
    if !(rt::isa(&v_theirs, &[B::str]) && rt::truthy(&rt::strip(&v_theirs)?)) {
        return Ok(V::Bool(false));
    }
    v_put = { let o6 = crate::memory::earlier::put_right(&[v_theirs.clone(), v_memory.clone(), rt::default(crate::memory::earlier::n::G_put_right, 2)])?; if rt::truthy(&o6) { o6 } else { crate::memory::earlier::a_misquoted_line(&[v_theirs.clone(), v_memory.clone(), v_text.clone()])? } };
    if (rt::truthy(&v_put) && !rt::eq(&v_put, &v_theirs)) {
        return Ok(V::Bool(true));
    }
    return Ok(crate::memory::earlier::another_line_was_asked_for(&[v_text.clone(), v_memory.clone(), v_theirs.clone()])?);
}
static SIG_TAKES_AS_IT_COMES: rt::Sig = rt::Sig { name: "TAKES_AS_IT_COMES", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Their line handed back where the reply would deny it or miss it, else None.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_theirs = V::Undef;
    let mut v_put = V::Undef;
    if (!rt::isa(&v_text, &[B::str]) || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(V::None);
    }
    v_theirs = self::_the_store_would_say(&[v_text.clone(), v_memory.clone()])?;
    if (rt::isa(&v_theirs, &[B::str]) && rt::truthy(&rt::strip(&v_theirs)?)) {
        v_put = { let o7 = crate::memory::earlier::put_right(&[v_theirs.clone(), v_memory.clone(), rt::default(crate::memory::earlier::n::G_put_right, 2)])?; if rt::truthy(&o7) { o7 } else { crate::memory::earlier::a_misquoted_line(&[v_theirs.clone(), v_memory.clone(), v_text.clone()])? } };
        if rt::truthy(&v_put) {
            return Ok(v_put.clone());
        }
        if (rt::truthy(&crate::memory::earlier::another_line_was_asked_for(&[v_text.clone(), v_memory.clone(), v_theirs.clone()])?) && !rt::truthy(&self::_another_module_gives_the_value(&[v_text.clone(), v_memory.clone()])?)) {
        } else {
            if !rt::truthy(&self::_nothing_to_give(&[v_theirs.clone()])?) {
                return Ok(V::None);
            }
        }
    }
    if rt::truthy(&self::_said_back_already(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    if (!rt::truthy(&crate::memory::earlier::their_own_words(&[v_text.clone()])?) && rt::truthy(&self::_someone_answers_it(&[v_text.clone(), v_memory.clone()])?)) {
        return Ok(V::None);
    }
    return Ok({ let o8 = crate::memory::earlier::answer_for(&[v_text.clone(), v_memory.clone()])?; if rt::truthy(&o8) { o8 } else { crate::memory::earlier::from_the_line(&[v_text.clone(), v_memory.clone()])? } });
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_earlier, rt::import_from(crate::memory::ID, "earlier")?);
    rt::gset(n::G_lineback, rt::import_from(crate::memory::ID, "lineback")?);
    rt::gset(n::G_ANSWERS, rt::import_from(crate::memory::store_lines::ID, "ANSWERS")?);
    rt::gset(n::G_PRIORITY, V::Int(7050));
    rt::gset(n::G_observe, rt::def(&SIG_observe, vec![], self::observe));
    rt::gset(n::G__the_store_would_say, rt::def(&SIG__the_store_would_say, vec![], self::_the_store_would_say));
    rt::gset(n::G__nothing_to_give, rt::def(&SIG__nothing_to_give, vec![], self::_nothing_to_give));
    rt::gset(n::G__someone_answers_it, rt::def(&SIG__someone_answers_it, vec![], self::_someone_answers_it));
    rt::gset(n::G__another_module_gives_the_value, rt::def(&SIG__another_module_gives_the_value, vec![], self::_another_module_gives_the_value));
    rt::gset(n::G__said_back_already, rt::def(&SIG__said_back_already, vec![], self::_said_back_already));
    rt::gset(n::G_TAKES_AS_IT_COMES, rt::def(&SIG_TAKES_AS_IT_COMES, vec![], self::TAKES_AS_IT_COMES));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
