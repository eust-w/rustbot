//! Generated from `bot/compose/circumstance.py` by tools/py2rs.py.
//!
//! A standing situation of theirs, said on its own, is where they are starting from.
//!
//! People open a conversation with a stranger with the fact that decides what help is worth giving:
//! "i rent", "im a carer", "im self employed", "im on benefits", "im disabled", "im divorced".
//! Today each of those is read as something it is not:
//!
//! - "im a tenant", "im a carer", "im a single parent" reach the role pool, which asks about it as
//!   a job - "Tenant - good to know. What do you like most about it?";
//! - "im disabled" and "im self employed" reach the small-day pool, which answers a day that went
//!   by - "Good to hear. What was the best bit?" to somebody saying they are disabled;
//! - "im divorced" is read as bad news - "I'm sorry - that's frustrating";
//! - "i rent", "im on benefits" reach the receipt - "Thanks for telling me", which files the fact
//!   and gives the person nothing.
//!
//! None of those is a reply to the situation. What a friend does with it is take it in, say the one
//! thing it changes, and ask the question that opens the next turn. That is what this module does,
//! with its own lines for each kind, so the reply is about their situation rather than any message.
//!
//! Only the whole line counts, and only the simple forms of it. "im a carer for my mum who has
//! dementia" is about her and keeps its own reading, as does "i rent and the boiler is broken",
//! which is about the boiler.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 18;
const K: u32 = 714;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 617;
    pub const G__AM: u32 = 618;
    pub const G__ARE: u32 = 619;
    pub const G__TONE: u32 = 620;
    pub const G__SITUATIONS: u32 = 621;
    pub const G__POOLS: u32 = 622;
    pub const G__line: u32 = 623;
    pub const G_reads_as_situation: u32 = 624;
    pub const G_pool: u32 = 625;
}


