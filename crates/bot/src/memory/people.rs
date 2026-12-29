//! Generated from `bot/memory/people.py` by tools/py2rs.py.
//!
//! The person a line is about, when the chat already knows one: who, and how old they are.
//!
//! The store keeps facts about other people in `memory["others"]` (`bot/memory/__init__.py`), one
//! record per person: `{"who": "son", "age": 4}` from `my son is 4`. An answer that needs something
//! about that person - a present for their birthday, how long they should sleep - can only use it
//! if it can say *which* of the people in the store the line means. That is all this module does:
//!
//!     my son is 4 / what should i get him for his birthday
//!     -> {"who": "son", "age": 4}, so the present is a four-year-old's and not a grown-up's
//!
//! A line that names the relation ("my daughter", "my mum") is the sure case. A line that says only
//! `him` or `her` is read by the gender of the relation the store holds, and only when the store
//! holds exactly one person of it: two sons and a `him` is nobody in particular, and a guess about
//! whose age it is is worse than saying nothing. Everyone else returns None, so a module that asks
//! falls back to the answer it had before.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 350;
const K: u32 = 60117;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 27477;
    pub const G_HIM: u32 = 27478;
    pub const G_HER: u32 = 27479;
    pub const G_HIM_SAID: u32 = 27480;
    pub const G_HER_SAID: u32 = 27481;
    pub const G_THEM_SAID: u32 = 27482;
    pub const G__the_age_of_the_group: u32 = 27483;
    pub const G__with_an_age: u32 = 27484;
    pub const G__age: u32 = 27485;
    pub const G_a_person_with_an_age: u32 = 27486;
    pub const G__the_group_record: u32 = 27487;
    pub const G__the_ones_a_them_points_at: u32 = 27488;
    pub const G_CHILD_OF_THE_FAMILY: u32 = 27489;
    pub const G_the_people: u32 = 27490;
    pub const G_a_child_the_chat_is_about: u32 = 27491;
    pub const G_the_age_of_the_person_they_mean: u32 = 27492;
}


