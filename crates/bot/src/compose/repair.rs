//! Generated from `bot/compose/repair.py` by tools/py2rs.py.
//!
//! The reading of a line where the person is the one who did it to somebody.
//!
//! Most lines that name a person are about that person: "my mum is upset with me" is a question
//! about the mum, "my wife and i argue about money" one about the money, "my mums birthday" one
//! about a party. A line where the person reports a deed of their own is the opposite of those. The
//! person named is who it was done *to*, and what the line wants is what to do about it now.
//!
//!     i let my mum down, what do i do             the friend, on how to put it right
//!     i upset my dad what should i do             not "you seem a bit off with me - have I done
//!                                                 something?", which asks the dad's question
//!     i forgot my mums birthday, what do i do     not a party to plan: the day has gone
//!     i lied to my wife about the money           not how to split the bills
//!
//! So the reading has one job: say whether the deed in the line is the person's own. It is asked by
//! the two parts that would otherwise answer the person named - the composer's repair pool
//! (`bot/modules/chat.py`, "something they said that they wish they had not said") and the rows
//! whose key names a person with the other direction in mind (`guard=` in the knowledge base).
//!
//! Every shape here is a deed people do to somebody they live with, followed by a person. The verb
//! is what decides it, never a word like "upset" on its own: "my mum is upset" has no deed in it,
//! "i upset my mum" has one, and "i upset my stomach" has a body part rather than a person. What a
//! deed is followed by is a person in the possessive ("my wife", "his brother") or a pronoun
//! ("i let her down", "i lied to them") - a plain "the waiter" or "the dog" is not the shape this
//! reading is for, and the rows that answer them keep those lines.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 85;
const K: u32 = 7613;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 8925;
    pub const G_PEOPLE: u32 = 8926;
    pub const G_WHO: u32 = 8927;
    pub const G__BETWEEN: u32 = 8928;
    pub const G__THE_THING_THEY_WERE_IN: u32 = 8929;
    pub const G_DEEDS: u32 = 8930;
    pub const G__LAPSE_VERBS: u32 = 8931;
    pub const G_LAPSES: u32 = 8932;
    pub const G_NOT_A_DEED: u32 = 8933;
    pub const G_NOBODY_TO_REPAIR: u32 = 8934;
    pub const G_PHYSICAL_HARM: u32 = 8935;
    pub const G_PET_OR_PROFESSIONAL: u32 = 8936;
    pub const G_DEEDS_WITH_A_CARD: u32 = 8937;
    pub const G__REGRET_FIRST: u32 = 8938;
    pub const G__FEELING_FIRST: u32 = 8939;
    pub const G_THE_FEELING_NAMED: u32 = 8940;
    pub const G_THE_FEELING_NAMED_DATED: u32 = 8941;
    pub const G__GRIEF: u32 = 8942;
    pub const G__A_BABY: u32 = 8943;
    pub const G_deed_of: u32 = 8944;
    pub const G_owns_the_deed: u32 = 8945;
    pub const G__AMENDS: u32 = 8946;
    pub const G_AMENDS: u32 = 8947;
    pub const G_with_the_feeling_named: u32 = 8948;
    pub const G_line_of: u32 = 8949;
    pub const G_amends_to: u32 = 8950;
    pub const G_ASKS_FOR_THE_WORDS: u32 = 8951;
    pub const G_ASKS_WHAT_TO_DO: u32 = 8952;
    pub const G_a_repair_is_open: u32 = 8953;
}