/// The line as this reader wants it: lower case, no edge punctuation, no tone on the end.
pub fn _line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_trimmed = V::Undef;
    v_said = rt::lower(&rt::strip(&rt::method(&rt::str(&{ let o1 = v_clean.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } }), "replace", &[rt::k(K + 1 /* ’ */).clone(), rt::k(K + 2 /* ' */).clone()], &[])?)?)?;
    v_said = rt::method(&v_said, "strip", &[rt::k(K + 3 /*  .,!;:-\"' */).clone()], &[])?;
    v_said = rt::b(B::re_sub, &[rt::k(K + 4 /* \\s+ */).clone(), rt::k(K + 5 /*   */).clone(), v_said.clone()], &[])?;
    'l2: loop {
        v_trimmed = rt::method(&rt::g(n::G__TONE), "sub", &[rt::k(K + 0 /*  */).clone(), v_said.clone()], &[])?;
        if rt::eq(&v_trimmed, &v_said) {
            return Ok(v_said.clone());
        }
        v_said = v_trimmed.clone();
    }
}
static SIG__line: rt::Sig = rt::Sig { name: "_line", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The kind of situation the whole line is, or None.
///
/// Whole lines only: a line that goes on to say something else ("i rent and the boiler is
/// broken", "im a carer for my mum who has dementia") is about that something else.
pub fn reads_as_situation(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v__lines = V::Undef;
    v_said = self::_line(&[v_clean.clone()])?;
    if (!rt::truthy(&v_said) || rt::contains(&v_said, rt::k(K + 6 /* ? */))?) {
        return Ok(V::None);
    }
    'l4: for x3 in rt::iter(&rt::g(n::G__SITUATIONS))? {
        let w5 = x3;
        let u5 = rt::unpack(&w5, 3)?;
        v_kind = u5[0].clone();
        v_pattern = u5[1].clone();
        v__lines = u5[2].clone();
        if rt::truthy(&rt::method(&v_pattern, "match", &[v_said.clone()], &[])?) {
            return Ok(v_kind.clone());
        }
    }
    return Ok(V::None);
}
static SIG_reads_as_situation: rt::Sig = rt::Sig { name: "reads_as_situation", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The lines that answer this situation, or None when the line is not one.
pub fn pool(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_kind = V::Undef;
    v_kind = self::reads_as_situation(&[v_clean.clone()])?;
    if !rt::truthy(&v_kind) {
        return Ok(V::None);
    }
    return Ok(rt::index(&rt::g(n::G__POOLS), &v_kind)?);
}
static SIG_pool: rt::Sig = rt::Sig { name: "pool", params: &["clean"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G__AM, rt::k(K + 7 /* (?:i\\s*m|im|iam|i\\s+am) */).clone());
    rt::gset(n::G__ARE, rt::k(K + 8 /* (?:we\\s*'?\\s*re|we\\s+are) */).clone());
    rt::gset(n::G__TONE, rt::pattern(rt::k(K + 9), &V::Int(0))?);
    rt::gset(n::G__SITUATIONS, V::tuple(vec![V::tuple(vec![rt::k(K + 10 /* tenant */).clone(), rt::pattern(&{ let mut s6 = String::new(); s6.push_str("^(?:"); rt::push_str(&mut s6, &rt::g_checked(n::G__AM, "_AM")?); s6.push_str("|"); rt::push_str(&mut s6, &rt::g_checked(n::G__ARE, "_ARE")?); s6.push_str(")\\s+(?:a\\s+|an\\s+)?(?:private\\s+|council\\s+|housing\\s+association\\s+)?(?:tenant|tenants|renter|renters|lodger|lodgers)$|^(?:i|we)\\s+rent(?:ing)?(?:\\s+(?:a|an|my|our|the)\\s+(?:flat|house|home|place|bungalow|room|council\\s+flat|housing\\s+association\\s+flat))?$|^(?:i|we)\\s+pay\\s+rent$"); V::from(s6) }, &V::Int(0))?, rt::k(K + 11).clone()]), V::tuple(vec![rt::k(K + 12 /* carer */).clone(), rt::pattern(rt::k(K + 13), &V::Int(0))?, rt::k(K + 14).clone()]), V::tuple(vec![rt::k(K + 15 /* single_parent */).clone(), rt::pattern(&{ let mut s7 = String::new(); s7.push_str("^(?:"); rt::push_str(&mut s7, &rt::g_checked(n::G__AM, "_AM")?); s7.push_str(")\\s+(?:a\\s+|an\\s+)?(?:single|lone|solo)\\s+(?:parent|mum|mom|dad|mother|father|mam)$"); V::from(s7) }, &V::Int(0))?, rt::k(K + 16).clone()]), V::tuple(vec![rt::k(K + 17 /* student */).clone(), rt::pattern(&{ let mut s8 = String::new(); s8.push_str("^(?:"); rt::push_str(&mut s8, &rt::g_checked(n::G__AM, "_AM")?); s8.push_str(")\\s+(?:a\\s+|an\\s+)?(?:(?:mature|full[- ]time|part[- ]time|postgrad|phd|undergrad|university|uni|college)\\s+)*student$"); V::from(s8) }, &V::Int(0))?, rt::k(K + 18).clone()]), V::tuple(vec![rt::k(K + 19 /* owner */).clone(), rt::pattern(&{ let mut s9 = String::new(); s9.push_str("^(?:"); rt::push_str(&mut s9, &rt::g_checked(n::G__AM, "_AM")?); s9.push_str(")\\s+(?:a\\s+|an\\s+)?home\\s*owner$|^(?:i|we)\\s+own\\s+(?:my|our|the)\\s+(?:house|flat|home|place)$|^(?:i|we)\\s+own\\s+(?:it|mine|ours)$"); V::from(s9) }, &V::Int(0))?, rt::k(K + 20).clone()]), V::tuple(vec![rt::k(K + 21 /* self_employed */).clone(), rt::pattern(&{ let mut s10 = String::new(); s10.push_str("^(?:"); rt::push_str(&mut s10, &rt::g_checked(n::G__AM, "_AM")?); s10.push_str(")\\s+(?:a\\s+)?self[- ]?employed$|^(?:i|we)\\s+work\\s+for\\s+(?:myself|ourselves)$|^(?:"); rt::push_str(&mut s10, &rt::g_checked(n::G__AM, "_AM")?); s10.push_str(")\\s+(?:a\\s+)?(?:freelancer|contractor|sole\\s+trader)$"); V::from(s10) }, &V::Int(0))?, rt::k(K + 22).clone()]), V::tuple(vec![rt::k(K + 23 /* benefits */).clone(), rt::pattern(&{ let mut s11 = String::new(); s11.push_str("^(?:"); rt::push_str(&mut s11, &rt::g_checked(n::G__AM, "_AM")?); s11.push_str("|"); rt::push_str(&mut s11, &rt::g_checked(n::G__ARE, "_ARE")?); s11.push_str(")\\s+on\\s+(?:benefits|universal\\s+credit|uc|tax\\s+credits|pip|esa|jsa|income\\s+support|housing\\s+benefit)$"); V::from(s11) }, &V::Int(0))?, rt::k(K + 24).clone()]), V::tuple(vec![rt::k(K + 25 /* disabled */).clone(), rt::pattern(&{ let mut s12 = String::new(); s12.push_str("^(?:"); rt::push_str(&mut s12, &rt::g_checked(n::G__AM, "_AM")?); s12.push_str(")\\s+(?:disabled|a\\s+disabled\\s+person)$|^(?:i|we)\\s+have\\s+(?:a\\s+)?disabilit(?:y|ies)$|^(?:"); rt::push_str(&mut s12, &rt::g_checked(n::G__AM, "_AM")?); s12.push_str(")\\s+(?:registered\\s+)?(?:blind|deaf|partially\\s+sighted)$"); V::from(s12) }, &V::Int(0))?, rt::k(K + 26).clone()]), V::tuple(vec![rt::k(K + 27 /* separated */).clone(), rt::pattern(&{ let mut s13 = String::new(); s13.push_str("^(?:"); rt::push_str(&mut s13, &rt::g_checked(n::G__AM, "_AM")?); s13.push_str(")\\s+(?:divorced|separated|a\\s+divorcee|newly\\s+single|recently\\s+single)$|^(?:i|we)\\s+got\\s+divorced$"); V::from(s13) }, &V::Int(0))?, rt::k(K + 28).clone()])]));
    rt::gset(n::G__POOLS, { let mut d14 = rt::Dict::default();
    for x15 in rt::iter(&rt::g_checked(n::G__SITUATIONS, "_SITUATIONS")?)? {
    let u16 = rt::unpack(&x15, 3)?;
    let v_kind = u16[0].clone();
    let v__pattern = u16[1].clone();
    let v_lines = u16[2].clone();
    let (a14, b14) = (v_kind.clone(), v_lines.clone());
    rt::dict_put(&mut d14, a14, b14)?;
    }
V::dict(d14) });
    rt::gset(n::G__line, rt::def(&SIG__line, vec![], self::_line));
    rt::gset(n::G_reads_as_situation, rt::def(&SIG_reads_as_situation, vec![], self::reads_as_situation));
    rt::gset(n::G_pool, rt::def(&SIG_pool, vec![], self::pool));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
