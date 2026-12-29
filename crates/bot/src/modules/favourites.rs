//! Generated from `bot/modules/favourites.py` by tools/py2rs.py.
//!
//! A favourite the person names, and the ask for it a turn later.
//!
//! A favourite is a fact about the person and nothing in the knowledge base knows it: "my favourite
//! food is curry" was kept as a taste (and became a dish), "my favourite band is blur" reached the
//! entry for "band" as an object, "what is my favourite genre" reached the entry for genes, and
//! "what is my favourite colour" the paint card. The slot and its wording are in
//! `bot/memory/favourite.py`; this module is the store's face for them.
//!
//! `observe` keeps one: a colour, a film, a food, a team, a genre, whatever they name, plus the
//! change said out loud ("i prefer blue now") and the correction ("no wait its blade runner").
//! `respond` says it back - the receipt for the line that said it, the one thing they named for the
//! ask - and leaves the turn alone whenever something better answers it: a line that states a
//! favourite and asks something else in the same breath, and a favourite of a thing the knowledge
//! base has an entry for, which is answered about the thing rather than as a receipt.
//!
//! The whole of it is in one module on purpose: a favourite is nobody else's business, and the store
//! is a big file every lane edits.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 447;
const K: u32 = 69409;

/// Where this module keeps its names.
pub mod n {
    pub const G_pick: u32 = 35038;
    pub const G_lookup: u32 = 35039;
    pub const G_favourite: u32 = 35040;
    pub const G_read_tastes: u32 = 35041;
    pub const G_PRIORITY: u32 = 35042;
    pub const G_observe: u32 = 35043;
    pub const G_TAKES_AS_IT_COMES: u32 = 35044;
    pub const G_respond: u32 = 35045;
    pub const G__said_back: u32 = 35046;
}


