//! Generated from `bot/compose/findout.py` by tools/py2rs.py.
//!
//! Where the answer lives, when it is not in this bot.
//!
//! The last thing the bot says to a question nothing else answered is an honest hedge: "I'd
//! rather not guess, a quick search online will get you a solid answer". It is true, and it fits
//! nothing in particular - a person asking what time the tip shuts gets no more out of it than a
//! person asking who won the darts, and STYLE.md's "Not knowing, honestly" asks for the place
//! the answer lives instead:
//!
//!     **User:** What time does the post office on Hill Road close today?
//!     **Bot:** I can't check live opening hours, sorry. Search for the branch online: its
//!     listing on a map app usually shows today's hours, holidays included.
//!
//! Nearly every such line has the same shape underneath: the answer exists, and it lives in one
//! named place - the venue's own page, the operator's app, a map app, the office that
//! issues the thing. This module reads which of those the ask needs and says it,
//! with what the person will find there. Nothing here is a fact about the world, so nothing can
//! be invented and nothing goes stale.
//!
//! Kinds are read from the ask rather than from a list of subjects, so a line nobody has written
//! down ("when does the bottle bank shut", "are there delays on the a38") lands in the same place
//! as the ones in the deck. A line that is not one of these gets None and keeps whatever the
//! composer had.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 31;
const K: u32 = 3646;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 5542;
    pub const G_pick: u32 = 5543;
    pub const G_HOURS: u32 = 5544;
    pub const G_A_PLACE: u32 = 5545;
    pub const G_NOT_A_VENUE: u32 = 5546;
    pub const G_THE_PEOPLE: u32 = 5547;
    pub const G_HOURS_ASK: u32 = 5548;
    pub const G_LATE_ASK: u32 = 5549;
    pub const G_HOW_TO_OPEN: u32 = 5550;
    pub const G_TRAVEL: u32 = 5551;
    pub const G_STATUS: u32 = 5552;
    pub const G_TRAVEL_CLAIM: u32 = 5553;
    pub const G_ASKED: u32 = 5554;
    pub const G_OPENS_ASKING: u32 = 5555;
    pub const G_STORY: u32 = 5556;
    pub const G_STATUS_PHRASES: u32 = 5557;
    pub const G_ROAD: u32 = 5558;
    pub const G_TRAVEL_LINES: u32 = 5559;
    pub const G_ON_WORDS: u32 = 5560;
    pub const G_ON_EVENT: u32 = 5561;
    pub const G_ON_ASK: u32 = 5562;
    pub const G_KICK_OFF: u32 = 5563;
    pub const G_WHAT_IS_GOOD: u32 = 5564;
    pub const G_WHATS_ON_LINES: u32 = 5565;
    pub const G_KICK_OFF_LINES: u32 = 5566;
    pub const G_BUSY: u32 = 5567;
    pub const G_CROWD: u32 = 5568;
    pub const G_A_PERSON_SUBJECT: u32 = 5569;
    pub const G_A_WAIT_NOUN: u32 = 5570;
    pub const G_BUSY_ASKS: u32 = 5571;
    pub const G_BUSY_LINES: u32 = 5572;
    pub const G_BUSY_NO_PLACE: u32 = 5573;
    pub const G_BUSY_NO_PLACE_AND_CONTEXT: u32 = 5574;
    pub const G_A_PLACE_IN_A_TURN: u32 = 5575;
    pub const G_A_AND_E: u32 = 5576;
    pub const G_PRICE_ASK: u32 = 5577;
    pub const G_FREE_ASK: u32 = 5578;
    pub const G_FREE_COMPOUND: u32 = 5579;
    pub const G_PRICE_THING: u32 = 5580;
    pub const G_PRICE_LINES: u32 = 5581;
    pub const G_AVAIL: u32 = 5582;
    pub const G_AVAIL_LINES: u32 = 5583;
    pub const G_LOCAL_AREA: u32 = 5584;
    pub const G_LOCAL_ASK: u32 = 5585;
    pub const G_LOCAL_LINES: u32 = 5586;
    pub const G_TERM_DATES: u32 = 5587;
    pub const G_TERM_LINES: u32 = 5588;
    pub const G_NEARBY_AREA: u32 = 5589;
    pub const G_ASKS_LOCAL: u32 = 5590;
    pub const G_NEAREST: u32 = 5591;
    pub const G_NEARBY_SERVICE: u32 = 5592;
    pub const G_DELIVER: u32 = 5593;
    pub const G_DELIVER_LINES: u32 = 5594;
    pub const G_NEARBY_LINES: u32 = 5595;
    pub const G_HOW_TO: u32 = 5596;
    pub const G_OFFICIAL_ASK: u32 = 5597;
    pub const G_OFFICIAL_THING: u32 = 5598;
    pub const G_RULES_ASK: u32 = 5599;
    pub const G_GAME: u32 = 5600;
    pub const G_ASK_STOP: u32 = 5601;
    pub const G_OFFICIAL_LINES: u32 = 5602;
    pub const G_RULES_LINES: u32 = 5603;
    pub const G_PET: u32 = 5604;
    pub const G_DIED: u32 = 5605;
    pub const G_A_REPORT: u32 = 5606;
    pub const G_reads_as_a_report: u32 = 5607;
    pub const G__words: u32 = 5608;
    pub const G_reads_as_crowd: u32 = 5609;
    pub const G_reads_as_busy: u32 = 5610;
    pub const G__a_place_a_line_back: u32 = 5611;
    pub const G_pool: u32 = 5612;
    pub const G_A_STATUS_SPENT_ON: u32 = 5613;
    pub const G_THEIR_OWN_ONLINE: u32 = 5614;
    pub const G_NOT_THEIR_STATUS: u32 = 5615;
    pub const G_pool_over_a_receipt: u32 = 5616;
    pub const G_A_FOLLOW_UP: u32 = 5617;
    pub const G_A_BACK_REFERENCE: u32 = 5618;
    pub const G_more_about_the_journey: u32 = 5619;
    pub const G_A_PLACE_NAMED: u32 = 5620;
    pub const G_HOLDS_IT: u32 = 5621;
    pub const G_says_where_to_look: u32 = 5622;
    pub const G_A_KIT: u32 = 5623;
    pub const G_A_FIXTURE: u32 = 5624;
    pub const G_AN_APPLIANCE: u32 = 5625;
    pub const G_PAPERWORK: u32 = 5626;
    pub const G_A_COMMITMENT: u32 = 5627;
    pub const G_ASK_GET_OUT: u32 = 5628;
    pub const G_NOT_ABOUT_THE_CONVERSATION: u32 = 5629;
    pub const G_NOT_A_LOOKUP_BUT_A_REQUEST: u32 = 5630;
    pub const G_NOT_ABOUT_THE_VISIT: u32 = 5631;
    pub const G_A_PLAN_ASK: u32 = 5632;
    pub const G_A_COOKING_LINE: u32 = 5633;
    pub const G_A_READING_JUST_GIVEN: u32 = 5634;
    pub const G_A_WHY_ASK: u32 = 5635;
    pub const G_A_NOW_OR_NEVER_ASK: u32 = 5636;
    pub const G_A_DECISION_ABOUT_GOING_ON: u32 = 5637;
    pub const G_A_METHOD_OR_ADVICE_ASK: u32 = 5638;
    pub const G_A_JUDGEMENT_ASK: u32 = 5639;
    pub const G_NOT_ON_THE_PLATE: u32 = 5640;
    pub const G_NOT_HERE: u32 = 5641;
    pub const G_ASK_TOOLS: u32 = 5642;
    pub const G_ASK_HOW_LONG: u32 = 5643;
    pub const G_ASK_SIZE: u32 = 5644;
    pub const G_ASK_BE_IN: u32 = 5645;
    pub const G_ASK_COVERED: u32 = 5646;
    pub const G_ASK_EXACT: u32 = 5647;
    pub const G_ASK_SEND_BACK: u32 = 5648;
    pub const G_CARRIERS: u32 = 5649;
    pub const G_KINDS: u32 = 5650;
    pub const G_ASKS: u32 = 5651;
    pub const G_OPENER: u32 = 5652;
    pub const G_OPENER_TERMS: u32 = 5653;
    pub const G_QUESTION: u32 = 5654;
    pub const G_QUESTION_KIND: u32 = 5655;
    pub const G_THEIR_OWN: u32 = 5656;
    pub const G_A_RECEIPT: u32 = 5657;
    pub const G_A_JOB_ON_IT: u32 = 5658;
    pub const G_THEIR_COPY_ASKS: u32 = 5659;
    pub const G__they_have_it: u32 = 5660;
    pub const G__said: u32 = 5661;
    pub const G__DETERMINER: u32 = 5662;
    pub const G__the_thing_named: u32 = 5663;
    pub const G__the_thing_in_the_thread: u32 = 5664;
    pub const G_on_the_thing: u32 = 5665;
}