/// The age the chat holds for the people a "them" points back at, or None.
///
/// "theyre 4 in august" is filed as `memory["their_age"] = {"age": 4, "turns": "in august"}` -
/// the same shape a person's age is kept in, with no relation to key it by, because the line
/// named no relation. A question about "them" later in the chat is about those people, so
/// their age is read here the way a relation's is read from `memory["others"]`.
pub fn _the_age_of_the_group(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_theirs = V::Undef;
    let mut v_age = V::Undef;
    v_theirs = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 0 /* their_age */))? } else { V::None };
    if rt::isa(&v_theirs, &[B::dict]) {
        v_age = rt::get(&v_theirs, rt::k(K + 1 /* age */))?;
        if (rt::isa(&v_age, &[B::int]) && { let c1_0 = V::Int(0); let c1_1 = v_age.clone(); rt::lt(&c1_0, &c1_1)? && { let c1_2 = V::Int(120); rt::lt(&c1_1, &c1_2)? } }) {
            return Ok(v_age.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_age_of_the_group: rt::Sig = rt::Sig { name: "_the_age_of_the_group", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True for a person the store knows the age of, whether it was said as one number or a list.
pub fn _with_an_age(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_record = a[0].clone();
    if !rt::isa(&v_record, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    if (rt::isa(&rt::get(&v_record, rt::k(K + 1 /* age */))?, &[B::int]) && rt::gt(&rt::get(&v_record, rt::k(K + 1 /* age */))?, &V::Int(0))?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r2 = false;
    'g2: for x3 in rt::iter(&{ let o4 = rt::get(&v_record, rt::k(K + 3 /* ages */))?; if rt::truthy(&o4) { o4 } else { rt::k(K + 2).clone() } })? {
    let v_age = x3;
    if (rt::isa(&v_age, &[B::int]) && rt::gt(&v_age, &V::Int(0))?) { r2 = true; break 'g2; }
    }
r2 }));
}
static SIG__with_an_age: rt::Sig = rt::Sig { name: "_with_an_age", params: &["record"], positional: 1, vararg: false, kwarg: false };

/// The age the store holds for a person: the one number, or the first of a list.
pub fn _age(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_record = a[0].clone();
    let mut v_age = V::Undef;
    if rt::isa(&rt::get(&v_record, rt::k(K + 1 /* age */))?, &[B::int]) {
        return Ok(rt::index(&v_record, rt::k(K + 1 /* age */))?);
    }
    'l7: for x5 in rt::iter(&{ let o6 = rt::get(&v_record, rt::k(K + 3 /* ages */))?; if rt::truthy(&o6) { o6 } else { rt::k(K + 2).clone() } })? {
        v_age = x5;
        if rt::isa(&v_age, &[B::int]) {
            return Ok(v_age.clone());
        }
    }
    return Ok(V::None);
}
static SIG__age: rt::Sig = rt::Sig { name: "_age", params: &["record"], positional: 1, vararg: false, kwarg: false };

/// The person the line is about, taken from the store, as `{"who", "age", ...}` or None.
///
/// `understood` is this turn's reading; its `clean`/`text` is what the line is read from, so a
/// module that already has the reading does not have to pass the words twice.
pub fn a_person_with_an_age(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_reading = V::Undef;
    let mut v_line = V::Undef;
    let mut v_people = V::Undef;
    let mut v_named = V::Undef;
    let mut v_one = V::Undef;
    let mut v_said_him = V::Undef;
    let mut v_said_her = V::Undef;
    let mut v_wanted = V::Undef;
    let mut v_found = V::Undef;
    let _ = rt::import_from(crate::memory::ID, "others")?;
    let _ = rt::import_from(crate::memory::topics::ID, "person")?;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_line = rt::str(&{ let o10 = rt::get(&v_reading, rt::k(K + 6 /* clean */))?; if rt::truthy(&o10) { o10 } else { { let o9 = rt::get(&v_reading, rt::k(K + 5 /* text */))?; if rt::truthy(&o9) { o9 } else { rt::k(K + 4 /*  */).clone() } } } });
    v_people = V::list({ let mut l11: Vec<V> = Vec::new();
    for x12 in rt::iter(&crate::memory::others(&[v_memory.clone()])?)? {
    let v_one = x12;
    if !(rt::isa(&v_one, &[B::dict]) && rt::truthy(&rt::get(&v_one, rt::k(K + 7 /* who */))?)) { continue; }
    l11.push(v_one.clone());
    }
l11 });
    if !rt::truthy(&v_people) {
        return Ok(self::_the_group_record(&[v_memory.clone(), v_line.clone()])?);
    }
    v_named = crate::memory::topics::person(&[v_line.clone()])?;
    if rt::truthy(&v_named) {
        'l14: for x13 in rt::iter(&v_people)? {
            v_one = x13;
            if (rt::eq(&rt::lower(&rt::str(&{ let o15 = rt::get(&v_one, rt::k(K + 7 /* who */))?; if rt::truthy(&o15) { o15 } else { rt::k(K + 4 /*  */).clone() } }))?, &v_named) && rt::truthy(&self::_with_an_age(&[v_one.clone()])?)) {
                return Ok(v_one.clone());
            }
        }
    }
    if rt::truthy(&v_named) {
        return Ok(V::None);
    }
    v_said_him = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_HIM_SAID), "search", &[v_line.clone()], &[])?));
    v_said_her = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_HER_SAID), "search", &[v_line.clone()], &[])?));
    if (rt::eq(&v_said_him, &v_said_her) && rt::truthy(&rt::method(&rt::g(n::G_THEM_SAID), "search", &[v_line.clone()], &[])?)) {
        return Ok(self::_the_ones_a_them_points_at(&[v_people.clone()])?);
    }
    if rt::eq(&v_said_him, &v_said_her) {
        return Ok(self::_the_group_record(&[v_memory.clone(), v_line.clone()])?);
    }
    v_wanted = if rt::truthy(&v_said_him) { rt::g(n::G_HIM) } else { rt::g(n::G_HER) };
    v_found = V::list({ let mut l16: Vec<V> = Vec::new();
    for x17 in rt::iter(&v_people)? {
    let v_one = x17;
    if !(rt::contains(&v_wanted, &rt::lower(&rt::str(&{ let o18 = rt::get(&v_one, rt::k(K + 7 /* who */))?; if rt::truthy(&o18) { o18 } else { rt::k(K + 4 /*  */).clone() } }))?)? && rt::truthy(&self::_with_an_age(&[v_one.clone()])?)) { continue; }
    l16.push(v_one.clone());
    }
l16 });
    if !rt::eq(&V::int(rt::len(&v_found)?), &V::Int(1)) {
        return Ok(V::None);
    }
    return Ok(rt::index(&v_found, &V::Int(0))?);
}
static SIG_a_person_with_an_age: rt::Sig = rt::Sig { name: "a_person_with_an_age", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The people a "them" points back at, as a person record with their age, or None.
pub fn _the_group_record(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_age = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G_THEM_SAID), "search", &[{ let o19 = v_line.clone(); if rt::truthy(&o19) { o19 } else { rt::k(K + 4 /*  */).clone() } }], &[])?) {
        return Ok(V::None);
    }
    v_age = self::_the_age_of_the_group(&[v_memory.clone()])?;
    if !rt::truthy(&v_age) {
        return Ok(V::None);
    }
    return Ok({ let mut d20 = rt::Dict::default();
rt::dict_put(&mut d20, rt::k(K + 7 /* who */).clone(), rt::k(K + 8 /* them */).clone())?;
rt::dict_put(&mut d20, rt::k(K + 1 /* age */).clone(), v_age.clone())?;
V::dict(d20) });
}
static SIG__the_group_record: rt::Sig = rt::Sig { name: "_the_group_record", params: &["memory", "line"], positional: 2, vararg: false, kwarg: false };

