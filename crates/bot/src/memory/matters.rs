//! Generated from `bot/memory/matters.py` by tools/py2rs.py.
//!
//! A follow-up that says a fact about the person the answer was about, written out with them in it.
//!
//!     my mum is 78 and keeps falling
//!       -> Falls are usually several small things adding up ... Ask the GP for a falls review ...
//!     she lives alone
//!       -> Got it - she lives alone.                      (base: the receipt STYLE.md rules out)
//!
//! "she lives alone" is not news about the person and not a new question: it is the one fact that
//! changes which part of that answer matters. On her own, the strength and balance class is not the
//! first thing - a free care needs assessment, a pendant alarm, a key safe and a neighbour with a key
//! are - and the knowledge base already has that answer under "my mum lives alone".
//!
//! What it does not have is "she lives alone": the store holds the person as "mum", so a line that
//! says "she" names nobody the entries are keyed on, the lookup finds nothing, and the turn falls to
//! the store, which says the line back. This module writes the line out with the person in it and
//! hands it on, so the answer is the answer to the fact and not a receipt.
//!
//! Only the narrow shape is taken, because a pronoun is not always the person on screen:
//!   * the line opens with "she" or "he" and says nothing else of its own - no question mark, a
//!     handful of words, and the rest of the line starts with a verb a fact about a person uses
//!     ("lives", "is", "has", "keeps", "falls", "wont", "refuses", "uses");
//!   * the store holds exactly one person (`memory["others"]`), so "she" has one person to be;
//!   * that person's sex agrees with the pronoun, where the store knows it.
//! Everything else - "my sister lives alone", which the entries already reach, two people in the
//! store, a question about her ("should she move?"), a report ("she said thanks") - is passed on
//! unchanged, and the turn is answered exactly as it was before this module existed.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 333;
const K: u32 = 58984;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 26608;
    pub const G_people: u32 = 26609;
    pub const G_MINE: u32 = 26610;
    pub const G_SO: u32 = 26611;
    pub const G_FACT_VERB: u32 = 26612;
    pub const G_A_REPORT: u32 = 26613;
    pub const G_THEIR_DIET: u32 = 26614;
    pub const G_MOST_WORDS: u32 = 26615;
    pub const G_ON_THEIR_OWN: u32 = 26616;
    pub const G_LIVES_ALONE: u32 = 26617;
    pub const G__the_person: u32 = 26618;
    pub const G_about_them: u32 = 26619;
    pub const G_THEIR_WORD: u32 = 26620;
    pub const G_CARE_MATTER: u32 = 26621;
    pub const G_FINE_REPLY: u32 = 26622;
    pub const G__a_worry_in_the_chat: u32 = 26623;
    pub const G_what_they_say: u32 = 26624;
    pub const G__ONE_AGE: u32 = 26625;
    pub const G__NOT_THE_OLD_ONE: u32 = 26626;
    pub const G__OLDEST: u32 = 26627;
    pub const G__YOUNGEST: u32 = 26628;
    pub const G__A_CORRECTION: u32 = 26629;
    pub const G__the_group_ages: u32 = 26630;
    pub const G__say_the_ages: u32 = 26631;
    pub const G_a_corrected_age: u32 = 26632;
}