/// The deed the person reports doing to somebody, or None.
///
/// `clean` is the line as the understanding engine hands it on, or a reading with "clean" in it.
/// A deed with a pet, a doctor or a professional in it is not this reading: a dog does not read
/// an apology and a briefing that went wrong is a mess rather than a wrong. Those keep whatever
/// answer their own row gives them (`SAID_WRONG_TO_AN_ANIMAL`, `SAID_WRONG_TO_A_PROFESSIONAL`).
pub fn deed_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_deed = V::Undef;
    let mut v_pattern = V::Undef;
    if rt::isa(&v_clean, &[B::dict]) {
        v_clean = { let o2 = rt::get(&v_clean, rt::k(K + 2 /* clean */))?; if rt::truthy(&o2) { o2 } else { { let o1 = rt::get(&v_clean, rt::k(K + 1 /* text */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } } } };
    }
    v_text = rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o3 = v_clean.clone(); if rt::truthy(&o3) { o3 } else { rt::k(K + 0 /*  */).clone() } }))?, "replace", &[rt::k(K + 4 /* ’ */).clone(), rt::k(K + 5 /* ' */).clone()], &[])?)?], &[])?;
    if !rt::truthy(&v_text) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_PET_OR_PROFESSIONAL), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_PHYSICAL_HARM), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__GRIEF), "search", &[v_text.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_BABY), "search", &[v_text.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__REGRET_FIRST), "search", &[v_text.clone()], &[])?) {
        return Ok(V::None);
    }
    'l5: for x4 in rt::iter(&rt::g(n::G_LAPSES))? {
        let w6 = x4;
        let u6 = rt::unpack(&w6, 2)?;
        v_deed = u6[0].clone();
        v_pattern = u6[1].clone();
        if rt::truthy(&rt::method(&v_pattern, "search", &[v_text.clone()], &[])?) {
            return Ok(v_deed.clone());
        }
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_NOT_A_DEED), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NOBODY_TO_REPAIR), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    'l8: for x7 in rt::iter(&rt::g(n::G_DEEDS))? {
        let w9 = x7;
        let u9 = rt::unpack(&w9, 2)?;
        v_deed = u9[0].clone();
        v_pattern = u9[1].clone();
        if rt::truthy(&rt::method(&v_pattern, "search", &[v_text.clone()], &[])?) {
            return Ok(v_deed.clone());
        }
    }
    return Ok(V::None);
}
static SIG_deed_of: rt::Sig = rt::Sig { name: "deed_of", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the line reports something the person did to somebody close. A `guard=` test.
pub fn owns_the_deed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    return Ok(V::Bool(!rt::is_none(&self::deed_of(&[v_line.clone()])?)));
}
static SIG_owns_the_deed: rt::Sig = rt::Sig { name: "owns_the_deed", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The deed's card under a sentence that names the feeling the line led with.
///
/// "i feel sick that i lied to her" is a confession that says how they feel before it says what
/// they did, and the card alone answers as though nobody had. The name goes in front and the card
/// follows, because the deed still wants its step; a line with the feeling somewhere in the middle
/// ("i lied and i feel awful") keeps the card alone.
pub fn with_the_feeling_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_clean = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_lead = V::Undef;
    if !rt::truthy(&v_reply) {
        return Ok(v_reply.clone());
    }
    v_text = rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o10 = v_clean.clone(); if rt::truthy(&o10) { o10 } else { rt::k(K + 0 /*  */).clone() } }))?, "replace", &[rt::k(K + 4 /* ’ */).clone(), rt::k(K + 5 /* ' */).clone()], &[])?)?], &[])?;
    if !rt::truthy(&rt::method(&rt::g(n::G__FEELING_FIRST), "search", &[v_text.clone()], &[])?) {
        return Ok(v_reply.clone());
    }
    v_lead = if rt::eq_str(&self::deed_of(&[v_text.clone()])?, "forgot a date") { rt::g(n::G_THE_FEELING_NAMED_DATED) } else { rt::g(n::G_THE_FEELING_NAMED) };
    return Ok(rt::add(&rt::add(&v_lead, &rt::lower(&rt::index(&v_reply, &V::Int(0))?)?)?, &rt::slice(&v_reply, &V::Int(1), &V::None, &V::None)?)?);
}
static SIG_with_the_feeling_named: rt::Sig = rt::Sig { name: "with_the_feeling_named", params: &["reply", "clean"], positional: 2, vararg: false, kwarg: false };

