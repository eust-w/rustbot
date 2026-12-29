//! Generated from `bot/compose/liveask.py` by tools/py2rs.py.
//!
//! A decision that turns on live information: the one-tap check, then the weighing.
//!
//! The composer's live note is the honest answer to "what time does the shop close today" - it says
//! the bot cannot see live hours and names the page that can - and it is the wrong answer on its own
//! to "should i go before it shuts". That line asks for a decision, and the decision turns on the one
//! thing the bot cannot see, so a reply that only says where to look leaves the question on the floor:
//!
//!     should i take a coat tomorrow
//!     No live weather here, sorry. A forecast app or site will tell you in one tap, and the averages
//!     are worth a look for a trip later in the year.
//!
//! Nothing in that is wrong and nothing in it is an answer. STYLE.md's "Not knowing, honestly" has
//! the shape that is: say what the bot cannot see, name the one place that knows, and stay with the
//! person for the rest of it. So the kind's own check is kept, in one step, and the weighing is handed
//! back in words the person can answer:
//!
//!     I can't see the weather from here, sorry. A weather app has the next few days in one tap, with
//!     the feels-like temperature. Nobody can call that but you - say what you'd lose either way and
//!     I'll lay both out with you.
//!
//! What is written here is where each kind of live information is found and how a decision is offered;
//! no fact about the world is added, because the bot was asked precisely the thing it cannot see.
//!
//! This is a last resort: `bot/modules/greeting.py` asks it after the composer, and it stands down
//! unless the composer's reply is one of its own live notes (`fallback.LIVE_KINDS`), so a line the
//! composer answers with anything else - or a line any entry or module answered - never reaches it.
//! Adding the note rather than replacing it would be the safer-looking change and the worse one: two
//! tips at the end of one reply ("a forecast app will tell you in one tap" ... "a weather app has the
//! next few days in one tap") reads as a machine talking to itself.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 51;
const K: u32 = 5275;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 6981;
    pub const G_fallback: u32 = 6982;
    pub const G_pick: u32 = 6983;
    pub const G_LIVE_DECIDE: u32 = 6984;
    pub const G_LIVE_CHECK: u32 = 6985;
    pub const G_LIVE_DECIDE_ASKS: u32 = 6986;
    pub const G_NOTE_KIND: u32 = 6987;
    pub const G_NO_MARK: u32 = 6988;
    pub const G_answer_for: u32 = 6989;
}


/// The check and the weighing for a decision about live information, or None.
///
/// `reply` is what the composer has already said. Only one of its live notes is replaced, so the
/// file can neither take a turn off a better answer nor answer a line nobody asked a decision
/// about.
pub fn answer_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_reply = a[2].clone();
    let mut v_kind = V::Undef;
    let mut v_check = V::Undef;
    let mut v_word = V::Undef;
    let mut v_said = V::Undef;
    let mut v_options = V::Undef;
    let mut v_read = V::Undef;
    v_kind = rt::get(&rt::g(n::G_NOTE_KIND), &rt::strip(&rt::str(&{ let o1 = v_reply.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } }))?)?;
    if !rt::truthy(&v_kind) {
        return Ok(V::None);
    }
    let w2 = rt::method(&rt::g(n::G_LIVE_CHECK), "get", &[v_kind.clone(), rt::k(K + 1).clone()], &[])?;
    let u2 = rt::unpack(&w2, 2)?;
    v_check = u2[0].clone();
    v_word = u2[1].clone();
    if !rt::truthy(&v_check) {
        return Ok(V::None);
    }
    v_said = rt::method(&rt::g(n::G_NO_MARK), "sub", &[rt::k(K + 0 /*  */).clone(), rt::lower(&rt::str(&{ let o3 = v_text.clone(); if rt::truthy(&o3) { o3 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&rt::method(&rt::g(n::G_LIVE_DECIDE_ASKS), "search", &[v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    v_options = V::tuple({ let mut l4: Vec<V> = Vec::new();
    for x5 in rt::iter(&rt::g(n::G_LIVE_DECIDE))? {
    let v_line = x5;
    l4.push(rt::method(&v_line, "format", &[], &[("check", v_check.clone()), ("kind", v_word.clone())])?);
    }
l4 });
    v_read = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 2 /* understood */))? } else { V::None };
    return Ok(crate::compose::pick(&[v_options.clone(), v_read.clone(), v_said.clone()])?);
}
static SIG_answer_for: rt::Sig = rt::Sig { name: "answer_for", params: &["text", "memory", "reply"], positional: 3, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_fallback, rt::import_from(crate::compose::ID, "fallback")?);
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_LIVE_DECIDE, rt::k(K + 3).clone());
    rt::gset(n::G_LIVE_CHECK, rt::k(K + 4).clone());
    rt::gset(n::G_LIVE_DECIDE_ASKS, rt::pattern(rt::k(K + 5), &V::Int(0))?);
    rt::gset(n::G_NOTE_KIND, { let mut d6 = rt::Dict::default();
    for x7 in rt::iter(&rt::g_checked(crate::compose::fallback::n::G_LIVE_KINDS, "LIVE_KINDS")?)? {
    let u8 = rt::unpack(&x7, 3)?;
    let v_kind = u8[0].clone();
    let v__phrases = u8[1].clone();
    let v_pool = u8[2].clone();
    for x9 in rt::iter(&v_pool)? {
    let v_line = x9;
    let (a6, b6) = (v_line.clone(), v_kind.clone());
    rt::dict_put(&mut d6, a6, b6)?;
    }
    }
V::dict(d6) });
    rt::gset(n::G_NO_MARK, rt::pattern(rt::k(K + 6 /* ['\\u2019`] */), &V::Int(0))?);
    rt::gset(n::G_answer_for, rt::def(&SIG_answer_for, vec![V::Undef, V::None, rt::k(K + 0 /*  */).clone()], self::answer_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
