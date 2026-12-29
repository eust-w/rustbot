//! Generated from `bot/modules/the_wait_about_a_body.py` by tools/py2rs.py.
//!
//! A wait about a body is not a bad day at work, and the bot says the wait or it says nothing.
//!
//! Five lines were answered by the generic pool on main - the same line a person gets for a missed bus:
//!
//!     they think its cancer         -> "That sounds rough. If you want, I can help you think..."
//!     theyre testing me for cancer  -> "Ugh, that's a lot to carry."
//!     my mum might have cancer      -> "I'm sorry - that's frustrating. Want a hand..."
//!     i have cancer                 -> "That sounds rough. If you want, I can help you think..."
//!     its not cancer                -> "Sorry to hear that."   (the opposite of the news)
//!
//! The composer's own answer is asked for first, and this module stands down unless it is one of those
//! generic families: a card about a symptom, an entry, a pool that names the condition, or an answer
//! with somebody to ask in it all keep the turn. So the worst case here is that a placeholder is
//! replaced by one of four lines written for the wait, the news, or the thing ruled out
//! (bot/compose/a_wait_about_a_body.py) - and none of those states a fact about the world.
//!
//! It sits above greeting (-1000) and below every card, which is the band a floor module wants. The
//! `results` half of this (`im worried about my results` gets the driving-test line) is in `chat`, at
//! CHATTER, and is reported to #conversation rather than reached from here.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 497;
const K: u32 = 73128;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 38904;
    pub const G_fallback: u32 = 38905;
    pub const G_a_wait_about_a_body: u32 = 38906;
    pub const G_PRIORITY: u32 = 38907;
    pub const G_GENERIC: u32 = 38908;
    pub const G_NOTED: u32 = 38909;
    pub const G_GOT_IT: u32 = 38910;
    pub const G_SAID_AGAIN: u32 = 38911;
    pub const G_is_generic: u32 = 38912;
    pub const G__words: u32 = 38913;
    pub const G_said_back: u32 = 38914;
    pub const G_respond: u32 = 38915;
}