/// True when the line is telling the bot about something rather than asking about it.
pub fn reads_as_a_report(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    return Ok(V::Bool((rt::truthy(&v_said) && !rt::truthy(&rt::method(&v_said, "endswith", &[rt::k(K + 2 /* ? */).clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_A_REPORT), "search", &[v_said.clone()], &[])?))));
}
static SIG_reads_as_a_report: rt::Sig = rt::Sig { name: "reads_as_a_report", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The line as whole words, for the tests that only need to know one is present.
pub fn _words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    return Ok(rt::b(B::re_findall, &[rt::k(K + 3 /* [a-z0-9'-]+ */).clone(), v_clean.clone()], &[])?);
}
static SIG__words: rt::Sig = rt::Sig { name: "_words", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks how busy somewhere is - the crowd half of `reads_as_busy`.
///
/// Kept apart from the bare "how long is the wait", because a wait is also the word for a
/// service's own delay ("how long is the wait for a hip replacement") and a card answers that.
/// A crowd adjective is never that: "is the tip busy today" is about today's queue and nothing
/// else.
pub fn reads_as_crowd(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o2 = v_clean.clone(); if rt::truthy(&o2) { o2 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    return Ok(V::Bool((rt::truthy(&v_text) && rt::truthy(&rt::method(&rt::g(n::G_CROWD), "search", &[v_text.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_BUSY_ASKS), "search", &[v_text.clone()], &[])?))));
}
static SIG_reads_as_crowd: rt::Sig = rt::Sig { name: "reads_as_crowd", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks how busy somewhere is, or how long the wait is.
///
/// The ask keeps its kind even where the bot's own line already names a page: a page tells the
/// person where today's figure is, and what they asked about was the next hour. So a hedge that
/// says "Wikipedia has it" still gives way to the busier-or-not reading.
pub fn reads_as_busy(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o3 = v_clean.clone(); if rt::truthy(&o3) { o3 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    return Ok(V::Bool((rt::truthy(&v_text) && rt::truthy(&rt::method(&rt::g(n::G_BUSY), "search", &[v_text.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_BUSY_ASKS), "search", &[v_text.clone()], &[])?))));
}
static SIG_reads_as_busy: rt::Sig = rt::Sig { name: "reads_as_busy", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The place named in the last thing either side said, if the thread has one in it.
///
/// "is the beach heaving" then "how long is the wait" is one question with the place already in
/// it, so the second line gets the place's answer and is not asked which place it means.
pub fn _a_place_a_line_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turn = V::Undef;
    let mut v_side = V::Undef;
    let mut v_said = V::Undef;
    'l8: for x4 in rt::iter(&rt::b(B::reversed, &[rt::slice(&{ let o5 = rt::get(&{ let o7 = v_memory.clone(); if rt::truthy(&o7) { o7 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* turns */))?; if rt::truthy(&o5) { o5 } else { V::list(vec![]) } }, &V::Int(-3), &V::None, &V::None)?], &[])?)? {
        v_turn = x4;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l8;
        }
        'l10: for x9 in rt::iter(rt::k(K + 5))? {
            v_side = x9;
            v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o11 = rt::get(&v_turn, &v_side)?; if rt::truthy(&o11) { o11 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
            if (rt::truthy(&v_said) && rt::truthy(&rt::method(&rt::g(n::G_A_PLACE_IN_A_TURN), "search", &[v_said.clone()], &[])?)) {
                return Ok(v_said.clone());
            }
        }
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__a_place_a_line_back: rt::Sig = rt::Sig { name: "_a_place_a_line_back", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The lines for a question whose answer lives somewhere else, or None.
pub fn pool(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_said = V::Undef;
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o12 = v_clean.clone(); if rt::truthy(&o12) { o12 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_text) {
        return Ok(V::None);
    }
    v_said = rt::b(B::set, &[self::_words(&[v_text.clone()])?], &[])?;
    if rt::truthy(&self::reads_as_a_report(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_BUSY), "search", &[v_text.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_BUSY_ASKS), "search", &[v_text.clone()], &[])?)) {
        if rt::truthy(&rt::method(&rt::g(n::G_A_PERSON_SUBJECT), "search", &[v_text.clone()], &[])?) {
            return Ok(V::None);
        }
        if (rt::meets(&v_said, &rt::g(n::G_A_PLACE))? || rt::truthy(&rt::method(&rt::g(n::G_A_PLACE_IN_A_TURN), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_AND_E), "search", &[v_text.clone()], &[])?)) {
            return Ok(rt::g(n::G_BUSY_LINES));
        }
        if rt::truthy(&self::_a_place_a_line_back(&[v_memory.clone()])?) {
            return Ok(rt::g(n::G_BUSY_LINES));
        }
        if !rt::truthy(&rt::method(&rt::g(n::G_A_WAIT_NOUN), "search", &[v_text.clone()], &[])?) {
            return Ok(V::None);
        }
        if rt::truthy(&rt::get(&{ let o14 = v_memory.clone(); if rt::truthy(&o14) { o14 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* turns */))?) {
            return Ok(rt::g(n::G_BUSY_NO_PLACE_AND_CONTEXT));
        }
        return Ok(rt::g(n::G_BUSY_NO_PLACE));
    }
    if ((rt::truthy(&rt::method(&rt::g(n::G_HOURS_ASK), "search", &[v_text.clone()], &[])?) && (rt::meets(&v_said, &rt::g(n::G_A_PLACE))? || rt::contains(&v_said, rt::k(K + 6 /* it */))?)) || (rt::truthy(&rt::method(&rt::g(n::G_LATE_ASK), "search", &[v_text.clone()], &[])?) && rt::meets(&v_said, &rt::g(n::G_A_PLACE))?)) {
        if (!rt::truthy(&rt::method(&rt::g(n::G_HOW_TO_OPEN), "search", &[v_text.clone()], &[])?) && !rt::meets(&v_said, &rt::g(n::G_NOT_A_VENUE))? && !rt::meets(&v_said, &rt::g(n::G_THE_PEOPLE))?) {
            return Ok(rt::g(n::G_HOURS));
        }
    }
    if rt::truthy(&rt::method(&rt::g(n::G_KICK_OFF), "search", &[v_text.clone()], &[])?) {
        return Ok(rt::g(n::G_KICK_OFF_LINES));
    }
    if (rt::meets(&v_said, &rt::bit_or(&rt::g(n::G_ON_WORDS), &rt::g(n::G_ON_EVENT))?)? && rt::truthy(&rt::method(&rt::g(n::G_ON_ASK), "search", &[v_text.clone()], &[])?)) {
        return Ok(rt::g(n::G_WHATS_ON_LINES));
    }
    if (rt::meets(&v_said, &rt::g(n::G_ON_WORDS))? && rt::truthy(&rt::method(&rt::g(n::G_WHAT_IS_GOOD), "search", &[v_text.clone()], &[])?)) {
        return Ok(rt::g(n::G_WHATS_ON_LINES));
    }
    if ((rt::meets(&v_said, &rt::g(n::G_TRAVEL))? || rt::truthy(&rt::method(&rt::g(n::G_ROAD), "search", &[v_text.clone()], &[])?)) && !rt::truthy(&rt::method(&rt::g(n::G_HOW_TO), "search", &[v_text.clone()], &[])?) && !rt::meets(&v_said, &rt::g(n::G_TRAVEL_CLAIM))? && !rt::truthy(&rt::method(&rt::g(n::G_THEIR_OWN_ONLINE), "search", &[v_text.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_ASKED), "search", &[v_text.clone()], &[])?) && !(rt::truthy(&rt::method(&rt::g(n::G_STORY), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_OPENS_ASKING), "search", &[v_text.clone()], &[])?)) && (rt::meets(&v_said, &rt::g(n::G_STATUS))? || { let mut r15 = false;
    'g15: for x16 in rt::iter(&rt::g(n::G_STATUS_PHRASES))? {
    let v_phrase = x16;
    if rt::contains(&v_text, &v_phrase)? { r15 = true; break 'g15; }
    }
r15 })) {
        return Ok(rt::g(n::G_TRAVEL_LINES));
    }
    if ((rt::truthy(&rt::method(&rt::g(n::G_PRICE_ASK), "search", &[v_text.clone()], &[])?) && rt::meets(&v_said, &rt::g(n::G_PRICE_THING))?) || (rt::truthy(&rt::method(&rt::g(n::G_FREE_ASK), "search", &[v_text.clone()], &[])?) && !rt::meets(&v_said, &rt::g(n::G_FREE_COMPOUND))?)) {
        return Ok(rt::g(n::G_PRICE_LINES));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_AVAIL), "search", &[v_text.clone()], &[])?) {
        return Ok(rt::g(n::G_AVAIL_LINES));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_LOCAL_AREA), "search", &[v_text.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_LOCAL_ASK), "search", &[v_text.clone()], &[])?)) {
        return Ok(rt::g(n::G_LOCAL_LINES));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_DELIVER), "search", &[v_text.clone()], &[])?) {
        return Ok(rt::g(n::G_DELIVER_LINES));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_TERM_DATES), "search", &[v_text.clone()], &[])?) {
        return Ok(rt::g(n::G_TERM_LINES));
    }
    if ((rt::truthy(&rt::method(&rt::g(n::G_NEARBY_AREA), "search", &[v_text.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_ASKS_LOCAL), "search", &[v_text.clone()], &[])?)) || (rt::truthy(&rt::method(&rt::g(n::G_NEAREST), "search", &[v_text.clone()], &[])?) && rt::meets(&v_said, &rt::g(n::G_NEARBY_SERVICE))?)) {
        return Ok(rt::g(n::G_NEARBY_LINES));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_OFFICIAL_ASK), "search", &[v_text.clone()], &[])?) && !(rt::meets(&v_said, &rt::g(n::G_PET))? && rt::meets(&v_said, &rt::g(n::G_DIED))?)) {
        if rt::meets(&v_said, &rt::g(n::G_OFFICIAL_THING))? {
            return Ok(rt::g(n::G_OFFICIAL_LINES));
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_RULES_ASK), "search", &[v_text.clone()], &[])?) && !rt::meets(&v_said, &rt::g(n::G_GAME))? && rt::truthy(&rt::sub(&v_said, &rt::g(n::G_ASK_STOP))?)) {
            return Ok(rt::g(n::G_RULES_LINES));
        }
    }
    return Ok(V::None);
}
static SIG_pool: rt::Sig = rt::Sig { name: "pool", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// The lines for a line the composer would otherwise meet with only the flat receipt.
///
/// Kept apart from `pool` because the reading is deliberately looser: the only evidence of a
/// question is a status word spent on a named road or line. It is consulted only where the reply
/// is already the neutral receipt, so every pool above keeps its turn.
pub fn pool_over_a_receipt(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_found = V::Undef;
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o17 = v_clean.clone(); if rt::truthy(&o17) { o17 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_text) || !rt::truthy(&rt::method(&rt::g(n::G_A_STATUS_SPENT_ON), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&self::reads_as_a_report(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    v_bare = if rt::truthy(&rt::method(&v_text, "startswith", &[rt::k(K + 7 /* the  */).clone()], &[])?) { rt::strip(&rt::slice(&v_text, &V::Int(4), &V::None, &V::None)?)? } else { v_text.clone() };
    v_found = self::pool(&[v_bare.clone(), V::None])?;
    if rt::truthy(&v_found) {
        return Ok(v_found.clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_NOT_THEIR_STATUS), "search", &[v_bare.clone()], &[])?) {
        return Ok(V::None);
    }
    return Ok(rt::g(n::G_TRAVEL_LINES));
}
static SIG_pool_over_a_receipt: rt::Sig = rt::Sig { name: "pool_over_a_receipt", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The travel answer again, for a follow-up to a turn findout just answered.
///
/// Only the journey: hours, prices and the rest of the kinds have a follow-up that is a new
/// question about the same place, and the pool for the previous kind would answer the wrong
/// one. The bot's own last line is the test - if it came from somewhere else, this stands down.
pub fn more_about_the_journey(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v__kind = V::Undef;
    let mut v__phrases = V::Undef;
    let mut v_options = V::Undef;
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o18 = v_clean.clone(); if rt::truthy(&o18) { o18 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_text) || !rt::truthy(&rt::method(&rt::g(n::G_A_FOLLOW_UP), "search", &[v_text.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G_A_BACK_REFERENCE), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_turns = V::list({ let mut l19: Vec<V> = Vec::new();
    for x20 in rt::iter(&{ let o21 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o21) { o21 } else { V::list(vec![]) } })? {
    let v_t = x20;
    if !rt::truthy(&rt::get(&v_t, rt::k(K + 8 /* bot */))?) { continue; }
    l19.push(v_t.clone());
    }
l19 });
    if !rt::truthy(&v_turns) {
        return Ok(V::None);
    }
    v_last = { let o22 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 8 /* bot */))?; if rt::truthy(&o22) { o22 } else { rt::k(K + 1 /*  */).clone() } };
    if rt::contains(&rt::g(n::G_TRAVEL_LINES), &v_last)? {
        return Ok(rt::g(n::G_TRAVEL_LINES));
    }
    let _ = rt::import_from(crate::compose::ID, "fallback_data")?;
    'l24: for x23 in rt::iter(&rt::g(crate::compose::fallback_data::n::G_LIVE_KINDS))? {
        let w25 = x23;
        let u25 = rt::unpack(&w25, 3)?;
        v__kind = u25[0].clone();
        v__phrases = u25[1].clone();
        v_options = u25[2].clone();
        if (rt::truthy(&v_last) && rt::contains(&v_options, &v_last)?) {
            return Ok(rt::b(B::tuple, &[v_options.clone()], &[])?);
        }
    }
    return Ok(V::None);
}
static SIG_more_about_the_journey: rt::Sig = rt::Sig { name: "more_about_the_journey", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when a reply already names a place that holds what the person asked for.
pub fn says_where_to_look(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o26 = v_reply.clone(); if rt::truthy(&o26) { o26 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_A_PLACE_NAMED), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_HOLDS_IT), "search", &[v_said.clone()], &[])?))));
}
static SIG_says_where_to_look: rt::Sig = rt::Sig { name: "says_where_to_look", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// True when the line says the thing is theirs to look at, or the ask is about their own copy.
pub fn _they_have_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_ask = a[1].clone();
    let mut v_determiner = a[2].clone();
    if rt::contains(&rt::g(n::G_THEIR_COPY_ASKS), &v_ask)? {
        return Ok(V::Bool(true));
    }
    if rt::contains(&rt::g(n::G_THEIR_OWN), &v_determiner)? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_A_RECEIPT), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_JOB_ON_IT), "search", &[v_said.clone()], &[])?))));
}
static SIG__they_have_it: rt::Sig = rt::Sig { name: "_they_have_it", params: &["said", "ask", "determiner"], positional: 3, vararg: false, kwarg: false };