/// The one person the chat knows: (relation, sex) or None. Two people is nobody in particular.
pub fn _the_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_others = V::Undef;
    let mut v_seen = V::Undef;
    let mut v_record = V::Undef;
    let mut v_who = V::Undef;
    let mut v_sex = V::Undef;
    v_others = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 0 /* others */))? } else { V::None };
    if !rt::isa(&v_others, &[B::list]) {
        return Ok(V::None);
    }
    v_seen = V::list(vec![]);
    'l2: for x1 in rt::iter(&v_others)? {
        v_record = x1;
        if !rt::isa(&v_record, &[B::dict]) {
            continue 'l2;
        }
        v_who = rt::lower(&rt::strip(&rt::str(&{ let o3 = rt::get(&v_record, rt::k(K + 2 /* who */))?; if rt::truthy(&o3) { o3 } else { rt::k(K + 1 /*  */).clone() } }))?)?;
        if (rt::truthy(&v_who) && !rt::contains(&V::list({ let mut l4: Vec<V> = Vec::new();
        for x5 in rt::iter(&v_seen)? {
        let v_one = x5;
        l4.push(rt::index(&v_one, &V::Int(0))?);
        }
l4 }), &v_who)?) {
            let _ = rt::method(&v_seen, "append", &[V::tuple(vec![v_who.clone(), v_record.clone()])], &[])?;
        }
    }
    if !rt::eq(&V::int(rt::len(&v_seen)?), &V::Int(1)) {
        return Ok(V::None);
    }
    let w6 = rt::index(&v_seen, &V::Int(0))?;
    let u6 = rt::unpack(&w6, 2)?;
    v_who = u6[0].clone();
    v_record = u6[1].clone();
    v_sex = rt::k(K + 1 /*  */).clone();
    if rt::contains(&rt::g(crate::memory::people::n::G_HIM), &v_who)? {
        v_sex = rt::k(K + 3 /* him */).clone();
    } else {
        if rt::contains(&rt::g(crate::memory::people::n::G_HER), &v_who)? {
            v_sex = rt::k(K + 4 /* her */).clone();
        }
    }
    return Ok(V::tuple(vec![v_who.clone(), v_record.clone(), v_sex.clone()]));
}
static SIG__the_person: rt::Sig = rt::Sig { name: "_the_person", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The line written with the person in it: "she lives alone" -> "my mum lives alone".
///
/// Empty when the line is not the narrow shape above, so the caller answers exactly as before.
pub fn about_them(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_found = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_alone = V::Undef;
    let mut v_person = V::Undef;
    let mut v_who = V::Undef;
    let mut v__record = V::Undef;
    let mut v_sex = V::Undef;
    let mut v_said = V::Undef;
    if !rt::isa(&v_text, &[B::str]) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_found = rt::method(&rt::g(n::G_SO), "match", &[v_text.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_rest = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::method(&v_found, "group", &[rt::k(K + 6 /* rest */).clone()], &[])?)?], &[])?;
    if rt::gt(&V::int(rt::len(&rt::split(&v_rest)?)?), &rt::g(n::G_MOST_WORDS))? {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_REPORT), "match", &[v_rest.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_THEIR_DIET), "match", &[v_rest.clone()], &[])?)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_alone = rt::method(&rt::g(n::G_ON_THEIR_OWN), "match", &[v_rest.clone()], &[])?;
    if rt::truthy(&v_alone) {
        v_rest = rt::strip(&rt::add(&rt::add(&rt::g(n::G_LIVES_ALONE), rt::k(K + 5 /*   */))?, &rt::slice(&v_rest, &rt::method(&v_alone, "end", &[], &[])?, &V::None, &V::None)?)?)?;
    } else {
        if !rt::contains(&rt::g(n::G_FACT_VERB), &rt::lower(&rt::method(&rt::index(&rt::split(&v_rest)?, &V::Int(0))?, "strip", &[rt::k(K + 7 /* ,. */).clone()], &[])?)?)? {
            return Ok(rt::k(K + 1 /*  */).clone());
        }
    }
    v_person = self::_the_person(&[v_memory.clone()])?;
    if rt::is_none(&v_person) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    let w7 = v_person.clone();
    let u7 = rt::unpack(&w7, 3)?;
    v_who = u7[0].clone();
    v__record = u7[1].clone();
    v_sex = u7[2].clone();
    v_said = rt::lower(&rt::method(&v_found, "group", &[rt::k(K + 2 /* who */).clone()], &[])?)?;
    if (rt::truthy(&v_sex) && ((rt::eq_str(&v_said, "she") && !rt::eq_str(&v_sex, "her")) || (rt::eq_str(&v_said, "he") && !rt::eq_str(&v_sex, "him")))) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if rt::contains(&rt::split(&rt::lower(&v_rest)?)?, &v_who)? {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if rt::truthy(&v_alone) {
        return Ok(rt::add(&rt::add(&rt::add(&rt::g(n::G_MINE), &v_who)?, rt::k(K + 5 /*   */))?, &v_rest)?);
    }
    if rt::truthy(&rt::method(&v_found, "group", &[rt::k(K + 10 /* is */).clone()], &[])?) {
        return Ok(rt::add(&rt::add(&rt::add(&rt::g(n::G_MINE), &v_who)?, rt::k(K + 11 /*  is  */))?, &v_rest)?);
    }
    return Ok(rt::add(&rt::add(&rt::add(&rt::g(n::G_MINE), &v_who)?, rt::k(K + 5 /*   */))?, &v_rest)?);
}
static SIG_about_them: rt::Sig = rt::Sig { name: "about_them", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the chat has named a care worry about the person, and not just a mood.
pub fn _a_worry_in_the_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    let mut v_turn = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_turns = { let o8 = rt::get(&v_memory, rt::k(K + 13 /* turns */))?; if rt::truthy(&o8) { o8 } else { rt::k(K + 12).clone() } };
    v_said = V::list(vec![]);
    'l10: for x9 in rt::iter(&rt::slice(&rt::b(B::list, &[v_turns.clone()], &[])?, &V::Int(-5), &V::None, &V::None)?)? {
        v_turn = x9;
        if rt::isa(&v_turn, &[B::dict]) {
            let _ = rt::method(&v_said, "append", &[rt::str(&{ let o11 = rt::get(&v_turn, rt::k(K + 14 /* user */))?; if rt::truthy(&o11) { o11 } else { rt::k(K + 1 /*  */).clone() } })], &[])?;
        } else {
            if (rt::isa(&v_turn, &[B::list, B::tuple]) && rt::truthy(&v_turn)) {
                let _ = rt::method(&v_said, "append", &[rt::str(&rt::index(&v_turn, &V::Int(0))?)], &[])?;
            } else {
                let _ = rt::method(&v_said, "append", &[rt::str(&v_turn)], &[])?;
            }
        }
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_CARE_MATTER), "search", &[rt::method(rt::k(K + 5 /*   */), "join", &[v_said.clone()], &[])?], &[])?)));
}
static SIG__a_worry_in_the_chat: rt::Sig = rt::Sig { name: "_a_worry_in_the_chat", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The reply for "she says she's fine" about the person on screen, or "" to pass.
///
/// Asked only when the store holds one person, the pronoun is that person's, and the chat has a
/// care worry in it: anything else is somebody's ordinary remark and keeps its own turn.
pub fn what_they_say(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_found = V::Undef;
    let mut v_person = V::Undef;
    let mut v_who = V::Undef;
    let mut v__record = V::Undef;
    let mut v_sex = V::Undef;
    let mut v_said = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_at = V::Undef;
    if !rt::isa(&v_text, &[B::str]) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_found = rt::method(&rt::g(n::G_THEIR_WORD), "match", &[v_text.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_person = self::_the_person(&[v_memory.clone()])?;
    if rt::is_none(&v_person) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    let w12 = v_person.clone();
    let u12 = rt::unpack(&w12, 3)?;
    v_who = u12[0].clone();
    v__record = u12[1].clone();
    v_sex = u12[2].clone();
    v_said = rt::lower(&rt::method(&v_found, "group", &[rt::k(K + 2 /* who */).clone()], &[])?)?;
    if (rt::truthy(&v_sex) && ((rt::contains(rt::k(K + 15), &v_said)? && !rt::eq_str(&v_sex, "her")) || (rt::eq_str(&v_said, "he") && !rt::eq_str(&v_sex, "him")))) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if !rt::truthy(&self::_a_worry_in_the_chat(&[v_memory.clone()])?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_pool = rt::b(B::list, &[rt::g(n::G_FINE_REPLY)], &[])?;
    v_at = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 16 /* fine_said */))? } else { V::Int(0) };
    if (!rt::isa(&v_at, &[B::int]) || rt::lt(&v_at, &V::Int(0))?) {
        v_at = V::Int(0);
    }
    if rt::isa(&v_memory, &[B::dict]) {
        let w13 = rt::add(&v_at, &V::Int(1))?;
        rt::set_index(&v_memory, rt::k(K + 16 /* fine_said */), w13)?;
    }
    return Ok(rt::method(&rt::index(&v_pool, &rt::rem(&v_at, &V::int(rt::len(&v_pool)?))?)?, "format", &[], &[("who", v_who.clone())])?);
}
static SIG_what_they_say: rt::Sig = rt::Sig { name: "what_they_say", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The single group of ages the store holds, or (None, []).
pub fn _the_group_ages(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_ages = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::tuple(vec![V::None, V::list(vec![])]));
    }
    v_found = V::list(vec![]);
    'l16: for x14 in rt::iter(&{ let o15 = rt::get(&v_memory, rt::k(K + 0 /* others */))?; if rt::truthy(&o15) { o15 } else { rt::k(K + 12).clone() } })? {
        v_entry = x14;
        if !rt::isa(&v_entry, &[B::dict]) {
            continue 'l16;
        }
        v_ages = V::list({ let mut l17: Vec<V> = Vec::new();
        for x18 in rt::iter(&{ let o19 = rt::get(&v_entry, rt::k(K + 17 /* ages */))?; if rt::truthy(&o19) { o19 } else { rt::k(K + 12).clone() } })? {
        let v_age = x18;
        if !rt::isa(&v_age, &[B::int]) { continue; }
        l17.push(v_age.clone());
        }
l17 });
        if rt::gt(&V::int(rt::len(&v_ages)?), &V::Int(1))? {
            let _ = rt::method(&v_found, "append", &[V::tuple(vec![v_entry.clone(), v_ages.clone()])], &[])?;
        }
    }
    if !rt::eq(&V::int(rt::len(&v_found)?), &V::Int(1)) {
        return Ok(V::tuple(vec![V::None, V::list(vec![])]));
    }
    return Ok(rt::index(&v_found, &V::Int(0))?);
}
static SIG__the_group_ages: rt::Sig = rt::Sig { name: "_the_group_ages", params: &["memory"], positional: 1, vararg: false, kwarg: false };

