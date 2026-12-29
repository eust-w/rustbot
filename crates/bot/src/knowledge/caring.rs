//! Generated from `bot/knowledge/caring.py` by tools/py2rs.py.
//!
//! Caring for somebody: the break from it, and the words for the last part of it.
//!
//! The answers lane owns this domain. Most people who look after a parent, a partner or a
//! neighbour find out what help exists years late, and the questions about the help itself are
//! few: respite, and what a hospice and palliative care actually are. Every entry is keyed by the
//! thing asked about rather than by the wording, so "what is palliative care", "how do i get a
//! referral to a hospice" and "can i get a break from caring" each reach their own row.
//!
//! The two money-and-rights rows used to be somebody else's on paper - Carer's Allowance named as
//! bot/knowledge/money.py's and the carer's assessment as bot/knowledge/lifeadmin.py's - and neither
//! file ever got one, so the questions fell to the search hedge ("what is carer's allowance") and to
//! the disabled person's bus pass ("can i get a carer's assessment"). They are here now, because
//! the line carries a carer in it and this is the carer's domain. Attendance Allowance is still
//! money.py's, with the two rates and form AA1.
//!
//! Why its own domain: the money rows answer benefits as a figure, and the health rows answer a
//! symptom. These are neither - they are what a carer can claim or ask for, on behalf of somebody
//! else - and the lines carry another person in every one of them ("my dad", "mum"), so the
//! subject rows in money.py and health.py stand down where these answer.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 140;
const K: u32 = 11443;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 11411;
    pub const G_entry: u32 = 11412;
    pub const G_ANSWERS: u32 = 11413;
    pub const G__ASKING: u32 = 11414;
    pub const G__NOT_THE_JOB: u32 = 11415;
    pub const G__A_KEPT_ANIMAL: u32 = 11416;
    pub const G__AN_ANIMAL_CARED_FOR: u32 = 11417;
    pub const G__AN_ANIMAL_WEARS_ME_OUT: u32 = 11418;
    pub const G__an_animal_is_the_one_cared_for: u32 = 11419;
    pub const G__THE_LOAD: u32 = 11420;
    pub const G__THE_CARER: u32 = 11421;
    pub const G_ENTRIES: u32 = 11422;
    pub const G__CARERS_PAY: u32 = 11423;
    pub const G__CARERS_ASSESSMENT: u32 = 11424;
    pub const G__NOT_THE_CARERS_MONEY: u32 = 11425;
    pub const G__the_care_is_for_a_grown_up: u32 = 11426;
    pub const G__LOOKED_AFTER_ME: u32 = 11427;
    pub const G__MY_FAMILY_CARER: u32 = 11428;
    pub const G__NOT_THIS_ROW: u32 = 11429;
}