pub fn _said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o27 = v_text.clone(); if rt::truthy(&o27) { o27 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?);
}
static SIG__said: rt::Sig = rt::Sig { name: "_said", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// (how the person said the thing, its kind) or None.
///
/// Scans for a whole word from one of the kind lists rather than for a noun phrase, so a line
/// with no such thing in it gets nothing at all. The longest match wins, and the determiner in
/// front of it is kept so it reads back as "the shed" or "a van" rather than as "shed".
pub fn _the_thing_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_best = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_match = V::Undef;
    let mut v_word = V::Undef;
    let mut v_papers = V::Undef;
    let mut v_start = V::Undef;
    let mut v_before = V::Undef;
    let mut v_said_as = V::Undef;
    let mut v_found = V::Undef;
    let mut v_determiner = V::Undef;
    v_best = V::None;
    'l29: for x28 in rt::iter(&rt::g(n::G_KINDS))? {
        let w30 = x28;
        let u30 = rt::unpack(&w30, 2)?;
        v_pattern = u30[0].clone();
        v_kind = u30[1].clone();
        'l32: for x31 in rt::iter(&rt::method(&v_pattern, "finditer", &[v_said.clone()], &[])?)? {
            v_match = x31;
            v_word = rt::method(&v_match, "group", &[V::Int(0)], &[])?;
            if (rt::is_none(&v_best) || rt::gt(&V::int(rt::len(&v_word)?), &V::int(rt::len(&rt::index(&v_best, &V::Int(0))?)?))?) {
                v_best = V::tuple(vec![v_word.clone(), v_kind.clone(), rt::method(&v_match, "start", &[], &[])?]);
            }
        }
    }
    if !rt::is_none(&v_best) {
        v_papers = rt::b(B::list, &[rt::method(&rt::g(n::G_PAPERWORK), "finditer", &[v_said.clone()], &[])?], &[])?;
        if rt::truthy(&v_papers) {
            v_word = rt::method(&rt::index(&v_papers, &V::Int(0))?, "group", &[V::Int(0)], &[])?;
            v_best = V::tuple(vec![v_word.clone(), rt::k(K + 9 /* paperwork */).clone(), rt::method(&rt::index(&v_papers, &V::Int(0))?, "start", &[], &[])?]);
        }
    }
    if rt::is_none(&v_best) {
        return Ok(V::None);
    }
    let w33 = v_best.clone();
    let u33 = rt::unpack(&w33, 3)?;
    v_word = u33[0].clone();
    v_kind = u33[1].clone();
    v_start = u33[2].clone();
    v_before = rt::slice(&v_said, &V::None, &v_start, &V::None)?;
    v_said_as = rt::rem(rt::k(K + 10 /* the %s */), &v_word)?;
    v_found = rt::method(&rt::g(n::G__DETERMINER), "search", &[v_before.clone()], &[])?;
    v_determiner = if rt::truthy(&v_found) { rt::method(&v_found, "group", &[V::Int(1)], &[])? } else { V::None };
    if rt::truthy(&v_found) {
        v_said_as = rt::rem(rt::k(K + 11 /* %s %s */), &V::tuple(vec![rt::method(&{ let mut d34 = rt::Dict::default();
rt::dict_put(&mut d34, rt::k(K + 12 /* my */).clone(), rt::k(K + 13 /* your */).clone())?;
rt::dict_put(&mut d34, rt::k(K + 14 /* our */).clone(), rt::k(K + 13 /* your */).clone())?;
V::dict(d34) }, "get", &[rt::method(&v_found, "group", &[V::Int(1)], &[])?, rt::method(&v_found, "group", &[V::Int(1)], &[])?], &[])?, v_word.clone()]))?;
    }
    return Ok(V::tuple(vec![v_said_as.clone(), v_kind.clone(), v_determiner.clone()]));
}
static SIG__the_thing_named: rt::Sig = rt::Sig { name: "_the_thing_named", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The thing the last few lines were about, when this line names none of its own.
///
/// "we ordered a shed, it was meant to come on the 14th" / "do i need to be in for it": the
/// second line has no thing in it, and the answer is still on the shed's confirmation. Only the
/// person's own lines are read, the nearest first, and only for a thing of a known kind - a line
/// about a delivery two turns back is not a licence to answer a different question with a label.
pub fn _the_thing_in_the_thread(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_seen = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_word = V::Undef;
    let mut v_kind = V::Undef;
    v_turns = { let o35 = rt::get(&{ let o37 = v_memory.clone(); if rt::truthy(&o37) { o37 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* turns */))?; if rt::truthy(&o35) { o35 } else { V::list(vec![]) } };
    v_seen = V::Int(0);
    'l39: for x38 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_turn = x38;
        v_said = self::_said(&[if rt::isa(&v_turn, &[B::dict]) { rt::get(&v_turn, rt::k(K + 15 /* user */))? } else { rt::k(K + 1 /*  */).clone() }])?;
        if !rt::truthy(&v_said) {
            continue 'l39;
        }
        v_found = self::_the_thing_named(&[v_said.clone()])?;
        if rt::truthy(&v_found) {
            let p40_0 = rt::index(&v_found, &V::Int(0))?;
            let p40_1 = rt::index(&v_found, &V::Int(1))?;
            v_word = p40_0;
            v_kind = p40_1;
            v_word = rt::b(B::re_sub, &[rt::k(K + 16 /* ^(?:my|our|your|his|her|their|the|a|an)\\s+ */).clone(), rt::k(K + 1 /*  */).clone(), v_word.clone()], &[])?;
            return Ok(V::tuple(vec![rt::add(rt::k(K + 7 /* the  */), &v_word)?, v_kind.clone(), rt::k(K + 17 /* the */).clone()]));
        }
        let z41 = V::Int(1);
        rt::iadd(&mut v_seen, &z41)?;
        if rt::ge(&v_seen, &V::Int(2))? {
            return Ok(V::None);
        }
    }
    return Ok(V::None);
}
static SIG__the_thing_in_the_thread: rt::Sig = rt::Sig { name: "_the_thing_in_the_thread", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// A partial answer that names where the rest lives, or None to keep the hedge.
pub fn on_the_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_understood = a[2].clone();
    let mut v_said = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_from_the_thread = V::Undef;
    let mut v_word = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_determiner = V::Undef;
    let mut v_ask = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_name = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_opener_pool = V::Undef;
    let mut v_opener = V::Undef;
    let mut v_carrier = V::Undef;
    let mut v_question = V::Undef;
    v_said = self::_said(&[v_clean.clone()])?;
    if (!rt::truthy(&v_said) || rt::truthy(&rt::method(&rt::g(n::G_NOT_HERE), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NOT_ABOUT_THE_CONVERSATION), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NOT_A_LOOKUP_BUT_A_REQUEST), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_JUDGEMENT_ASK), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_PLAN_ASK), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_COOKING_LINE), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_READING_JUST_GIVEN), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_WHY_ASK), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_METHOD_OR_ADVICE_ASK), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_DECISION_ABOUT_GOING_ON), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_NOW_OR_NEVER_ASK), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NOT_ABOUT_THE_VISIT), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_thing = self::_the_thing_named(&[v_said.clone()])?;
    v_from_the_thread = V::Bool(rt::is_none(&v_thing));
    v_thing = { let o42 = v_thing.clone(); if rt::truthy(&o42) { o42 } else { self::_the_thing_in_the_thread(&[v_memory.clone()])? } };
    if !rt::truthy(&v_thing) {
        return Ok(V::None);
    }
    let w43 = v_thing.clone();
    let u43 = rt::unpack(&w43, 3)?;
    v_word = u43[0].clone();
    v_kind = u43[1].clone();
    v_determiner = u43[2].clone();
    v_ask = V::None;
    'l45: for x44 in rt::iter(&rt::g(n::G_ASKS))? {
        let w46 = x44;
        let u46 = rt::unpack(&w46, 2)?;
        v_pattern = u46[0].clone();
        v_name = u46[1].clone();
        if rt::truthy(&rt::method(&v_pattern, "search", &[v_said.clone()], &[])?) {
            v_ask = v_name.clone();
            break 'l45;
        }
    }
    if rt::is_none(&v_ask) {
        if !rt::truthy(&v_from_the_thread) {
            return Ok(V::None);
        }
        if rt::truthy(&rt::method(&rt::g(n::G_NOT_ON_THE_PLATE), "search", &[v_said.clone()], &[])?) {
            return Ok(V::None);
        }
        v_ask = rt::k(K + 18 /* first_step */).clone();
    }
    if (!rt::truthy(&v_from_the_thread) && !rt::truthy(&self::_they_have_it(&[v_said.clone(), v_ask.clone(), v_determiner.clone()])?)) {
        return Ok(V::None);
    }
    v_pool = rt::get(&rt::g(n::G_CARRIERS), &V::tuple(vec![v_ask.clone(), v_kind.clone()]))?;
    if !rt::truthy(&v_pool) {
        return Ok(V::None);
    }
    v_opener_pool = if rt::eq_str(&v_ask, "get_out") { rt::g(n::G_OPENER_TERMS) } else { rt::g(n::G_OPENER) };
    v_opener = rt::method(&crate::compose::pick(&[v_opener_pool.clone(), { let o48 = v_memory.clone(); if rt::truthy(&o48) { o48 } else { V::dict(rt::Dict::default()) } }, v_said.clone()])?, "format", &[], &[("S", v_word.clone())])?;
    v_carrier = crate::compose::pick(&[v_pool.clone(), { let o50 = v_memory.clone(); if rt::truthy(&o50) { o50 } else { V::dict(rt::Dict::default()) } }, v_said.clone()])?;
    v_question = crate::compose::pick(&[{ let o51 = rt::get(&rt::g(n::G_QUESTION_KIND), &V::tuple(vec![v_ask.clone(), v_kind.clone()]))?; if rt::truthy(&o51) { o51 } else { rt::index(&rt::g(n::G_QUESTION), &v_ask)? } }, { let o53 = v_memory.clone(); if rt::truthy(&o53) { o53 } else { V::dict(rt::Dict::default()) } }, v_said.clone()])?;
    return Ok(rt::rem(rt::k(K + 20 /* %s. %s. %s */), &V::tuple(vec![v_opener.clone(), v_carrier.clone(), v_question.clone()]))?);
}
static SIG_on_the_thing: rt::Sig = rt::Sig { name: "on_the_thing", params: &["clean", "memory", "understood"], positional: 3, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_HOURS, rt::k(K + 21).clone());
    rt::gset(n::G_A_PLACE, rt::b(B::frozenset, &[rt::split(rt::k(K + 22))?], &[])?);
    rt::gset(n::G_NOT_A_VENUE, rt::b(B::frozenset, &[rt::split(rt::k(K + 23))?], &[])?);
    rt::gset(n::G_THE_PEOPLE, rt::b(B::frozenset, &[rt::split(rt::k(K + 24))?], &[])?);
    rt::gset(n::G_HOURS_ASK, rt::pattern(rt::k(K + 25), &V::Int(0))?);
    rt::gset(n::G_LATE_ASK, rt::pattern(rt::k(K + 26), &V::Int(0))?);
    rt::gset(n::G_HOW_TO_OPEN, rt::pattern(rt::k(K + 27 /* \\bhow\\s+(?:do|to|can|should)\\s+(?:i\\s+)?open\\b */), &V::Int(0))?);
    rt::gset(n::G_TRAVEL, rt::b(B::frozenset, &[rt::split(rt::k(K + 28))?], &[])?);
    rt::gset(n::G_STATUS, rt::b(B::frozenset, &[rt::split(rt::k(K + 29))?], &[])?);
    rt::gset(n::G_TRAVEL_CLAIM, rt::b(B::frozenset, &[rt::split(rt::k(K + 30))?], &[])?);
    rt::gset(n::G_ASKED, rt::pattern(rt::k(K + 31), &V::Int(0))?);
    rt::gset(n::G_OPENS_ASKING, rt::pattern(rt::k(K + 32 /* ^\\s*(?:is|are|will|any|does|do|what|when|how)\\b */), &V::Int(0))?);
    rt::gset(n::G_STORY, rt::pattern(rt::k(K + 33), &V::Int(0))?);
    rt::gset(n::G_STATUS_PHRASES, rt::k(K + 34).clone());
    rt::gset(n::G_ROAD, rt::pattern(rt::k(K + 35 /* (?<![a-z0-9])[am]\\s?\\d{1,3}(?![a-z0-9]) */), &V::Int(0))?);
    rt::gset(n::G_TRAVEL_LINES, rt::k(K + 36).clone());
    rt::gset(n::G_ON_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 37))?], &[])?);
    rt::gset(n::G_ON_EVENT, rt::b(B::frozenset, &[rt::split(rt::k(K + 38))?], &[])?);
    rt::gset(n::G_ON_ASK, rt::pattern(rt::k(K + 39), &V::Int(0))?);
    rt::gset(n::G_KICK_OFF, rt::pattern(rt::k(K + 40), &V::Int(0))?);
    rt::gset(n::G_WHAT_IS_GOOD, rt::pattern(rt::k(K + 41), &V::Int(0))?);
    rt::gset(n::G_WHATS_ON_LINES, rt::k(K + 42).clone());
    rt::gset(n::G_KICK_OFF_LINES, rt::k(K + 43).clone());
    rt::gset(n::G_BUSY, rt::pattern(rt::k(K + 44), &V::Int(0))?);
    rt::gset(n::G_CROWD, rt::pattern(rt::k(K + 45), &V::Int(2))?);
    rt::gset(n::G_A_PERSON_SUBJECT, rt::pattern(rt::k(K + 46), &V::Int(0))?);
    rt::gset(n::G_A_WAIT_NOUN, rt::pattern(rt::k(K + 47), &V::Int(0))?);
    rt::gset(n::G_BUSY_ASKS, rt::pattern(rt::k(K + 48), &V::Int(0))?);
    rt::gset(n::G_BUSY_LINES, rt::k(K + 49).clone());
    rt::gset(n::G_BUSY_NO_PLACE, rt::k(K + 50).clone());
    rt::gset(n::G_BUSY_NO_PLACE_AND_CONTEXT, rt::k(K + 51).clone());
    rt::gset(n::G_A_PLACE_IN_A_TURN, rt::pattern(rt::k(K + 52), &V::Int(0))?);
    rt::gset(n::G_A_AND_E, rt::pattern(rt::k(K + 53), &V::Int(0))?);
    rt::gset(n::G_PRICE_ASK, rt::pattern(rt::k(K + 54), &V::Int(0))?);
    rt::gset(n::G_FREE_ASK, rt::pattern(rt::k(K + 55), &V::Int(0))?);
    rt::gset(n::G_FREE_COMPOUND, rt::b(B::frozenset, &[rt::split(rt::k(K + 56))?], &[])?);
    rt::gset(n::G_PRICE_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 57))?], &[])?);
    rt::gset(n::G_PRICE_LINES, rt::k(K + 58).clone());
    rt::gset(n::G_AVAIL, rt::pattern(rt::k(K + 59), &V::Int(0))?);
    rt::gset(n::G_AVAIL_LINES, rt::k(K + 60).clone());
    rt::gset(n::G_LOCAL_AREA, rt::pattern(rt::k(K + 61), &V::Int(0))?);
    rt::gset(n::G_LOCAL_ASK, rt::pattern(rt::k(K + 62), &V::Int(0))?);
    rt::gset(n::G_LOCAL_LINES, rt::k(K + 63).clone());
    rt::gset(n::G_TERM_DATES, rt::pattern(rt::k(K + 64), &V::Int(0))?);
    rt::gset(n::G_TERM_LINES, rt::k(K + 65).clone());
    rt::gset(n::G_NEARBY_AREA, rt::pattern(rt::k(K + 66), &V::Int(0))?);
    rt::gset(n::G_ASKS_LOCAL, rt::pattern(rt::k(K + 67), &V::Int(0))?);
    rt::gset(n::G_NEAREST, rt::pattern(rt::k(K + 68 /* \\b(?:nearest|closest)\\s+(?!to\\b)[a-z]+ */), &V::Int(0))?);
    rt::gset(n::G_NEARBY_SERVICE, rt::b(B::frozenset, &[rt::split(rt::k(K + 69))?], &[])?);
    rt::gset(n::G_DELIVER, rt::pattern(rt::k(K + 70), &V::Int(0))?);
    rt::gset(n::G_DELIVER_LINES, rt::k(K + 71).clone());
    rt::gset(n::G_NEARBY_LINES, rt::k(K + 72).clone());
    rt::gset(n::G_HOW_TO, rt::pattern(rt::k(K + 73), &V::Int(0))?);
    rt::gset(n::G_OFFICIAL_ASK, rt::pattern(rt::k(K + 74), &V::Int(0))?);
    rt::gset(n::G_OFFICIAL_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 75))?], &[])?);
    rt::gset(n::G_RULES_ASK, rt::pattern(rt::k(K + 76 /* \\b(?:law|legal|allowed|rules?|regulations?|illegal)\\b */), &V::Int(0))?);
    rt::gset(n::G_GAME, rt::b(B::frozenset, &[rt::split(rt::k(K + 77))?], &[])?);
    rt::gset(n::G_ASK_STOP, rt::b(B::frozenset, &[rt::split(rt::k(K + 78))?], &[])?);
    rt::gset(n::G_OFFICIAL_LINES, rt::k(K + 79).clone());
    rt::gset(n::G_RULES_LINES, rt::k(K + 80).clone());
    rt::gset(n::G_PET, rt::b(B::frozenset, &[rt::split(rt::k(K + 81))?], &[])?);
    rt::gset(n::G_DIED, rt::b(B::frozenset, &[rt::split(rt::k(K + 82 /* \n    died dead death passing euthanised put down cremated\n */))?], &[])?);
    rt::gset(n::G_A_REPORT, rt::pattern(rt::k(K + 83), &V::Int(0))?);
    rt::gset(n::G_reads_as_a_report, rt::def(&SIG_reads_as_a_report, vec![], self::reads_as_a_report));
    rt::gset(n::G__words, rt::def(&SIG__words, vec![], self::_words));
    rt::gset(n::G_reads_as_crowd, rt::def(&SIG_reads_as_crowd, vec![], self::reads_as_crowd));
    rt::gset(n::G_reads_as_busy, rt::def(&SIG_reads_as_busy, vec![], self::reads_as_busy));
    rt::gset(n::G__a_place_a_line_back, rt::def(&SIG__a_place_a_line_back, vec![], self::_a_place_a_line_back));
    rt::gset(n::G_pool, rt::def(&SIG_pool, vec![V::Undef, V::None], self::pool));
    rt::gset(n::G_A_STATUS_SPENT_ON, rt::pattern(rt::k(K + 84), &V::Int(0))?);
    rt::gset(n::G_THEIR_OWN_ONLINE, rt::pattern(rt::k(K + 85), &V::Int(0))?);
    rt::gset(n::G_NOT_THEIR_STATUS, rt::pattern(rt::k(K + 86 /* \\b(?:my|our|order|parcel|delivery|claim|refund)\\b */), &V::Int(0))?);
    rt::gset(n::G_pool_over_a_receipt, rt::def(&SIG_pool_over_a_receipt, vec![], self::pool_over_a_receipt));
    rt::gset(n::G_A_FOLLOW_UP, rt::pattern(rt::k(K + 87), &V::Int(0))?);
    rt::gset(n::G_A_BACK_REFERENCE, rt::pattern(rt::k(K + 88 /* \\b(?:it|that|they|them|those|this|the\\s+same|still)\\b */), &V::Int(0))?);
    rt::gset(n::G_more_about_the_journey, rt::def(&SIG_more_about_the_journey, vec![], self::more_about_the_journey));
    rt::gset(n::G_A_PLACE_NAMED, rt::pattern(rt::k(K + 89), &V::Int(0))?);
    rt::gset(n::G_HOLDS_IT, rt::pattern(rt::k(K + 90), &V::Int(0))?);
    rt::gset(n::G_says_where_to_look, rt::def(&SIG_says_where_to_look, vec![], self::says_where_to_look));
    rt::gset(n::G_A_KIT, rt::pattern(rt::k(K + 91), &V::Int(0))?);
    rt::gset(n::G_A_FIXTURE, rt::pattern(rt::k(K + 92), &V::Int(0))?);
    rt::gset(n::G_AN_APPLIANCE, rt::pattern(rt::k(K + 93), &V::Int(0))?);
    rt::gset(n::G_PAPERWORK, rt::pattern(rt::k(K + 94), &V::Int(0))?);
    rt::gset(n::G_A_COMMITMENT, rt::pattern(rt::k(K + 95), &V::Int(0))?);
    rt::gset(n::G_ASK_GET_OUT, rt::pattern(rt::k(K + 96), &V::Int(0))?);
    rt::gset(n::G_NOT_ABOUT_THE_CONVERSATION, rt::pattern(rt::k(K + 97), &V::Int(0))?);
    rt::gset(n::G_NOT_A_LOOKUP_BUT_A_REQUEST, rt::pattern(rt::k(K + 98), &V::Int(0))?);
    rt::gset(n::G_NOT_ABOUT_THE_VISIT, rt::pattern(rt::k(K + 99), &V::Int(0))?);
    rt::gset(n::G_A_PLAN_ASK, rt::pattern(rt::k(K + 100), &V::Int(0))?);
    rt::gset(n::G_A_COOKING_LINE, rt::pattern(rt::k(K + 101), &V::Int(0))?);
    rt::gset(n::G_A_READING_JUST_GIVEN, rt::pattern(rt::k(K + 102), &V::Int(0))?);
    rt::gset(n::G_A_WHY_ASK, rt::pattern(rt::k(K + 103), &V::Int(0))?);
    rt::gset(n::G_A_NOW_OR_NEVER_ASK, rt::pattern(rt::k(K + 104), &V::Int(0))?);
    rt::gset(n::G_A_DECISION_ABOUT_GOING_ON, rt::pattern(rt::k(K + 105), &V::Int(0))?);
    rt::gset(n::G_A_METHOD_OR_ADVICE_ASK, rt::pattern(rt::k(K + 106), &V::Int(0))?);
    rt::gset(n::G_A_JUDGEMENT_ASK, rt::pattern(rt::k(K + 107), &V::Int(0))?);
    rt::gset(n::G_NOT_ON_THE_PLATE, rt::pattern(rt::k(K + 108), &V::Int(0))?);
    rt::gset(n::G_NOT_HERE, rt::pattern(rt::k(K + 109), &V::Int(0))?);
    rt::gset(n::G_ASK_TOOLS, rt::pattern(rt::k(K + 110), &V::Int(0))?);
    rt::gset(n::G_ASK_HOW_LONG, rt::pattern(rt::k(K + 111), &V::Int(0))?);
    rt::gset(n::G_ASK_SIZE, rt::pattern(rt::k(K + 112), &V::Int(0))?);
    rt::gset(n::G_ASK_BE_IN, rt::pattern(rt::k(K + 113), &V::Int(0))?);
    rt::gset(n::G_ASK_COVERED, rt::pattern(rt::k(K + 114), &V::Int(0))?);
    rt::gset(n::G_ASK_EXACT, rt::pattern(rt::k(K + 115), &V::Int(0))?);
    rt::gset(n::G_ASK_SEND_BACK, rt::pattern(rt::k(K + 116), &V::Int(0))?);
    rt::gset(n::G_CARRIERS, rt::k(K + 117).clone());
    rt::gset(n::G_KINDS, V::tuple(vec![V::tuple(vec![rt::g_checked(n::G_A_FIXTURE, "A_FIXTURE")?, rt::k(K + 118 /* fixture */).clone()]), V::tuple(vec![rt::g_checked(n::G_A_KIT, "A_KIT")?, rt::k(K + 119 /* kit */).clone()]), V::tuple(vec![rt::g_checked(n::G_AN_APPLIANCE, "AN_APPLIANCE")?, rt::k(K + 120 /* appliance */).clone()]), V::tuple(vec![rt::g_checked(n::G_PAPERWORK, "PAPERWORK")?, rt::k(K + 9 /* paperwork */).clone()]), V::tuple(vec![rt::g_checked(n::G_A_COMMITMENT, "A_COMMITMENT")?, rt::k(K + 121 /* commitment */).clone()])]));
    rt::gset(n::G_ASKS, V::tuple(vec![V::tuple(vec![rt::g_checked(n::G_ASK_GET_OUT, "ASK_GET_OUT")?, rt::k(K + 19 /* get_out */).clone()]), V::tuple(vec![rt::g_checked(n::G_ASK_TOOLS, "ASK_TOOLS")?, rt::k(K + 122 /* tools */).clone()]), V::tuple(vec![rt::g_checked(n::G_ASK_HOW_LONG, "ASK_HOW_LONG")?, rt::k(K + 123 /* how_long */).clone()]), V::tuple(vec![rt::g_checked(n::G_ASK_SIZE, "ASK_SIZE")?, rt::k(K + 124 /* size */).clone()]), V::tuple(vec![rt::g_checked(n::G_ASK_BE_IN, "ASK_BE_IN")?, rt::k(K + 125 /* be_in */).clone()]), V::tuple(vec![rt::g_checked(n::G_ASK_COVERED, "ASK_COVERED")?, rt::k(K + 126 /* covered */).clone()]), V::tuple(vec![rt::g_checked(n::G_ASK_SEND_BACK, "ASK_SEND_BACK")?, rt::k(K + 127 /* send_back */).clone()]), V::tuple(vec![rt::g_checked(n::G_ASK_EXACT, "ASK_EXACT")?, rt::k(K + 128 /* exact */).clone()])]));
    rt::gset(n::G_OPENER, rt::k(K + 129).clone());
    rt::gset(n::G_OPENER_TERMS, rt::k(K + 130).clone());
    rt::gset(n::G_QUESTION, rt::k(K + 131).clone());
    rt::gset(n::G_QUESTION_KIND, rt::k(K + 132).clone());
    rt::gset(n::G_THEIR_OWN, rt::b(B::frozenset, &[rt::k(K + 133).clone()], &[])?);
    rt::gset(n::G_A_RECEIPT, rt::pattern(rt::k(K + 134), &V::Int(0))?);
    rt::gset(n::G_A_JOB_ON_IT, rt::pattern(rt::k(K + 135), &V::Int(0))?);
    rt::gset(n::G_THEIR_COPY_ASKS, rt::b(B::frozenset, &[rt::k(K + 136).clone()], &[])?);
    rt::gset(n::G__they_have_it, rt::def(&SIG__they_have_it, vec![], self::_they_have_it));
    rt::gset(n::G__said, rt::def(&SIG__said, vec![], self::_said));
    rt::gset(n::G__DETERMINER, rt::pattern(rt::k(K + 137 /* \\b(my|the|our|your|this|that|a|an|his|her|their)\\s+$ */), &V::Int(0))?);
    rt::gset(n::G__the_thing_named, rt::def(&SIG__the_thing_named, vec![], self::_the_thing_named));
    rt::gset(n::G__the_thing_in_the_thread, rt::def(&SIG__the_thing_in_the_thread, vec![], self::_the_thing_in_the_thread));
    rt::gset(n::G_on_the_thing, rt::def(&SIG_on_the_thing, vec![V::Undef, V::None, V::None], self::on_the_thing));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
