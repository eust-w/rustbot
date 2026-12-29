//! Generated from `bot/compose/hedge.py` by tools/py2rs.py.
//!
//! The composer's reply to a line, asked before a module answers over it.
//!
//! A module that sits just above the composer floor (the greeting pool, -1000) takes every turn
//! nobody else claims. Most of those turns deserve taking: the echo of the person's own words, the
//! nod, the search hedge. Some do not, because the composer's floor is not only those three - it
//! answers a dog with what a dog needs, a school label with the SENCO card, a form nobody can read
//! with the three things to look for. A module that answered over those would be trading a real
//! answer for its own.
//!
//! So a module asks the composer first, in the same way `bot/memory/cause.py` does
//! (`_the_bot_would_only_shrug`): copy the memory, put the random state back afterwards, and read
//! what `fallback.reply_for` says for the line on its own (`verdict=False`, the words rather than
//! this turn).

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 41;
const K: u32 = 4979;

/// Where this module keeps its names.
pub mod n {
    pub const G_copy: u32 = 6678;
    pub const G_random: u32 = 6679;
    pub const G_re: u32 = 6680;
    pub const G_fallback: u32 = 6681;
    pub const G_NOTHING_SAID: u32 = 6682;
    pub const G_OUT_OF_THEIR_HANDS: u32 = 6683;
    pub const G_MISREAD_AS_GOOD_NEWS: u32 = 6684;
    pub const G_what_the_composer_would_say: u32 = 6685;
    pub const G_only_a_shrug: u32 = 6686;
}


/// The composer's own reply to this line, or "" when it has none.
pub fn what_the_composer_would_say(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_probe = V::Undef;
    let mut v_state = V::Undef;
    v_probe = rt::b(B::copy_deepcopy, &[v_memory.clone()], &[])?;
    v_state = rt::b(B::random_getstate, &[], &[])?;
    let f1: Result<Option<V>, rt::Exc> = 't1: {
        let r2: Result<(), rt::Exc> = 't2: {
            break 't1 Ok(Some({ let o3 = rt::tr!('t2, crate::compose::fallback_chain::reply_for(&[v_text.clone(), v_probe.clone(), V::Bool(false)])); if rt::truthy(&o3) { o3 } else { rt::k(K + 0 /*  */).clone() } }));
            Ok(())
        };
        if let Err(e2) = r2 {
            {
                break 't1 Ok(Some(rt::k(K + 0 /*  */).clone()));
            }
        }
        unreachable!();
        Ok(None)
    };
    let _ = rt::b(B::random_setstate, &[v_state.clone()], &[])?;
    match f1 {
    Ok(None) => {}
    Ok(Some(v)) => {
    return Ok(v);
    }
    Err(e) => {
    return Err(e);
    }
    }
    unreachable!();
}
static SIG_what_the_composer_would_say: rt::Sig = rt::Sig { name: "what_the_composer_would_say", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the composer has no answer of its own for this line.
///
/// `misreads` is a pattern for the answers that are worse than nothing on this kind of line (a
/// congratulation where the person said something would not go in). A reply matching it counts
/// as the composer having nothing, because the line cannot mean what it read.
pub fn only_a_shrug(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_misreads = a[2].clone();
    let mut v_said = V::Undef;
    v_said = self::what_the_composer_would_say(&[v_text.clone(), v_memory.clone()])?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_NOTHING_SAID), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_OUT_OF_THEIR_HANDS), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    if (!rt::is_none(&v_misreads) && rt::truthy(&rt::method(&v_misreads, "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG_only_a_shrug: rt::Sig = rt::Sig { name: "only_a_shrug", params: &["text", "memory", "misreads"], positional: 3, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_fallback, rt::import_from(crate::compose::ID, "fallback")?);
    rt::gset(n::G_NOTHING_SAID, rt::pattern(rt::k(K + 1), &V::Int(2))?);
    rt::gset(n::G_OUT_OF_THEIR_HANDS, rt::pattern(rt::k(K + 2 /* out of your hands|when do you find out */), &V::Int(2))?);
    rt::gset(n::G_MISREAD_AS_GOOD_NEWS, rt::pattern(rt::k(K + 3), &V::Int(2))?);
    rt::gset(n::G_what_the_composer_would_say, rt::def(&SIG_what_the_composer_would_say, vec![], self::what_the_composer_would_say));
    rt::gset(n::G_only_a_shrug, rt::def(&SIG_only_a_shrug, vec![V::Undef, V::Undef, V::None], self::only_a_shrug));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
