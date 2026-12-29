//! Generated from `bot/compose/fallback_words.py` by tools/py2rs.py.
//!
//! These are patterns from `bot/compose/fallback.py`, kept in their own file.
//!
//! The world refuses a PR whose clone holds a file over 1 MB, and this file reached more than
//! that on main: from then on every change to it was refused before a reviewer saw it.
//! Every name here is a literal or a `re.compile` of literals, and none reads anything the
//! file defines, so each block moves as one piece with no change to a character of it. They
//! are imported back where they used to be defined, so every pattern built from them below
//! and every name a test reads off the module still resolves.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 28;
const K: u32 = 3421;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 5336;
    pub const G_WHO_FOR_IT: u32 = 5337;
    pub const G_CRISIS_ASK: u32 = 5338;
    pub const G_A_PERSON_IN_A_CRISIS: u32 = 5339;
    pub const G_WHO_FOR_IT_SAID: u32 = 5340;
    pub const G_WHO_FOR_IT_SAID_VOICE: u32 = 5341;
    pub const G_WHO_NAMED_BEFORE: u32 = 5342;
    pub const G_WHO_FOR_IT_BODY: u32 = 5343;
    pub const G_WHO_FOR_IT_ROUTES: u32 = 5344;
    pub const G_WHO_TO_TALK_ASK: u32 = 5345;
    pub const G_WHO_TO_TALK_TO: u32 = 5346;
    pub const G_WHO_TO_TALK_TO_A_BAD_STRETCH: u32 = 5347;
    pub const G_REPAIR_DECISION: u32 = 5348;
    pub const G_REPAIR_WHETHER: u32 = 5349;
    pub const G_REPAIR_WHAT_IT_IS_WORTH: u32 = 5350;
    pub const G_REPAIR_BARE_IT: u32 = 5351;
    pub const G_REPAIR_TRADE: u32 = 5352;
    pub const G_REPAIR_PERSON: u32 = 5353;
    pub const G_LEAVING_IN_THE_LINE: u32 = 5354;
    pub const G_REPAIR_TARIFF: u32 = 5355;
    pub const G_TRUST_ASK: u32 = 5356;
    pub const G_PRIVACY_NOT_THIS: u32 = 5357;
    pub const G_REFERS_BACK: u32 = 5358;
    pub const G_NAMES_THE_BOT: u32 = 5359;
    pub const G_A_VIEW_ASKED_FOR: u32 = 5360;
    pub const G_SELF_ASK: u32 = 5361;
    pub const G_HUMAN_ASK: u32 = 5362;
    pub const G_HUMAN_TAIL: u32 = 5363;
    pub const G_HUMAN_HELPS: u32 = 5364;
    pub const G_HUMAN_LEAD: u32 = 5365;
    pub const G_HUMAN_QUOTED: u32 = 5366;
    pub const G_TRIED_THE_LOT: u32 = 5367;
    pub const G_DONE_IT: u32 = 5368;
    pub const G_REFUSED: u32 = 5369;
    pub const G_REFUSED_NOT: u32 = 5370;
    pub const G_OWN_NO: u32 = 5371;
    pub const G_REFUSED_FAMILY: u32 = 5372;
    pub const G_REFUSED_PARTY: u32 = 5373;
    pub const G_REFUSED_NO_OBJECT: u32 = 5374;
    pub const G_AN_ANSWER_ABOUT_A_NO: u32 = 5375;
    pub const G_ASKS_WHY: u32 = 5376;
    pub const G_HYPOTHETICAL: u32 = 5377;
    pub const G_FEELS_BETTER: u32 = 5378;
    pub const G_FEELS_NOT_BETTER: u32 = 5379;
    pub const G_MOVE_ON: u32 = 5380;
    pub const G_STILL_GOING: u32 = 5381;
    pub const G_CARE_SEEN_ASKS: u32 = 5382;
    pub const G_IN_HOSPITAL: u32 = 5383;
    pub const G_VISIT_ASK: u32 = 5384;
    pub const G_NOT_A_VISIT: u32 = 5385;
    pub const G_MEDICAL_PLACE: u32 = 5386;
    pub const G_BURN_ON_IT: u32 = 5387;
    pub const G_BURN_THING: u32 = 5388;
    pub const G_BURN_ASK: u32 = 5389;
    pub const G_BURN_BLISTER_LINE: u32 = 5390;
    pub const G_BURN_WORD: u32 = 5391;
    pub const G_POP_A_BARE_IT: u32 = 5392;
    pub const G_ADVICE_TIME_ASK: u32 = 5393;
    pub const G_ADVICE_COOL_ASK: u32 = 5394;
    pub const G_ADVICE_TIME_WORDS: u32 = 5395;
    pub const G_ADVICE_AGAIN_ASK: u32 = 5396;
    pub const G_ADVICE_WORSE_ASK: u32 = 5397;
}