/// True when the reply is one of the placeholder families this module answers over.
pub fn is_generic(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(&rt::lower(&rt::strip(&rt::str(&{ let o1 = v_reply.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } }))?)?, "replace", &[rt::k(K + 1 /* ’ */).clone(), rt::k(K + 2 /* ' */).clone()], &[])?;
    if rt::truthy(&rt::method(&v_said, "startswith", &[rt::g(n::G_SAID_AGAIN)], &[])?) {
        v_said = rt::strip(&rt::slice(&v_said, &V::int(rt::len(&rt::g(n::G_SAID_AGAIN))?), &V::None, &V::None)?)?;
    }
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    return Ok({ let o4 = rt::method(&v_said, "startswith", &[rt::g(n::G_NOTED)], &[])?; if rt::truthy(&o4) { o4 } else { V::Bool({ let mut r2 = false;
    'g2: for x3 in rt::iter(&rt::g(n::G_GENERIC))? {
    let v_opener = x3;
    if rt::truthy(&rt::method(&v_said, "startswith", &[v_opener.clone()], &[])?) { r2 = true; break 'g2; }
    }
r2 }) } });
}
static SIG_is_generic: rt::Sig = rt::Sig { name: "is_generic", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// The words of a line, with the person's own "my" heard as the bot's "your".
pub fn _words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    v_said = rt::method(&rt::lower(&rt::str(&{ let o5 = v_line.clone(); if rt::truthy(&o5) { o5 } else { rt::k(K + 0 /*  */).clone() } }))?, "replace", &[rt::k(K + 1 /* ’ */).clone(), rt::k(K + 2 /* ' */).clone()], &[])?;
    v_said = rt::b(B::re_sub, &[rt::k(K + 3 /* [^a-z0-9' ]+ */).clone(), rt::k(K + 4 /*   */).clone(), v_said.clone()], &[])?;
    v_words = V::list({ let mut l6: Vec<V> = Vec::new();
    for x7 in rt::iter(&rt::split(&v_said)?)? {
    let v_w = x7;
    if !rt::truthy(&v_w) { continue; }
    l6.push(v_w.clone());
    }
l6 });
    return Ok(V::tuple({ let mut l8: Vec<V> = Vec::new();
    for x9 in rt::iter(&v_words)? {
    let v_w = x9;
    l8.push(if rt::eq_str(&v_w, "my") { rt::k(K + 6 /* your */).clone() } else { if rt::eq_str(&v_w, "our") { rt::k(K + 7 /* our */).clone() } else { v_w.clone() } });
    }
l8 }));
}
static SIG__words: rt::Sig = rt::Sig { name: "_words", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the reply is the person's own line handed back and nothing else.
///
/// "Got it - your sister might have ms." says that the bot heard it and no more, which is the
/// placeholder this module exists for. Only the words are compared, in order, after the one
/// wrapper the bot puts in front of an echo, so "Got it - your sister might have ms. When do you
/// hear?" is a reply and not an echo.
pub fn said_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_wrapper = V::Undef;
    v_said = rt::method(&rt::lower(&rt::strip(&rt::str(&{ let o10 = v_reply.clone(); if rt::truthy(&o10) { o10 } else { rt::k(K + 0 /*  */).clone() } }))?)?, "replace", &[rt::k(K + 1 /* ’ */).clone(), rt::k(K + 2 /* ' */).clone()], &[])?;
    let mut else12 = true;
    'l12: for x11 in rt::iter(&rt::add(&rt::g(n::G_GOT_IT), &V::tuple(vec![rt::g(n::G_NOTED)]))?)? {
        v_wrapper = x11;
        if rt::truthy(&rt::method(&v_said, "startswith", &[v_wrapper.clone()], &[])?) {
            v_said = rt::slice(&v_said, &V::int(rt::len(&v_wrapper)?), &V::None, &V::None)?;
            else12 = false;
            break 'l12;
        }
    }
    if else12 {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&self::_words(&[v_said.clone()])?) && rt::eq(&self::_words(&[v_said.clone()])?, &self::_words(&[v_text.clone()])?))));
}
static SIG_said_back: rt::Sig = rt::Sig { name: "said_back", params: &["reply", "text"], positional: 2, vararg: false, kwarg: false };

/// Say the wait, the news or the ruled-out thing, or say nothing and leave the answer alone.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    v_memory = if rt::isa(&v_memory, &[B::dict]) { v_memory.clone() } else { V::dict(rt::Dict::default()) };
    v_said = crate::compose::fallback_chain::reply_for(&[v_text.clone(), v_memory.clone(), V::Bool(true)])?;
    if !(rt::truthy(&self::is_generic(&[v_said.clone()])?) || rt::truthy(&self::said_back(&[v_said.clone(), v_text.clone()])?)) {
        return Ok(V::None);
    }
    return Ok(crate::compose::a_wait_about_a_body::reply_for(&[v_text.clone(), v_memory.clone()])?);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_fallback, rt::import_from(crate::compose::ID, "fallback")?);
    rt::gset(n::G_a_wait_about_a_body, rt::import_from(crate::compose::ID, "a_wait_about_a_body")?);
    rt::gset(n::G_PRIORITY, V::Int(-999));
    rt::gset(n::G_GENERIC, rt::k(K + 8).clone());
    rt::gset(n::G_NOTED, rt::k(K + 9 /* noted:  */).clone());
    rt::gset(n::G_GOT_IT, rt::k(K + 10).clone());
    rt::gset(n::G_SAID_AGAIN, rt::k(K + 11 /* same as before:  */).clone());
    rt::gset(n::G_is_generic, rt::def(&SIG_is_generic, vec![], self::is_generic));
    rt::gset(n::G__words, rt::def(&SIG__words, vec![], self::_words));
    rt::gset(n::G_said_back, rt::def(&SIG_said_back, vec![], self::said_back));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
