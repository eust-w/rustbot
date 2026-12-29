//! Generated from `bot/modules/recap.py` by tools/py2rs.py.
//!
//! A recap asked for with the wrapper still on it is still the recap.
//!
//! Main reads the recap as the whole line: "what were we talking about", "what were we saying",
//! "where were we". People say it with the reminder wrapper still on, with a word in front, or
//! with the place instead of the words:
//!
//!     remind me what we were talking about
//!     remind me where we got to
//!     back to my question
//!     where were we up to
//!     what were we looking at
//!     what were we just saying
//!
//! None of those is the line the store's gate reads, so the store hands the turn on and the
//! punting modules answer: "That's a job in the world and I can't reach one", "Searching for it
//! will turn up better sources", "That's beyond what I know well, sorry". The person asked what
//! the two of you were on and got a shrug from a bot that had just been told.
//!
//! Nothing new is said here. The gate is wider, so the store's own recap is reached on those
//! lines and the answer is the store's ("You said you have a washer and a spanner. Want to
//! carry on?"). It proposes at the recall band because that is what the line is: a question about
//! the conversation, not about the thing its words name. A line that ends on the ask only - "what
//! we were talking about was the roof" - is a statement, so every shape here has to end the line.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 476;
const K: u32 = 70140;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 36377;
    pub const G_memory_store: u32 = 36378;
    pub const G_PRIORITY: u32 = 36379;
    pub const G_WANTED_AGAIN: u32 = 36380;
    pub const G__recap_shape: u32 = 36381;
    pub const G_ASKS_ABOUT_THE_CHAT: u32 = 36382;
    pub const G__not_a_recap: u32 = 36383;
    pub const G__the_recap: u32 = 36384;
    pub const G__fresh: u32 = 36385;
    pub const G_respond: u32 = 36386;
}


/// The line, folded, when it is a recap main's own gate does not read, else "".
pub fn _recap_shape(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_low = V::Undef;
    let r1: Result<(), rt::Exc> = 't1: {
        v_low = rt::tr!('t1, rt::call(&rt::g(crate::modules::memory_store::n::G__folded), &[v_text.clone(), v_memory.clone()], &[]));
        Ok(())
    };
    if let Err(e1) = r1 {
        {
            return Ok(rt::k(K + 0 /*  */).clone());
        }
    }
    if (!rt::truthy(&v_low) || !rt::truthy(&rt::method(&rt::g(n::G_WANTED_AGAIN), "search", &[v_low.clone()], &[])?)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(v_low.clone());
}
static SIG__recap_shape: rt::Sig = rt::Sig { name: "_recap_shape", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// This line asks about the conversation, whatever topic its words happen to name.
pub fn ASKS_ABOUT_THE_CHAT(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    return Ok(V::Bool(rt::truthy(&self::_recap_shape(&[v_text.clone(), v_memory.clone()])?)));
}
static SIG_ASKS_ABOUT_THE_CHAT: rt::Sig = rt::Sig { name: "ASKS_ABOUT_THE_CHAT", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when a line is about the conversation rather than about the world it names.
///
/// The store's own reading, widened by the shapes this module adds: a recap ask said back
/// beside the thing we were on is the machine reading its own question out - "back to my
/// question" came back as "You said remind you where you were" - so the newest line that is
/// one of these is never the thing the chat is on, and never a thing the chat said.
pub fn _not_a_recap(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let r2: Result<(), rt::Exc> = 't2: {
        return Ok(V::Bool((rt::truthy(&rt::tr!('t2, crate::memory::store_replies::_about_this_chat(&[v_text.clone(), v_memory.clone()]))) || rt::truthy(&rt::tr!('t2, self::_recap_shape(&[v_text.clone(), v_memory.clone()]))))));
        Ok(())
    };
    if let Err(e2) = r2 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__not_a_recap: rt::Sig = rt::Sig { name: "_not_a_recap", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The thing we were on and the ask, said back in the person's own words.
pub fn _the_recap(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_low = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_ask = V::Undef;
    let mut v_options = V::Undef;
    let _ = rt::import_from(crate::memory::ID, "thread")?;
    v_said = crate::memory::thread::last_said(&[v_memory.clone(), rt::g(n::G__not_a_recap)])?;
    v_thing = crate::memory::thread::about(&[v_memory.clone(), rt::g(n::G__not_a_recap)])?;
    if (rt::truthy(&v_thing) && !rt::truthy(&crate::memory::store_replies::_a_thing(&[v_thing.clone()])?)) {
        v_thing = V::None;
    }
    v_ask = crate::memory::thread::last_ask(&[v_memory.clone(), rt::g(n::G__not_a_recap), crate::memory::thread::topic_index(&[v_memory.clone(), rt::g(n::G__not_a_recap)])?])?;
    if (rt::truthy(&v_thing) && rt::truthy(&v_ask)) {
        v_options = V::list(vec![rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 1 /* We were on  */), &v_thing)?, rt::k(K + 2 /*  — you asked  */))?, &v_ask)?, rt::k(K + 3 /* . Want to carry on? */))?, rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 4 /* Still on  */), &v_thing)?, rt::k(K + 5 /* : you asked  */))?, &v_ask)?, rt::k(K + 6 /* . */))?, rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 7 /* The last thing we got into was  */), &v_thing)?, rt::k(K + 8 /* , and you asked  */))?, &v_ask)?, rt::k(K + 6 /* . */))?]);
    } else {
        if (rt::truthy(&v_ask) && rt::truthy(&v_said)) {
            v_options = V::list(vec![rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 9 /* You said  */), &v_said)?, rt::k(K + 10 /* . You asked  */))?, &v_ask)?, rt::k(K + 3 /* . Want to carry on? */))?, rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 9 /* You said  */), &v_said)?, rt::k(K + 11 /*  - and you asked  */))?, &v_ask)?, rt::k(K + 6 /* . */))?, rt::add(&rt::add(&rt::add(&rt::add(&rt::method(&rt::slice(&v_said, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 12 /* . Your question was  */))?, &v_ask)?, rt::k(K + 6 /* . */))?]);
        } else {
            if rt::truthy(&v_ask) {
                v_options = V::list(vec![rt::add(&rt::add(rt::k(K + 13 /* You asked  */), &v_ask)?, rt::k(K + 3 /* . Want to carry on? */))?, rt::add(&rt::add(rt::k(K + 14 /* You were asking  */), &v_ask)?, rt::k(K + 6 /* . */))?]);
            } else {
                if rt::truthy(&v_said) {
                    v_options = V::list(vec![rt::add(&rt::add(rt::k(K + 9 /* You said  */), &v_said)?, rt::k(K + 3 /* . Want to carry on? */))?, rt::add(&rt::add(rt::k(K + 15 /* You last said  */), &v_said)?, rt::k(K + 6 /* . */))?, rt::add(&rt::add(rt::k(K + 16 /* You'd told me  */), &v_said)?, rt::k(K + 6 /* . */))?, rt::add(&rt::add(rt::k(K + 17 /* Last thing you said was  */), &v_said)?, rt::k(K + 6 /* . */))?]);
                } else {
                    if rt::truthy(&v_thing) {
                        v_options = V::list(vec![rt::add(&rt::add(rt::k(K + 1 /* We were on  */), &v_thing)?, rt::k(K + 6 /* . */))?, rt::add(&rt::add(rt::k(K + 18 /* Still  */), &v_thing)?, rt::k(K + 6 /* . */))?]);
                    } else {
                        return Ok(rt::k(K + 0 /*  */).clone());
                    }
                }
            }
        }
    }
    return Ok(self::_fresh(&[v_options.clone(), v_memory.clone()])?);
}
static SIG__the_recap: rt::Sig = rt::Sig { name: "_the_recap", params: &["memory", "low"], positional: 2, vararg: false, kwarg: false };

