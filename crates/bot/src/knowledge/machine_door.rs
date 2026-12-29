//! Generated from `bot/knowledge/machine_door.py` by tools/py2rs.py.
//!
//! The door of a machine: a damp washer, and a remark about leaving it shut.
//!
//! This is one row, and it sits in its own file rather than in home.py because home.py is at the
//! publisher's 1 MiB limit and every lane is appending to the end of it, so a row there collides on
//! every rebase. It answers a line that is a *cause*, not a fault.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 216;
const K: u32 = 35867;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 18352;
    pub const G_entry: u32 = 18353;
    pub const G_ANSWERS: u32 = 18354;
    pub const G__MACHINE_IN_THE_CHAT: u32 = 18355;
    pub const G__A_SMELLY_MACHINE: u32 = 18356;
    pub const G__a_damp_machine_and_its_door: u32 = 18357;
    pub const G_ENTRIES: u32 = 18358;
}


/// The door left shut, said after a smelly machine, is the cause of the smell.
///
/// Deck row `door-subject-01`: "my washing machine smells of damp" then "i leave the door shut".
/// On main that second turn gets "Oil the hinges" - the machine card has just said that leaving
/// the door and drawer open is what stops the smell coming back, and the person is telling the bot
/// why their machine smells.
///
/// The row needs the machine and a smell in what the *person* said (not in the bot's last answer,
/// which mentions a smell on the way past), and a door that is shut rather than a fault with it:
/// a door that will not shut, swings, rubs, squeaks, bangs, hangs off or needs a lock is the hinge
/// and latch rows' answer, and so is another door - a fridge, an oven, a car, a bedroom door.
pub fn _a_damp_machine_and_its_door(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_said = V::Undef;
    let mut v_chat = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&rt::str(&{ let o4 = rt::get(&{ let o6 = v_understood.clone(); if rt::truthy(&o6) { o6 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o4) { o4 } else { { let o1 = rt::get(&{ let o3 = v_understood.clone(); if rt::truthy(&o3) { o3 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } } } }))?)?, rt::k(K + 0 /*   */))?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 4).clone(), v_text.clone(), V::Int(2)], &[])?) {
        return Ok(V::None);
    }
    v_said = V::list(vec![rt::str(&{ let o7 = rt::get(&{ let o9 = rt::get(&v_memory, rt::k(K + 5 /* topic */))?; if rt::truthy(&o9) { o9 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o7) { o7 } else { rt::k(K + 1 /*  */).clone() } })]);
    let z10 = V::list({ let mut l11: Vec<V> = Vec::new();
    for x12 in rt::iter(&rt::slice(&{ let o13 = rt::get(&v_memory, rt::k(K + 6 /* topics */))?; if rt::truthy(&o13) { o13 } else { V::list(vec![]) } }, &V::Int(-4), &V::None, &V::None)?)? {
    let v_one = x12;
    l11.push(rt::str(&{ let o14 = rt::get(&v_one, rt::k(K + 2 /* text */))?; if rt::truthy(&o14) { o14 } else { rt::k(K + 1 /*  */).clone() } }));
    }
l11 });
    rt::iadd(&mut v_said, &z10)?;
    v_chat = rt::lower(&rt::method(rt::k(K + 0 /*   */), "join", &[v_said.clone()], &[])?)?;
    if !{ let mut r15 = false;
    'g15: for x16 in rt::iter(&rt::g(n::G__MACHINE_IN_THE_CHAT))? {
    let v_word = x16;
    if rt::contains(&v_chat, &v_word)? { r15 = true; break 'g15; }
    }
r15 } {
        return Ok(V::None);
    }
    if !{ let mut r17 = false;
    'g17: for x18 in rt::iter(&rt::g(n::G__A_SMELLY_MACHINE))? {
    let v_word = x18;
    if rt::contains(&v_chat, &v_word)? { r17 = true; break 'g17; }
    }
r17 } {
        return Ok(V::None);
    }
    return Ok(rt::k(K + 7).clone());
}
static SIG__a_damp_machine_and_its_door: rt::Sig = rt::Sig { name: "_a_damp_machine_and_its_door", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 8).clone());
    rt::gset(n::G__MACHINE_IN_THE_CHAT, rt::k(K + 9).clone());
    rt::gset(n::G__A_SMELLY_MACHINE, rt::k(K + 10).clone());
    rt::gset(n::G__a_damp_machine_and_its_door, rt::def(&SIG__a_damp_machine_and_its_door, vec![], self::_a_damp_machine_and_its_door));
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 11 /* damp-machine-door */).clone(), rt::k(K + 12).clone(), rt::g(n::G__a_damp_machine_and_its_door), rt::k(K + 13).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
