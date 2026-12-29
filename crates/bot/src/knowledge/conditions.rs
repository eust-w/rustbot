//! Generated from `bot/knowledge/conditions.py` by tools/py2rs.py.
//!
//! The conditions people ask about by name, where the knowledge base had no card at all.
//!
//! These are not complaints to hand to a pharmacist (those are complaints.py) and they are not
//! symptoms in a body part (those are body.py): they are the named diagnoses an adult brings to a
//! chat, and on the day this file was written the bot answered almost all of them with a shrug -
//! "what is endometriosis", "what is sleep apnoea", "what is the menopause" -
//! or with a neighbour's card, because a symptom row sat next door and the name itself was keyed
//! nowhere.
//!
//! So the subject here is the name, and the second half is how the line asks about it: the explain
//! shapes ("what is", "tell me about", "explain"), the diagnosis shapes ("how is it diagnosed"),
//! the symptom shapes and the treatment shapes. `explain=True` lets the bare ask reach the name
//! ("tell me about gallstones"), `report=True` lets a person say they have it ("i have
//! gallstones") and hear the answer rather than "Got it", and every card names the one thing to do
//! first, how long it takes, and the line where it stops being a wait-and-see question.
//!
//! What these rows deliberately do not take: a cooking or pet line about a word that is also a
//! food or an animal, a pregnancy line (the pregnancy rows own those), and the money questions
//! about sick pay and benefits, which have their own cards.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 149;
const K: u32 = 14318;

/// Where this module keeps its names.
pub mod n {
    pub const G_ASK_ABOUT: u32 = 12007;
    pub const G_entry: u32 = 12008;
    pub const G_ENTRIES: u32 = 12009;
    pub const G__ASKING: u32 = 12010;
    pub const G__PREGNANT: u32 = 12011;
    pub const G__NOT_A_PERSON: u32 = 12012;
    pub const G__MONEY: u32 = 12013;
}