/// False when the line's caring is for an animal: the pet files answer that, and this card is
/// about a person. Read from the line, because the animal only steps aside when it sits where
/// the person sits.
pub fn _an_animal_is_the_one_cared_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::join(rt::k(K + 0 /*   */), { let mut l1: Vec<V> = Vec::new();
    for x2 in rt::iter(rt::k(K + 1))? {
    let v_key = x2;
    l1.push(rt::str(&{ let o3 = rt::get(&{ let o5 = v_reading.clone(); if rt::truthy(&o5) { o5 } else { V::dict(rt::Dict::default()) } }, &v_key)?; if rt::truthy(&o3) { o3 } else { rt::k(K + 2 /*  */).clone() } }));
    }
l1 })?;
    v_said = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::b(B::re_sub, &[rt::k(K + 3 /* [^a-z0-9' ]+ */).clone(), rt::k(K + 0 /*   */).clone(), rt::lower(&v_said)?], &[])?)?, rt::k(K + 0 /*   */))?;
    if (rt::truthy(&rt::method(&rt::g(n::G__AN_ANIMAL_CARED_FOR), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__AN_ANIMAL_WEARS_ME_OUT), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__an_animal_is_the_one_cared_for: rt::Sig = rt::Sig { name: "_an_animal_is_the_one_cared_for", params: &["reading"], positional: 1, vararg: false, kwarg: false };

/// A child named as the one being looked after is a paid favour, not the carer's benefit.
///
/// "can i get paid to look after my friend's kids" is childcare, and the allowance is for
/// caring for someone who gets PIP daily living, Attendance Allowance or DLA. A line that
/// says carer or caring with the child in it still counts: a parent caring for a disabled
/// child can claim, and that question names the benefit.
pub fn _the_care_is_for_a_grown_up(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    v_line = rt::lower(&rt::str(&{ let o7 = rt::get(&v_understood, rt::k(K + 5 /* clean */))?; if rt::truthy(&o7) { o7 } else { { let o6 = rt::get(&v_understood, rt::k(K + 4 /* text */))?; if rt::truthy(&o6) { o6 } else { rt::k(K + 2 /*  */).clone() } } } }))?;
    if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 6).clone(), v_line.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 7 /* \\bcarers?'?\\s*(?:allowance|credit)\\b|\\bcaring\\b|\\bcarer\\b */).clone(), v_line.clone()], &[])?)));
}
static SIG__the_care_is_for_a_grown_up: rt::Sig = rt::Sig { name: "_the_care_is_for_a_grown_up", params: &["understood"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 8).clone());
    rt::gset(n::G__ASKING, rt::k(K + 9).clone());
    rt::gset(n::G__NOT_THE_JOB, rt::k(K + 10).clone());
    rt::gset(n::G__A_KEPT_ANIMAL, rt::k(K + 11).clone());
    rt::gset(n::G__AN_ANIMAL_CARED_FOR, rt::pattern(&rt::add(&rt::add(rt::k(K + 12), &rt::g_checked(n::G__A_KEPT_ANIMAL, "_A_KEPT_ANIMAL")?)?, rt::k(K + 13 /* \\b */))?, &V::Int(0))?);
    rt::gset(n::G__AN_ANIMAL_WEARS_ME_OUT, rt::pattern(&rt::add(&rt::add(rt::k(K + 14 /* \\b(?:my|our|the)\\s+(?:\\w+\\s+){0,1}? */), &rt::g_checked(n::G__A_KEPT_ANIMAL, "_A_KEPT_ANIMAL")?)?, rt::k(K + 15 /* \\s+(?:is|are|has|have|keeps?|takes|took)\\b */))?, &V::Int(0))?);
    rt::gset(n::G__an_animal_is_the_one_cared_for, rt::def(&SIG__an_animal_is_the_one_cared_for, vec![], self::_an_animal_is_the_one_cared_for));
    rt::gset(n::G__THE_LOAD, rt::k(K + 16).clone());
    rt::gset(n::G__THE_CARER, rt::k(K + 17).clone());
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 18 /* respite-care */).clone(), V::tuple(vec![rt::k(K + 19).clone(), rt::g_checked(n::G__ASKING, "_ASKING")?]), rt::k(K + 20).clone(), rt::g_checked(n::G__NOT_THE_JOB, "_NOT_THE_JOB")?, V::Int(1), rt::g_checked(n::G__ASKING, "_ASKING")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(true), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 21 /* hospice */).clone(), V::tuple(vec![rt::k(K + 22).clone(), rt::g_checked(n::G__ASKING, "_ASKING")?]), rt::k(K + 23).clone(), rt::add(&rt::g_checked(n::G__NOT_THE_JOB, "_NOT_THE_JOB")?, rt::k(K + 24))?, V::Int(1), rt::g_checked(n::G__ASKING, "_ASKING")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(true), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 25 /* palliative-care */).clone(), V::tuple(vec![rt::k(K + 26).clone(), rt::g_checked(n::G__ASKING, "_ASKING")?]), rt::k(K + 27).clone(), rt::g_checked(n::G__NOT_THE_JOB, "_NOT_THE_JOB")?, V::Int(1), rt::g_checked(n::G__ASKING, "_ASKING")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(true), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 28 /* carer-burnout */).clone(), V::tuple(vec![rt::g_checked(n::G__THE_CARER, "_THE_CARER")?, rt::g_checked(n::G__THE_LOAD, "_THE_LOAD")?]), rt::k(K + 29).clone(), rt::add(&rt::g_checked(n::G__NOT_THE_JOB, "_NOT_THE_JOB")?, rt::k(K + 30))?, V::Int(1), rt::g_checked(n::G__THE_LOAD, "_THE_LOAD")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(true), rt::g(n::G__an_animal_is_the_one_cared_for), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    rt::gset(n::G__CARERS_PAY, rt::k(K + 31).clone());
    rt::gset(n::G__CARERS_ASSESSMENT, rt::k(K + 32).clone());
    rt::gset(n::G__NOT_THE_CARERS_MONEY, rt::add(&rt::g_checked(n::G__NOT_THE_JOB, "_NOT_THE_JOB")?, rt::k(K + 33))?);
    rt::gset(n::G__the_care_is_for_a_grown_up, rt::def(&SIG__the_care_is_for_a_grown_up, vec![], self::_the_care_is_for_a_grown_up));
    let mut y8 = rt::g_checked(n::G_ENTRIES, "ENTRIES")?;
    let z8 = V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 34 /* carers-allowance */).clone(), V::tuple(vec![rt::g_checked(n::G__CARERS_PAY, "_CARERS_PAY")?, rt::g_checked(n::G__ASKING, "_ASKING")?]), rt::k(K + 35).clone(), rt::g_checked(n::G__NOT_THE_CARERS_MONEY, "_NOT_THE_CARERS_MONEY")?, V::Int(1), rt::g_checked(n::G__ASKING, "_ASKING")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_care_is_for_a_grown_up), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(true), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 36 /* carers-assessment */).clone(), V::tuple(vec![rt::g_checked(n::G__CARERS_ASSESSMENT, "_CARERS_ASSESSMENT")?, rt::g_checked(n::G__ASKING, "_ASKING")?]), rt::k(K + 37).clone(), rt::add(&rt::g_checked(n::G__NOT_THE_CARERS_MONEY, "_NOT_THE_CARERS_MONEY")?, rt::k(K + 38))?, V::Int(1), rt::g_checked(n::G__ASKING, "_ASKING")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(true), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]);
    rt::iadd(&mut y8, &z8)?;
    rt::gset(n::G_ENTRIES, y8);
    rt::gset(n::G__LOOKED_AFTER_ME, rt::k(K + 39).clone());
    rt::gset(n::G__MY_FAMILY_CARER, rt::k(K + 40).clone());
    rt::gset(n::G__NOT_THIS_ROW, rt::add(&rt::g_checked(n::G__NOT_THE_JOB, "_NOT_THE_JOB")?, rt::k(K + 41))?);
    let mut y9 = rt::g_checked(n::G_ENTRIES, "ENTRIES")?;
    let z9 = V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 42 /* my-family-cares-for-me */).clone(), V::tuple(vec![rt::g_checked(n::G__LOOKED_AFTER_ME, "_LOOKED_AFTER_ME")?, rt::g_checked(n::G__MY_FAMILY_CARER, "_MY_FAMILY_CARER")?]), rt::k(K + 43).clone(), rt::g_checked(n::G__NOT_THIS_ROW, "_NOT_THIS_ROW")?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]);
    rt::iadd(&mut y9, &z9)?;
    rt::gset(n::G_ENTRIES, y9);
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