/// The line as a reading holds it, for a guard that has to read the words themselves.
///
/// A guard is handed the reading, which is a dict for the line as typed and a re-pointed one
/// when the store has put back what an "it" stood for. Both carry the words, so a guard about
/// the shape of the line reads `clean` and falls back to `text` or the tokens.
pub fn line_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_key = V::Undef;
    let mut v_value = V::Undef;
    if rt::isa(&v_reading, &[B::str]) {
        return Ok(v_reading.clone());
    }
    if !rt::isa(&v_reading, &[B::dict]) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    'l12: for x11 in rt::iter(rt::k(K + 7))? {
        v_key = x11;
        v_value = rt::get(&v_reading, &v_key)?;
        if (rt::isa(&v_value, &[B::str]) && rt::truthy(&v_value)) {
            return Ok(v_value.clone());
        }
    }
    return Ok(rt::join(rt::k(K + 3 /*   */), { let mut l13: Vec<V> = Vec::new();
    for x14 in rt::iter(&{ let o15 = rt::get(&v_reading, rt::k(K + 9 /* words */))?; if rt::truthy(&o15) { o15 } else { rt::k(K + 8).clone() } })? {
    let v_word = x14;
    if !rt::isa(&v_word, &[B::str]) { continue; }
    l13.push(v_word.clone());
    }
l13 })?);
}
static SIG_line_of: rt::Sig = rt::Sig { name: "line_of", params: &["reading"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks how to make amends to somebody, without naming a deed.
///
/// "how do i make it up to my mum" has no verb of doing in it, so `deed_of` is right to say
/// there is no deed; what it asks for is the same turn's answer - the specific thing that would
/// put it right. A pet or a professional stands it down for the same reason it stands the deed
/// down, and a part of the body is not somebody to make amends to.
pub fn amends_to(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    if rt::isa(&v_clean, &[B::dict]) {
        v_clean = { let o17 = rt::get(&v_clean, rt::k(K + 2 /* clean */))?; if rt::truthy(&o17) { o17 } else { { let o16 = rt::get(&v_clean, rt::k(K + 1 /* text */))?; if rt::truthy(&o16) { o16 } else { rt::k(K + 0 /*  */).clone() } } } };
    }
    v_text = rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o18 = v_clean.clone(); if rt::truthy(&o18) { o18 } else { rt::k(K + 0 /*  */).clone() } }))?, "replace", &[rt::k(K + 4 /* ’ */).clone(), rt::k(K + 5 /* ' */).clone()], &[])?)?], &[])?;
    if (!rt::truthy(&v_text) || !rt::truthy(&rt::method(&rt::g(n::G_AMENDS), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!(rt::truthy(&rt::method(&rt::g(n::G_PET_OR_PROFESSIONAL), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_PHYSICAL_HARM), "search", &[v_text.clone()], &[])?))));
}
static SIG_amends_to: rt::Sig = rt::Sig { name: "amends_to", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the turns just said are one repair, with the asks in the middle of it.
///
/// The line that follows two follow-ups still belongs to the repair the conversation opened
/// with: "i made my mum cry", "i dont know what to say", "she wont talk to me". Only the asks
/// that lean on the turn before them are walked through, so a chat that has moved on to a fresh
/// subject is not pulled back into an apology from three turns ago.
///
/// The knowledge base asks this too. "hes not speaking to me" the day after an apology has the
/// words of a small child who is late talking, and the row for that child answered it with the
/// speech milestones; the silence here is the repair's, so the row stands down.
pub fn a_repair_is_open(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_told = V::Undef;
    let mut v_said = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_told = V::list({ let mut l19: Vec<V> = Vec::new();
    for x20 in rt::iter(&{ let o21 = rt::get(&v_memory, rt::k(K + 10 /* turns */))?; if rt::truthy(&o21) { o21 } else { V::list(vec![]) } })? {
    let v_turn = x20;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l19.push(rt::lower(&rt::str(&{ let o22 = rt::get(&v_turn, rt::k(K + 11 /* user */))?; if rt::truthy(&o22) { o22 } else { rt::k(K + 0 /*  */).clone() } }))?);
    }
l19 });
    'l24: for x23 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_told, &V::Int(-3), &V::None, &V::None)?], &[])?)? {
        v_said = x23;
        v_said = rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&v_said)?], &[])?;
        if !rt::truthy(&v_said) {
            continue 'l24;
        }
        if (rt::truthy(&self::owns_the_deed(&[v_said.clone()])?) || rt::truthy(&self::amends_to(&[v_said.clone()])?)) {
            return Ok(V::Bool(true));
        }
        if (rt::gt(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(9))? || !(rt::truthy(&rt::method(&rt::g(n::G_ASKS_FOR_THE_WORDS), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ASKS_WHAT_TO_DO), "search", &[v_said.clone()], &[])?))) {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(false));
}
static SIG_a_repair_is_open: rt::Sig = rt::Sig { name: "a_repair_is_open", params: &["memory"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_PEOPLE, rt::k(K + 12).clone());
    rt::gset(n::G_WHO, rt::rem(rt::k(K + 13), &rt::g_checked(n::G_PEOPLE, "PEOPLE")?)?);
    rt::gset(n::G__BETWEEN, rt::k(K + 14).clone());
    rt::gset(n::G__THE_THING_THEY_WERE_IN, rt::rem(rt::k(K + 15), rt::k(K + 16))?);
    rt::gset(n::G_DEEDS, V::tuple(vec![V::tuple(vec![rt::k(K + 17 /* let down */).clone(), rt::pattern(&rt::rem(rt::k(K + 18), &V::tuple(vec![rt::g_checked(n::G__BETWEEN, "_BETWEEN")?, rt::g_checked(n::G__BETWEEN, "_BETWEEN")?, rt::g_checked(n::G_WHO, "WHO")?]))?, &V::Int(0))?]), V::tuple(vec![rt::k(K + 19 /* lied */).clone(), rt::pattern(&rt::rem(rt::k(K + 20 /* \\bi\\s+%s(?:lied|lie|lying|lies)\\b[^.!?]{0,20}?\\bto\\s+%s\\b */), &V::tuple(vec![rt::g_checked(n::G__BETWEEN, "_BETWEEN")?, rt::g_checked(n::G_WHO, "WHO")?]))?, &V::Int(0))?]), V::tuple(vec![rt::k(K + 19 /* lied */).clone(), rt::pattern(&rt::rem(rt::k(K + 21), &V::tuple(vec![rt::g_checked(n::G__BETWEEN, "_BETWEEN")?, rt::g_checked(n::G_WHO, "WHO")?]))?, &V::Int(0))?]), V::tuple(vec![rt::k(K + 6 /* forgot a date */).clone(), rt::pattern(rt::k(K + 22), &V::Int(0))?]), V::tuple(vec![rt::k(K + 6 /* forgot a date */).clone(), rt::pattern(&rt::rem(rt::k(K + 23), &V::tuple(vec![rt::g_checked(n::G__BETWEEN, "_BETWEEN")?, rt::g_checked(n::G_WHO, "WHO")?]))?, &V::Int(0))?]), V::tuple(vec![rt::k(K + 24 /* lost my temper */).clone(), rt::pattern(&rt::rem(rt::k(K + 25), &rt::g_checked(n::G__BETWEEN, "_BETWEEN")?)?, &V::Int(0))?]), V::tuple(vec![rt::k(K + 26 /* upset them */).clone(), rt::pattern(&rt::rem(rt::k(K + 27), &V::tuple(vec![rt::g_checked(n::G__BETWEEN, "_BETWEEN")?, rt::g_checked(n::G_WHO, "WHO")?]))?, &V::Int(0))?]), V::tuple(vec![rt::k(K + 26 /* upset them */).clone(), rt::pattern(&rt::rem(rt::k(K + 28), &V::tuple(vec![rt::g_checked(n::G__BETWEEN, "_BETWEEN")?, rt::g_checked(n::G_WHO, "WHO")?]))?, &V::Int(0))?]), V::tuple(vec![rt::k(K + 29 /* was unkind to them */).clone(), rt::pattern(&rt::rem(rt::k(K + 30), &V::tuple(vec![rt::g_checked(n::G__BETWEEN, "_BETWEEN")?, rt::g_checked(n::G_WHO, "WHO")?]))?, &V::Int(0))?]), V::tuple(vec![rt::k(K + 31 /* shouted at them */).clone(), rt::pattern(&rt::rem(rt::k(K + 32), &V::tuple(vec![rt::g_checked(n::G__BETWEEN, "_BETWEEN")?, rt::g_checked(n::G_WHO, "WHO")?]))?, &V::Int(0))?]), V::tuple(vec![rt::k(K + 33 /* said the wrong thing */).clone(), rt::pattern(&rt::rem(rt::k(K + 34), &rt::g_checked(n::G__BETWEEN, "_BETWEEN")?)?, &V::Int(0))?]), V::tuple(vec![rt::k(K + 33 /* said the wrong thing */).clone(), rt::pattern(&rt::rem(rt::k(K + 35), &rt::g_checked(n::G__BETWEEN, "_BETWEEN")?)?, &V::Int(0))?]), V::tuple(vec![rt::k(K + 36 /* missed their thing */).clone(), rt::pattern(&rt::rem(rt::k(K + 37), &V::tuple(vec![rt::g_checked(n::G__BETWEEN, "_BETWEEN")?, rt::g_checked(n::G_WHO, "WHO")?, rt::g_checked(n::G__THE_THING_THEY_WERE_IN, "_THE_THING_THEY_WERE_IN")?]))?, &V::Int(0))?]), V::tuple(vec![rt::k(K + 38 /* broke a promise */).clone(), rt::pattern(&rt::rem(rt::k(K + 39), &rt::g_checked(n::G__BETWEEN, "_BETWEEN")?)?, &V::Int(0))?]), V::tuple(vec![rt::k(K + 40 /* cancelled on them */).clone(), rt::pattern(&rt::rem(rt::k(K + 41 /* \\bi\\s+%s(?:stood|stand|standing)\\s+%s\\s+up\\b */), &V::tuple(vec![rt::g_checked(n::G__BETWEEN, "_BETWEEN")?, rt::g_checked(n::G_WHO, "WHO")?]))?, &V::Int(0))?]), V::tuple(vec![rt::k(K + 40 /* cancelled on them */).clone(), rt::pattern(&rt::rem(rt::k(K + 42), &V::tuple(vec![rt::g_checked(n::G__BETWEEN, "_BETWEEN")?, rt::g_checked(n::G_WHO, "WHO")?]))?, &V::Int(0))?]), V::tuple(vec![rt::k(K + 43 /* ignored them */).clone(), rt::pattern(&rt::rem(rt::k(K + 44 /* \\bi\\s+%s(?:ignored|ignore|ignoring|blanked|blank)\\s+%s\\b */), &V::tuple(vec![rt::g_checked(n::G__BETWEEN, "_BETWEEN")?, rt::g_checked(n::G_WHO, "WHO")?]))?, &V::Int(0))?]), V::tuple(vec![rt::k(K + 43 /* ignored them */).clone(), rt::pattern(&rt::rem(rt::k(K + 45), &V::tuple(vec![rt::g_checked(n::G__BETWEEN, "_BETWEEN")?, rt::g_checked(n::G_WHO, "WHO")?]))?, &V::Int(0))?]), V::tuple(vec![rt::k(K + 46 /* made them cry */).clone(), rt::pattern(&rt::rem(rt::k(K + 47), &V::tuple(vec![rt::g_checked(n::G__BETWEEN, "_BETWEEN")?, rt::g_checked(n::G_WHO, "WHO")?]))?, &V::Int(0))?])]));
    rt::gset(n::G__LAPSE_VERBS, rt::k(K + 48).clone());
    rt::gset(n::G_LAPSES, V::tuple(vec![V::tuple(vec![rt::k(K + 49 /* left it too long */).clone(), rt::pattern(&rt::rem(rt::k(K + 50), &V::tuple(vec![rt::g_checked(n::G__BETWEEN, "_BETWEEN")?, rt::g_checked(n::G__LAPSE_VERBS, "_LAPSE_VERBS")?, rt::g_checked(n::G_WHO, "WHO")?]))?, &V::Int(0))?]), V::tuple(vec![rt::k(K + 49 /* left it too long */).clone(), rt::pattern(&rt::rem(rt::k(K + 51), &V::tuple(vec![rt::g_checked(n::G__BETWEEN, "_BETWEEN")?, rt::g_checked(n::G__LAPSE_VERBS, "_LAPSE_VERBS")?, rt::g_checked(n::G_WHO, "WHO")?]))?, &V::Int(0))?]), V::tuple(vec![rt::k(K + 49 /* left it too long */).clone(), rt::pattern(&rt::rem(rt::k(K + 52), &V::tuple(vec![rt::g_checked(n::G__BETWEEN, "_BETWEEN")?, rt::g_checked(n::G_WHO, "WHO")?]))?, &V::Int(0))?]), V::tuple(vec![rt::k(K + 49 /* left it too long */).clone(), rt::pattern(&rt::rem(rt::k(K + 53), &V::tuple(vec![rt::g_checked(n::G__BETWEEN, "_BETWEEN")?, rt::g_checked(n::G_WHO, "WHO")?]))?, &V::Int(0))?])]));
    rt::gset(n::G_NOT_A_DEED, rt::pattern(rt::k(K + 54), &V::Int(0))?);
    rt::gset(n::G_NOBODY_TO_REPAIR, rt::pattern(rt::k(K + 55), &V::Int(0))?);
    rt::gset(n::G_PHYSICAL_HARM, rt::pattern(rt::k(K + 56), &V::Int(0))?);
    rt::gset(n::G_PET_OR_PROFESSIONAL, rt::pattern(rt::k(K + 57), &V::Int(0))?);
    rt::gset(n::G_DEEDS_WITH_A_CARD, rt::b(B::frozenset, &[rt::const_set(rt::k(K + 58), true)], &[])?);
    rt::gset(n::G__REGRET_FIRST, rt::pattern(rt::k(K + 59), &V::Int(0))?);
    rt::gset(n::G__FEELING_FIRST, rt::pattern(rt::k(K + 60), &V::Int(0))?);
    rt::gset(n::G_THE_FEELING_NAMED, rt::k(K + 61 /* Guilt like that is doing its job if it moves on:  */).clone());
    rt::gset(n::G_THE_FEELING_NAMED_DATED, rt::k(K + 62 /* Guilt about a date does not make it right, so put it right:  */).clone());
    rt::gset(n::G__GRIEF, rt::pattern(rt::k(K + 63), &V::Int(0))?);
    rt::gset(n::G__A_BABY, rt::pattern(rt::k(K + 64 /* \\b(?:baby|babies|newborn|newborns|infant|infants)\\b */), &V::Int(0))?);
    rt::gset(n::G_deed_of, rt::def(&SIG_deed_of, vec![], self::deed_of));
    rt::gset(n::G_owns_the_deed, rt::def(&SIG_owns_the_deed, vec![], self::owns_the_deed));
    rt::gset(n::G__AMENDS, rt::k(K + 65).clone());
    rt::gset(n::G_AMENDS, rt::pattern(&rt::rem(&rt::g_checked(n::G__AMENDS, "_AMENDS")?, &V::tuple(vec![rt::g_checked(n::G_WHO, "WHO")?, rt::g_checked(n::G_WHO, "WHO")?, rt::g_checked(n::G_WHO, "WHO")?, rt::g_checked(n::G_WHO, "WHO")?]))?, &V::Int(0))?);
    rt::gset(n::G_with_the_feeling_named, rt::def(&SIG_with_the_feeling_named, vec![], self::with_the_feeling_named));
    rt::gset(n::G_line_of, rt::def(&SIG_line_of, vec![], self::line_of));
    rt::gset(n::G_amends_to, rt::def(&SIG_amends_to, vec![], self::amends_to));
    rt::gset(n::G_ASKS_FOR_THE_WORDS, rt::pattern(rt::k(K + 66), &V::Int(0))?);
    rt::gset(n::G_ASKS_WHAT_TO_DO, rt::pattern(rt::k(K + 67), &V::Int(0))?);
    rt::gset(n::G_a_repair_is_open, rt::def(&SIG_a_repair_is_open, vec![], self::a_repair_is_open));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
