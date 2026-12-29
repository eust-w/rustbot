//! Generated from `bot/knowledge/pets_health.py` by tools/py2rs.py.
//!
//! A cat or a dog with kidney disease, which is the commonest long illness an old pet has.
//!
//! `tools/candidates.py` found this one in the deck: `my cat has kidney disease` was answered with
//! "You're worried about your cat... is it eating and drinking as usual", and every question after
//! it went somewhere else - "how long has he got" got the *lifespan* card ("an indoor cat lives
//! about 12 to 15 years"), "what should i feed him" got the ordinary portion card ("3 or 4 pouches
//! of 85g"), "how often should he see the vet" got the yearly-booster card, and "what is chronic
//! kidney disease in cats" got the search hedge. Chronic kidney disease is not a small thing to
//! guess at: it is the diagnosis behind a large share of the last years of a cat's life, and the
//! few things that actually help (a renal diet, water, blood pressure, the bloods every few months,
//! and taking a cat that stops eating to the vet the same day) are all cheap to say.
//!
//! The rows live here rather than in `pets.py` because that file is at the size limit and waiting to
//! be split; nothing about them is specific to this file.
//!
//! What these rows do not take: a person's own kidneys (that is `body.py`), a dog or a rabbit
//! asking about cats (each has its own row here, and the cat row stands down on the other animals),
//! and a line about what a pet should eat in general, which the feeding rows answer.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 242;
const K: u32 = 42460;

/// Where this module keeps its names.
pub mod n {
    pub const G_entry: u32 = 20263;
    pub const G_ANSWERS: u32 = 20264;
    pub const G__KIDNEY: u32 = 20265;
    pub const G__ASKING: u32 = 20266;
    pub const G__CAT: u32 = 20267;
    pub const G__DOG: u32 = 20268;
    pub const G__NOT_A_PET: u32 = 20269;
    pub const G__NOT_THE_OTHER_ANIMAL: u32 = 20270;
    pub const G_ENTRIES: u32 = 20271;
}


fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 0).clone());
    rt::gset(n::G__KIDNEY, rt::k(K + 1).clone());
    rt::gset(n::G__ASKING, rt::k(K + 2).clone());
    rt::gset(n::G__CAT, rt::k(K + 3).clone());
    rt::gset(n::G__DOG, rt::k(K + 4).clone());
    rt::gset(n::G__NOT_A_PET, rt::k(K + 5).clone());
    rt::gset(n::G__NOT_THE_OTHER_ANIMAL, rt::k(K + 6).clone());
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 7 /* cat-kidney-disease */).clone(), V::tuple(vec![rt::g_checked(n::G__KIDNEY, "_KIDNEY")?, rt::add(&rt::g_checked(n::G__CAT, "_CAT")?, &rt::g_checked(n::G__ASKING, "_ASKING")?)?]), rt::k(K + 8).clone(), rt::add(&rt::add(&rt::g_checked(n::G__NOT_A_PET, "_NOT_A_PET")?, &rt::g_checked(n::G__DOG, "_DOG")?)?, &rt::g_checked(n::G__NOT_THE_OTHER_ANIMAL, "_NOT_THE_OTHER_ANIMAL")?)?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(true), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(true), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 9 /* dog-kidney-disease */).clone(), V::tuple(vec![rt::g_checked(n::G__KIDNEY, "_KIDNEY")?, rt::add(&rt::g_checked(n::G__DOG, "_DOG")?, &rt::g_checked(n::G__ASKING, "_ASKING")?)?]), rt::k(K + 10).clone(), rt::add(&rt::add(&rt::g_checked(n::G__NOT_A_PET, "_NOT_A_PET")?, &rt::g_checked(n::G__CAT, "_CAT")?)?, &rt::g_checked(n::G__NOT_THE_OTHER_ANIMAL, "_NOT_THE_OTHER_ANIMAL")?)?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(true), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(true), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