/// The person a plural pronoun points at: the one with an age, when there is only one age.
///
/// "them" is a group word, so it is read through what the store holds rather than guessed: one
/// person with an age is who they mean, and so is a houseful of children the same age ("the
/// twins are 5"). Two people of different ages and a "them" is nobody in particular - a present
/// for the wrong age is worse than the answer written for nobody.
pub fn _the_ones_a_them_points_at(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_people = a[0].clone();
    let mut v_with_an_age = V::Undef;
    let mut v_ages = V::Undef;
    v_with_an_age = V::list({ let mut l21: Vec<V> = Vec::new();
    for x22 in rt::iter(&v_people)? {
    let v_one = x22;
    if !rt::truthy(&self::_with_an_age(&[v_one.clone()])?) { continue; }
    l21.push(v_one.clone());
    }
l21 });
    if !rt::truthy(&v_with_an_age) {
        return Ok(V::None);
    }
    v_ages = V::set({ let mut t23 = rt::Set::default();
    for x24 in rt::iter(&v_with_an_age)? {
    let v_one = x24;
    let y23 = self::_age(&[v_one.clone()])?;
    rt::set_put(&mut t23, y23)?;
    }
t23 });
    if !rt::eq(&V::int(rt::len(&v_ages)?), &V::Int(1)) {
        return Ok(V::None);
    }
    return Ok(rt::index(&v_with_an_age, &V::Int(0))?);
}
static SIG__the_ones_a_them_points_at: rt::Sig = rt::Sig { name: "_the_ones_a_them_points_at", params: &["people"], positional: 1, vararg: false, kwarg: false };

