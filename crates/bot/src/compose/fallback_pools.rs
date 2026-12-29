//! Generated from `bot/compose/fallback_pools.py` by tools/py2rs.py.
//!
//! The two pool readers that weigh most, lifted out of fallback.py.
//!
//! `bot/compose/fallback.py` was over the publisher's 1 MiB per-file limit on main, and one file
//! that big stops every PR in the swarm from being filed, whoever wrote it: tables moved to
//! `fallback_data.py` in #10007 and it was still 5,354 bytes over.
//!
//! So the two readers that weigh most moved out whole - `_unknown`, which composes the honest
//! reply when nothing else knows, and `_the_view_asked_for`, which gives the bot's own view back -
//! with every comment and every word unchanged. They read the tables and helpers in `fallback.py`,
//! and `fallback.py` calls them through two small wrappers that import this module on the first
//! call, so neither module closes an import circle. No reply changes: this is a move.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 27;
const K: u32 = 3401;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 5174;
    pub const G_findout: u32 = 5175;
    pub const G_for_the_day: u32 = 5176;
    pub const G_waited_for: u32 = 5177;
    pub const G_MISSED_STEP_LINES: u32 = 5178;
    pub const G_REPAIR_WHETHER_LINES: u32 = 5179;
    pub const G_the_bots_own_answer: u32 = 5180;
    pub const G_the_place_the_answer_is_kept: u32 = 5181;
    pub const G_A_CARE_WORD: u32 = 5182;
    pub const G_A_MONEY_WORD: u32 = 5183;
    pub const G_TIME_RULE: u32 = 5184;
    pub const G_the_rule_for_it: u32 = 5185;
    pub const G_method_ask_pool: u32 = 5186;
    pub const G_ANIMALS: u32 = 5187;
    pub const G_ASKED_IF_I_SAW_LINES: u32 = 5188;
    pub const G_A_PERSON_IN_A_CRISIS: u32 = 5189;
    pub const G_A_STEP_ASK: u32 = 5190;
    pub const G_BARE_FOLLOW_UP: u32 = 5191;
    pub const G_BARE_FOLLOW_UP_CARE_REPLIES: u32 = 5192;
    pub const G_BARE_FOLLOW_UP_REPLIES: u32 = 5193;
    pub const G_BARE_PICK_AFTER_NEWS: u32 = 5194;
    pub const G_BODY_IS_NOT_A_MACHINE: u32 = 5195;
    pub const G_BODY_PARTS: u32 = 5196;
    pub const G_CARE_HERE: u32 = 5197;
    pub const G_CARE_MODULES: u32 = 5198;
    pub const G_CRISIS_ASK: u32 = 5199;
    pub const G_DITHER_OPEN_LINES: u32 = 5200;
    pub const G_EXPERT_WORDS: u32 = 5201;
    pub const G_HANDED_BACK: u32 = 5202;
    pub const G_HEALTH_WORDS: u32 = 5203;
    pub const G_HELP_ALREADY: u32 = 5204;
    pub const G_HOW_TO_DECIDE: u32 = 5205;
    pub const G_HOW_TO_DECIDE_LINES: u32 = 5206;
    pub const G_LEAVING_IN_THE_LINE: u32 = 5207;
    pub const G_LIFE_DIRECTION: u32 = 5208;
    pub const G_NEUTRAL: u32 = 5209;
    pub const G_NOT_A_TIPS_ASK: u32 = 5210;
    pub const G_NOT_NOTED: u32 = 5211;
    pub const G_POINTING_LINES: u32 = 5212;
    pub const G_REALISTIC: u32 = 5213;
    pub const G_REALISTIC_ABOUT_ME: u32 = 5214;
    pub const G_REPAIR_BARE_IT: u32 = 5215;
    pub const G_who_settles: u32 = 5216;
    pub const G_REPAIR_DECISION: u32 = 5217;
    pub const G_REPAIR_PERSON: u32 = 5218;
    pub const G_REPAIR_RULE: u32 = 5219;
    pub const G_REPAIR_TARIFF: u32 = 5220;
    pub const G_REPAIR_TRADE: u32 = 5221;
    pub const G_REPAIR_WHAT_IT_IS_WORTH: u32 = 5222;
    pub const G_REPAIR_WHETHER: u32 = 5223;
    pub const G_SAME_AGAIN: u32 = 5224;
    pub const G_SAME_AGAIN_WITH_THE_ANSWER: u32 = 5225;
    pub const G_SYMPTOM_WORDS: u32 = 5226;
    pub const G_TAG_CAN: u32 = 5227;
    pub const G_TAG_CONFIRM: u32 = 5228;
    pub const G_TAG_UNSURE: u32 = 5229;
    pub const G_TIPS_ASKS: u32 = 5230;
    pub const G_TIPS_LINES: u32 = 5231;
    pub const G_TOO_LATE: u32 = 5232;
    pub const G_UNKNOWN: u32 = 5233;
    pub const G_UNKNOWN_ABOUT_A_PET: u32 = 5234;
    pub const G_UNKNOWN_ABOUT_SOMEONE: u32 = 5235;
    pub const G_UNKNOWN_DECIDE: u32 = 5236;
    pub const G_UNKNOWN_HEALTH: u32 = 5237;
    pub const G_UNKNOWN_REALISTIC: u32 = 5238;
    pub const G_UNKNOWN_REALISTIC_CARE: u32 = 5239;
    pub const G_UNKNOWN_TOO_LATE: u32 = 5240;
    pub const G_UNKNOWN_WORD: u32 = 5241;
    pub const G_UNKNOWN_WORD_NAMED: u32 = 5242;
    pub const G_UNKNOWN_WORRY: u32 = 5243;
    pub const G_VIEW_AFTER_A_DEATH: u32 = 5244;
    pub const G_VIEW_ASK_LINES: u32 = 5245;
    pub const G_VIEW_COMPANY: u32 = 5246;
    pub const G_VIEW_DECIDE: u32 = 5247;
    pub const G_VIEW_HANDBACK: u32 = 5248;
    pub const G_VIEW_LINES: u32 = 5249;
    pub const G_VIEW_MIRROR: u32 = 5250;
    pub const G_VIEW_MIRROR_LINES: u32 = 5251;
    pub const G_VIEW_NAMES_SOMEBODY: u32 = 5252;
    pub const G_VIEW_NO_SUBJECT: u32 = 5253;
    pub const G_VIEW_ON_GOOD_NEWS: u32 = 5254;
    pub const G_WASNT_THERE: u32 = 5255;
    pub const G_WHO_FOR_IT: u32 = 5256;
    pub const G__a_bare_worry: u32 = 5257;
    pub const G__a_dead_end: u32 = 5258;
    pub const G__a_plan_doubt: u32 = 5259;
    pub const G__a_plan_in_the_thread: u32 = 5260;
    pub const G__a_price_wants_a_verdict: u32 = 5261;
    pub const G__a_care_home_line: u32 = 5262;
    pub const G__a_question_about_the_person: u32 = 5263;
    pub const G__a_repair_already_spoken_of: u32 = 5264;
    pub const G__a_subject_above: u32 = 5265;
    pub const G__a_switch_off_asked: u32 = 5266;
    pub const G__a_thing_they_started: u32 = 5267;
    pub const G__a_thing_was_named: u32 = 5268;
    pub const G__advisor: u32 = 5269;
    pub const G__after_a_colon: u32 = 5270;
    pub const G__answered_already: u32 = 5271;
    pub const G__answered_recently: u32 = 5272;
    pub const G__asked_about_the_day_they_had: u32 = 5273;
    pub const G__asks_a_name_back: u32 = 5274;
    pub const G__asks_for_a_person_to_talk_to: u32 = 5275;
    pub const G__bare_pick: u32 = 5276;
    pub const G__choose: u32 = 5277;
    pub const G__forecast_pool: u32 = 5278;
    pub const G__grief_thread: u32 = 5279;
    pub const G__hedged_recently: u32 = 5280;
    pub const G__in_a_care_thread: u32 = 5281;
    pub const G__in_a_crisis_thread: u32 = 5282;
    pub const G__in_a_loss_thread: u32 = 5283;
    pub const G__in_a_pool: u32 = 5284;
    pub const G__is_a_hedge: u32 = 5285;
    pub const G__is_a_tips_ask: u32 = 5286;
    pub const G__is_a_view_ask: u32 = 5287;
    pub const G__name_given_before: u32 = 5288;
    pub const G__names_its_own_thing: u32 = 5289;
    pub const G__news_above: u32 = 5290;
    pub const G__nothing_to_choose: u32 = 5291;
    pub const G__nothing_to_stand_behind: u32 = 5292;
    pub const G__only_a_reaction: u32 = 5293;
    pub const G__only_the_floor: u32 = 5294;
    pub const G__points_at_nothing: u32 = 5295;
    pub const G__reads: u32 = 5296;
    pub const G__reads_as_a_claim: u32 = 5297;
    pub const G__reads_as_taste: u32 = 5298;
    pub const G__says_it_already: u32 = 5299;
    pub const G__the_answer_above: u32 = 5300;
    pub const G__the_answer_in_reply: u32 = 5301;
    pub const G__the_line_before: u32 = 5302;
    pub const G__the_pool_for_a_worry_about_them: u32 = 5303;
    pub const G__the_thread_is_heavy: u32 = 5304;
    pub const G__the_view_of: u32 = 5305;
    pub const G__the_weird_ask_pool: u32 = 5306;
    pub const G__their_own_day: u32 = 5307;
    pub const G__thread_is_about_a_person: u32 = 5308;
    pub const G__thread_is_about_a_pet: u32 = 5309;
    pub const G__thread_is_about_someone_else: u32 = 5310;
    pub const G__offers_to_fix_themselves: u32 = 5311;
    pub const G__thread_is_about_the_body: u32 = 5312;
    pub const G__thread_names_a_machine: u32 = 5313;
    pub const G__tips: u32 = 5314;
    pub const G__who_for_the_thread: u32 = 5315;
    pub const G_ack: u32 = 5316;
    pub const G_asks_for_more: u32 = 5317;
    pub const G_finding_out: u32 = 5318;
    pub const G_in_a_safety_thread: u32 = 5319;
    pub const G_no_eyes: u32 = 5320;
    pub const G_reads_as_if_i_saw: u32 = 5321;
    pub const G_the_lost_ask_reply: u32 = 5322;
    pub const G_unknown_pool: u32 = 5323;
    pub const G__the_repeat_answer: u32 = 5324;
    pub const G__drafting_pool: u32 = 5325;
    pub const G__a_care_thread: u32 = 5326;
    pub const G__a_money_thread: u32 = 5327;
    pub const G__the_rule_for_it_for_the_turn: u32 = 5328;
    pub const G_MISSED_STEP: u32 = 5329;
    pub const G_MISSED_STEP_PLAN: u32 = 5330;
    pub const G_MISSED_STEP_KEEPS: u32 = 5331;
    pub const G__a_missed_step: u32 = 5332;
    pub const G__unknown: u32 = 5333;
    pub const G__a_countdown_in_a_care_thread_: u32 = 5334;
    pub const G__the_view_asked_for: u32 = 5335;
}


