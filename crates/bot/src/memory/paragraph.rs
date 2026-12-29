//! Generated from `bot/memory/paragraph.py` by tools/py2rs.py.
//!
//! A paragraph the chat has had is not printed again in the same words.
//!
//! Every reader in the answers module frames a repeat it can see - the row handed back a turn ago,
//! the sentence of it this line names - and each of them compares the answer it would give with the
//! answer *just above*. What none of them sees is a reply that comes back a few turns later, after a
//! turn about something else, because the line reached the same row again:
//!
//!     the slugs are eating my hostas
//!       Go out after dark with a torch and pick them off, which beats most products; copper tape ...
//!     how do i get rid of them
//!       Start with this: Go out after dark with a torch and pick them off.
//!     changing subject, the lawn needs cutting
//!       Mow little and often in the growing season ...
//!     when should i mow it
//!       Mow little and often in the growing season ...          (the turn above, word for word)
//!     back to the slugs, when should i put the trap out
//!       Go out after dark with a torch and pick them off, which beats most products; copper tape ...
//!
//! A person reading that hears a bot that has stopped listening, and it is the thing a person notices
//! first in a long chat: the words are not wrong, they are the ones they have already read.
//!
//! So the framing is done once, for whatever route the reply came by, rather than in each of the
//! readers above: `bot/memory/again.instead` holds the lead-ins and every guard that says when a
//! repeat is not one (a figure asked back, a part of the answer the line adds, a lead-in already in
//! front), and it passes a reply the chat has not had, so this returns exactly what it was given.
//!
//! Why here and not in the answers module: the answers module is one of four parts, and the same
//! paragraph can come back through another one (a saving, the store's own reply). The reading is a
//! property of the chat, not of the part that chose the words, so it lives with the memory.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 347;
const K: u32 = 60050;

/// Where this module keeps its names.
pub mod n {
    pub const G_again: u32 = 27422;
    pub const G_A_LEAD_ALREADY: u32 = 27423;
    pub const G_a_paragraph_the_chat_has_had: u32 = 27424;
    pub const G_the_same_paragraph_again: u32 = 27425;
    pub const G_then_framed: u32 = 27426;
}


/// `again.instead(reply)`, or the reply itself when it is new to the chat.
pub fn a_paragraph_the_chat_has_had(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_framed = V::Undef;
    if (!rt::isa(&v_reply, &[B::str]) || !rt::truthy(&rt::strip(&v_reply)?)) {
        return Ok(v_reply.clone());
    }
    let r1: Result<(), rt::Exc> = 't1: {
        if rt::truthy(&rt::tr!('t1, rt::method(&rt::tr!('t1, rt::lower(&v_reply)), "startswith", &[rt::g(n::G_A_LEAD_ALREADY)], &[]))) {
            return Ok({ let o2 = rt::tr!('t1, self::the_same_paragraph_again(&[v_reply.clone(), v_memory.clone()])); if rt::truthy(&o2) { o2 } else { v_reply.clone() } });
        }
        v_framed = { let o3 = rt::tr!('t1, crate::memory::again::instead(&[v_reply.clone(), v_text.clone(), v_memory.clone()])); if rt::truthy(&o3) { o3 } else { rt::tr!('t1, crate::memory::again::already_had(&[v_reply.clone(), v_memory.clone()])) } };
        Ok(())
    };
    if let Err(e1) = r1 {
        {
            return Ok(v_reply.clone());
        }
    }
    if !rt::truthy(&v_framed) {
        return Ok(v_reply.clone());
    }
    return Ok({ let o4 = self::the_same_paragraph_again(&[v_framed.clone(), v_memory.clone()])?; if rt::truthy(&o4) { o4 } else { v_framed.clone() } });
}
static SIG_a_paragraph_the_chat_has_had: rt::Sig = rt::Sig { name: "a_paragraph_the_chat_has_had", params: &["reply", "text", "memory"], positional: 3, vararg: false, kwarg: false };