/// An option that is not the line the bot has just said.
///
/// A recap is short and made of the same few words as the last one, so a second ask in a row
/// can land on the same sentence - "where were we up to" straight after "what were we just
/// saying" - and the arbiter passes over a reply that only repeats the bot's last turn. Varying
/// the words is the module's job, so the last line said is dropped here before the pick.
pub fn _fresh(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_options = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_last = V::Undef;
    let mut v_fresh = V::Undef;
    let r3: Result<(), rt::Exc> = 't3: {
        v_last = rt::tr!('t3, rt::strip(&rt::str(&{ let o4 = rt::tr!('t3, crate::memory::last_bot(&[v_memory.clone()])); if rt::truthy(&o4) { o4 } else { rt::k(K + 0 /*  */).clone() } })));
        Ok(())
    };
    if let Err(e3) = r3 {
        {
            v_last = rt::k(K + 0 /*  */).clone();
        }
    }
    v_fresh = { let o5 = V::list({ let mut l6: Vec<V> = Vec::new();
    for x7 in rt::iter(&v_options)? {
    let v_option = x7;
    if !!rt::eq(&rt::strip(&v_option)?, &v_last) { continue; }
    l6.push(v_option.clone());
    }
l6 }); if rt::truthy(&o5) { o5 } else { v_options.clone() } };
    return Ok(crate::memory::store_replies::_vary(&[v_fresh.clone(), v_memory.clone()])?);
}
static SIG__fresh: rt::Sig = rt::Sig { name: "_fresh", params: &["options", "memory"], positional: 2, vararg: false, kwarg: false };

/// The recap itself, on the shapes the store's own gate does not read.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_low = V::Undef;
    let mut v_said = V::Undef;
    v_low = self::_recap_shape(&[v_text.clone(), v_memory.clone()])?;
    if !rt::truthy(&v_low) {
        return Ok(V::None);
    }
    let r8: Result<(), rt::Exc> = 't8: {
        if rt::truthy(&rt::tr!('t8, crate::memory::store_replies::_about_the_bot_here(&[v_memory.clone()]))) {
            return Ok(V::None);
        }
        v_said = rt::tr!('t8, self::_the_recap(&[v_memory.clone(), v_low.clone()]));
        Ok(())
    };
    if let Err(e8) = r8 {
        {
            return Ok(V::None);
        }
    }
    return Ok({ let o9 = v_said.clone(); if rt::truthy(&o9) { o9 } else { V::None } });
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_memory_store, rt::import_from(crate::modules::ID, "memory_store")?);
    rt::gset(n::G_PRIORITY, V::Int(7000));
    rt::gset(n::G_WANTED_AGAIN, rt::pattern(rt::k(K + 19), &V::Int(0))?);
    rt::gset(n::G__recap_shape, rt::def(&SIG__recap_shape, vec![], self::_recap_shape));
    rt::gset(n::G_ASKS_ABOUT_THE_CHAT, rt::def(&SIG_ASKS_ABOUT_THE_CHAT, vec![], self::ASKS_ABOUT_THE_CHAT));
    rt::gset(n::G__not_a_recap, rt::def(&SIG__not_a_recap, vec![], self::_not_a_recap));
    rt::gset(n::G__the_recap, rt::def(&SIG__the_recap, vec![], self::_the_recap));
    rt::gset(n::G__fresh, rt::def(&SIG__fresh, vec![], self::_fresh));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