pub fn _say_the_ages(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_ages = a[0].clone();
    v_ages = rt::b(B::sorted, &[v_ages.clone()], &[])?;
    if rt::eq(&V::int(rt::len(&v_ages)?), &V::Int(2)) {
        return Ok(rt::rem(rt::k(K + 18 /* %d and %d */), &V::tuple(vec![rt::index(&v_ages, &V::Int(0))?, rt::index(&v_ages, &V::Int(1))?]))?);
    }
    return Ok(rt::add(&rt::add(&rt::join(rt::k(K + 19 /* ,  */), { let mut l20: Vec<V> = Vec::new();
    for x21 in rt::iter(&rt::slice(&v_ages, &V::None, &V::Int(-1), &V::None)?)? {
    let v_age = x21;
    l20.push(rt::str(&v_age));
    }
l20 })?, rt::k(K + 20 /*  and  */))?, &rt::str(&rt::index(&v_ages, &V::Int(-1))?))?);
}
static SIG__say_the_ages: rt::Sig = rt::Sig { name: "_say_the_ages", params: &["ages"], positional: 1, vararg: false, kwarg: false };

/// The reply for a corrected age in a group of children, or "" to pass.
///
/// Only the corrections that say which child they are about are applied; one that could be either
/// asks which, because guessing puts the wrong age on a child and the chat then answers every
/// later question with it.
pub fn a_corrected_age(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_low = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_ages = V::Undef;
    let mut v_numbers = V::Undef;
    let mut v_correcting = V::Undef;
    let mut v_replaced = V::Undef;
    let mut v_was = V::Undef;
    let mut v_new = V::Undef;
    let mut v_which = V::Undef;
    if !rt::isa(&v_text, &[B::str]) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_low = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&v_text)?)?], &[])?;
    if (!rt::truthy(&v_low) || rt::gt(&V::int(rt::len(&rt::split(&v_low)?)?), &V::Int(10))?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    let w22 = self::_the_group_ages(&[v_memory.clone()])?;
    let u22 = rt::unpack(&w22, 2)?;
    v_entry = u22[0].clone();
    v_ages = u22[1].clone();
    if rt::is_none(&v_entry) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_numbers = V::list({ let mut l23: Vec<V> = Vec::new();
    for x24 in rt::iter(&rt::method(&rt::g(n::G__ONE_AGE), "finditer", &[v_low.clone()], &[])?)? {
    let v_m = x24;
    l23.push(rt::b(B::int, &[rt::method(&v_m, "group", &[rt::k(K + 21 /* age */).clone()], &[])?], &[])?);
    }
l23 });
    v_numbers = V::list({ let mut l25: Vec<V> = Vec::new();
    for x26 in rt::iter(&v_numbers)? {
    let v_age = x26;
    if !{ let c27_0 = V::Int(0); let c27_1 = v_age.clone(); rt::lt(&c27_0, &c27_1)? && { let c27_2 = V::Int(120); rt::le(&c27_1, &c27_2)? } } { continue; }
    l25.push(v_age.clone());
    }
l25 });
    if !rt::truthy(&v_numbers) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_correcting = V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_CORRECTION), "search", &[v_low.clone()], &[])?));
    v_replaced = rt::method(&rt::g(n::G__NOT_THE_OLD_ONE), "search", &[v_low.clone()], &[])?;
    if rt::truthy(&v_replaced) {
        v_was = rt::b(B::int, &[rt::method(&v_replaced, "group", &[rt::k(K + 22 /* old */).clone()], &[])?], &[])?;
        v_new = V::list({ let mut l28: Vec<V> = Vec::new();
        for x29 in rt::iter(&v_numbers)? {
        let v_age = x29;
        if !!rt::eq(&v_age, &v_was) { continue; }
        l28.push(v_age.clone());
        }
l28 });
        if (rt::contains(&v_ages, &v_was)? && rt::truthy(&v_new)) {
            let w30 = rt::index(&v_new, &V::Int(0))?;
            rt::set_index(&v_ages, &rt::method(&v_ages, "index", &[v_was.clone()], &[])?, w30)?;
            let w31 = rt::b(B::sorted, &[v_ages.clone()], &[])?;
            rt::set_index(&v_entry, rt::k(K + 17 /* ages */), w31)?;
            return Ok(rt::rem(rt::k(K + 23 /* Right — %s, then. */), &self::_say_the_ages(&[rt::index(&v_entry, rt::k(K + 17 /* ages */))?])?)?);
        }
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__OLDEST), "search", &[v_low.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__YOUNGEST), "search", &[v_low.clone()], &[])?)) {
        let w32 = rt::index(&v_numbers, &V::Int(0))?;
        rt::set_index(&v_ages, &rt::method(&v_ages, "index", &[rt::b(B::max, &[v_ages.clone()], &[])?], &[])?, w32)?;
        let w33 = rt::b(B::sorted, &[v_ages.clone()], &[])?;
        rt::set_index(&v_entry, rt::k(K + 17 /* ages */), w33)?;
        return Ok(rt::rem(rt::k(K + 23 /* Right — %s, then. */), &self::_say_the_ages(&[rt::index(&v_entry, rt::k(K + 17 /* ages */))?])?)?);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__YOUNGEST), "search", &[v_low.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__OLDEST), "search", &[v_low.clone()], &[])?)) {
        let w34 = rt::index(&v_numbers, &V::Int(0))?;
        rt::set_index(&v_ages, &rt::method(&v_ages, "index", &[rt::b(B::min, &[v_ages.clone()], &[])?], &[])?, w34)?;
        let w35 = rt::b(B::sorted, &[v_ages.clone()], &[])?;
        rt::set_index(&v_entry, rt::k(K + 17 /* ages */), w35)?;
        return Ok(rt::rem(rt::k(K + 23 /* Right — %s, then. */), &self::_say_the_ages(&[rt::index(&v_entry, rt::k(K + 17 /* ages */))?])?)?);
    }
    if (rt::truthy(&v_correcting) && !rt::contains(&v_ages, &rt::index(&v_numbers, &V::Int(0))?)?) {
        v_which = rt::join(rt::k(K + 24 /*  or the  */), { let mut l36: Vec<V> = Vec::new();
        for x37 in rt::iter(&rt::b(B::sorted, &[v_ages.clone()], &[])?)? {
        let v_age = x37;
        l36.push(rt::str(&v_age));
        }
l36 })?;
        return Ok(rt::rem(rt::k(K + 25 /* Which one is %d — the %s? */), &V::tuple(vec![rt::index(&v_numbers, &V::Int(0))?, v_which.clone()]))?);
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG_a_corrected_age: rt::Sig = rt::Sig { name: "a_corrected_age", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_people, rt::import_from(crate::memory::ID, "people")?);
    rt::gset(n::G_MINE, rt::k(K + 26 /* my  */).clone());
    rt::gset(n::G_SO, rt::pattern(rt::k(K + 27), &V::Int(2))?);
    rt::gset(n::G_FACT_VERB, rt::b(B::frozenset, &[rt::split(rt::k(K + 28))?], &[])?);
    rt::gset(n::G_A_REPORT, rt::pattern(rt::k(K + 29), &V::Int(2))?);
    rt::gset(n::G_THEIR_DIET, rt::pattern(rt::k(K + 30), &V::Int(2))?);
    rt::gset(n::G_MOST_WORDS, V::Int(8));
    rt::gset(n::G_ON_THEIR_OWN, rt::pattern(rt::k(K + 31), &V::Int(2))?);
    rt::gset(n::G_LIVES_ALONE, rt::k(K + 32 /* lives alone */).clone());
    rt::gset(n::G__the_person, rt::def(&SIG__the_person, vec![], self::_the_person));
    rt::gset(n::G_about_them, rt::def(&SIG_about_them, vec![], self::about_them));
    rt::gset(n::G_THEIR_WORD, rt::pattern(rt::k(K + 33), &V::Int(2))?);
    rt::gset(n::G_CARE_MATTER, rt::pattern(rt::k(K + 34), &V::Int(2))?);
    rt::gset(n::G_FINE_REPLY, rt::k(K + 35).clone());
    rt::gset(n::G__a_worry_in_the_chat, rt::def(&SIG__a_worry_in_the_chat, vec![], self::_a_worry_in_the_chat));
    rt::gset(n::G_what_they_say, rt::def(&SIG_what_they_say, vec![], self::what_they_say));
    rt::gset(n::G__ONE_AGE, rt::pattern(rt::k(K + 36 /* \\b(?P<age>\\d{1,3})\\b */), &V::Int(0))?);
    rt::gset(n::G__NOT_THE_OLD_ONE, rt::pattern(rt::k(K + 37), &V::Int(2))?);
    rt::gset(n::G__OLDEST, rt::pattern(rt::k(K + 38 /* \\b(?:oldest|eldest|older|bigger|elder|big one)\\b */), &V::Int(2))?);
    rt::gset(n::G__YOUNGEST, rt::pattern(rt::k(K + 39), &V::Int(2))?);
    rt::gset(n::G__A_CORRECTION, rt::pattern(rt::k(K + 40), &V::Int(2))?);
    rt::gset(n::G__the_group_ages, rt::def(&SIG__the_group_ages, vec![], self::_the_group_ages));
    rt::gset(n::G__say_the_ages, rt::def(&SIG__say_the_ages, vec![], self::_say_the_ages));
    rt::gset(n::G_a_corrected_age, rt::def(&SIG_a_corrected_age, vec![], self::a_corrected_age));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