/// A reader above framed it, and the chat has had that framed reply word for word.
///
/// The reader's own guard compares the whole reply with the turn above it, so the second time
/// the same card reaches the same reader the paragraph goes back out under the same lead - a
/// reply that repeats an earlier reply, which is the thing the first frame was there to avoid:
///
///     where do i get the part   -> Same answer, and it covers this: A dripping tap is nearly ...
///     do i need to turn the water off -> Same answer, and it covers this: A dripping tap is ...
///
/// So the short of the paragraph goes back behind the next lead in `again.SHORT_AGAIN` - the
/// leads other modules recognise as framed ("Same as before:", "As I said:"), which keeps a
/// second lead off it - and once those run out the person is asked what went wrong rather than
/// being handed the paragraph a fourth time. A reply with no lead-in is left alone here: the
/// reader above chose it, and `already_had` had its turn.
pub fn the_same_paragraph_again(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_body = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_said = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_short = V::Undef;
    v_body = crate::memory::again::unframed(&[v_reply.clone()])?;
    if !rt::truthy(&v_body) {
        return Ok(V::None);
    }
    v_mine = crate::memory::again::_flat(&[v_reply.clone()])?;
    v_said = V::Int(0);
    'l7: for x5 in rt::iter(&{ let o6 = rt::get(&v_memory, rt::k(K + 0 /* turns */))?; if rt::truthy(&o6) { o6 } else { V::list(vec![]) } })? {
        v_turn = x5;
        if (rt::isa(&v_turn, &[B::dict]) && rt::eq(&crate::memory::again::_flat(&[rt::get(&v_turn, rt::k(K + 1 /* bot */))?])?, &v_mine)) {
            let z8 = V::Int(1);
            rt::iadd(&mut v_said, &z8)?;
        }
    }
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    v_short = crate::memory::again::_short(&[v_body.clone(), V::None])?;
    if (!rt::truthy(&v_short) || rt::eq(&crate::memory::again::_flat(&[v_short.clone()])?, &crate::memory::again::_flat(&[v_body.clone()])?)) {
        v_short = v_body.clone();
    }
    if rt::ge(&v_said, &V::int(rt::len(&rt::g(crate::memory::again::n::G_SHORT_AGAIN))?))? {
        return Ok(rt::method(&rt::g(crate::memory::again::n::G_AGAIN_HELP), "format", &[], &[("reply", v_short.clone())])?);
    }
    return Ok(rt::method(&rt::index(&rt::g(crate::memory::again::n::G_SHORT_AGAIN), &rt::sub(&v_said, &V::Int(1))?)?, "format", &[], &[("reply", v_short.clone())])?);
}
static SIG_the_same_paragraph_again: rt::Sig = rt::Sig { name: "the_same_paragraph_again", params: &["reply", "memory"], positional: 2, vararg: false, kwarg: false };

/// Wrap a `respond(text, memory)` in the floor, so the module that owns the words is untouched.
///
/// The answers module already rebinds `respond` once at the end of the file (`again.replied`), so
/// the floor is applied the same way rather than written into the reader it sits under: the diff
/// to a module this busy stays at the file's tail, and the floor is read on its own here.
pub fn then_framed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_respond = a[0].clone();
    let mut v_a_reply_framed_as_the_repeat_it_is = V::Undef;
    v_a_reply_framed_as_the_repeat_it_is = { static SIG: rt::Sig = rt::Sig { name: "a_reply_framed_as_the_repeat_it_is", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; let v_respond = v_respond.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    return Ok(self::a_paragraph_the_chat_has_had(&[rt::call(&v_respond.clone(), &[v_text.clone(), v_memory.clone()], &[])?, v_text.clone(), v_memory.clone()])?);
}) };
    return Ok(v_a_reply_framed_as_the_repeat_it_is.clone());
}
static SIG_then_framed: rt::Sig = rt::Sig { name: "then_framed", params: &["respond"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_again, rt::import_from(crate::memory::ID, "again")?);
    rt::gset(n::G_A_LEAD_ALREADY, V::tuple({ let mut l9: Vec<V> = Vec::new();
    for x10 in rt::iter(&rt::g_checked(crate::memory::again::n::G_FRAMES, "FRAMES")?)? {
    let v_frame = x10;
    if !rt::truthy(&rt::strip(&rt::index(&rt::method(&v_frame, "split", &[rt::k(K + 2 /* { */).clone()], &[])?, &V::Int(0))?)?) { continue; }
    l9.push(rt::lower(&rt::strip(&rt::index(&rt::method(&v_frame, "split", &[rt::k(K + 2 /* { */).clone()], &[])?, &V::Int(0))?)?)?);
    }
l9 }));
    rt::gset(n::G_a_paragraph_the_chat_has_had, rt::def(&SIG_a_paragraph_the_chat_has_had, vec![], self::a_paragraph_the_chat_has_had));
    rt::gset(n::G_the_same_paragraph_again, rt::def(&SIG_the_same_paragraph_again, vec![], self::the_same_paragraph_again));
    rt::gset(n::G_then_framed, rt::def(&SIG_then_framed, vec![], self::then_framed));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