fn init_0() -> R<()> {
    rt::gset(n::G_WHO_FOR_IT, rt::pattern(rt::k(K + 0), &V::Int(0))?);
    rt::gset(n::G_CRISIS_ASK, rt::pattern(rt::k(K + 1), &V::Int(0))?);
    rt::gset(n::G_A_PERSON_IN_A_CRISIS, rt::k(K + 2).clone());
    rt::gset(n::G_WHO_FOR_IT_SAID, rt::k(K + 3).clone());
    rt::gset(n::G_WHO_FOR_IT_SAID_VOICE, rt::k(K + 4).clone());
    rt::gset(n::G_WHO_NAMED_BEFORE, rt::k(K + 5).clone());
    rt::gset(n::G_WHO_FOR_IT_BODY, rt::k(K + 6).clone());
    rt::gset(n::G_WHO_FOR_IT_ROUTES, rt::k(K + 7).clone());
    rt::gset(n::G_WHO_TO_TALK_ASK, rt::pattern(rt::k(K + 8), &V::Int(0))?);
    rt::gset(n::G_WHO_TO_TALK_TO, rt::k(K + 9).clone());
    rt::gset(n::G_WHO_TO_TALK_TO_A_BAD_STRETCH, rt::k(K + 10).clone());
    rt::gset(n::G_REPAIR_DECISION, rt::pattern(rt::k(K + 11), &V::Int(0))?);
    rt::gset(n::G_REPAIR_WHETHER, rt::pattern(rt::k(K + 12), &V::Int(0))?);
    rt::gset(n::G_REPAIR_WHAT_IT_IS_WORTH, rt::pattern(rt::k(K + 13 /* \\b(?:worth|bother|cheaper)\\b */), &V::Int(0))?);
    rt::gset(n::G_REPAIR_BARE_IT, rt::pattern(rt::k(K + 14), &V::Int(0))?);
    rt::gset(n::G_REPAIR_TRADE, rt::pattern(rt::k(K + 15), &V::Int(0))?);
    rt::gset(n::G_REPAIR_PERSON, rt::pattern(rt::k(K + 16), &V::Int(0))?);
    rt::gset(n::G_LEAVING_IN_THE_LINE, rt::pattern(rt::k(K + 17), &V::Int(0))?);
    rt::gset(n::G_REPAIR_TARIFF, rt::pattern(rt::k(K + 18), &V::Int(2))?);
    rt::gset(n::G_TRUST_ASK, rt::pattern(rt::k(K + 19), &V::Int(2))?);
    rt::gset(n::G_PRIVACY_NOT_THIS, rt::pattern(rt::k(K + 20), &V::Int(2))?);
    rt::gset(n::G_REFERS_BACK, rt::pattern(rt::k(K + 21), &V::Int(0))?);
    rt::gset(n::G_NAMES_THE_BOT, rt::pattern(rt::k(K + 22), &V::Int(0))?);
    rt::gset(n::G_A_VIEW_ASKED_FOR, rt::pattern(rt::k(K + 23), &V::Int(0))?);
    rt::gset(n::G_SELF_ASK, rt::pattern(rt::k(K + 24), &V::Int(0))?);
    rt::gset(n::G_HUMAN_ASK, rt::pattern(rt::k(K + 25), &V::Int(0))?);
    rt::gset(n::G_HUMAN_TAIL, rt::pattern(rt::k(K + 26), &V::Int(0))?);
    rt::gset(n::G_HUMAN_HELPS, rt::pattern(rt::k(K + 27), &V::Int(0))?);
    rt::gset(n::G_HUMAN_LEAD, rt::pattern(rt::k(K + 28), &V::Int(0))?);
    rt::gset(n::G_HUMAN_QUOTED, rt::pattern(rt::k(K + 29), &V::Int(0))?);
    rt::gset(n::G_TRIED_THE_LOT, rt::pattern(rt::k(K + 30), &V::Int(0))?);
    rt::gset(n::G_DONE_IT, rt::pattern(rt::k(K + 31), &V::Int(0))?);
    rt::gset(n::G_REFUSED, rt::pattern(rt::k(K + 32), &V::Int(2))?);
    rt::gset(n::G_REFUSED_NOT, rt::pattern(rt::k(K + 33), &V::Int(2))?);
    rt::gset(n::G_OWN_NO, rt::pattern(rt::k(K + 34), &V::Int(2))?);
    rt::gset(n::G_REFUSED_FAMILY, rt::pattern(rt::k(K + 35), &V::Int(2))?);
    rt::gset(n::G_REFUSED_PARTY, rt::pattern(rt::k(K + 36), &V::Int(2))?);
    rt::gset(n::G_REFUSED_NO_OBJECT, rt::pattern(rt::k(K + 37), &V::Int(2))?);
    rt::gset(n::G_AN_ANSWER_ABOUT_A_NO, rt::pattern(rt::k(K + 38), &V::Int(2))?);
    rt::gset(n::G_ASKS_WHY, rt::pattern(rt::k(K + 39), &V::Int(2))?);
    rt::gset(n::G_HYPOTHETICAL, rt::pattern(rt::k(K + 40), &V::Int(2))?);
    rt::gset(n::G_FEELS_BETTER, rt::pattern(rt::k(K + 41), &V::Int(0))?);
    rt::gset(n::G_FEELS_NOT_BETTER, rt::pattern(rt::k(K + 42), &V::Int(0))?);
    rt::gset(n::G_MOVE_ON, rt::pattern(rt::k(K + 43), &V::Int(0))?);
    rt::gset(n::G_STILL_GOING, rt::pattern(rt::k(K + 44), &V::Int(0))?);
    rt::gset(n::G_CARE_SEEN_ASKS, rt::pattern(rt::k(K + 45), &V::Int(0))?);
    rt::gset(n::G_IN_HOSPITAL, rt::pattern(rt::k(K + 46), &V::Int(0))?);
    rt::gset(n::G_VISIT_ASK, rt::pattern(rt::k(K + 47), &V::Int(0))?);
    rt::gset(n::G_NOT_A_VISIT, rt::pattern(rt::k(K + 48), &V::Int(0))?);
    rt::gset(n::G_MEDICAL_PLACE, rt::pattern(rt::k(K + 49), &V::Int(0))?);
    rt::gset(n::G_BURN_ON_IT, rt::pattern(rt::k(K + 50), &V::Int(0))?);
    rt::gset(n::G_BURN_THING, rt::pattern(rt::k(K + 51), &V::Int(0))?);
    rt::gset(n::G_BURN_ASK, rt::pattern(rt::k(K + 52), &V::Int(0))?);
    rt::gset(n::G_BURN_BLISTER_LINE, rt::pattern(rt::k(K + 53), &V::Int(0))?);
    rt::gset(n::G_BURN_WORD, rt::pattern(rt::k(K + 54), &V::Int(0))?);
    rt::gset(n::G_POP_A_BARE_IT, rt::pattern(rt::k(K + 55), &V::Int(0))?);
    rt::gset(n::G_ADVICE_TIME_ASK, rt::pattern(rt::k(K + 56), &V::Int(0))?);
    rt::gset(n::G_ADVICE_COOL_ASK, rt::pattern(rt::k(K + 57), &V::Int(0))?);
    rt::gset(n::G_ADVICE_TIME_WORDS, rt::pattern(rt::k(K + 58), &V::Int(0))?);
    rt::gset(n::G_ADVICE_AGAIN_ASK, rt::pattern(rt::k(K + 59), &V::Int(0))?);
    rt::gset(n::G_ADVICE_WORSE_ASK, rt::pattern(rt::k(K + 60), &V::Int(0))?);
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