/// Every person the store keeps for this chat: `memory["others"]` plus the one in hand.
pub fn the_people(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_one = V::Undef;
    let _ = rt::import_from(crate::memory::ID, "others")?;
    v_found = V::list({ let mut l25: Vec<V> = Vec::new();
    for x26 in rt::iter(&crate::memory::others(&[v_memory.clone()])?)? {
    let v_one = x26;
    if !(rt::isa(&v_one, &[B::dict]) && rt::truthy(&rt::get(&v_one, rt::k(K + 7 /* who */))?)) { continue; }
    l25.push(v_one.clone());
    }
l25 });
    v_one = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 9 /* person */))? } else { V::None };
    if (rt::isa(&v_one, &[B::dict]) && rt::truthy(&rt::get(&v_one, rt::k(K + 7 /* who */))?) && !rt::contains(&v_found, &v_one)?) {
        let _ = rt::method(&v_found, "append", &[v_one.clone()], &[])?;
    }
    return Ok(v_found.clone());
}
static SIG_the_people: rt::Sig = rt::Sig { name: "the_people", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the person this chat is about is a child of the family, with or without an age.
///
/// "my son starts school in september" then "what should i get him" was answered with the
/// grown-up list - a kitchen knife, warm socks, decent coffee - because the present reader asks
/// the store for an *age* and a line about a child starting school names no number. A relation
/// that is a child's relation is what the answer needs to know: a son, a daughter, a nephew is a
/// child's present unless the chat has said they are grown.
pub fn a_child_the_chat_is_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_reading = V::Undef;
    let mut v_line = V::Undef;
    let mut v_people = V::Undef;
    let mut v_named = V::Undef;
    let mut v_one = V::Undef;
    let mut v_age = V::Undef;
    let mut v_said_him = V::Undef;
    let mut v_said_her = V::Undef;
    let mut v_wanted = V::Undef;
    let mut v_ages = V::Undef;
    let mut v_who = V::Undef;
    let mut v_of_that_kind = V::Undef;
    let _ = rt::import_from(crate::memory::topics::ID, "person")?;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_line = rt::str(&{ let o29 = rt::get(&v_reading, rt::k(K + 6 /* clean */))?; if rt::truthy(&o29) { o29 } else { { let o28 = rt::get(&v_reading, rt::k(K + 5 /* text */))?; if rt::truthy(&o28) { o28 } else { rt::k(K + 4 /*  */).clone() } } } });
    v_people = self::the_people(&[v_memory.clone()])?;
    v_named = crate::memory::topics::person(&[v_line.clone()])?;
    if rt::truthy(&v_named) {
        if !rt::contains(&rt::g(n::G_CHILD_OF_THE_FAMILY), &v_named)? {
            return Ok(V::Bool(false));
        }
        'l31: for x30 in rt::iter(&v_people)? {
            v_one = x30;
            if !rt::eq(&rt::lower(&rt::str(&{ let o32 = rt::get(&v_one, rt::k(K + 7 /* who */))?; if rt::truthy(&o32) { o32 } else { rt::k(K + 4 /*  */).clone() } }))?, &v_named) {
                continue 'l31;
            }
            v_age = self::_age(&[v_one.clone()])?;
            if (!rt::is_none(&v_age) && rt::ge(&v_age, &V::Int(18))?) {
                return Ok(V::Bool(false));
            }
        }
        return Ok(V::Bool(true));
    }
    v_said_him = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_HIM_SAID), "search", &[v_line.clone()], &[])?));
    v_said_her = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_HER_SAID), "search", &[v_line.clone()], &[])?));
    v_wanted = if (rt::truthy(&v_said_him) && !rt::truthy(&v_said_her)) { rt::g(n::G_HIM) } else { if (rt::truthy(&v_said_her) && !rt::truthy(&v_said_him)) { rt::g(n::G_HER) } else { V::None } };
    v_ages = V::dict(rt::Dict::default());
    'l35: for x34 in rt::iter(&v_people)? {
        v_one = x34;
        v_who = rt::lower(&rt::str(&{ let o36 = rt::get(&v_one, rt::k(K + 7 /* who */))?; if rt::truthy(&o36) { o36 } else { rt::k(K + 4 /*  */).clone() } }))?;
        v_age = self::_age(&[v_one.clone()])?;
        if !rt::is_none(&v_age) {
            let w37 = v_age.clone();
            rt::set_index(&v_ages, &v_who, w37)?;
        }
    }
    if !rt::is_none(&v_wanted) {
        v_of_that_kind = V::set({ let mut t38 = rt::Set::default();
        for x39 in rt::iter(&v_people)? {
        let v_one = x39;
        if !rt::contains(&v_wanted, &rt::lower(&rt::str(&{ let o40 = rt::get(&v_one, rt::k(K + 7 /* who */))?; if rt::truthy(&o40) { o40 } else { rt::k(K + 4 /*  */).clone() } }))?)? { continue; }
        let y38 = rt::lower(&rt::str(&{ let o41 = rt::get(&v_one, rt::k(K + 7 /* who */))?; if rt::truthy(&o41) { o41 } else { rt::k(K + 4 /*  */).clone() } }))?;
        rt::set_put(&mut t38, y38)?;
        }
t38 });
        if rt::gt(&V::int(rt::len(&v_of_that_kind)?), &V::Int(1))? {
            return Ok(V::Bool(false));
        }
    }
    'l43: for x42 in rt::iter(&v_people)? {
        v_one = x42;
        v_who = rt::lower(&rt::str(&{ let o44 = rt::get(&v_one, rt::k(K + 7 /* who */))?; if rt::truthy(&o44) { o44 } else { rt::k(K + 4 /*  */).clone() } }))?;
        if !rt::contains(&rt::g(n::G_CHILD_OF_THE_FAMILY), &v_who)? {
            continue 'l43;
        }
        if (!rt::is_none(&v_wanted) && !rt::contains(&v_wanted, &v_who)?) {
            continue 'l43;
        }
        v_age = rt::get(&v_ages, &v_who)?;
        if (!rt::is_none(&v_age) && rt::ge(&v_age, &V::Int(18))?) {
            continue 'l43;
        }
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG_a_child_the_chat_is_about: rt::Sig = rt::Sig { name: "a_child_the_chat_is_about", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// How old the person this line is about is, from the store, or None.
///
/// A group the chat said the age of ("theyre 5 in june", kept as `memory["their_age"]`) is read
/// the same way when the line points at them, so "what can i get them" is a five-year-old's
/// present and not the list written for a grown-up nobody.
pub fn the_age_of_the_person_they_mean(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_found = V::Undef;
    let mut v_reading = V::Undef;
    let mut v_line = V::Undef;
    let mut v_held = V::Undef;
    v_found = self::a_person_with_an_age(&[v_memory.clone(), v_understood.clone()])?;
    if rt::truthy(&v_found) {
        return Ok(self::_age(&[v_found.clone()])?);
    }
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_line = rt::str(&{ let o47 = rt::get(&v_reading, rt::k(K + 6 /* clean */))?; if rt::truthy(&o47) { o47 } else { { let o46 = rt::get(&v_reading, rt::k(K + 5 /* text */))?; if rt::truthy(&o46) { o46 } else { rt::k(K + 4 /*  */).clone() } } } });
    if (!rt::truthy(&rt::method(&rt::g(n::G_THEM_SAID), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_HIM_SAID), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_HER_SAID), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_held = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 0 /* their_age */))? } else { V::None };
    if (rt::isa(&v_held, &[B::dict]) && rt::truthy(&self::_with_an_age(&[v_held.clone()])?)) {
        return Ok(self::_age(&[v_held.clone()])?);
    }
    return Ok(V::None);
}
static SIG_the_age_of_the_person_they_mean: rt::Sig = rt::Sig { name: "the_age_of_the_person_they_mean", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_HIM, rt::b(B::frozenset, &[rt::split(rt::k(K + 10))?], &[])?);
    rt::gset(n::G_HER, rt::b(B::frozenset, &[rt::split(rt::k(K + 11))?], &[])?);
    rt::gset(n::G_HIM_SAID, rt::pattern(rt::k(K + 12 /* \\b(?:him|his|he)\\b */), &V::Int(2))?);
    rt::gset(n::G_HER_SAID, rt::pattern(rt::k(K + 13 /* \\b(?:her|hers|she)\\b */), &V::Int(2))?);
    rt::gset(n::G_THEM_SAID, rt::pattern(rt::k(K + 14 /* \\b(?:them|they|theirs|their)\\b */), &V::Int(2))?);
    rt::gset(n::G__the_age_of_the_group, rt::def(&SIG__the_age_of_the_group, vec![], self::_the_age_of_the_group));
    rt::gset(n::G__with_an_age, rt::def(&SIG__with_an_age, vec![], self::_with_an_age));
    rt::gset(n::G__age, rt::def(&SIG__age, vec![], self::_age));
    rt::gset(n::G_a_person_with_an_age, rt::def(&SIG_a_person_with_an_age, vec![V::Undef, V::None], self::a_person_with_an_age));
    rt::gset(n::G__the_group_record, rt::def(&SIG__the_group_record, vec![], self::_the_group_record));
    rt::gset(n::G__the_ones_a_them_points_at, rt::def(&SIG__the_ones_a_them_points_at, vec![], self::_the_ones_a_them_points_at));
    rt::gset(n::G_CHILD_OF_THE_FAMILY, rt::b(B::frozenset, &[rt::split(rt::k(K + 15))?], &[])?);
    rt::gset(n::G_the_people, rt::def(&SIG_the_people, vec![], self::the_people));
    rt::gset(n::G_a_child_the_chat_is_about, rt::def(&SIG_a_child_the_chat_is_about, vec![V::Undef, V::None], self::a_child_the_chat_is_about));
    rt::gset(n::G_the_age_of_the_person_they_mean, rt::def(&SIG_the_age_of_the_person_they_mean, vec![V::Undef, V::None], self::the_age_of_the_person_they_mean));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