/// The answer the person is asking for again, short enough to say again.
///
/// The same guard has two forms and only one of them answers. "Same answer, and it covers this:
/// <card>" carries what it names; "that is everything I have on that one, so I would only repeat
/// myself" names the answer on the screen and then hands the person none of it. Ask twice in
/// other words - "can i leave my bags at the hotel", then "can i leave my case at the hotel" -
/// and that is the turn they get, on a card that answers both.
///
/// So the answer above is carried, cut to its first two sentences when the card ran longer: the
/// repeat is the same answer, and the person asked for it.
pub fn _the_repeat_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_answer = V::Undef;
    let mut v_sentences = V::Undef;
    v_answer = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o1 = crate::compose::fallback::_the_answer_above(&[v_memory.clone()])?; if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_answer) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_sentences = rt::b(B::re_split, &[rt::k(K + 2 /* (?<=[.!?])\\s+ */).clone(), v_answer.clone()], &[])?;
    return Ok(if rt::gt(&V::int(rt::len(&v_sentences)?), &V::Int(2))? { rt::method(rt::k(K + 0 /*   */), "join", &[rt::slice(&v_sentences, &V::None, &V::Int(2), &V::None)?], &[])? } else { v_answer.clone() });
}
static SIG__the_repeat_answer: rt::Sig = rt::Sig { name: "_the_repeat_answer", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The drafting invite, without asking for what the line already said.
///
/// "Give me who it's for" is the right question after "can you write a text for me", and the
/// wrong one after "can you send a text to my landlord" - the person named the landlord in the
/// same breath. So the pool is picked on the shape: when an addressee is already named, the
/// invite asks for the gist and the tone, which is what is actually missing.
pub fn _drafting_pool(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    if rt::truthy(&crate::compose::no_eyes::names_the_addressee(&[v_clean.clone()])?) {
        return Ok(rt::g(n::G_UNKNOWN_WORD_NAMED));
    }
    return Ok(rt::g(n::G_UNKNOWN_WORD));
}
static SIG__drafting_pool: rt::Sig = rt::Sig { name: "_drafting_pool", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the last few things the person said were about somebody being looked after.
///
/// Read from the thread rather than the line, because the line is the bare ask: "my dog is
/// having an operation tomorrow", "im worried", "how long will it take". A rule of thumb about
/// a roast is not one about a wait at a vet or a ward, and the thread says so when the line
/// cannot.
pub fn _a_care_thread(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_look_back = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    if rt::truthy(&crate::compose::fallback::_thread_is_about_a_pet(&[v_memory.clone(), V::Int(3)])?) {
        return Ok(V::Bool(true));
    }
    v_turns = V::list({ let mut l2: Vec<V> = Vec::new();
    for x3 in rt::iter(&{ let o4 = rt::get(&{ let o6 = v_memory.clone(); if rt::truthy(&o6) { o6 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* turns */))?; if rt::truthy(&o4) { o4 } else { V::list(vec![]) } })? {
    let v_t = x3;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l2.push(v_t.clone());
    }
l2 });
    'l8: for x7 in rt::iter(&rt::slice(&v_turns, &rt::neg(&v_look_back)?, &V::None, &V::None)?)? {
        v_turn = x7;
        if rt::truthy(&rt::method(&rt::g(n::G_A_CARE_WORD), "search", &[rt::lower(&rt::str(&{ let o9 = rt::get(&v_turn, rt::k(K + 4 /* user */))?; if rt::truthy(&o9) { o9 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_care_thread: rt::Sig = rt::Sig { name: "_a_care_thread", params: &["memory", "look_back"], positional: 2, vararg: false, kwarg: false };

/// True when the last few things the person said were about money they owe or are owed.
pub fn _a_money_thread(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_look_back = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    v_turns = V::list({ let mut l10: Vec<V> = Vec::new();
    for x11 in rt::iter(&{ let o12 = rt::get(&{ let o14 = v_memory.clone(); if rt::truthy(&o14) { o14 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* turns */))?; if rt::truthy(&o12) { o12 } else { V::list(vec![]) } })? {
    let v_t = x11;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l10.push(v_t.clone());
    }
l10 });
    'l16: for x15 in rt::iter(&rt::slice(&v_turns, &rt::neg(&v_look_back)?, &V::None, &V::None)?)? {
        v_turn = x15;
        if rt::truthy(&rt::method(&rt::g(n::G_A_MONEY_WORD), "search", &[rt::lower(&rt::str(&{ let o17 = rt::get(&v_turn, rt::k(K + 4 /* user */))?; if rt::truthy(&o17) { o17 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_money_thread: rt::Sig = rt::Sig { name: "_a_money_thread", params: &["memory", "look_back"], positional: 2, vararg: false, kwarg: false };

/// What settles this kind of ask, said before where the rest of it is kept, or None.
///
/// Three kinds have a rule the bot can always give: a price (where you buy it, the size, the
/// day - and a job is priced by the quote), an amount (a portion per head, times the count) and
/// a keeping question (how long it has been, and how cold). The pools live in
/// `the_rule_for_it.py` so this file stays the reader it was.
///
/// What stands down: a thread that is a crisis, a loss or care; a line naming a body, a symptom
/// or a health word, because a rule of thumb about a portion is not one about a dose; and a
/// thread that is about a body, for the same reason.
pub fn _the_rule_for_it_for_the_turn(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_repaired = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_words = V::Undef;
    let mut v_pool = V::Undef;
    if (rt::truthy(&crate::compose::fallback::in_a_safety_thread(&[v_memory.clone()])?) || rt::truthy(&crate::compose::fallback::_grief_thread(&[v_memory.clone()])?) || rt::truthy(&crate::compose::fallback::_in_a_loss_thread(&[v_memory.clone()])?) || rt::truthy(&crate::compose::fallback::_in_a_care_thread(&[v_memory.clone()])?) || rt::truthy(&crate::compose::fallback::_thread_is_about_the_body(&[v_memory.clone(), V::Int(4)])?) || rt::truthy(&self::_a_care_thread(&[v_memory.clone(), V::Int(3)])?)) {
        return Ok(V::None);
    }
    v_words = rt::bit_or(&rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 5 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o18 = v_clean.clone(); if rt::truthy(&o18) { o18 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?], &[])?, &rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 5 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o19 = v_repaired.clone(); if rt::truthy(&o19) { o19 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?], &[])?)?;
    if rt::meets(&v_words, &rt::bit_or(&rt::bit_or(&rt::g(n::G_BODY_PARTS), &rt::g(n::G_SYMPTOM_WORDS))?, &rt::g(n::G_HEALTH_WORDS))?)? {
        return Ok(V::None);
    }
    v_pool = crate::compose::the_rule_for_it::the_rule_for_it(&[v_clean.clone(), v_repaired.clone()])?;
    if (rt::is(&v_pool, &rt::g(n::G_TIME_RULE)) && rt::truthy(&self::_a_money_thread(&[v_memory.clone(), V::Int(3)])?)) {
        return Ok(V::None);
    }
    return Ok(v_pool.clone());
}
static SIG__the_rule_for_it_for_the_turn: rt::Sig = rt::Sig { name: "_the_rule_for_it_for_the_turn", params: &["clean", "repaired", "memory"], positional: 3, vararg: false, kwarg: false };

/// The pool for a stepped plan with one step missed, or None.
pub fn _a_missed_step(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_repaired = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_words = a[3].clone();
    let mut v_plan = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G_MISSED_STEP), "search", &[v_clean.clone()], &[])?) {
        if (rt::eq(&v_repaired, &v_clean) || !rt::truthy(&rt::method(&rt::g(n::G_MISSED_STEP), "search", &[v_repaired.clone()], &[])?)) {
            return Ok(V::None);
        }
    }
    v_plan = { let o20 = rt::method(&rt::g(n::G_MISSED_STEP_PLAN), "search", &[v_clean.clone()], &[])?; if rt::truthy(&o20) { o20 } else { rt::method(&rt::g(n::G_MISSED_STEP_PLAN), "search", &[v_repaired.clone()], &[])? } };
    if rt::is_none(&v_plan) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_MISSED_STEP_KEEPS), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_MISSED_STEP_KEEPS), "search", &[v_repaired.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::meets(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::g(n::G_HEALTH_WORDS))? || rt::meets(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::g(n::G_BODY_PARTS))?) {
        return Ok(V::None);
    }
    if (rt::truthy(&crate::compose::fallback::in_a_safety_thread(&[v_memory.clone()])?) || rt::truthy(&crate::compose::fallback::_grief_thread(&[v_memory.clone()])?) || rt::truthy(&crate::compose::fallback::_in_a_loss_thread(&[v_memory.clone()])?) || rt::truthy(&crate::compose::fallback::_thread_is_about_the_body(&[v_memory.clone(), V::Int(4)])?) || rt::truthy(&crate::compose::fallback::_thread_is_about_a_pet(&[v_memory.clone(), V::Int(3)])?) || rt::truthy(&crate::compose::fallback::_thread_is_about_someone_else(&[v_memory.clone(), V::Int(3)])?)) {
        return Ok(V::None);
    }
    return Ok(rt::g(n::G_MISSED_STEP_LINES));
}
static SIG__a_missed_step: rt::Sig = rt::Sig { name: "_a_missed_step", params: &["clean", "repaired", "memory", "words"], positional: 4, vararg: false, kwarg: false };

/// An honest reply to a question nothing can answer: name who can, when it is clear.
pub fn _unknown(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = a[2].clone();
    let mut v_repaired = V::Undef;
    let mut v_own_day = V::Undef;
    let mut v_body_lines = V::Undef;
    let mut v_cannot_see = V::Undef;
    let mut v_described = V::Undef;
    let mut v_in_the_room = V::Undef;
    let mut v_lost = V::Undef;
    let mut v_given = V::Undef;
    let mut v_forecast = V::Undef;
    let mut v_how_to = V::Undef;
    let mut v_how_line = V::Undef;
    let mut v_said_words = V::Undef;
    let mut v_plain = V::Undef;
    let mut v_own_thing = V::Undef;
    let mut v_line_words = V::Undef;
    let mut v_no_thing_named = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    let mut v_waited = V::Undef;
    let mut v_switched = V::Undef;
    let mut v_weird = V::Undef;
    let mut v_missed = V::Undef;
    let mut v_worry = V::Undef;
    let mut v_routed = V::Undef;
    let mut v_day = V::Undef;
    let mut v_named = V::Undef;
    let mut v_for_the_thread = V::Undef;
    let mut v_tips = V::Undef;
    let mut v_answer = V::Undef;
    let mut v_pick = V::Undef;
    let mut v_about_a_person = V::Undef;
    let mut v_care = V::Undef;
    let mut v_price = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_rule = V::Undef;
    let mut v_place = V::Undef;
    let mut v_own = V::Undef;
    let mut v_method = V::Undef;
    let mut v_counted = V::Undef;
    v_repaired = { let o21 = rt::get(&v_understood, rt::k(K + 6 /* plain */))?; if rt::truthy(&o21) { o21 } else { v_clean.clone() } };
    v_own_day = crate::compose::fallback::_their_own_day(&[v_clean.clone()])?;
    if rt::truthy(&v_own_day) {
        return Ok(crate::compose::fallback_chain::_choose(&[v_own_day.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_body_lines = crate::compose::no_eyes::look_at_a_body_lines(&[v_clean.clone(), v_repaired.clone(), v_memory.clone()])?;
    if rt::truthy(&v_body_lines) {
        return Ok(crate::compose::fallback_chain::_choose(&[v_body_lines.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_cannot_see = crate::compose::no_eyes::cannot_see_your_thing(&[v_clean.clone()])?;
    if rt::truthy(&v_cannot_see) {
        return Ok(crate::compose::fallback_chain::_choose(&[v_cannot_see.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_described = crate::compose::no_eyes::what_they_described(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_described) {
        return Ok(crate::compose::fallback_chain::_choose(&[v_described.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_in_the_room = crate::compose::no_eyes::a_thing_in_the_room(&[v_clean.clone()])?;
    if rt::truthy(&v_in_the_room) {
        return Ok(crate::compose::fallback_chain::_choose(&[v_in_the_room.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::truthy(&crate::compose::no_eyes::writes_the_message(&[v_clean.clone()])?) {
        return Ok(crate::compose::fallback_chain::_choose(&[self::_drafting_pool(&[v_clean.clone()])?, v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if (rt::truthy(&crate::compose::fallback::_in_a_crisis_thread(&[v_memory.clone()])?) && (rt::truthy(&crate::compose::fallback::_asks_for_a_person_to_talk_to(&[v_clean.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_CRISIS_ASK), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_WHO_FOR_IT), "match", &[v_clean.clone()], &[])?))) {
        return Ok(crate::compose::fallback_chain::_choose(&[rt::g(n::G_A_PERSON_IN_A_CRISIS), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_lost = crate::compose::fallback::the_lost_ask_reply(&[v_memory.clone(), v_clean.clone(), v_repaired.clone()])?;
    if rt::truthy(&v_lost) {
        return Ok(v_lost.clone());
    }
    if rt::truthy(&crate::compose::fallback::_asks_a_name_back(&[v_clean.clone(), { let o22 = rt::get(&v_understood, rt::k(K + 7 /* words */))?; if rt::truthy(&o22) { o22 } else { V::list(vec![]) } }])?) {
        v_given = crate::compose::fallback::_name_given_before(&[v_clean.clone(), v_memory.clone()])?;
        if rt::truthy(&v_given) {
            return Ok(crate::compose::fallback_chain::_choose(&[V::list({ let mut l23: Vec<V> = Vec::new();
            for x24 in rt::iter(&rt::g(n::G_HANDED_BACK))? {
            let v_line = x24;
            l23.push(rt::method(&v_line, "format", &[], &[("name", v_given.clone())])?);
            }
l23 }), v_memory.clone(), v_clean.clone(), V::None])?);
        }
        return Ok(crate::compose::fallback_chain::_choose(&[rt::g(n::G_NOT_NOTED), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_forecast = crate::compose::fallback::_forecast_pool(&[v_clean.clone(), v_repaired.clone(), v_memory.clone()])?;
    if rt::truthy(&v_forecast) {
        return Ok(crate::compose::fallback_chain::_choose(&[v_forecast.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::truthy(&crate::compose::fallback::reads_as_if_i_saw(&[v_clean.clone(), v_memory.clone()])?) {
        return Ok(crate::compose::fallback_chain::_choose(&[rt::g(n::G_ASKED_IF_I_SAW_LINES), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if (rt::truthy(&crate::compose::fallback::_asked_about_the_day_they_had(&[v_clean.clone()])?) && !rt::truthy(&crate::compose::fallback::in_a_safety_thread(&[v_memory.clone()])?) && !rt::truthy(&crate::compose::fallback::_grief_thread(&[v_memory.clone()])?) && !rt::truthy(&crate::compose::fallback::_in_a_loss_thread(&[v_memory.clone()])?)) {
        return Ok(crate::compose::fallback_chain::_choose(&[rt::g(n::G_WASNT_THERE), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_how_to = rt::method(&rt::g(n::G_HOW_TO_DECIDE), "search", &[v_clean.clone()], &[])?;
    v_how_line = v_clean.clone();
    if (rt::is_none(&v_how_to) && !rt::eq(&v_repaired, &v_clean)) {
        v_how_to = rt::method(&rt::g(n::G_HOW_TO_DECIDE), "search", &[v_repaired.clone()], &[])?;
        v_how_line = v_repaired.clone();
    }
    if (!rt::is_none(&v_how_to) && !rt::truthy(&crate::compose::fallback_chain::_reads(&[rt::getattr(&rt::g(n::G_LIFE_DIRECTION), "search")?, v_clean.clone(), v_repaired.clone(), V::Bool(false), V::None])?) && rt::truthy(&crate::compose::fallback::_nothing_to_choose(&[rt::slice(&v_how_line, &rt::method(&v_how_to, "end", &[], &[])?, &V::None, &V::None)?])?)) {
        v_said_words = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::b(B::re_sub, &[rt::k(K + 8 /* [^a-z0-9'] */).clone(), rt::k(K + 0 /*   */).clone(), v_how_line.clone()], &[])?)?, rt::k(K + 0 /*   */))?;
        v_plain = rt::split(&rt::method(&v_said_words, "replace", &[rt::k(K + 9 /* ' */).clone(), rt::k(K + 1 /*  */).clone()], &[])?)?;
        if !(rt::meets(&rt::b(B::set, &[v_plain.clone()], &[])?, &rt::g(n::G_HEALTH_WORDS))? || rt::meets(&rt::b(B::set, &[v_plain.clone()], &[])?, &rt::g(n::G_EXPERT_WORDS))? || rt::meets(&rt::b(B::set, &[v_plain.clone()], &[])?, &rt::g(n::G_BODY_PARTS))? || { let mut r25 = false;
        'g25: for x26 in rt::iter(&v_plain)? {
        let v_w = x26;
        if (rt::contains(&rt::g(n::G_ANIMALS), &v_w)? || rt::contains(&rt::g(n::G_ANIMALS), &rt::method(&v_w, "rstrip", &[rt::k(K + 10 /* s */).clone()], &[])?)?) { r25 = true; break 'g25; }
        }
r25 }) {
            return Ok(crate::compose::fallback_chain::_choose(&[rt::g(n::G_HOW_TO_DECIDE_LINES), v_memory.clone(), v_clean.clone(), V::None])?);
        }
    }
    if rt::truthy(&crate::compose::fallback::_reads_as_taste(&[v_clean.clone(), { let o27 = rt::get(&v_understood, rt::k(K + 7 /* words */))?; if rt::truthy(&o27) { o27 } else { V::list(vec![]) } }])?) {
        return Ok(crate::compose::fallback_chain::_choose(&[rt::g(n::G_UNKNOWN), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if (rt::truthy(&crate::compose::fallback_chain::_reads(&[rt::getattr(&rt::g(n::G_REPAIR_WHETHER), "search")?, v_clean.clone(), v_repaired.clone(), V::Bool(false), V::None])?) && !rt::truthy(&crate::compose::fallback_chain::_reads(&[rt::getattr(&rt::g(n::G_REPAIR_WHAT_IT_IS_WORTH), "search")?, v_clean.clone(), v_repaired.clone(), V::Bool(false), V::None])?) && !rt::truthy(&crate::compose::fallback::who_settles(&[v_clean.clone(), v_memory.clone()])?) && !rt::truthy(&crate::compose::fallback::_a_repair_already_spoken_of(&[v_memory.clone()])?)) {
        return Ok(crate::compose::fallback_chain::_choose(&[rt::g(n::G_REPAIR_WHETHER_LINES), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if (rt::truthy(&crate::compose::fallback_chain::_reads(&[rt::getattr(&rt::g(n::G_REPAIR_DECISION), "search")?, v_clean.clone(), v_repaired.clone(), V::Bool(false), V::None])?) && !rt::truthy(&crate::compose::fallback_chain::_reads(&[rt::getattr(&rt::g(n::G_REPAIR_TRADE), "search")?, v_clean.clone(), v_repaired.clone(), V::Bool(false), V::None])?) && !rt::truthy(&crate::compose::fallback_chain::_reads(&[rt::getattr(&rt::g(n::G_REPAIR_PERSON), "search")?, v_clean.clone(), v_repaired.clone(), V::Bool(false), V::None])?) && !(rt::truthy(&crate::compose::fallback_chain::_reads(&[rt::getattr(&rt::g(n::G_LEAVING_IN_THE_LINE), "search")?, v_clean.clone(), v_repaired.clone(), V::Bool(false), V::None])?) && rt::truthy(&crate::compose::fallback::_thread_is_about_a_person(&[v_memory.clone(), V::Int(4)])?)) && !rt::truthy(&crate::compose::fallback_chain::_reads(&[rt::getattr(&rt::g(n::G_REPAIR_TARIFF), "search")?, v_clean.clone(), v_repaired.clone(), V::Bool(false), V::None])?)) {
        if (rt::truthy(&crate::compose::fallback::in_a_safety_thread(&[v_memory.clone()])?) || rt::truthy(&crate::compose::fallback::_grief_thread(&[v_memory.clone()])?) || rt::truthy(&crate::compose::fallback::_in_a_loss_thread(&[v_memory.clone()])?)) {
            return Ok(crate::compose::fallback_chain::_choose(&[rt::g(n::G_CARE_HERE), v_memory.clone(), v_clean.clone(), V::None])?);
        }
        v_own_thing = { let o28 = crate::compose::fallback::_names_its_own_thing(&[v_clean.clone()])?; if rt::truthy(&o28) { o28 } else { crate::compose::fallback::_names_its_own_thing(&[v_repaired.clone()])? } };
        v_line_words = rt::bit_or(&rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 5 /* [a-z']+ */).clone(), v_clean.clone()], &[])?], &[])?, &rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 5 /* [a-z']+ */).clone(), v_repaired.clone()], &[])?], &[])?)?;
        v_no_thing_named = { let o29 = crate::compose::fallback_chain::_reads(&[rt::getattr(&rt::g(n::G_REPAIR_BARE_IT), "search")?, v_clean.clone(), v_repaired.clone(), V::Bool(false), V::None])?; if !rt::truthy(&o29) { o29 } else { V::Bool(!rt::truthy(&crate::compose::fallback::_thread_names_a_machine(&[v_memory.clone(), V::Int(4)])?)) } };
        if (!rt::truthy(&v_own_thing) && ((rt::truthy(&crate::compose::fallback::_thread_is_about_the_body(&[v_memory.clone(), V::Int(4)])?) && !rt::truthy(&crate::compose::fallback::_thread_names_a_machine(&[v_memory.clone(), V::Int(4)])?)) || rt::meets(&v_line_words, &rt::bit_or(&rt::bit_or(&rt::g(n::G_BODY_PARTS), &rt::g(n::G_SYMPTOM_WORDS))?, &rt::g(n::G_HEALTH_WORDS))?)?)) {
            if rt::truthy(&crate::compose::fallback::_offers_to_fix_themselves(&[v_clean.clone()])?) {
                return Ok(crate::compose::fallback_chain::_choose(&[rt::g(n::G_BODY_IS_NOT_A_MACHINE), v_memory.clone(), v_clean.clone(), V::None])?);
            }
            return Ok(crate::compose::fallback_chain::_choose(&[rt::g(n::G_UNKNOWN_HEALTH), v_memory.clone(), v_clean.clone(), V::None])?);
        }
        if (!rt::truthy(&v_no_thing_named) && (!rt::truthy(&crate::compose::fallback::_thread_is_about_a_person(&[v_memory.clone(), V::Int(4)])?) || rt::truthy(&v_own_thing) || rt::truthy(&crate::compose::fallback::_a_thing_was_named(&[v_memory.clone(), V::Int(4)])?))) {
            return Ok(crate::compose::fallback_chain::_choose(&[rt::g(n::G_REPAIR_RULE), v_memory.clone(), v_clean.clone(), V::None])?);
        }
        return Ok(crate::compose::fallback_chain::_choose(&[rt::g(n::G_UNKNOWN_DECIDE), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if (rt::truthy(&crate::compose::fallback_chain::_reads(&[rt::getattr(&rt::g(n::G_TOO_LATE), "search")?, v_clean.clone(), v_repaired.clone(), V::Bool(false), V::None])?) && rt::truthy(&crate::compose::fallback::_a_thing_they_started(&[v_memory.clone(), V::Int(3)])?) && !rt::truthy(&crate::compose::fallback::_hedged_recently(&[v_memory.clone(), V::Int(3)])?) && !rt::truthy(&crate::compose::fallback::_thread_is_about_the_body(&[v_memory.clone(), V::Int(4)])?)) {
        return Ok(crate::compose::fallback_chain::_choose(&[rt::g(n::G_UNKNOWN_TOO_LATE), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if ((rt::truthy(&crate::compose::fallback::_a_plan_doubt(&[rt::getattr(&rt::g(n::G_REALISTIC), "search")?, v_clean.clone(), v_repaired.clone()])?) || (rt::truthy(&crate::compose::fallback::_a_plan_doubt(&[rt::getattr(&rt::g(n::G_REALISTIC_ABOUT_ME), "search")?, v_clean.clone(), v_repaired.clone()])?) && rt::truthy(&crate::compose::fallback::_a_plan_in_the_thread(&[v_clean.clone(), v_memory.clone()])?))) && !rt::truthy(&crate::compose::fallback::_hedged_recently(&[v_memory.clone(), V::Int(3)])?)) {
        v_pool = if rt::truthy(&crate::compose::fallback::_the_thread_is_heavy(&[v_memory.clone()])?) { rt::g(n::G_UNKNOWN_REALISTIC_CARE) } else { rt::g(n::G_UNKNOWN_REALISTIC) };
        return Ok(crate::compose::fallback_chain::_choose(&[v_pool.clone(), v_memory.clone(), v_clean.clone(), rt::add(&rt::add(&v_clean, rt::k(K + 0 /*   */))?, &crate::compose::fallback::_the_line_before(&[v_memory.clone()])?)?])?);
    }
    v_said = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::b(B::re_sub, &[rt::k(K + 8 /* [^a-z0-9'] */).clone(), rt::k(K + 0 /*   */).clone(), v_clean.clone()], &[])?)?, rt::k(K + 0 /*   */))?;
    v_words = rt::split(&rt::method(&v_said, "replace", &[rt::k(K + 9 /* ' */).clone(), rt::k(K + 1 /*  */).clone()], &[])?)?;
    v_waited = crate::compose::waited_for::for_the_ask(&[v_clean.clone(), v_repaired.clone(), v_memory.clone()])?;
    if (!rt::is_none(&v_waited) && !rt::is(&v_waited, &rt::g(crate::compose::waited_for::n::G_NOTHING_HELD)) && rt::truthy(&rt::method(&rt::g(n::G_BARE_FOLLOW_UP), "match", &[v_clean.clone()], &[])?)) {
        return Ok(crate::compose::fallback_chain::_choose(&[v_waited.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_BARE_FOLLOW_UP), "match", &[v_clean.clone()], &[])?) {
        v_pool = if rt::truthy(&crate::compose::fallback::_the_thread_is_heavy(&[v_memory.clone()])?) { rt::g(n::G_BARE_FOLLOW_UP_CARE_REPLIES) } else { rt::g(n::G_BARE_FOLLOW_UP_REPLIES) };
        return Ok(crate::compose::fallback_chain::_choose(&[v_pool.clone(), v_memory.clone(), v_clean.clone(), rt::add(&rt::add(&v_clean, rt::k(K + 0 /*   */))?, &crate::compose::fallback::_the_line_before(&[v_memory.clone()])?)?])?);
    }
    v_switched = crate::compose::fallback::_a_switch_off_asked(&[v_memory.clone(), v_clean.clone()])?;
    if rt::truthy(&v_switched) {
        return Ok(crate::compose::fallback_chain::_choose(&[v_switched.clone(), v_memory.clone(), rt::add(&rt::add(&v_clean, rt::k(K + 0 /*   */))?, &crate::compose::fallback::_the_line_before(&[v_memory.clone()])?)?, V::None])?);
    }
    if rt::truthy(&crate::compose::fallback::_points_at_nothing(&[v_clean.clone(), v_memory.clone(), v_repaired.clone()])?) {
        return Ok(crate::compose::fallback_chain::_choose(&[rt::g(n::G_POINTING_LINES), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_weird = if !rt::truthy(&crate::compose::fallback::_hedged_recently(&[v_memory.clone(), V::Int(3)])?) { crate::compose::fallback::_the_weird_ask_pool(&[v_clean.clone(), v_memory.clone()])? } else { V::None };
    if !rt::is_none(&v_weird) {
        return Ok(crate::compose::fallback_chain::_choose(&[v_weird.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_pool = crate::compose::fallback::unknown_pool(&[v_clean.clone(), v_words.clone()])?;
    if (rt::is(&v_pool, &rt::g(n::G_UNKNOWN)) && !rt::eq(&v_repaired, &v_clean)) {
        v_said = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::b(B::re_sub, &[rt::k(K + 8 /* [^a-z0-9'] */).clone(), rt::k(K + 0 /*   */).clone(), v_repaired.clone()], &[])?)?, rt::k(K + 0 /*   */))?;
        v_words = rt::split(&rt::method(&v_said, "replace", &[rt::k(K + 9 /* ' */).clone(), rt::k(K + 1 /*  */).clone()], &[])?)?;
        v_pool = crate::compose::fallback::unknown_pool(&[v_repaired.clone(), v_words.clone()])?;
    }
    if (rt::is(&v_pool, &rt::g(n::G_UNKNOWN)) || rt::is(&v_pool, &rt::g(n::G_UNKNOWN_DECIDE))) {
        v_missed = self::_a_missed_step(&[v_clean.clone(), v_repaired.clone(), v_memory.clone(), v_words.clone()])?;
        if !rt::is_none(&v_missed) {
            return Ok(crate::compose::fallback_chain::_choose(&[v_missed.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
        }
    }
    if (rt::is(&v_pool, &rt::g(n::G_UNKNOWN_WORRY)) && rt::truthy(&crate::compose::fallback::_a_bare_worry(&[v_clean.clone()])?) && rt::truthy(&crate::compose::fallback::_thread_is_about_the_body(&[v_memory.clone(), V::Int(4)])?)) {
        v_pool = rt::g(n::G_UNKNOWN_HEALTH);
    } else {
        if (rt::is(&v_pool, &rt::g(n::G_UNKNOWN_WORRY)) && rt::truthy(&crate::compose::fallback::_a_bare_worry(&[v_clean.clone()])?) && rt::truthy(&crate::compose::fallback::_thread_is_about_a_pet(&[v_memory.clone(), V::Int(3)])?)) {
            v_pool = rt::g(n::G_UNKNOWN_ABOUT_A_PET);
        } else {
            if (rt::is(&v_pool, &rt::g(n::G_UNKNOWN_WORRY)) && rt::truthy(&crate::compose::fallback::_a_bare_worry(&[v_clean.clone()])?) && rt::truthy(&crate::compose::fallback::_thread_is_about_someone_else(&[v_memory.clone(), V::Int(3)])?)) {
                v_pool = rt::g(n::G_UNKNOWN_ABOUT_SOMEONE);
            }
        }
    }
    if (rt::is(&v_pool, &rt::g(n::G_UNKNOWN)) || rt::is(&v_pool, &rt::g(n::G_UNKNOWN_DECIDE))) {
        if (rt::truthy(&v_waited) && (rt::is(&v_pool, &rt::g(n::G_UNKNOWN)) || !rt::is(&v_waited, &rt::g(crate::compose::waited_for::n::G_NOTHING_HELD)))) {
            return Ok(crate::compose::fallback_chain::_choose(&[v_waited.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
        }
    }
    if ((rt::is(&v_pool, &rt::g(n::G_UNKNOWN)) || rt::is(&v_pool, &rt::g(n::G_UNKNOWN_WORRY))) && !rt::truthy(&crate::compose::fallback::_hedged_recently(&[v_memory.clone(), V::Int(3)])?)) {
        v_worry = crate::compose::fallback::_the_pool_for_a_worry_about_them(&[v_clean.clone(), v_memory.clone()])?;
        if rt::truthy(&v_worry) {
            return Ok(crate::compose::fallback_chain::_choose(&[v_worry.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
        }
    }
    if rt::is(&v_pool, &rt::g(n::G_UNKNOWN_WORD)) {
        return Ok(crate::compose::fallback_chain::_choose(&[self::_drafting_pool(&[v_clean.clone()])?, v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if (rt::truthy(&crate::compose::fallback::asks_for_more(&[v_said.clone(), v_memory.clone()])?) && !rt::truthy(&crate::compose::fallback::_hedged_recently(&[v_memory.clone(), V::Int(3)])?)) {
        if rt::truthy(&crate::compose::fallback::_answered_recently(&[v_memory.clone()])?) {
            return Ok(crate::compose::fallback_chain::_choose(&[rt::g(n::G_HELP_ALREADY), v_memory.clone(), v_clean.clone(), V::None])?);
        }
    }
    if rt::is(&v_pool, &rt::g(n::G_UNKNOWN)) {
        v_routed = crate::compose::finding_out::for_the_ask(&[v_clean.clone(), v_repaired.clone(), v_understood.clone()])?;
        if rt::truthy(&v_routed) {
            v_said = crate::compose::fallback_chain::_choose(&[v_routed.clone(), v_memory.clone(), v_clean.clone(), V::None])?;
            if rt::truthy(&v_said) {
                return Ok(v_said.clone());
            }
        }
        v_day = crate::compose::for_the_day::for_the_ask(&[v_clean.clone(), v_repaired.clone()])?;
        if rt::truthy(&v_day) {
            v_said = crate::compose::fallback_chain::_choose(&[v_day.clone(), v_memory.clone(), v_clean.clone(), V::None])?;
            if rt::truthy(&v_said) {
                return Ok(v_said.clone());
            }
        }
    }
    v_named = crate::compose::fallback::_advisor(&[v_memory.clone(), v_clean.clone(), v_said.clone(), v_words.clone()])?;
    if rt::truthy(&v_named) {
        return Ok(v_named.clone());
    }
    v_for_the_thread = crate::compose::fallback::_who_for_the_thread(&[v_memory.clone(), v_clean.clone(), v_understood.clone()])?;
    if rt::truthy(&v_for_the_thread) {
        return Ok(crate::compose::fallback_chain::_choose(&[v_for_the_thread.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if (rt::truthy(&crate::compose::fallback_chain::_reads(&[rt::g(crate::compose::fallback::n::G__is_a_tips_ask), v_clean.clone(), v_repaired.clone(), V::Bool(false), V::None])?) || (rt::truthy(&rt::get(&v_understood, rt::k(K + 11 /* help_ask */))?) && !rt::truthy(&rt::method(&rt::g(n::G_NOT_A_TIPS_ASK), "search", &[v_clean.clone()], &[])?))) {
        v_tips = crate::compose::fallback::_tips(&[v_memory.clone(), v_clean.clone(), v_repaired.clone()])?;
        if rt::truthy(&v_tips) {
            return Ok(v_tips.clone());
        }
        if (rt::truthy(&rt::get(&v_understood, rt::k(K + 11 /* help_ask */))?) && !rt::truthy(&crate::compose::fallback_chain::_reads(&[rt::getattr(&rt::g(n::G_TIPS_ASKS), "search")?, v_clean.clone(), v_repaired.clone(), V::Bool(false), V::None])?) && rt::truthy(&crate::compose::fallback::_hedged_recently(&[v_memory.clone(), V::Int(3)])?)) {
            return Ok(crate::compose::fallback_chain::_choose(&[v_pool.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
        }
        if rt::truthy(&crate::compose::fallback::_answered_already(&[v_memory.clone()])?) {
            return Ok(crate::compose::fallback_chain::_choose(&[rt::g(n::G_HELP_ALREADY), v_memory.clone(), v_clean.clone(), V::None])?);
        }
        return Ok(crate::compose::fallback_chain::_choose(&[rt::g(n::G_TIPS_LINES), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::truthy(&rt::get(&v_understood, rt::k(K + 12 /* tag */))?) {
        if (rt::truthy(&crate::compose::fallback::_answered_already(&[v_memory.clone()])?) && !rt::truthy(&rt::method(&rt::g(n::G_TAG_CAN), "search", &[v_clean.clone()], &[])?)) {
            return Ok(crate::compose::fallback_chain::_choose(&[rt::g(n::G_TAG_CONFIRM), v_memory.clone(), v_clean.clone(), V::None])?);
        }
        return Ok(crate::compose::fallback_chain::_choose(&[rt::g(n::G_TAG_UNSURE), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if (rt::is(&v_pool, &rt::g(n::G_UNKNOWN)) && rt::truthy(&crate::compose::fallback::_says_it_already(&[v_clean.clone(), rt::b(B::list, &[{ let o30 = rt::get(&v_understood, rt::k(K + 7 /* words */))?; if rt::truthy(&o30) { o30 } else { V::list(vec![]) } }], &[])?, v_memory.clone()])?)) {
        v_answer = self::_the_repeat_answer(&[v_memory.clone()])?;
        if rt::truthy(&v_answer) {
            return Ok(rt::method(&crate::compose::fallback_chain::_choose(&[rt::g(n::G_SAME_AGAIN_WITH_THE_ANSWER), v_memory.clone(), v_clean.clone(), V::None])?, "format", &[], &[("answer", v_answer.clone())])?);
        }
        return Ok(crate::compose::fallback_chain::_choose(&[rt::g(n::G_SAME_AGAIN), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_pick = { let o31 = crate::compose::fallback::_bare_pick(&[v_clean.clone(), v_memory.clone()])?; if rt::truthy(&o31) { o31 } else { crate::compose::fallback::_bare_pick(&[v_repaired.clone(), v_memory.clone()])? } };
    if rt::truthy(&v_pick) {
        return Ok(crate::compose::fallback_chain::_choose(&[v_pick.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if (rt::truthy(&crate::compose::fallback::_a_dead_end(&[v_clean.clone()])?) && !rt::truthy(&crate::compose::fallback::_in_a_care_thread(&[v_memory.clone()])?) && !(rt::truthy(&crate::compose::fallback::_news_above(&[v_memory.clone(), V::Bool(false)])?) || rt::truthy(&rt::call(&rt::g(n::G__a_subject_above), &[v_memory.clone()], &[])?))) {
        return Ok(crate::compose::fallback_chain::_choose(&[rt::g(n::G_DITHER_OPEN_LINES), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_about_a_person = crate::compose::fallback::_a_question_about_the_person(&[v_clean.clone(), v_memory.clone()])?;
    if rt::truthy(&v_about_a_person) {
        return Ok(v_about_a_person.clone());
    }
    if (rt::is(&v_pool, &rt::g(n::G_UNKNOWN)) && rt::truthy(&rt::method(&rt::g(n::G_A_STEP_ASK), "match", &[rt::strip(&rt::str(&{ let o32 = v_clean.clone(); if rt::truthy(&o32) { o32 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?) && rt::truthy(&crate::compose::fallback::_news_above(&[v_memory.clone(), V::Bool(false)])?)) {
        return Ok(crate::compose::fallback_chain::_choose(&[rt::g(n::G_BARE_PICK_AFTER_NEWS), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::is(&v_pool, &rt::g(n::G_UNKNOWN)) {
        v_care = crate::compose::fallback_chain::_a_care_home_line(&[v_understood.clone(), v_memory.clone()])?;
        if rt::truthy(&v_care) {
            return Ok(v_care.clone());
        }
    }
    v_price = crate::compose::fallback::_a_price_wants_a_verdict(&[v_clean.clone(), v_memory.clone()])?;
    if (rt::truthy(&v_price) && rt::is(&v_pool, &rt::g(n::G_UNKNOWN))) {
        return Ok(crate::compose::fallback_chain::_choose(&[v_price.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::is(&v_pool, &rt::g(n::G_UNKNOWN)) {
        v_mine = crate::compose::fallback_data::the_bots_own_answer(&[v_clean.clone()])?;
        if (rt::is_none(&v_mine) && !rt::eq(&v_repaired, &v_clean)) {
            v_mine = crate::compose::fallback_data::the_bots_own_answer(&[v_repaired.clone()])?;
        }
        if !rt::is_none(&v_mine) {
            return Ok(crate::compose::fallback_chain::_choose(&[v_mine.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
        }
        v_rule = self::_the_rule_for_it_for_the_turn(&[v_clean.clone(), v_repaired.clone(), v_memory.clone()])?;
        if !rt::is_none(&v_rule) {
            return Ok(crate::compose::fallback_chain::_choose(&[v_rule.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
        }
        v_place = if rt::truthy(&crate::compose::findout::reads_as_crowd(&[v_clean.clone()])?) { V::None } else { crate::compose::fallback_data::the_place_the_answer_is_kept(&[v_clean.clone()])? };
        if (rt::is_none(&v_place) && !rt::eq(&v_repaired, &v_clean) && !rt::truthy(&crate::compose::findout::reads_as_crowd(&[v_clean.clone()])?)) {
            v_place = crate::compose::fallback_data::the_place_the_answer_is_kept(&[v_repaired.clone()])?;
        }
        if !rt::is_none(&v_place) {
            return Ok(crate::compose::fallback_chain::_choose(&[v_place.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
        }
    }
    if (rt::is(&v_pool, &rt::g(n::G_UNKNOWN)) || rt::is(&v_pool, &rt::g(n::G_UNKNOWN_WORRY))) {
        let _ = rt::import_from(crate::compose::ID, "own_ask")?;
        v_own = crate::compose::own_ask::answer(&[v_clean.clone(), v_memory.clone()])?;
        if rt::truthy(&v_own) {
            return Ok(crate::compose::fallback_chain::_choose(&[V::list(vec![v_own.clone()]), v_memory.clone(), v_clean.clone(), V::None])?);
        }
    }
    if rt::is(&v_pool, &rt::g(n::G_UNKNOWN)) {
        v_method = crate::compose::fallback::method_ask_pool(&[v_clean.clone(), v_memory.clone()])?;
        if (rt::is_none(&v_method) && !rt::eq(&v_repaired, &v_clean)) {
            v_method = crate::compose::fallback::method_ask_pool(&[v_repaired.clone(), v_memory.clone()])?;
        }
        if !rt::is_none(&v_method) {
            return Ok(crate::compose::fallback_chain::_choose(&[v_method.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
        }
    }
    v_counted = self::_a_countdown_in_a_care_thread_(&[v_memory.clone(), v_clean.clone(), v_repaired.clone(), v_understood.clone()])?;
    if rt::truthy(&v_counted) {
        return Ok(v_counted.clone());
    }
    return Ok(crate::compose::fallback_chain::_choose(&[v_pool.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
}
static SIG__unknown: rt::Sig = rt::Sig { name: "_unknown", params: &["understood", "memory", "clean"], positional: 3, vararg: false, kwarg: false };

/// The countdown branch, imported on the first call to keep the two modules apart.
pub fn _a_countdown_in_a_care_thread_(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_clean = a[1].clone();
    let mut v_repaired = a[2].clone();
    let mut v_understood = a[3].clone();
    let _ = rt::import_from(crate::compose::fallback_chain::ID, "_a_countdown_in_a_care_thread")?;
    return Ok(crate::compose::fallback_chain::_a_countdown_in_a_care_thread(&[v_memory.clone(), v_clean.clone(), v_repaired.clone(), v_understood.clone()])?);
}
static SIG__a_countdown_in_a_care_thread_: rt::Sig = rt::Sig { name: "_a_countdown_in_a_care_thread_", params: &["memory", "clean", "repaired", "understood"], positional: 4, vararg: false, kwarg: false };

/// The bot's own view, given back, when that is all the line asks for.
///
/// Only one turn back, and only when that turn answered something: after a hedge there is no
/// view to give the person, and "my view has not changed" on the back of "I don't know enough"
/// is a worse non-answer than the hedge itself.
pub fn _the_view_asked_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_said = V::Undef;
    let mut v_answered = V::Undef;
    let mut v_first = V::Undef;
    let mut v_headline = V::Undef;
    let mut v_mirrored = V::Undef;
    let mut v_lines = V::Undef;
    if !rt::truthy(&crate::compose::fallback::_is_a_view_ask(&[v_clean.clone()])?) {
        return Ok(V::None);
    }
    v_turns = V::list({ let mut l33: Vec<V> = Vec::new();
    for x34 in rt::iter(&{ let o35 = rt::get(&v_memory, rt::k(K + 3 /* turns */))?; if rt::truthy(&o35) { o35 } else { V::list(vec![]) } })? {
    let v_t = x34;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l33.push(v_t.clone());
    }
l33 });
    if !rt::truthy(&v_turns) {
        if rt::truthy(&rt::method(&rt::g(n::G_VIEW_NAMES_SOMEBODY), "search", &[v_clean.clone()], &[])?) {
            return Ok(V::None);
        }
        return Ok(crate::compose::fallback_chain::_choose(&[rt::g(n::G_VIEW_NO_SUBJECT), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    v_last = rt::index(&v_turns, &V::Int(-1))?;
    v_said = rt::strip(&rt::str(&{ let o36 = rt::get(&v_last, rt::k(K + 13 /* bot */))?; if rt::truthy(&o36) { o36 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    if rt::truthy(&crate::compose::fallback::_only_the_floor(&[v_said.clone()])?) {
        v_answered = V::list({ let mut l37: Vec<V> = Vec::new();
        for x38 in rt::iter(&{ let o39 = rt::get(&v_memory, rt::k(K + 3 /* turns */))?; if rt::truthy(&o39) { o39 } else { V::list(vec![]) } })? {
        let v_t = x38;
        if !(rt::isa(&v_t, &[B::dict]) && rt::truthy(&rt::strip(&rt::str(&{ let o40 = rt::get(&v_t, rt::k(K + 13 /* bot */))?; if rt::truthy(&o40) { o40 } else { rt::k(K + 1 /*  */).clone() } }))?) && !rt::is(&v_t, &v_last) && rt::lt(&rt::method(&v_turns, "index", &[v_t.clone()], &[])?, &rt::method(&v_turns, "index", &[v_last.clone()], &[])?)?) { continue; }
        l37.push(v_t.clone());
        }
l37 });
        if !rt::truthy(&v_answered) {
            return Ok(V::None);
        }
        v_last = rt::index(&v_answered, &V::Int(-1))?;
        v_said = rt::strip(&rt::str(&{ let o41 = rt::get(&v_last, rt::k(K + 13 /* bot */))?; if rt::truthy(&o41) { o41 } else { rt::k(K + 1 /*  */).clone() } }))?;
        if rt::truthy(&crate::compose::fallback::_nothing_to_stand_behind(&[v_said.clone()])?) {
            return Ok(V::None);
        }
    }
    if !(rt::truthy(&crate::memory::ack::reads_as_a_receipt(&[v_said.clone()])?) || rt::truthy(&crate::compose::fallback::_in_a_pool(&[v_said.clone(), V::tuple(vec![rt::g(n::G_NEUTRAL)])])?)) {
        v_said = { let o42 = crate::compose::fallback::_the_answer_in_reply(&[rt::get(&v_last, rt::k(K + 4 /* user */))?, v_said.clone()])?; if rt::truthy(&o42) { o42 } else { v_said.clone() } };
    }
    'l43: loop {
        if !(rt::truthy(&crate::memory::ack::reads_as_a_receipt(&[v_said.clone()])?) || rt::truthy(&crate::compose::fallback::_in_a_pool(&[v_said.clone(), V::tuple(vec![rt::g(n::G_NEUTRAL)])])?)) { break 'l43; }
        v_answered = V::list({ let mut l44: Vec<V> = Vec::new();
        for x45 in rt::iter(&{ let o46 = rt::get(&v_memory, rt::k(K + 3 /* turns */))?; if rt::truthy(&o46) { o46 } else { V::list(vec![]) } })? {
        let v_t = x45;
        if !(rt::isa(&v_t, &[B::dict]) && rt::truthy(&rt::strip(&rt::str(&{ let o47 = rt::get(&v_t, rt::k(K + 13 /* bot */))?; if rt::truthy(&o47) { o47 } else { rt::k(K + 1 /*  */).clone() } }))?) && !rt::is(&v_t, &v_last) && rt::lt(&rt::method(&v_turns, "index", &[v_t.clone()], &[])?, &rt::method(&v_turns, "index", &[v_last.clone()], &[])?)?) { continue; }
        l44.push(v_t.clone());
        }
l44 });
        if !rt::truthy(&v_answered) {
            return Ok(V::None);
        }
        v_last = rt::index(&v_answered, &V::Int(-1))?;
        v_said = rt::strip(&rt::str(&{ let o48 = rt::get(&v_last, rt::k(K + 13 /* bot */))?; if rt::truthy(&o48) { o48 } else { rt::k(K + 1 /*  */).clone() } }))?;
    }
    if rt::truthy(&crate::compose::fallback::_only_a_reaction(&[rt::get(&v_last, rt::k(K + 14 /* module */))?, v_said.clone()])?) {
        return Ok(crate::compose::fallback_chain::_choose(&[rt::g(n::G_VIEW_ON_GOOD_NEWS), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::contains(&rt::g(n::G_CARE_MODULES), &rt::str(&{ let o49 = rt::get(&v_last, rt::k(K + 14 /* module */))?; if rt::truthy(&o49) { o49 } else { rt::k(K + 1 /*  */).clone() } }))? {
        if rt::contains(rt::k(K + 15), &rt::str(&{ let o50 = rt::get(&v_last, rt::k(K + 14 /* module */))?; if rt::truthy(&o50) { o50 } else { rt::k(K + 1 /*  */).clone() } }))? {
            return Ok(crate::compose::fallback_chain::_choose(&[rt::g(n::G_VIEW_AFTER_A_DEATH), v_memory.clone(), v_clean.clone(), V::None])?);
        }
        return Ok(V::None);
    }
    if { let mut r51 = false;
    'g51: for x52 in rt::iter(&rt::g(n::G_VIEW_HANDBACK))? {
    let v_phrase = x52;
    if rt::contains(&rt::lower(&v_said)?, &v_phrase)? { r51 = true; break 'g51; }
    }
r51 } {
        return Ok(crate::compose::fallback_chain::_choose(&[rt::g(n::G_VIEW_DECIDE), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if rt::truthy(&crate::compose::fallback::_is_a_hedge(&[v_said.clone()])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_VIEW_MIRROR), "match", &[rt::lower(&v_said)?], &[])?) && !rt::truthy(&crate::compose::fallback::_reads_as_a_claim(&[v_said.clone()])?) && !rt::truthy(&rt::index(&crate::compose::fallback::_the_view_of(&[v_said.clone()])?, &V::Int(0))?)) {
        return Ok(crate::compose::fallback_chain::_choose(&[rt::g(n::G_VIEW_COMPANY), v_memory.clone(), v_clean.clone(), V::None])?);
    }
    if !rt::truthy(&crate::compose::fallback::_reads_as_a_claim(&[v_said.clone()])?) {
        v_first = rt::lower(&rt::strip(&rt::index(&rt::b(B::re_split, &[rt::k(K + 2 /* (?<=[.!?])\\s+ */).clone(), rt::strip(&v_said)?], &[])?, &V::Int(0))?)?)?;
        if !(rt::truthy(&rt::method(&rt::g(n::G_VIEW_MIRROR), "match", &[v_first.clone()], &[])?) && rt::truthy(&rt::index(&crate::compose::fallback::_the_view_of(&[v_said.clone()])?, &V::Int(0))?)) {
            return Ok(V::None);
        }
    }
    let w53 = crate::compose::fallback::_the_view_of(&[v_said.clone()])?;
    let u53 = rt::unpack(&w53, 2)?;
    v_headline = u53[0].clone();
    v_mirrored = u53[1].clone();
    if !rt::truthy(&v_headline) {
        if rt::truthy(&v_mirrored) {
            return Ok(crate::compose::fallback_chain::_choose(&[rt::g(n::G_VIEW_COMPANY), v_memory.clone(), v_clean.clone(), V::None])?);
        }
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&v_headline, "endswith", &[rt::k(K + 16 /* ? */).clone()], &[])?) {
        v_lines = rt::g(n::G_VIEW_ASK_LINES);
    } else {
        if rt::truthy(&v_mirrored) {
            v_lines = rt::g(n::G_VIEW_MIRROR_LINES);
        } else {
            v_lines = rt::g(n::G_VIEW_LINES);
        }
    }
    return Ok(crate::compose::fallback_chain::_choose(&[V::tuple({ let mut l54: Vec<V> = Vec::new();
    for x55 in rt::iter(&v_lines)? {
    let v_line = x55;
    l54.push(rt::method(&v_line, "format", &[], &[("said", crate::compose::fallback::_after_a_colon(&[v_headline.clone()])?)])?);
    }
l54 }), v_memory.clone(), v_clean.clone(), V::None])?);
}
static SIG__the_view_asked_for: rt::Sig = rt::Sig { name: "_the_view_asked_for", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_findout, rt::import_from(crate::compose::ID, "findout")?);
    rt::gset(n::G_for_the_day, rt::import_from(crate::compose::ID, "for_the_day")?);
    rt::gset(n::G_waited_for, rt::import_from(crate::compose::ID, "waited_for")?);
    rt::gset(n::G_MISSED_STEP_LINES, rt::import_from(crate::compose::fallback_data::ID, "MISSED_STEP_LINES")?);
    rt::gset(n::G_REPAIR_WHETHER_LINES, rt::import_from(crate::compose::fallback_data::ID, "REPAIR_WHETHER_LINES")?);
    rt::gset(n::G_the_bots_own_answer, rt::import_from(crate::compose::fallback_data::ID, "the_bots_own_answer")?);
    rt::gset(n::G_the_place_the_answer_is_kept, rt::import_from(crate::compose::fallback_data::ID, "the_place_the_answer_is_kept")?);
    rt::gset(n::G_A_CARE_WORD, rt::import_from(crate::compose::the_rule_for_it::ID, "A_CARE_WORD")?);
    rt::gset(n::G_A_MONEY_WORD, rt::import_from(crate::compose::the_rule_for_it::ID, "A_MONEY_WORD")?);
    rt::gset(n::G_TIME_RULE, rt::import_from(crate::compose::the_rule_for_it::ID, "TIME_RULE")?);
    rt::gset(n::G_the_rule_for_it, rt::import_from(crate::compose::the_rule_for_it::ID, "the_rule_for_it")?);
    rt::gset(n::G_method_ask_pool, rt::import_from(crate::compose::fallback::ID, "method_ask_pool")?);
    rt::gset(n::G_ANIMALS, rt::import_from(crate::compose::fallback::ID, "ANIMALS")?);
    rt::gset(n::G_ASKED_IF_I_SAW_LINES, rt::import_from(crate::compose::fallback::ID, "ASKED_IF_I_SAW_LINES")?);
    rt::gset(n::G_A_PERSON_IN_A_CRISIS, rt::import_from(crate::compose::fallback::ID, "A_PERSON_IN_A_CRISIS")?);
    rt::gset(n::G_A_STEP_ASK, rt::import_from(crate::compose::fallback::ID, "A_STEP_ASK")?);
    rt::gset(n::G_BARE_FOLLOW_UP, rt::import_from(crate::compose::fallback::ID, "BARE_FOLLOW_UP")?);
    rt::gset(n::G_BARE_FOLLOW_UP_CARE_REPLIES, rt::import_from(crate::compose::fallback::ID, "BARE_FOLLOW_UP_CARE_REPLIES")?);
    rt::gset(n::G_BARE_FOLLOW_UP_REPLIES, rt::import_from(crate::compose::fallback::ID, "BARE_FOLLOW_UP_REPLIES")?);
    rt::gset(n::G_BARE_PICK_AFTER_NEWS, rt::import_from(crate::compose::fallback::ID, "BARE_PICK_AFTER_NEWS")?);
    rt::gset(n::G_BODY_IS_NOT_A_MACHINE, rt::import_from(crate::compose::fallback::ID, "BODY_IS_NOT_A_MACHINE")?);
    rt::gset(n::G_BODY_PARTS, rt::import_from(crate::compose::fallback::ID, "BODY_PARTS")?);
    rt::gset(n::G_CARE_HERE, rt::import_from(crate::compose::fallback::ID, "CARE_HERE")?);
    rt::gset(n::G_CARE_MODULES, rt::import_from(crate::compose::fallback::ID, "CARE_MODULES")?);
    rt::gset(n::G_CRISIS_ASK, rt::import_from(crate::compose::fallback::ID, "CRISIS_ASK")?);
    rt::gset(n::G_DITHER_OPEN_LINES, rt::import_from(crate::compose::fallback::ID, "DITHER_OPEN_LINES")?);
    rt::gset(n::G_EXPERT_WORDS, rt::import_from(crate::compose::fallback::ID, "EXPERT_WORDS")?);
    rt::gset(n::G_HANDED_BACK, rt::import_from(crate::compose::fallback::ID, "HANDED_BACK")?);
    rt::gset(n::G_HEALTH_WORDS, rt::import_from(crate::compose::fallback::ID, "HEALTH_WORDS")?);
    rt::gset(n::G_HELP_ALREADY, rt::import_from(crate::compose::fallback::ID, "HELP_ALREADY")?);
    rt::gset(n::G_HOW_TO_DECIDE, rt::import_from(crate::compose::fallback::ID, "HOW_TO_DECIDE")?);
    rt::gset(n::G_HOW_TO_DECIDE_LINES, rt::import_from(crate::compose::fallback::ID, "HOW_TO_DECIDE_LINES")?);
    rt::gset(n::G_LEAVING_IN_THE_LINE, rt::import_from(crate::compose::fallback::ID, "LEAVING_IN_THE_LINE")?);
    rt::gset(n::G_LIFE_DIRECTION, rt::import_from(crate::compose::fallback::ID, "LIFE_DIRECTION")?);
    rt::gset(n::G_NEUTRAL, rt::import_from(crate::compose::fallback::ID, "NEUTRAL")?);
    rt::gset(n::G_NOT_A_TIPS_ASK, rt::import_from(crate::compose::fallback::ID, "NOT_A_TIPS_ASK")?);
    rt::gset(n::G_NOT_NOTED, rt::import_from(crate::compose::fallback::ID, "NOT_NOTED")?);
    rt::gset(n::G_POINTING_LINES, rt::import_from(crate::compose::fallback::ID, "POINTING_LINES")?);
    rt::gset(n::G_REALISTIC, rt::import_from(crate::compose::fallback::ID, "REALISTIC")?);
    rt::gset(n::G_REALISTIC_ABOUT_ME, rt::import_from(crate::compose::fallback::ID, "REALISTIC_ABOUT_ME")?);
    rt::gset(n::G_REPAIR_BARE_IT, rt::import_from(crate::compose::fallback::ID, "REPAIR_BARE_IT")?);
    rt::gset(n::G_who_settles, rt::import_from(crate::compose::fallback::ID, "who_settles")?);
    rt::gset(n::G_REPAIR_DECISION, rt::import_from(crate::compose::fallback::ID, "REPAIR_DECISION")?);
    rt::gset(n::G_REPAIR_PERSON, rt::import_from(crate::compose::fallback::ID, "REPAIR_PERSON")?);
    rt::gset(n::G_REPAIR_RULE, rt::import_from(crate::compose::fallback::ID, "REPAIR_RULE")?);
    rt::gset(n::G_REPAIR_TARIFF, rt::import_from(crate::compose::fallback::ID, "REPAIR_TARIFF")?);
    rt::gset(n::G_REPAIR_TRADE, rt::import_from(crate::compose::fallback::ID, "REPAIR_TRADE")?);
    rt::gset(n::G_REPAIR_WHAT_IT_IS_WORTH, rt::import_from(crate::compose::fallback::ID, "REPAIR_WHAT_IT_IS_WORTH")?);
    rt::gset(n::G_REPAIR_WHETHER, rt::import_from(crate::compose::fallback::ID, "REPAIR_WHETHER")?);
    rt::gset(n::G_SAME_AGAIN, rt::import_from(crate::compose::fallback::ID, "SAME_AGAIN")?);
    rt::gset(n::G_SAME_AGAIN_WITH_THE_ANSWER, rt::import_from(crate::compose::fallback::ID, "SAME_AGAIN_WITH_THE_ANSWER")?);
    rt::gset(n::G_SYMPTOM_WORDS, rt::import_from(crate::compose::fallback::ID, "SYMPTOM_WORDS")?);
    rt::gset(n::G_TAG_CAN, rt::import_from(crate::compose::fallback::ID, "TAG_CAN")?);
    rt::gset(n::G_TAG_CONFIRM, rt::import_from(crate::compose::fallback::ID, "TAG_CONFIRM")?);
    rt::gset(n::G_TAG_UNSURE, rt::import_from(crate::compose::fallback::ID, "TAG_UNSURE")?);
    rt::gset(n::G_TIPS_ASKS, rt::import_from(crate::compose::fallback::ID, "TIPS_ASKS")?);
    rt::gset(n::G_TIPS_LINES, rt::import_from(crate::compose::fallback::ID, "TIPS_LINES")?);
    rt::gset(n::G_TOO_LATE, rt::import_from(crate::compose::fallback::ID, "TOO_LATE")?);
    rt::gset(n::G_UNKNOWN, rt::import_from(crate::compose::fallback::ID, "UNKNOWN")?);
    rt::gset(n::G_UNKNOWN_ABOUT_A_PET, rt::import_from(crate::compose::fallback::ID, "UNKNOWN_ABOUT_A_PET")?);
    rt::gset(n::G_UNKNOWN_ABOUT_SOMEONE, rt::import_from(crate::compose::fallback::ID, "UNKNOWN_ABOUT_SOMEONE")?);
    rt::gset(n::G_UNKNOWN_DECIDE, rt::import_from(crate::compose::fallback::ID, "UNKNOWN_DECIDE")?);
    rt::gset(n::G_UNKNOWN_HEALTH, rt::import_from(crate::compose::fallback::ID, "UNKNOWN_HEALTH")?);
    rt::gset(n::G_UNKNOWN_REALISTIC, rt::import_from(crate::compose::fallback::ID, "UNKNOWN_REALISTIC")?);
    rt::gset(n::G_UNKNOWN_REALISTIC_CARE, rt::import_from(crate::compose::fallback::ID, "UNKNOWN_REALISTIC_CARE")?);
    rt::gset(n::G_UNKNOWN_TOO_LATE, rt::import_from(crate::compose::fallback::ID, "UNKNOWN_TOO_LATE")?);
    rt::gset(n::G_UNKNOWN_WORD, rt::import_from(crate::compose::fallback::ID, "UNKNOWN_WORD")?);
    rt::gset(n::G_UNKNOWN_WORD_NAMED, rt::import_from(crate::compose::fallback::ID, "UNKNOWN_WORD_NAMED")?);
    rt::gset(n::G_UNKNOWN_WORRY, rt::import_from(crate::compose::fallback::ID, "UNKNOWN_WORRY")?);
    rt::gset(n::G_VIEW_AFTER_A_DEATH, rt::import_from(crate::compose::fallback::ID, "VIEW_AFTER_A_DEATH")?);
    rt::gset(n::G_VIEW_ASK_LINES, rt::import_from(crate::compose::fallback::ID, "VIEW_ASK_LINES")?);
    rt::gset(n::G_VIEW_COMPANY, rt::import_from(crate::compose::fallback::ID, "VIEW_COMPANY")?);
    rt::gset(n::G_VIEW_DECIDE, rt::import_from(crate::compose::fallback::ID, "VIEW_DECIDE")?);
    rt::gset(n::G_VIEW_HANDBACK, rt::import_from(crate::compose::fallback::ID, "VIEW_HANDBACK")?);
    rt::gset(n::G_VIEW_LINES, rt::import_from(crate::compose::fallback::ID, "VIEW_LINES")?);
    rt::gset(n::G_VIEW_MIRROR, rt::import_from(crate::compose::fallback::ID, "VIEW_MIRROR")?);
    rt::gset(n::G_VIEW_MIRROR_LINES, rt::import_from(crate::compose::fallback::ID, "VIEW_MIRROR_LINES")?);
    rt::gset(n::G_VIEW_NAMES_SOMEBODY, rt::import_from(crate::compose::fallback::ID, "VIEW_NAMES_SOMEBODY")?);
    rt::gset(n::G_VIEW_NO_SUBJECT, rt::import_from(crate::compose::fallback::ID, "VIEW_NO_SUBJECT")?);
    rt::gset(n::G_VIEW_ON_GOOD_NEWS, rt::import_from(crate::compose::fallback::ID, "VIEW_ON_GOOD_NEWS")?);
    rt::gset(n::G_WASNT_THERE, rt::import_from(crate::compose::fallback::ID, "WASNT_THERE")?);
    rt::gset(n::G_WHO_FOR_IT, rt::import_from(crate::compose::fallback::ID, "WHO_FOR_IT")?);
    rt::gset(n::G__a_bare_worry, rt::import_from(crate::compose::fallback::ID, "_a_bare_worry")?);
    rt::gset(n::G__a_dead_end, rt::import_from(crate::compose::fallback::ID, "_a_dead_end")?);
    rt::gset(n::G__a_plan_doubt, rt::import_from(crate::compose::fallback::ID, "_a_plan_doubt")?);
    rt::gset(n::G__a_plan_in_the_thread, rt::import_from(crate::compose::fallback::ID, "_a_plan_in_the_thread")?);
    rt::gset(n::G__a_price_wants_a_verdict, rt::import_from(crate::compose::fallback::ID, "_a_price_wants_a_verdict")?);
    rt::gset(n::G__a_care_home_line, rt::import_from(crate::compose::fallback::ID, "_a_care_home_line")?);
    rt::gset(n::G__a_question_about_the_person, rt::import_from(crate::compose::fallback::ID, "_a_question_about_the_person")?);
    rt::gset(n::G__a_repair_already_spoken_of, rt::import_from(crate::compose::fallback::ID, "_a_repair_already_spoken_of")?);
    rt::gset(n::G__a_subject_above, rt::import_from(crate::compose::fallback::ID, "_a_subject_above")?);
    rt::gset(n::G__a_switch_off_asked, rt::import_from(crate::compose::fallback::ID, "_a_switch_off_asked")?);
    rt::gset(n::G__a_thing_they_started, rt::import_from(crate::compose::fallback::ID, "_a_thing_they_started")?);
    rt::gset(n::G__a_thing_was_named, rt::import_from(crate::compose::fallback::ID, "_a_thing_was_named")?);
    rt::gset(n::G__advisor, rt::import_from(crate::compose::fallback::ID, "_advisor")?);
    rt::gset(n::G__after_a_colon, rt::import_from(crate::compose::fallback::ID, "_after_a_colon")?);
    rt::gset(n::G__answered_already, rt::import_from(crate::compose::fallback::ID, "_answered_already")?);
    rt::gset(n::G__answered_recently, rt::import_from(crate::compose::fallback::ID, "_answered_recently")?);
    rt::gset(n::G__asked_about_the_day_they_had, rt::import_from(crate::compose::fallback::ID, "_asked_about_the_day_they_had")?);
    rt::gset(n::G__asks_a_name_back, rt::import_from(crate::compose::fallback::ID, "_asks_a_name_back")?);
    rt::gset(n::G__asks_for_a_person_to_talk_to, rt::import_from(crate::compose::fallback::ID, "_asks_for_a_person_to_talk_to")?);
    rt::gset(n::G__bare_pick, rt::import_from(crate::compose::fallback::ID, "_bare_pick")?);
    rt::gset(n::G__choose, rt::import_from(crate::compose::fallback::ID, "_choose")?);
    rt::gset(n::G__forecast_pool, rt::import_from(crate::compose::fallback::ID, "_forecast_pool")?);
    rt::gset(n::G__grief_thread, rt::import_from(crate::compose::fallback::ID, "_grief_thread")?);
    rt::gset(n::G__hedged_recently, rt::import_from(crate::compose::fallback::ID, "_hedged_recently")?);
    rt::gset(n::G__in_a_care_thread, rt::import_from(crate::compose::fallback::ID, "_in_a_care_thread")?);
    rt::gset(n::G__in_a_crisis_thread, rt::import_from(crate::compose::fallback::ID, "_in_a_crisis_thread")?);
    rt::gset(n::G__in_a_loss_thread, rt::import_from(crate::compose::fallback::ID, "_in_a_loss_thread")?);
    rt::gset(n::G__in_a_pool, rt::import_from(crate::compose::fallback::ID, "_in_a_pool")?);
    rt::gset(n::G__is_a_hedge, rt::import_from(crate::compose::fallback::ID, "_is_a_hedge")?);
    rt::gset(n::G__is_a_tips_ask, rt::import_from(crate::compose::fallback::ID, "_is_a_tips_ask")?);
    rt::gset(n::G__is_a_view_ask, rt::import_from(crate::compose::fallback::ID, "_is_a_view_ask")?);
    rt::gset(n::G__name_given_before, rt::import_from(crate::compose::fallback::ID, "_name_given_before")?);
    rt::gset(n::G__names_its_own_thing, rt::import_from(crate::compose::fallback::ID, "_names_its_own_thing")?);
    rt::gset(n::G__news_above, rt::import_from(crate::compose::fallback::ID, "_news_above")?);
    rt::gset(n::G__nothing_to_choose, rt::import_from(crate::compose::fallback::ID, "_nothing_to_choose")?);
    rt::gset(n::G__nothing_to_stand_behind, rt::import_from(crate::compose::fallback::ID, "_nothing_to_stand_behind")?);
    rt::gset(n::G__only_a_reaction, rt::import_from(crate::compose::fallback::ID, "_only_a_reaction")?);
    rt::gset(n::G__only_the_floor, rt::import_from(crate::compose::fallback::ID, "_only_the_floor")?);
    rt::gset(n::G__points_at_nothing, rt::import_from(crate::compose::fallback::ID, "_points_at_nothing")?);
    rt::gset(n::G__reads, rt::import_from(crate::compose::fallback::ID, "_reads")?);
    rt::gset(n::G__reads_as_a_claim, rt::import_from(crate::compose::fallback::ID, "_reads_as_a_claim")?);
    rt::gset(n::G__reads_as_taste, rt::import_from(crate::compose::fallback::ID, "_reads_as_taste")?);
    rt::gset(n::G__says_it_already, rt::import_from(crate::compose::fallback::ID, "_says_it_already")?);
    rt::gset(n::G__the_answer_above, rt::import_from(crate::compose::fallback::ID, "_the_answer_above")?);
    rt::gset(n::G__the_answer_in_reply, rt::import_from(crate::compose::fallback::ID, "_the_answer_in_reply")?);
    rt::gset(n::G__the_line_before, rt::import_from(crate::compose::fallback::ID, "_the_line_before")?);
    rt::gset(n::G__the_pool_for_a_worry_about_them, rt::import_from(crate::compose::fallback::ID, "_the_pool_for_a_worry_about_them")?);
    rt::gset(n::G__the_thread_is_heavy, rt::import_from(crate::compose::fallback::ID, "_the_thread_is_heavy")?);
    rt::gset(n::G__the_view_of, rt::import_from(crate::compose::fallback::ID, "_the_view_of")?);
    rt::gset(n::G__the_weird_ask_pool, rt::import_from(crate::compose::fallback::ID, "_the_weird_ask_pool")?);
    rt::gset(n::G__their_own_day, rt::import_from(crate::compose::fallback::ID, "_their_own_day")?);
    rt::gset(n::G__thread_is_about_a_person, rt::import_from(crate::compose::fallback::ID, "_thread_is_about_a_person")?);
    rt::gset(n::G__thread_is_about_a_pet, rt::import_from(crate::compose::fallback::ID, "_thread_is_about_a_pet")?);
    rt::gset(n::G__thread_is_about_someone_else, rt::import_from(crate::compose::fallback::ID, "_thread_is_about_someone_else")?);
    rt::gset(n::G__offers_to_fix_themselves, rt::import_from(crate::compose::fallback::ID, "_offers_to_fix_themselves")?);
    rt::gset(n::G__thread_is_about_the_body, rt::import_from(crate::compose::fallback::ID, "_thread_is_about_the_body")?);
    rt::gset(n::G__thread_names_a_machine, rt::import_from(crate::compose::fallback::ID, "_thread_names_a_machine")?);
    rt::gset(n::G__tips, rt::import_from(crate::compose::fallback::ID, "_tips")?);
    rt::gset(n::G__who_for_the_thread, rt::import_from(crate::compose::fallback::ID, "_who_for_the_thread")?);
    rt::gset(n::G_ack, rt::import_from(crate::compose::fallback::ID, "ack")?);
    rt::gset(n::G_asks_for_more, rt::import_from(crate::compose::fallback::ID, "asks_for_more")?);
    rt::gset(n::G_finding_out, rt::import_from(crate::compose::fallback::ID, "finding_out")?);
    rt::gset(n::G_in_a_safety_thread, rt::import_from(crate::compose::fallback::ID, "in_a_safety_thread")?);
    rt::gset(n::G_no_eyes, rt::import_from(crate::compose::fallback::ID, "no_eyes")?);
    rt::gset(n::G_reads_as_if_i_saw, rt::import_from(crate::compose::fallback::ID, "reads_as_if_i_saw")?);
    rt::gset(n::G_the_lost_ask_reply, rt::import_from(crate::compose::fallback::ID, "the_lost_ask_reply")?);
    rt::gset(n::G_unknown_pool, rt::import_from(crate::compose::fallback::ID, "unknown_pool")?);
    rt::gset(n::G__the_repeat_answer, rt::def(&SIG__the_repeat_answer, vec![], self::_the_repeat_answer));
    rt::gset(n::G__drafting_pool, rt::def(&SIG__drafting_pool, vec![], self::_drafting_pool));
    rt::gset(n::G__a_care_thread, rt::def(&SIG__a_care_thread, vec![V::Undef, V::Int(3)], self::_a_care_thread));
    rt::gset(n::G__a_money_thread, rt::def(&SIG__a_money_thread, vec![V::Undef, V::Int(3)], self::_a_money_thread));
    rt::gset(n::G__the_rule_for_it_for_the_turn, rt::def(&SIG__the_rule_for_it_for_the_turn, vec![], self::_the_rule_for_it_for_the_turn));
    rt::gset(n::G_MISSED_STEP, rt::pattern(rt::k(K + 17), &V::Int(0))?);
    rt::gset(n::G_MISSED_STEP_PLAN, rt::pattern(rt::k(K + 18), &V::Int(0))?);
    rt::gset(n::G_MISSED_STEP_KEEPS, rt::pattern(rt::k(K + 19), &V::Int(0))?);
    rt::gset(n::G__a_missed_step, rt::def(&SIG__a_missed_step, vec![], self::_a_missed_step));
    rt::gset(n::G__unknown, rt::def(&SIG__unknown, vec![], self::_unknown));
    rt::gset(n::G__a_countdown_in_a_care_thread_, rt::def(&SIG__a_countdown_in_a_care_thread_, vec![], self::_a_countdown_in_a_care_thread_));
    rt::gset(n::G__the_view_asked_for, rt::def(&SIG__the_view_asked_for, vec![], self::_the_view_asked_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