/// Keep the favourite a line names, corrects or changes (bot/memory/favourite.py).
pub fn observe(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let r1: Result<(), rt::Exc> = 't1: {
        let _ = rt::tr!('t1, crate::memory::favourite::watch(&[v_text.clone(), v_memory.clone()]));
        Ok(())
    };
    if let Err(e1) = r1 {
        {
            return Ok(V::None);
        }
    }
    Ok(V::None)
}
static SIG_observe: rt::Sig = rt::Sig { name: "observe", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether this line is one this module answers as it comes (bot/modules/arbiter.py).
///
/// The arbiter settles a specialist against a generalist by the topic the line fits, and the ask
/// for a favourite fits one: "what is my favourite genre" is read as an opinions line, so the
/// entry that owns novels and television was given the turn over the one thing the person had
/// already said ("A gene is a section of DNA...", for a favourite thing they had named a line
/// earlier). A favourite is what the person said about themselves, the same claim `memory_store`
/// makes for a name or a plan, and it is answered as it comes for the same reason.
///
/// Asked on a shallow copy of memory, because answering pops the flags the reply was marked
/// with - the live memory is the store's to write, not this hook's.
pub fn TAKES_AS_IT_COMES(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    if (!rt::isa(&v_text, &[B::str]) || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(V::Bool(false));
    }
    let r2: Result<(), rt::Exc> = 't2: {
        return Ok(V::Bool(!rt::is_none(&rt::tr!('t2, self::_said_back(&[v_text.clone(), rt::tr!('t2, rt::b(B::dict, &[v_memory.clone()], &[]))])))));
        Ok(())
    };
    if let Err(e2) = r2 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG_TAKES_AS_IT_COMES: rt::Sig = rt::Sig { name: "TAKES_AS_IT_COMES", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Say the favourite back, or leave the turn to whoever answers the line better.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let r3: Result<(), rt::Exc> = 't3: {
        return Ok(rt::tr!('t3, self::_said_back(&[v_text.clone(), v_memory.clone()])));
        Ok(())
    };
    if let Err(e3) = r3 {
        {
            return Ok(V::None);
        }
    }
    unreachable!();
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The favourite a line names or asks for, said back (bot/memory/favourite.py).
///
/// "my favourite food is curry" is a fact about the person and nothing in the knowledge base
/// knows it, so the store keeps it. The ask comes back as the one thing they named - "Your
/// favourite colour is green." - because the reply that repeated the last paragraph ("Same as
/// before: White or cream lets green breathe...") answers a question they did not ask. A thing
/// they have never said a favourite of is left to the other modules rather than denied.
pub fn _said_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_told = V::Undef;
    let mut v_changed = V::Undef;
    let mut v_shown = V::Undef;
    let mut v_held = V::Undef;
    let mut v_last = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_said_all = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_value = V::Undef;
    let mut v_said = V::Undef;
    let mut v_options = V::Undef;
    if (!rt::isa(&v_text, &[B::str]) || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(V::None);
    }
    v_told = if rt::isa(&v_memory, &[B::dict]) { rt::method(&v_memory, "pop", &[rt::k(K + 0 /* favourite_told */).clone(), V::None], &[])? } else { V::None };
    v_changed = if rt::isa(&v_memory, &[B::dict]) { rt::method(&v_memory, "pop", &[rt::k(K + 1 /* favourite_changed */).clone(), V::None], &[])? } else { V::None };
    if rt::truthy(&crate::memory::favourite::asks_something_too(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    if (rt::isa(&v_changed, &[B::dict]) && rt::truthy(&rt::get(&v_changed, rt::k(K + 2 /* thing */))?)) {
        v_shown = crate::memory::favourite::their_words(&[rt::get(&v_changed, rt::k(K + 3 /* value */))?])?;
        v_shown = rt::add(&rt::method(&rt::slice(&v_shown, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_shown, &V::Int(1), &V::None, &V::None)?)?;
        if rt::truthy(&rt::get(&v_changed, rt::k(K + 4 /* was */))?) {
            return Ok(crate::compose::pick(&[V::list(vec![rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&v_shown, rt::k(K + 5 /*  now, then — I have your favourite  */))?, &rt::str(&rt::index(&v_changed, rt::k(K + 2 /* thing */))?))?, rt::k(K + 6 /*  as  */))?, &crate::memory::favourite::their_words(&[rt::get(&v_changed, rt::k(K + 3 /* value */))?])?)?, rt::k(K + 7 /* . */))?, rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 8 /* Changed: your favourite  */), &rt::str(&rt::index(&v_changed, rt::k(K + 2 /* thing */))?))?, rt::k(K + 9 /*  is  */))?, &crate::memory::favourite::their_words(&[rt::get(&v_changed, rt::k(K + 3 /* value */))?])?)?, rt::k(K + 10 /*  now, not  */))?, &crate::memory::favourite::their_words(&[rt::get(&v_changed, rt::k(K + 4 /* was */))?])?)?, rt::k(K + 7 /* . */))?]), v_memory.clone(), v_text.clone()])?);
        }
        return Ok(rt::add(&rt::add(&rt::add(&v_shown, rt::k(K + 11 /*  for your favourite  */))?, &rt::str(&rt::index(&v_changed, rt::k(K + 2 /* thing */))?))?, rt::k(K + 12 /* , then — noted. */))?);
    }
    if (rt::isa(&v_told, &[B::dict]) && rt::truthy(&rt::get(&v_told, rt::k(K + 2 /* thing */))?)) {
        return Ok(rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 13 /* Noted: your favourite  */), &rt::str(&rt::index(&v_told, rt::k(K + 2 /* thing */))?))?, rt::k(K + 9 /*  is  */))?, &crate::memory::favourite::their_words(&[rt::get(&v_told, rt::k(K + 3 /* value */))?])?)?, rt::k(K + 7 /* . */))?);
    }
    if rt::truthy(&crate::memory::favourite::asks_all(&[v_text.clone()])?) {
        v_held = crate::memory::favourite::the_favourites(&[v_memory.clone()])?;
        if rt::truthy(&v_held) {
            v_last = rt::slice(&v_held, &V::Int(-4), &V::None, &V::None)?;
            v_parts = V::list({ let mut l4: Vec<V> = Vec::new();
            for x5 in rt::iter(&v_last)? {
            let u6 = rt::unpack(&x5, 2)?;
            let v_thing = u6[0].clone();
            let v_value = u6[1].clone();
            l4.push(rt::add(&rt::add(&rt::add(rt::k(K + 14 /* your favourite  */), &rt::str(&v_thing))?, rt::k(K + 9 /*  is  */))?, &rt::str(&v_value))?);
            }
l4 });
            if rt::eq(&V::int(rt::len(&v_parts)?), &V::Int(1)) {
                v_said_all = rt::add(&rt::add(rt::k(K + 15 /* You have told me one:  */), &rt::index(&v_parts, &V::Int(0))?)?, rt::k(K + 7 /* . */))?;
            } else {
                v_said_all = rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 16 /* You have told me  */), &rt::method(rt::k(K + 17 /* ,  */), "join", &[rt::slice(&v_parts, &V::None, &V::Int(-1), &V::None)?], &[])?)?, rt::k(K + 18 /*  and  */))?, &rt::index(&v_parts, &V::Int(-1))?)?, rt::k(K + 7 /* . */))?;
            }
            return Ok(crate::compose::pick(&[V::list(vec![v_said_all.clone(), rt::method(&v_said_all, "replace", &[rt::k(K + 16 /* You have told me  */).clone(), rt::k(K + 19 /* Here is what I have:  */).clone()], &[])?]), v_memory.clone(), v_text.clone()])?);
        }
        return Ok(V::None);
    }
    v_asked = crate::memory::favourite::asked(&[v_text.clone()])?;
    if (rt::truthy(&v_asked) && !rt::truthy(&crate::memory::favourite::kept(&[v_memory.clone(), v_asked.clone()])?) && rt::truthy(&crate::memory::taste::read_all(&[v_memory.clone()])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&v_asked) {
        v_value = crate::memory::favourite::kept(&[v_memory.clone(), v_asked.clone()])?;
        if !rt::truthy(&v_value) {
            let w7 = v_asked.clone();
            rt::set_index(&v_memory, rt::k(K + 20 /* favourite_asked */), w7)?;
            return Ok(crate::compose::pick(&[V::list(vec![rt::add(&rt::add(rt::k(K + 21 /* You haven't told me your favourite  */), &v_asked)?, rt::k(K + 22 /*  — what is it? */))?, rt::add(&rt::add(rt::k(K + 23 /* I don't have a favourite  */), &v_asked)?, rt::k(K + 24 /*  for you yet. What is it? */))?, rt::add(&rt::add(rt::k(K + 25 /* Your favourite  */), &v_asked)?, rt::k(K + 26 /*  hasn't come up yet. What is it? */))?]), v_memory.clone(), v_text.clone()])?);
        }
        v_value = crate::memory::favourite::their_words(&[v_value.clone()])?;
        v_shown = rt::add(&rt::method(&rt::slice(&v_value, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_value, &V::Int(1), &V::None, &V::None)?)?;
        return Ok(crate::compose::pick(&[V::list(vec![rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 25 /* Your favourite  */), &v_asked)?, rt::k(K + 9 /*  is  */))?, &v_value)?, rt::k(K + 7 /* . */))?, rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 27 /* You said  */), &v_value)?, rt::k(K + 28 /*  — that is your favourite  */))?, &v_asked)?, rt::k(K + 7 /* . */))?, rt::add(&rt::add(&rt::add(&v_shown, rt::k(K + 29 /* , you said. That is your favourite  */))?, &v_asked)?, rt::k(K + 7 /* . */))?]), v_memory.clone(), v_text.clone()])?);
    }
    v_said = crate::memory::favourite::read(&[v_text.clone()])?;
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    if (rt::isa(&v_memory, &[B::dict]) && rt::isa(&rt::get(&v_memory, rt::k(K + 30 /* understood */))?, &[B::dict])) {
        let r8: Result<(), rt::Exc> = 't8: {
            if !rt::is_none(&rt::tr!('t8, crate::knowledge::lookup::find(&[rt::tr!('t8, rt::index(&v_memory, rt::k(K + 30 /* understood */))), V::None, V::None, V::Bool(false)]))) {
                return Ok(V::None);
            }
            Ok(())
        };
        if let Err(e8) = r8 {
            {
            }
        }
    }
    v_value = crate::memory::favourite::their_words(&[rt::index(&v_said, rt::k(K + 3 /* value */))?])?;
    v_options = V::list(vec![rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 13 /* Noted: your favourite  */), &rt::index(&v_said, rt::k(K + 2 /* thing */))?)?, rt::k(K + 9 /*  is  */))?, &v_value)?, rt::k(K + 7 /* . */))?, rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 31 /* Favourite  */), &rt::index(&v_said, rt::k(K + 2 /* thing */))?)?, rt::k(K + 32 /* :  */))?, &v_value)?, rt::k(K + 33 /* . Got it. */))?]);
    if (rt::le(&V::int(rt::len(&rt::split(&v_value)?)?), &V::Int(2))? && !rt::truthy(&rt::method(&rt::lower(&v_value)?, "startswith", &[rt::k(K + 34).clone()], &[])?)) {
        let _ = rt::method(&v_options, "append", &[rt::add(&rt::add(&rt::add(&rt::add(&rt::method(&rt::slice(&v_value, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_value, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 11 /*  for your favourite  */))?, &rt::index(&v_said, rt::k(K + 2 /* thing */))?)?, rt::k(K + 12 /* , then — noted. */))?], &[])?;
    }
    return Ok(crate::compose::pick(&[v_options.clone(), v_memory.clone(), v_text.clone()])?);
}
static SIG__said_back: rt::Sig = rt::Sig { name: "_said_back", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_lookup, rt::import_from(crate::knowledge::ID, "lookup")?);
    rt::gset(n::G_favourite, rt::import_from(crate::memory::ID, "favourite")?);
    rt::gset(n::G_read_tastes, rt::import_from(crate::memory::taste::ID, "read_all")?);
    rt::gset(n::G_PRIORITY, V::Int(7000));
    rt::gset(n::G_observe, rt::def(&SIG_observe, vec![], self::observe));
    rt::gset(n::G_TAKES_AS_IT_COMES, rt::def(&SIG_TAKES_AS_IT_COMES, vec![V::Undef, V::None], self::TAKES_AS_IT_COMES));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    rt::gset(n::G__said_back, rt::def(&SIG__said_back, vec![], self::_said_back));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