fn init_0() -> R<()> {
    rt::gset(n::G_ASK_ABOUT, rt::import_from(crate::knowledge::lookup::ID, "ASK_ABOUT")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ENTRIES, V::list(vec![]));
    rt::gset(n::G__ASKING, rt::add(&rt::g_checked(n::G_ASK_ABOUT, "ASK_ABOUT")?, rt::k(K + 0))?);
    rt::gset(n::G__PREGNANT, rt::k(K + 1).clone());
    rt::gset(n::G__NOT_A_PERSON, rt::k(K + 2).clone());
    rt::gset(n::G__MONEY, rt::k(K + 3).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 4 /* endometriosis */).clone(), V::tuple(vec![rt::k(K + 5).clone(), rt::add(&rt::g_checked(n::G__ASKING, "_ASKING")?, rt::k(K + 6))?]), rt::k(K + 7).clone(), rt::add(&rt::add(&rt::g_checked(n::G__PREGNANT, "_PREGNANT")?, &rt::g_checked(n::G__NOT_A_PERSON, "_NOT_A_PERSON")?)?, &rt::g_checked(n::G__MONEY, "_MONEY")?)?, V::Int(1), rt::k(K + 5).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(true), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(true), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 8 /* gallstones */).clone(), V::tuple(vec![rt::k(K + 9).clone(), rt::add(&rt::g_checked(n::G__ASKING, "_ASKING")?, rt::k(K + 10))?]), rt::k(K + 11).clone(), rt::add(&rt::add(&rt::add(&rt::g_checked(n::G__PREGNANT, "_PREGNANT")?, &rt::g_checked(n::G__NOT_A_PERSON, "_NOT_A_PERSON")?)?, &rt::g_checked(n::G__MONEY, "_MONEY")?)?, rt::k(K + 12))?, V::Int(1), rt::k(K + 9).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(true), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(true), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 13 /* sinusitis */).clone(), V::tuple(vec![rt::k(K + 14).clone(), rt::add(&rt::g_checked(n::G__ASKING, "_ASKING")?, rt::k(K + 15))?]), rt::k(K + 16).clone(), rt::add(&rt::add(&rt::add(&rt::g_checked(n::G__PREGNANT, "_PREGNANT")?, &rt::g_checked(n::G__NOT_A_PERSON, "_NOT_A_PERSON")?)?, &rt::g_checked(n::G__MONEY, "_MONEY")?)?, rt::k(K + 17))?, V::Int(1), rt::k(K + 14).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(true), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(true), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 18 /* diverticulitis */).clone(), V::tuple(vec![rt::k(K + 19).clone(), rt::add(&rt::g_checked(n::G__ASKING, "_ASKING")?, rt::k(K + 20))?]), rt::k(K + 21).clone(), rt::add(&rt::add(&rt::g_checked(n::G__PREGNANT, "_PREGNANT")?, &rt::g_checked(n::G__NOT_A_PERSON, "_NOT_A_PERSON")?)?, &rt::g_checked(n::G__MONEY, "_MONEY")?)?, V::Int(1), rt::k(K + 19).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(true), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(true), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 22 /* varicose-veins */).clone(), V::tuple(vec![rt::k(K + 23).clone(), rt::add(&rt::g_checked(n::G__ASKING, "_ASKING")?, rt::k(K + 24))?]), rt::k(K + 25).clone(), rt::add(&rt::add(&rt::g_checked(n::G__PREGNANT, "_PREGNANT")?, &rt::g_checked(n::G__NOT_A_PERSON, "_NOT_A_PERSON")?)?, &rt::g_checked(n::G__MONEY, "_MONEY")?)?, V::Int(1), rt::k(K + 23).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(true), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(true), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 26 /* rosacea */).clone(), V::tuple(vec![rt::k(K + 27).clone(), rt::add(&rt::g_checked(n::G__ASKING, "_ASKING")?, rt::k(K + 28))?]), rt::k(K + 29).clone(), rt::add(&rt::add(&rt::g_checked(n::G__PREGNANT, "_PREGNANT")?, &rt::g_checked(n::G__NOT_A_PERSON, "_NOT_A_PERSON")?)?, &rt::g_checked(n::G__MONEY, "_MONEY")?)?, V::Int(1), rt::k(K + 27).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(true), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(true), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 30 /* labyrinthitis */).clone(), V::tuple(vec![rt::k(K + 31).clone(), rt::add(&rt::g_checked(n::G__ASKING, "_ASKING")?, rt::k(K + 32))?]), rt::k(K + 33).clone(), rt::add(&rt::add(&rt::g_checked(n::G__PREGNANT, "_PREGNANT")?, &rt::g_checked(n::G__NOT_A_PERSON, "_NOT_A_PERSON")?)?, &rt::g_checked(n::G__MONEY, "_MONEY")?)?, V::Int(1), rt::k(K + 31).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(true), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(true), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 34 /* tennis-elbow */).clone(), V::tuple(vec![rt::k(K + 35).clone(), rt::add(&rt::g_checked(n::G__ASKING, "_ASKING")?, rt::k(K + 36))?]), rt::k(K + 37).clone(), rt::add(&rt::add(&rt::g_checked(n::G__PREGNANT, "_PREGNANT")?, &rt::g_checked(n::G__NOT_A_PERSON, "_NOT_A_PERSON")?)?, &rt::g_checked(n::G__MONEY, "_MONEY")?)?, V::Int(1), rt::k(K + 35).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(true), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(true), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 38 /* menopause */).clone(), V::tuple(vec![rt::k(K + 39).clone(), rt::add(&rt::g_checked(n::G__ASKING, "_ASKING")?, rt::k(K + 40))?]), rt::k(K + 41).clone(), rt::add(&rt::add(&rt::add(&rt::g_checked(n::G__PREGNANT, "_PREGNANT")?, &rt::g_checked(n::G__NOT_A_PERSON, "_NOT_A_PERSON")?)?, &rt::g_checked(n::G__MONEY, "_MONEY")?)?, rt::k(K + 42))?, V::Int(1), rt::k(K + 43).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(true), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(true), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
