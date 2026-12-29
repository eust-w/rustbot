//! Generated from `bot/modules/greeting.py` by tools/py2rs.py.
//!
//! The seed's fallback: it only answers when no other module does.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 450;
const K: u32 = 69448;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 35059;
    pub const G_breakup: u32 = 35060;
    pub const G_fallback: u32 = 35061;
    pub const G_findout: u32 = 35062;
    pub const G_gap: u32 = 35063;
    pub const G_moving: u32 = 35064;
    pub const G_quantity: u32 = 35065;
    pub const G_no_page: u32 = 35066;
    pub const G_the_course_of_it: u32 = 35067;
    pub const G_checking: u32 = 35068;
    pub const G_goodnews: u32 = 35069;
    pub const G_griefplea: u32 = 35070;
    pub const G_hands: u32 = 35071;
    pub const G_how_it_went: u32 = 35072;
    pub const G_liveask: u32 = 35073;
    pub const G_missing_half: u32 = 35074;
    pub const G_onscreen: u32 = 35075;
    pub const G_own_facts: u32 = 35076;
    pub const G_plans: u32 = 35077;
    pub const G_stretches: u32 = 35078;
    pub const G_safety_doubt: u32 = 35079;
    pub const G_only_they_know: u32 = 35080;
    pub const G_rule: u32 = 35081;
    pub const G_their_day: u32 = 35082;
    pub const G_their_life: u32 = 35083;
    pub const G_taste: u32 = 35084;
    pub const G_the_turn_after: u32 = 35085;
    pub const G_find_a_place: u32 = 35086;
    pub const G_onmybehalf: u32 = 35087;
    pub const G_a_document_lives_with_an_office: u32 = 35088;
    pub const G_a_place_nobody_can_see: u32 = 35089;
    pub const G_ack: u32 = 35090;
    pub const G_detail: u32 = 35091;
    pub const G_matters: u32 = 35092;
    pub const G_obstacle: u32 = 35093;
    pub const G_repeat: u32 = 35094;
    pub const G_too_late: u32 = 35095;
    pub const G_pleased: u32 = 35096;
    pub const G_rotten_luck: u32 = 35097;
    pub const G_said_about_me: u32 = 35098;
    pub const G_nottheirbest: u32 = 35099;
    pub const G_no_eyes: u32 = 35100;
    pub const G_who_to_see: u32 = 35101;
    pub const G_remark: u32 = 35102;
    pub const G_setting_off: u32 = 35103;
    pub const G_back_again: u32 = 35104;
    pub const G_their_feeling: u32 = 35105;
    pub const G_PRIORITY: u32 = 35106;
    pub const G_A_REFERS_BACK: u32 = 35107;
    pub const G_NOTHING_BEFORE_IT: u32 = 35108;
    pub const G__a_line_pointing_back_at_nothing: u32 = 35109;
    pub const G_respond: u32 = 35110;
    pub const G_A_STEP_IN_IT: u32 = 35111;
    pub const G_PUSHING_BACK: u32 = 35112;
    pub const G_SIGNING_OFF: u32 = 35113;
    pub const G_SENTENCE: u32 = 35114;
    pub const G_QUOTE_MARK: u32 = 35115;
    pub const G__POINTS_BACK: u32 = 35116;
    pub const G__GO_ON: u32 = 35117;
    pub const G_first_line_points_back_at_nothing: u32 = 35118;
    pub const G_sentences_of: u32 = 35119;
    pub const G_THEN_TAIL: u32 = 35120;
    pub const G_PLAIN: u32 = 35121;
    pub const G_RESTART: u32 = 35122;
    pub const G__a_step_of_this_answer: u32 = 35123;
    pub const G_A_DETAIL_OF_IT: u32 = 35124;
    pub const G_A_FACT_OF_THEIRS: u32 = 35125;
    pub const G_DONE_A_STEP: u32 = 35126;
    pub const G_A_TIME_AHEAD: u32 = 35127;
    pub const G_A_DOING_SOON: u32 = 35128;
    pub const G_PAST_TENSE: u32 = 35129;
    pub const G_A_NEW_FACT_ABOUT_SOMEONE: u32 = 35130;
    pub const G__a_plan_for_later: u32 = 35131;
    pub const G__answers_the_line: u32 = 35132;
    pub const G__said_back: u32 = 35133;
    pub const G_the_step_they_have_not_had: u32 = 35134;
    pub const G__the_answer_again: u32 = 35135;
    pub const G_takes_as_it_comes: u32 = 35136;
    pub const G_TAKES_AS_IT_COMES: u32 = 35137;
    pub const G__said_before: u32 = 35138;
    pub const G__a_detail_dropped: u32 = 35139;
}


/// The pool for an opening line that points at an earlier turn, or None.
///
/// Only when the chat has no turns: after one turn there is something to point at, and every
/// reading that answers a real callback keeps the line.
pub fn _a_line_pointing_back_at_nothing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    if rt::truthy(&V::list({ let mut l1: Vec<V> = Vec::new();
    for x2 in rt::iter(&{ let o3 = rt::get(&v_memory, rt::k(K + 0 /* turns */))?; if rt::truthy(&o3) { o3 } else { V::list(vec![]) } })? {
    let v_turn = x2;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l1.push(v_turn.clone());
    }
l1 })) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_A_REFERS_BACK), "search", &[{ let o4 = v_clean.clone(); if rt::truthy(&o4) { o4 } else { rt::k(K + 1 /*  */).clone() } }], &[])?) {
        return Ok(V::None);
    }
    return Ok(crate::compose::fallback_chain::_choose(&[rt::g(n::G_NOTHING_BEFORE_IT), v_memory.clone(), v_clean.clone(), V::None])?);
}
static SIG__a_line_pointing_back_at_nothing: rt::Sig = rt::Sig { name: "_a_line_pointing_back_at_nothing", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_going_on = V::Undef;
    let mut v_who = V::Undef;
    let mut v_came_back = V::Undef;
    let mut v_about_them = V::Undef;
    let mut v_back_at_nothing = V::Undef;
    let mut v_against = V::Undef;
    let mut v_accepted = V::Undef;
    let mut v_verdict = V::Undef;
    let mut v_a_comment = V::Undef;
    let mut v_carried = V::Undef;
    let mut v_objected = V::Undef;
    let mut v_described = V::Undef;
    let mut v_reported = V::Undef;
    let mut v_corrected = V::Undef;
    let mut v_off_to = V::Undef;
    let mut v_tasted = V::Undef;
    let mut v_retoned = V::Undef;
    let mut v_serious = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_in_the_room = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_of_mine = V::Undef;
    let mut v_judged_line = V::Undef;
    let mut v_nothing_yet = V::Undef;
    let mut v_judged = V::Undef;
    let mut v_not_a_body = V::Undef;
    let mut v_keeping_going = V::Undef;
    let mut v_years_back = V::Undef;
    let mut v_stretch = V::Undef;
    let mut v_refused = V::Undef;
    let mut v_cannot_use = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_verdict_answer = V::Undef;
    let mut v_again_asked = V::Undef;
    let mut v_outcome = V::Undef;
    let mut v_figure = V::Undef;
    let mut v_worth = V::Undef;
    let mut v_back = V::Undef;
    let mut v_late = V::Undef;
    let mut v_checks = V::Undef;
    let mut v_theirs = V::Undef;
    let mut v_own = V::Undef;
    let mut v_past = V::Undef;
    let mut v_taught = V::Undef;
    let mut v_plan = V::Undef;
    let mut v_off = V::Undef;
    let mut v_gave = V::Undef;
    let mut v_owned = V::Undef;
    let mut v_named = V::Undef;
    let mut v_glad = V::Undef;
    let mut v_thread = V::Undef;
    let mut v_asked_back = V::Undef;
    let mut v_after = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_course = V::Undef;
    let mut v_deciding = V::Undef;
    let mut v_one_half = V::Undef;
    let mut v_plain = V::Undef;
    let mut v_on_screen = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_not_good = V::Undef;
    let mut v_low_day = V::Undef;
    let mut v_only = V::Undef;
    let mut v_held = V::Undef;
    let mut v_here = V::Undef;
    let mut v_handed = V::Undef;
    let mut v_known = V::Undef;
    let mut v_part = V::Undef;
    let mut v_knows = V::Undef;
    let mut v_understood = V::Undef;
    let mut v_clean = V::Undef;
    let mut v_thinner = V::Undef;
    let mut v_elsewhere = V::Undef;
    let mut v_looked = V::Undef;
    let mut v_gap_lines = V::Undef;
    let mut v_a_place = V::Undef;
    let mut v_hands_reply = V::Undef;
    let mut v_own_life = V::Undef;
    let _ = rt::import_from(crate::memory::ID, "tried")?;
    v_going_on = crate::memory::tried::reply_for(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_going_on) {
        return Ok(v_going_on.clone());
    }
    v_who = crate::compose::who_to_see::reply_for(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_who) {
        return Ok(v_who.clone());
    }
    v_came_back = crate::memory::back_again::reply_for(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_came_back) {
        return Ok(v_came_back.clone());
    }
    v_about_them = crate::memory::their_feeling::reply_for(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_about_them) {
        return Ok(v_about_them.clone());
    }
    v_back_at_nothing = self::_a_line_pointing_back_at_nothing(&[rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o5 = v_text.clone(); if rt::truthy(&o5) { o5 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?, v_memory.clone()])?;
    if rt::truthy(&v_back_at_nothing) {
        return Ok(v_back_at_nothing.clone());
    }
    v_against = crate::compose::quantity::the_figure_against_the_answer(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_against) {
        return Ok(v_against.clone());
    }
    v_accepted = crate::compose::fallback::a_doable(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_accepted) {
        return Ok(v_accepted.clone());
    }
    v_verdict = { let o6 = crate::compose::fallback::reads_as_a_verdict(&[v_text.clone(), v_memory.clone()])?; if !rt::truthy(&o6) { o6 } else { V::Bool(!rt::truthy(&crate::compose::fallback::a_verdict_stands_down(&[v_memory.clone()])?)) } };
    v_a_comment = crate::compose::fallback::reads_as_a_verdict(&[v_text.clone(), v_memory.clone()])?;
    v_carried = if rt::truthy(&v_a_comment) { V::None } else { crate::memory::detail::answer_for(&[v_text.clone(), v_memory.clone()])? };
    if rt::truthy(&v_carried) {
        return Ok(v_carried.clone());
    }
    v_objected = if rt::truthy(&v_a_comment) { V::None } else { crate::memory::obstacle::answer_for(&[v_text.clone(), v_memory.clone()])? };
    if rt::truthy(&v_objected) {
        return Ok(v_objected.clone());
    }
    v_described = crate::compose::no_eyes::what_they_described(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_described) {
        return Ok({ let o7 = crate::compose::fallback_chain::_choose(&[v_described.clone(), v_memory.clone(), v_text.clone(), V::None])?; if rt::truthy(&o7) { o7 } else { rt::k(K + 1 /*  */).clone() } });
    }
    v_reported = crate::memory::detail::a_report_about_the_thing(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_reported) {
        return Ok(v_reported.clone());
    }
    v_corrected = crate::memory::matters::a_corrected_age(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_corrected) {
        return Ok(v_corrected.clone());
    }
    v_off_to = if rt::truthy(&v_a_comment) { V::None } else { crate::compose::moving::reply_for(&[v_text.clone(), v_memory.clone()])? };
    if rt::truthy(&v_off_to) {
        return Ok(v_off_to.clone());
    }
    v_tasted = crate::compose::taste::reply_for(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_tasted) {
        return Ok(v_tasted.clone());
    }
    let _ = rt::import_from(crate::compose::tone_again::ID, "retone")?;
    v_retoned = crate::compose::tone_again::retone(&[v_memory.clone(), v_text.clone()])?;
    if rt::truthy(&v_retoned) {
        return Ok(v_retoned.clone());
    }
    v_serious = crate::compose::safety_doubt::reply_for(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_serious) {
        return Ok(v_serious.clone());
    }
    v_reply = crate::compose::fallback_chain::reply_for(&[v_text.clone(), v_memory.clone(), V::Bool(true)])?;
    if !rt::truthy(&v_a_comment) {
        v_in_the_room = crate::compose::no_eyes::a_thing_in_the_room_over_a_placeholder(&[v_text.clone(), v_reply.clone()])?;
        if rt::truthy(&v_in_the_room) {
            return Ok({ let o8 = crate::compose::fallback_chain::_choose(&[v_in_the_room.clone(), v_memory.clone(), v_text.clone(), V::None])?; if rt::truthy(&o8) { o8 } else { rt::k(K + 1 /*  */).clone() } });
        }
        if (rt::truthy(&crate::compose::no_eyes::_is_a_placeholder(&[v_reply.clone()])?) || rt::truthy(&rt::call(&rt::g(crate::compose::fallback::n::G_is_a_hedge), &[v_reply.clone()], &[])?)) {
            'l10: for x9 in rt::iter(&V::tuple(vec![crate::compose::no_eyes::a_contact_they_handed_over(&[v_text.clone()])?, crate::compose::no_eyes::a_recording_they_offer(&[v_text.clone()])?]))? {
                v_pool = x9;
                if rt::truthy(&v_pool) {
                    return Ok({ let o11 = crate::compose::fallback_chain::_choose(&[v_pool.clone(), v_memory.clone(), v_text.clone(), V::None])?; if rt::truthy(&o11) { o11 } else { rt::k(K + 1 /*  */).clone() } });
                }
            }
        }
    }
    if (rt::truthy(&v_reply) && (rt::truthy(&crate::compose::fallback::_in_a_pool(&[v_reply.clone(), V::tuple(vec![rt::g(crate::compose::fallback::n::G_A_SMALL_DAY)])])?) || rt::truthy(&crate::memory::ack::reads_as_a_receipt(&[v_reply.clone()])?))) {
        v_of_mine = crate::compose::remark::a_thing_of_theirs_reply_for(&[v_text.clone(), rt::split(&v_text)?, v_memory.clone()])?;
        if rt::truthy(&v_of_mine) {
            return Ok(v_of_mine.clone());
        }
    }
    v_judged_line = crate::compose::said_about_me::reads_as_reported_judgement(&[v_text.clone()])?;
    v_nothing_yet = { let o14 = V::Bool(!rt::truthy(&v_reply)); if rt::truthy(&o14) { o14 } else { { let o13 = crate::compose::fallback::_nothing_to_stand_behind(&[v_reply.clone()])?; if rt::truthy(&o13) { o13 } else { { let o12 = v_judged_line.clone(); if !rt::truthy(&o12) { o12 } else { crate::compose::said_about_me::speaks_to_a_self_judgement(&[v_reply.clone()])? } } } } } };
    if (!rt::truthy(&v_a_comment) && rt::truthy(&v_nothing_yet)) {
        v_judged = { let o15 = crate::compose::said_about_me::answer_for(&[v_text.clone(), v_memory.clone()])?; if rt::truthy(&o15) { o15 } else { crate::compose::said_about_me::answer_followup(&[v_text.clone(), v_memory.clone()])? } };
        if rt::truthy(&v_judged) {
            return Ok(v_judged.clone());
        }
    }
    v_not_a_body = crate::compose::breakup::answer_for(&[v_text.clone(), v_reply.clone(), v_memory.clone()])?;
    if rt::truthy(&v_not_a_body) {
        return Ok(v_not_a_body.clone());
    }
    v_keeping_going = crate::compose::griefplea::reply_for(&[v_text.clone(), v_reply.clone(), v_memory.clone()])?;
    if rt::truthy(&v_keeping_going) {
        return Ok(v_keeping_going.clone());
    }
    v_reply = self::first_line_points_back_at_nothing(&[v_reply.clone(), v_memory.clone()])?;
    v_years_back = crate::compose::goodnews::reply_for_a_year_ago(&[v_text.clone(), v_reply.clone(), v_memory.clone()])?;
    if rt::truthy(&v_years_back) {
        return Ok(v_years_back.clone());
    }
    v_stretch = crate::compose::stretches::the_stretch_said_back(&[v_text.clone(), v_memory.clone(), v_reply.clone()])?;
    if rt::truthy(&v_stretch) {
        return Ok(v_stretch.clone());
    }
    if (!rt::truthy(&v_a_comment) && rt::truthy(&v_reply) && rt::truthy(&crate::compose::fallback::_nothing_to_stand_behind(&[v_reply.clone()])?)) {
        v_refused = crate::memory::obstacle::a_move_refused(&[v_text.clone(), v_memory.clone()])?;
        if rt::truthy(&v_refused) {
            return Ok(v_refused.clone());
        }
    }
    if (rt::truthy(&v_reply) && (rt::truthy(&crate::compose::fallback::_nothing_to_stand_behind(&[v_reply.clone()])?) || rt::truthy(&crate::compose::fallback::_is_a_hedge(&[v_reply.clone()])?))) {
        v_cannot_use = crate::memory::obstacle::answer_for_a_thing_they_cannot_use(&[v_text.clone(), v_memory.clone()])?;
        if rt::truthy(&v_cannot_use) {
            return Ok(v_cannot_use.clone());
        }
    }
    v_rest = self::the_step_they_have_not_had(&[v_text.clone(), v_memory.clone(), v_reply.clone()])?;
    if rt::truthy(&v_rest) {
        return Ok(v_rest.clone());
    }
    if (rt::truthy(&v_reply) && (rt::truthy(&crate::compose::fallback::_nothing_to_stand_behind(&[v_reply.clone()])?) || rt::truthy(&crate::compose::fallback::_is_a_hedge(&[v_reply.clone()])?) || rt::truthy(&crate::compose::fallback::_in_a_pool(&[v_reply.clone(), V::tuple(vec![rt::g(crate::compose::fallback::n::G_A_SMALL_DAY)])])?))) {
        let _ = rt::import_from(crate::memory::the_verdict::ID, "answer_for")?;
        v_verdict_answer = crate::memory::the_verdict::answer_for(&[v_text.clone(), v_memory.clone()])?;
        if rt::truthy(&v_verdict_answer) {
            return Ok(v_verdict_answer.clone());
        }
    }
    if (rt::truthy(&v_reply) && rt::truthy(&crate::compose::fallback::_is_a_hedge(&[v_reply.clone()])?)) {
        v_again_asked = crate::memory::repeat::the_same_question_again(&[v_text.clone(), v_memory.clone()])?;
        if rt::truthy(&v_again_asked) {
            return Ok(v_again_asked.clone());
        }
        v_outcome = crate::compose::fallback::an_outcome_asked_about_someone(&[v_text.clone(), v_memory.clone()])?;
        if rt::truthy(&v_outcome) {
            return Ok(v_outcome.clone());
        }
        v_figure = crate::memory::repeat::the_figure_asked(&[v_text.clone(), v_memory.clone()])?;
        if rt::truthy(&v_figure) {
            return Ok(v_figure.clone());
        }
        v_figure = crate::memory::repeat::the_figure_they_gave(&[v_text.clone(), v_memory.clone()])?;
        if rt::truthy(&v_figure) {
            return Ok(v_figure.clone());
        }
        let _ = rt::import_from(crate::compose::ID, "is_it_worth_it")?;
        v_worth = crate::compose::is_it_worth_it::is_it_worth_it(&[v_text.clone(), v_memory.clone(), v_reply.clone()])?;
        if rt::truthy(&v_worth) {
            return Ok(v_worth.clone());
        }
    }
    v_back = crate::memory::repeat::asked_back(&[v_text.clone(), v_memory.clone()])?;
    if (rt::truthy(&v_back) && !rt::truthy(&crate::memory::repeat::carries_the_figure(&[v_back.clone(), v_reply.clone()])?)) {
        return Ok(v_back.clone());
    }
    if (rt::truthy(&v_reply) && rt::truthy(&crate::compose::fallback::_is_a_hedge(&[v_reply.clone()])?)) {
        v_late = crate::memory::too_late::answer_for(&[v_text.clone(), v_memory.clone()])?;
        if rt::truthy(&v_late) {
            return Ok(v_late.clone());
        }
    }
    if (rt::truthy(&v_reply) && (rt::truthy(&crate::compose::fallback::_is_a_hedge(&[v_reply.clone()])?) || rt::truthy(&crate::compose::fallback::_in_a_pool(&[v_reply.clone(), V::tuple(vec![rt::g(crate::compose::fallback::n::G_NEUTRAL)])])?))) {
        v_checks = crate::compose::checking::the_checks_already_named(&[v_text.clone(), v_memory.clone()])?;
        if rt::truthy(&v_checks) {
            return Ok(v_checks.clone());
        }
    }
    if (rt::truthy(&v_reply) && rt::truthy(&crate::compose::fallback::_is_a_hedge(&[v_reply.clone()])?)) {
        v_theirs = crate::compose::how_it_went::answer_for(&[v_text.clone(), v_memory.clone()])?;
        if rt::truthy(&v_theirs) {
            return Ok(v_theirs.clone());
        }
    }
    if (rt::truthy(&v_reply) && rt::truthy(&crate::compose::fallback::_is_a_hedge(&[v_reply.clone()])?)) {
        v_own = crate::compose::own_facts::answer_for(&[v_text.clone(), v_memory.clone()])?;
        if rt::truthy(&v_own) {
            return Ok(v_own.clone());
        }
    }
    if (rt::truthy(&v_reply) && rt::truthy(&crate::compose::fallback::_is_a_hedge(&[v_reply.clone()])?)) {
        v_past = crate::compose::own_facts::about_earlier_chats(&[v_text.clone(), v_memory.clone()])?;
        if rt::truthy(&v_past) {
            return Ok(v_past.clone());
        }
    }
    if (rt::truthy(&v_reply) && rt::truthy(&crate::compose::fallback::_is_a_hedge(&[v_reply.clone()])?)) {
        v_taught = crate::compose::own_facts::learns_from_the_chat(&[v_text.clone(), v_memory.clone()])?;
        if rt::truthy(&v_taught) {
            return Ok(v_taught.clone());
        }
    }
    if (rt::truthy(&v_reply) && rt::truthy(&crate::compose::fallback::_is_a_hedge(&[v_reply.clone()])?)) {
        v_plan = crate::compose::plans::answer_for(&[v_text.clone(), v_memory.clone()])?;
        if rt::truthy(&v_plan) {
            return Ok(v_plan.clone());
        }
    }
    if (rt::truthy(&v_reply) && (rt::truthy(&crate::compose::fallback::_is_a_hedge(&[v_reply.clone()])?) || rt::truthy(&crate::compose::fallback::_nothing_to_stand_behind(&[v_reply.clone()])?) || rt::truthy(&crate::compose::setting_off::is_a_pointer(&[v_reply.clone()])?))) {
        v_off = crate::compose::setting_off::answer_for(&[v_text.clone(), v_memory.clone()])?;
        if rt::truthy(&v_off) {
            return Ok(v_off.clone());
        }
    }
    if (rt::truthy(&v_reply) && (rt::truthy(&crate::compose::fallback::_is_a_hedge(&[v_reply.clone()])?) || rt::truthy(&crate::compose::fallback::_nothing_to_stand_behind(&[v_reply.clone()])?))) {
        v_gave = if (rt::truthy(&crate::compose::fallback::_thread_is_about_the_body(&[v_memory.clone(), V::Int(4)])?) || rt::truthy(&crate::compose::fallback::_the_thread_is_heavy(&[v_memory.clone()])?)) { V::None } else { crate::compose::how_it_went::the_answer_they_gave(&[v_text.clone(), v_memory.clone()])? };
        if rt::truthy(&v_gave) {
            return Ok(v_gave.clone());
        }
    }
    if (rt::truthy(&v_reply) && rt::truthy(&crate::compose::fallback::_is_a_hedge(&[v_reply.clone()])?)) {
        v_owned = crate::compose::rule::answer_for(&[v_text.clone(), v_memory.clone()])?;
        if rt::truthy(&v_owned) {
            return Ok(v_owned.clone());
        }
    }
    if (rt::truthy(&v_reply) && rt::truthy(&crate::compose::fallback::_is_a_hedge(&[v_reply.clone()])?)) {
        v_named = crate::compose::checking::answer_for(&[v_text.clone(), v_memory.clone()])?;
        if rt::truthy(&v_named) {
            return Ok(v_named.clone());
        }
    }
    if (rt::truthy(&v_reply) && rt::truthy(&crate::compose::fallback::_is_a_hedge(&[v_reply.clone()])?)) {
        v_glad = crate::compose::pleased::answer_for(&[v_text.clone(), v_memory.clone()])?;
        if rt::truthy(&v_glad) {
            return Ok(v_glad.clone());
        }
    }
    if (rt::truthy(&v_reply) && rt::truthy(&crate::compose::fallback::_is_a_hedge(&[v_reply.clone()])?)) {
        v_thread = crate::compose::fallback::the_threads_answer(&[v_text.clone(), v_memory.clone()])?;
        if rt::truthy(&v_thread) {
            return Ok(v_thread.clone());
        }
    }
    if (rt::truthy(&v_reply) && (rt::truthy(&crate::compose::fallback::_is_a_hedge(&[v_reply.clone()])?) || rt::truthy(&rt::method(&v_reply, "startswith", &[rt::g(crate::compose::their_day::n::G_WHO_TO_ASK)], &[])?))) {
        v_asked_back = crate::compose::their_day::pool_for(&[v_text.clone(), crate::compose::fallback::_the_thread_is_heavy(&[v_memory.clone()])?])?;
        if rt::truthy(&v_asked_back) {
            return Ok(crate::compose::fallback_chain::_choose(&[v_asked_back.clone(), v_memory.clone(), v_text.clone(), V::None])?);
        }
    }
    if (rt::truthy(&v_reply) && (rt::truthy(&crate::compose::fallback::_is_a_hedge(&[v_reply.clone()])?) || rt::truthy(&crate::compose::fallback::_nothing_to_stand_behind(&[v_reply.clone()])?))) {
        v_after = crate::compose::the_turn_after::answer_for(&[v_text.clone(), v_memory.clone()])?;
        if rt::truthy(&v_after) {
            return Ok(v_after.clone());
        }
    }
    if (rt::truthy(&v_reply) && rt::truthy(&crate::compose::fallback::_is_a_hedge(&[v_reply.clone()])?)) {
        v_own = crate::compose::their_day::own_fact_for(&[v_text.clone(), v_memory.clone()])?;
        if rt::truthy(&v_own) {
            return Ok(v_own.clone());
        }
        v_parts = crate::compose::no_page::reply_for(&[v_text.clone(), v_memory.clone()])?;
        if rt::truthy(&v_parts) {
            return Ok(v_parts.clone());
        }
    }
    if (rt::truthy(&v_reply) && (rt::truthy(&crate::compose::fallback::_is_a_hedge(&[v_reply.clone()])?) || rt::truthy(&crate::compose::fallback::_is_an_ask_which_bit(&[v_reply.clone()])?))) {
        v_course = crate::compose::the_course_of_it::reply_for(&[v_text.clone(), v_memory.clone()])?;
        if rt::truthy(&v_course) {
            return Ok(v_course.clone());
        }
    }
    v_deciding = crate::compose::liveask::answer_for(&[v_text.clone(), v_memory.clone(), v_reply.clone()])?;
    if rt::truthy(&v_deciding) {
        return Ok(v_deciding.clone());
    }
    if (rt::truthy(&v_reply) && rt::truthy(&crate::compose::fallback::_is_a_hedge(&[v_reply.clone()])?)) {
        v_one_half = crate::compose::missing_half::the_missing_half(&[v_text.clone(), v_memory.clone()])?;
        if rt::truthy(&v_one_half) {
            return Ok(v_one_half.clone());
        }
    }
    if (rt::truthy(&v_reply) && rt::truthy(&crate::compose::fallback::_is_a_hedge(&[v_reply.clone()])?)) {
        if !rt::truthy(&v_a_comment) {
            v_plain = crate::memory::detail::the_plain_ask(&[v_text.clone(), v_memory.clone()])?;
            if rt::truthy(&v_plain) {
                return Ok(v_plain.clone());
            }
        }
        v_on_screen = crate::compose::onscreen::the_answer_on_screen(&[v_text.clone(), v_memory.clone()])?;
        if rt::truthy(&v_on_screen) {
            return Ok(v_on_screen.clone());
        }
    }
    if (rt::truthy(&v_reply) && rt::truthy(&crate::compose::fallback::_is_a_hedge(&[v_reply.clone()])?)) {
        let _ = rt::import_from(crate::memory::ID, "asked_about")?;
        v_asked = crate::memory::asked_about::the_answer_this_chat_gave(&[v_text.clone(), v_memory.clone()])?;
        if rt::truthy(&v_asked) {
            return Ok(v_asked.clone());
        }
    }
    if rt::truthy(&v_reply) {
        v_not_good = crate::compose::rotten_luck::answer_for(&[v_text.clone(), v_memory.clone(), v_reply.clone()])?;
        if rt::truthy(&v_not_good) {
            return Ok(v_not_good.clone());
        }
    }
    v_low_day = crate::compose::nottheirbest::answer_for(&[v_text.clone(), v_reply.clone(), v_memory.clone()])?;
    if rt::truthy(&v_low_day) {
        return Ok(v_low_day.clone());
    }
    if (rt::truthy(&v_reply) && rt::contains(&V::list({ let mut l16: Vec<V> = Vec::new();
    for x17 in rt::iter(&rt::g(crate::compose::fallback::n::G_UNKNOWN))? {
    let v_line = x17;
    l16.push(rt::slice(&v_line, &V::None, &V::Int(40), &V::None)?);
    }
l16 }), &rt::slice(&v_reply, &V::None, &V::Int(40), &V::None)?)?) {
        v_only = crate::compose::only_they_know::answer_for(&[v_text.clone(), v_memory.clone()])?;
        if rt::truthy(&v_only) {
            return Ok(v_only.clone());
        }
    }
    if (rt::truthy(&v_reply) && (rt::truthy(&crate::compose::fallback::_is_a_hedge(&[v_reply.clone()])?) || rt::truthy(&crate::compose::a_document_lives_with_an_office::a_map_app_line(&[v_reply.clone()])?) || rt::truthy(&crate::compose::a_document_lives_with_an_office::a_lost_record(&[v_text.clone(), v_reply.clone()])?))) {
        v_held = crate::compose::a_document_lives_with_an_office::answer_for(&[v_text.clone(), v_memory.clone(), v_reply.clone()])?;
        if rt::truthy(&v_held) {
            return Ok(v_held.clone());
        }
    }
    if (rt::truthy(&v_reply) && (rt::truthy(&crate::compose::fallback::_is_a_hedge(&[v_reply.clone()])?) || rt::contains(&rt::g(crate::compose::find_a_place::n::G_A_NOD), &v_reply)?)) {
        v_here = if rt::truthy(&crate::compose::find_a_place::already_a_route(&[v_reply.clone()])?) { V::None } else { crate::compose::find_a_place::answer_for(&[v_text.clone(), v_memory.clone()])? };
        if rt::truthy(&v_here) {
            return Ok(v_here.clone());
        }
    }
    if rt::truthy(&v_reply) {
        v_handed = crate::compose::onmybehalf::answer_for(&[v_text.clone(), v_memory.clone(), v_reply.clone()])?;
        if rt::truthy(&v_handed) {
            return Ok(v_handed.clone());
        }
    }
    if (rt::truthy(&v_reply) && rt::truthy(&crate::compose::fallback::_is_a_hedge(&[v_reply.clone()])?)) {
        v_judged = crate::compose::a_place_nobody_can_see::answer_for(&[v_text.clone(), v_memory.clone(), v_reply.clone()])?;
        if rt::truthy(&v_judged) {
            return Ok(v_judged.clone());
        }
    }
    if (rt::truthy(&v_reply) && rt::truthy(&crate::compose::fallback::_is_a_hedge(&[v_reply.clone()])?)) {
        let _ = rt::import_from(crate::compose::ID, "what_i_do_know")?;
        v_known = crate::compose::what_i_do_know::reply_for(&[v_text.clone(), v_memory.clone(), v_reply.clone()])?;
        if rt::truthy(&v_known) {
            return Ok(v_known.clone());
        }
    }
    if rt::truthy(&crate::memory::repeat::answers_nothing(&[v_reply.clone()])?) {
        v_part = crate::memory::repeat::the_part_asked(&[v_text.clone(), v_memory.clone()])?;
        if rt::truthy(&v_part) {
            return Ok(v_part.clone());
        }
        if !rt::truthy(&crate::memory::repeat::the_advice_was_to_get_seen(&[v_memory.clone()])?) {
            v_knows = crate::memory::repeat::what_it_knows(&[v_text.clone(), v_memory.clone()])?;
            if rt::truthy(&v_knows) {
                return Ok(v_knows.clone());
            }
        }
    }
    v_understood = rt::get(&v_memory, rt::k(K + 3 /* understood */))?;
    v_clean = { let o18 = if rt::isa(&v_understood, &[B::dict]) { rt::get(&v_understood, rt::k(K + 4 /* clean */))? } else { V::None }; if rt::truthy(&o18) { o18 } else { rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::lower(&v_text)?)?], &[])? } };
    v_thinner = { let o22 = V::Bool(rt::truthy(&v_reply)); if !rt::truthy(&o22) { o22 } else { { let o21 = crate::compose::fallback::_in_a_pool(&[v_reply.clone(), V::tuple(vec![rt::g(crate::compose::fallback::n::G_NEUTRAL)])])?; if rt::truthy(&o21) { o21 } else { { let o20 = crate::compose::fallback::_is_a_hedge(&[v_reply.clone()])?; if !rt::truthy(&o20) { o20 } else { { let o19 = crate::compose::findout::reads_as_busy(&[v_clean.clone()])?; if rt::truthy(&o19) { o19 } else { V::Bool(!rt::truthy(&crate::compose::findout::says_where_to_look(&[v_reply.clone()])?)) } } } } } } } };
    if rt::truthy(&v_thinner) {
        v_elsewhere = { let o23 = crate::compose::findout::pool(&[v_clean.clone(), v_memory.clone()])?; if rt::truthy(&o23) { o23 } else { crate::compose::findout::more_about_the_journey(&[v_clean.clone(), v_memory.clone()])? } };
        if (!rt::truthy(&v_elsewhere) && rt::truthy(&crate::compose::fallback::_in_a_pool(&[v_reply.clone(), V::tuple(vec![rt::g(crate::compose::fallback::n::G_NEUTRAL)])])?)) {
            v_elsewhere = crate::compose::findout::pool_over_a_receipt(&[v_clean.clone()])?;
        }
        if rt::truthy(&v_elsewhere) {
            return Ok(crate::compose::fallback_chain::_choose(&[v_elsewhere.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
        }
    }
    if (rt::truthy(&v_reply) && rt::truthy(&crate::compose::fallback::_is_a_hedge(&[v_reply.clone()])?)) {
        v_looked = crate::compose::findout::on_the_thing(&[v_text.clone(), v_memory.clone(), rt::get(&v_memory, rt::k(K + 3 /* understood */))?])?;
        if rt::truthy(&v_looked) {
            return Ok(v_looked.clone());
        }
    }
    if (rt::truthy(&v_reply) && (rt::truthy(&crate::compose::fallback::_is_a_hedge(&[v_reply.clone()])?) || rt::truthy(&crate::compose::gap::names_only_a_page(&[v_reply.clone()])?)) && !rt::truthy(&crate::compose::gap::names_the_paper(&[v_reply.clone()])?)) {
        v_gap_lines = crate::compose::gap::pool(&[v_clean.clone(), V::None])?;
        if rt::truthy(&v_gap_lines) {
            return Ok(crate::compose::fallback_chain::_choose(&[v_gap_lines.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
        }
    }
    v_a_place = { let o25 = crate::compose::fallback::_is_a_hedge(&[v_reply.clone()])?; if rt::truthy(&o25) { o25 } else { { let o24 = crate::compose::fallback::_in_a_pool(&[v_reply.clone(), V::tuple(vec![rt::g(crate::compose::fallback::n::G_NEUTRAL), rt::g(crate::compose::fallback::n::G_A_SMALL_DAY)])])?; if rt::truthy(&o24) { o24 } else { crate::memory::ack::reads_as_a_receipt(&[v_reply.clone()])? } } } };
    if (!rt::truthy(&v_a_place) && rt::truthy(&crate::compose::hands::writes_the_words(&[v_text.clone()])?)) {
        v_a_place = crate::compose::fallback::_in_a_pool(&[v_reply.clone(), V::tuple(vec![rt::g(crate::compose::fallback::n::G_ACTS_FOR_ME)])])?;
    }
    if rt::truthy(&v_a_place) {
        v_hands_reply = crate::compose::hands::reply_for(&[v_text.clone(), v_memory.clone()])?;
        if rt::truthy(&v_hands_reply) {
            return Ok(v_hands_reply.clone());
        }
    }
    if (rt::truthy(&v_reply) && rt::truthy(&crate::compose::fallback::_is_a_hedge(&[v_reply.clone()])?)) {
        v_own_life = crate::compose::their_life::reply_for(&[v_text.clone(), v_memory.clone()])?;
        if rt::truthy(&v_own_life) {
            return Ok(v_own_life.clone());
        }
    }
    return Ok(v_reply.clone());
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The reply, with any "where were we" taken out when nothing has been said before it.
///
/// A chat's first line has no earlier thread: an apology for being quiet ("sorry ive been quiet,
/// its been a rough week") is the first thing the person has said, and "Where were we?" asks them
/// to resume a conversation that does not exist. Only a reply whose last sentence points back is
/// touched, only when the bot has not answered anything yet, and the rest of the reply is kept as
/// it is, so a card that answers something keeps its whole answer.
pub fn first_line_points_back_at_nothing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said_before = V::Undef;
    let mut v_sentences = V::Undef;
    let mut v_kept = V::Undef;
    if (!rt::isa(&v_reply, &[B::str]) || !rt::truthy(&rt::strip(&v_reply)?)) {
        return Ok(v_reply.clone());
    }
    v_memory = if rt::isa(&v_memory, &[B::dict]) { v_memory.clone() } else { V::dict(rt::Dict::default()) };
    v_said_before = V::list({ let mut l27: Vec<V> = Vec::new();
    for x28 in rt::iter(&{ let o29 = rt::get(&v_memory, rt::k(K + 0 /* turns */))?; if rt::truthy(&o29) { o29 } else { V::list(vec![]) } })? {
    let v_one = x28;
    if !rt::isa(&v_one, &[B::dict]) { continue; }
    l27.push(v_one.clone());
    }
l27 });
    if { let mut r30 = false;
    'g30: for x31 in rt::iter(&v_said_before)? {
    let v_one = x31;
    if rt::truthy(&rt::strip(&rt::str(&{ let o32 = rt::get(&v_one, rt::k(K + 5 /* bot */))?; if rt::truthy(&o32) { o32 } else { rt::k(K + 1 /*  */).clone() } }))?) { r30 = true; break 'g30; }
    }
r30 } {
        return Ok(v_reply.clone());
    }
    v_sentences = V::list({ let mut l33: Vec<V> = Vec::new();
    for x34 in rt::iter(&rt::method(&rt::g(n::G_SENTENCE), "split", &[rt::strip(&v_reply)?], &[])?)? {
    let v_one = x34;
    if !rt::truthy(&rt::strip(&v_one)?) { continue; }
    l33.push(v_one.clone());
    }
l33 });
    if (!rt::truthy(&v_sentences) || !rt::truthy(&rt::method(&rt::g(n::G__POINTS_BACK), "match", &[rt::strip(&rt::index(&v_sentences, &V::Int(-1))?)?], &[])?)) {
        return Ok(v_reply.clone());
    }
    v_kept = rt::join(rt::k(K + 2 /*   */), { let mut l35: Vec<V> = Vec::new();
    for x36 in rt::iter(&rt::slice(&v_sentences, &V::None, &V::Int(-1), &V::None)?)? {
    let v_one = x36;
    if !rt::truthy(&rt::strip(&v_one)?) { continue; }
    l35.push(v_one.clone());
    }
l35 })?;
    if !rt::truthy(&v_kept) {
        return Ok(rt::g(n::G__GO_ON));
    }
    return Ok(if rt::gt(&V::int(rt::len(&rt::split(&v_kept)?)?), &V::Int(6))? { v_kept.clone() } else { rt::add(&rt::add(&v_kept, rt::k(K + 2 /*   */))?, &rt::g(n::G__GO_ON))? });
}
static SIG_first_line_points_back_at_nothing: rt::Sig = rt::Sig { name: "first_line_points_back_at_nothing", params: &["reply", "memory"], positional: 2, vararg: false, kwarg: false };

/// The answer's sentences, with a boundary inside an open quotation left alone.
///
/// A card often quotes the words a person can say ("Say it as a preference and not as a
/// rejection, once, warmly: 'I love that you think of me - could we do a coffee and a walk
/// instead of a top? I only wear two of them.' Then make it easy for her..."). The question mark
/// is inside the quotation, so the card's sentence runs on past it, and splitting there handed
/// the person "I only wear two of them.' Then make it easy for her..." - a leftover that opens
/// mid-quote, which can never read right.
pub fn sentences_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_start = V::Undef;
    let mut v_match = V::Undef;
    let mut v_piece = V::Undef;
    let p37_0 = V::list(vec![]);
    let p37_1 = V::Int(0);
    v_out = p37_0;
    v_start = p37_1;
    'l39: for x38 in rt::iter(&rt::method(&rt::g(n::G_SENTENCE), "finditer", &[v_answer.clone()], &[])?)? {
        v_match = x38;
        v_piece = rt::slice(&v_answer, &v_start, &rt::method(&v_match, "start", &[], &[])?, &V::None)?;
        if rt::truthy(&rt::rem(&V::int(rt::len(&rt::method(&rt::g(n::G_QUOTE_MARK), "findall", &[v_piece.clone()], &[])?)?), &V::Int(2))?) {
            continue 'l39;
        }
        let _ = rt::method(&v_out, "append", &[rt::strip(&v_piece)?], &[])?;
        v_start = rt::method(&v_match, "end", &[], &[])?;
    }
    let _ = rt::method(&v_out, "append", &[rt::strip(&rt::slice(&v_answer, &v_start, &V::None, &V::None)?)?], &[])?;
    return Ok(V::list({ let mut l40: Vec<V> = Vec::new();
    for x41 in rt::iter(&v_out)? {
    let v_one = x41;
    if !rt::truthy(&v_one) { continue; }
    l40.push(v_one.clone());
    }
l40 }));
}
static SIG_sentences_of: rt::Sig = rt::Sig { name: "sentences_of", params: &["answer"], positional: 1, vararg: false, kwarg: false };

/// True when the step they report is one of the answer's own, so its next step is theirs.
pub fn _a_step_of_this_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_answer = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_theirs = V::Undef;
    let mut v_restarting = V::Undef;
    let mut v_word = V::Undef;
    v_words = V::list({ let mut l42: Vec<V> = Vec::new();
    for x43 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 6 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o44 = v_text.clone(); if rt::truthy(&o44) { o44 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)? {
    let v_word = x43;
    if !(rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))? && !rt::contains(&rt::g(n::G_PLAIN), &v_word)?) { continue; }
    l42.push(v_word.clone());
    }
l42 });
    v_theirs = V::set({ let mut t45 = rt::Set::default();
    for x46 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 6 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o47 = v_answer.clone(); if rt::truthy(&o47) { o47 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)? {
    let v_word = x46;
    let y45 = rt::slice(&v_word, &V::None, &V::Int(5), &V::None)?;
    rt::set_put(&mut t45, y45)?;
    }
t45 });
    v_restarting = V::Bool((rt::truthy(&rt::method(&rt::g(n::G_RESTART), "search", &[rt::lower(&rt::str(&{ let o49 = v_text.clone(); if rt::truthy(&o49) { o49 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_RESTART), "search", &[rt::lower(&rt::str(&{ let o50 = v_answer.clone(); if rt::truthy(&o50) { o50 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)));
    'l52: for x51 in rt::iter(&v_words)? {
        v_word = x51;
        if (rt::contains(&v_theirs, &rt::slice(&v_word, &V::None, &V::Int(5), &V::None)?)? || (rt::truthy(&v_restarting) && rt::truthy(&rt::method(&rt::g(n::G_RESTART), "search", &[v_word.clone()], &[])?))) {
            continue 'l52;
        }
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&v_words)));
}
static SIG__a_step_of_this_answer: rt::Sig = rt::Sig { name: "_a_step_of_this_answer", params: &["text", "answer"], positional: 2, vararg: false, kwarg: false };

/// True when the line says what they will do and when, rather than how things are.
///
/// Both halves are needed. A time on its own is a detail ("it started in the garden on
/// saturday") and a doing verb on its own is not ahead of them ("check the queue") - it is the
/// two together, with the doing not yet in the past, that puts the line in the future: "im
/// taking it back tomorrow", "i'll do it at the weekend", "get someone in next week".
pub fn _a_plan_for_later(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_doing = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G_DONE_A_STEP), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_A_TIME_AHEAD), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    'l54: for x53 in rt::iter(&rt::method(&rt::g(n::G_A_DOING_SOON), "finditer", &[v_text.clone()], &[])?)? {
        v_doing = x53;
        if !rt::truthy(&rt::method(&rt::g(n::G_PAST_TENSE), "search", &[rt::method(&v_doing, "group", &[V::Int(0)], &[])?], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_plan_for_later: rt::Sig = rt::Sig { name: "_a_plan_for_later", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line is a detail of that answer rather than news of its own.
///
/// A place or a thing named, a pronoun said about it, or a step reported as done is about the
/// answer whatever the answer is. A fact of theirs ("my review is next month") is only about
/// the answer when the answer is about the thing it names: "my daughter is allergic to milk"
/// came after an answer about nuts, and the leftover of that answer - "check the labels on
/// chocolate, muesli, pesto and satay, and anything marked 'may contain nuts'" - was handed back
/// as advice about milk, which is a wrong fact about a child's allergy. Nothing in the answer was
/// about the daughter or the milk, so the line is news and keeps the composer's own reply.
pub fn _answers_the_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_answer = a[1].clone();
    let mut v_turns = a[2].clone();
    let mut v_named = V::Undef;
    let mut v_asked_before = V::Undef;
    if (rt::truthy(&rt::method(&rt::g(n::G_A_DETAIL_OF_IT), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_DONE_A_STEP), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_A_FACT_OF_THEIRS), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_named = rt::b(B::set, &[crate::compose::fallback::content_words(&[v_text.clone()])?], &[])?;
    if rt::meets(&v_named, &rt::b(B::set, &[crate::compose::fallback::content_words(&[v_answer.clone()])?], &[])?)? {
        return Ok(V::Bool(true));
    }
    v_asked_before = rt::join(rt::k(K + 2 /*   */), { let mut l55: Vec<V> = Vec::new();
    for x56 in rt::iter(&rt::slice(&v_turns, &V::Int(-1), &V::None, &V::None)?)? {
    let v_one = x56;
    l55.push(rt::str(&{ let o57 = rt::get(&v_one, rt::k(K + 7 /* user */))?; if rt::truthy(&o57) { o57 } else { rt::k(K + 1 /*  */).clone() } }));
    }
l55 })?;
    return Ok(V::Bool(!rt::meets(&v_named, &rt::b(B::set, &[crate::compose::fallback::content_words(&[v_asked_before.clone()])?], &[])?)?));
}
static SIG__answers_the_line: rt::Sig = rt::Sig { name: "_answers_the_line", params: &["text", "answer", "turns"], positional: 3, vararg: false, kwarg: false };

/// True when the reply is the person's own words back, with no claim added.
///
/// The composer's ack ("Got it - you've turned it off and on") keeps the person's words and
/// adds a receipt, so the test is on the person's words: three quarters of what they said is in
/// the reply, and at least two of their words are. A reply that says something else shares
/// nothing with the line, which is how a real answer is told from a receipt.
pub fn _said_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_mine = V::Undef;
    let mut v_theirs = V::Undef;
    let mut v_shared = V::Undef;
    v_mine = crate::compose::fallback::_the_words(&[v_text.clone()])?;
    v_theirs = crate::compose::fallback::_the_words(&[v_said.clone()])?;
    if (rt::lt(&V::int(rt::len(&v_mine)?), &V::Int(2))? || !rt::truthy(&v_theirs)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&crate::compose::fallback::_is_a_hedge(&[v_said.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_shared = rt::bit_and(&v_mine, &v_theirs)?;
    return Ok(V::Bool((rt::ge(&V::int(rt::len(&v_shared)?), &V::Int(2))? && rt::ge(&rt::div(&V::int(rt::len(&v_shared)?), &V::int(rt::len(&v_mine)?))?, &V::Float(0.6))?)));
}
static SIG__said_back: rt::Sig = rt::Sig { name: "_said_back", params: &["text", "said"], positional: 2, vararg: false, kwarg: false };

/// The part of the last answer the person has not had yet, or "" when there is none.
///
/// "the wifi keeps dropping in the back bedroom" is answered with two sentences, the second of
/// which is the branch for one room still dropping; "its fine in the kitchen" then got the
/// composer's echo back - "Got it - it's fine in the kitchen" - with the branch still on the
/// screen. The person has answered the answer, so the reply is the answer's second sentence, not
/// their own words.
///
/// It is asked only of a reply that is an echo: a module that can answer for itself has already
/// answered, and a real line from the composer is never replaced. The line has to be short and
/// not a question, and the leftover has to hold a step, so a sign-off is not said back. A line
/// that says what they will do about it, and when, is a plan for later: "call the plumber on
/// monday" has read the answer, so the rest of it is not what they are waiting for.
pub fn the_step_they_have_not_had(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = a[2].clone();
    let mut v_an_echo = V::Undef;
    let mut v_a_step_done = V::Undef;
    let mut v_words = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_answer = V::Undef;
    let mut v_sentences = V::Undef;
    let mut v_candidates = V::Undef;
    let mut v_did_a_step = V::Undef;
    let mut v_match = V::Undef;
    let mut v_after = V::Undef;
    let mut v_leftover = V::Undef;
    let mut v_low = V::Undef;
    v_said = rt::strip(&rt::str(&{ let o58 = v_said.clone(); if rt::truthy(&o58) { o58 } else { rt::k(K + 1 /*  */).clone() } }))?;
    v_an_echo = self::_said_back(&[v_text.clone(), v_said.clone()])?;
    v_a_step_done = { let o59 = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_DONE_A_STEP), "search", &[v_text.clone()], &[])?)); if !rt::truthy(&o59) { o59 } else { crate::compose::fallback_chain::_a_small_day(&[v_text.clone(), v_memory.clone()])? } };
    if (!rt::truthy(&v_said) || !(rt::truthy(&v_an_echo) || rt::truthy(&v_a_step_done))) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if rt::truthy(&crate::compose::fallback::is_a_forecast(&[v_said.clone()])?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if rt::truthy(&crate::compose::fallback::is_a_forecast(&[v_said.clone()])?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if (rt::contains(&v_said, rt::k(K + 8 /* ? */))? && !(rt::truthy(&v_a_step_done) && !rt::truthy(&v_an_echo))) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_words = rt::b(B::re_findall, &[rt::k(K + 6 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o60 = v_text.clone(); if rt::truthy(&o60) { o60 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    if (!rt::truthy(&v_words) || rt::gt(&V::int(rt::len(&v_words)?), &V::Int(12))? || rt::contains(&rt::str(&{ let o61 = v_text.clone(); if rt::truthy(&o61) { o61 } else { rt::k(K + 1 /*  */).clone() } }), rt::k(K + 8 /* ? */))?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_turns = V::list({ let mut l62: Vec<V> = Vec::new();
    for x63 in rt::iter(&{ let o64 = rt::get(&v_memory, rt::k(K + 0 /* turns */))?; if rt::truthy(&o64) { o64 } else { V::list(vec![]) } })? {
    let v_one = x63;
    if !rt::isa(&v_one, &[B::dict]) { continue; }
    l62.push(v_one.clone());
    }
l62 });
    v_answer = if rt::truthy(&v_turns) { rt::strip(&rt::str(&{ let o65 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 5 /* bot */))?; if rt::truthy(&o65) { o65 } else { rt::k(K + 1 /*  */).clone() } }))? } else { rt::k(K + 1 /*  */).clone() };
    if (!rt::truthy(&v_answer) || !rt::truthy(&self::_answers_the_line(&[v_text.clone(), v_answer.clone(), v_turns.clone()])?)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if rt::truthy(&self::_the_answer_again(&[v_answer.clone(), v_turns.clone()])?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_PUSHING_BACK), "search", &[v_text.clone()], &[])?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_NEW_FACT_ABOUT_SOMEONE), "search", &[v_text.clone()], &[])?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if rt::truthy(&self::_a_plan_for_later(&[v_text.clone()])?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if (rt::truthy(&crate::compose::fallback::reads_as_a_verdict(&[v_text.clone(), v_memory.clone()])?) || rt::truthy(&crate::compose::fallback::a_verdict_stands_down(&[v_memory.clone()])?)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if (rt::truthy(&v_a_step_done) && !rt::truthy(&v_an_echo) && !rt::truthy(&self::_a_step_of_this_answer(&[v_text.clone(), v_answer.clone()])?)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_sentences = self::sentences_of(&[v_answer.clone()])?;
    v_candidates = V::list(vec![]);
    if (rt::gt(&V::int(rt::len(&v_sentences)?), &V::Int(1))? && !(rt::truthy(&v_a_step_done) && !rt::truthy(&v_an_echo))) {
        let _ = rt::method(&v_candidates, "append", &[rt::method(rt::k(K + 2 /*   */), "join", &[rt::slice(&v_sentences, &V::Int(1), &V::Int(3), &V::None)?], &[])?], &[])?;
    }
    v_did_a_step = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_DONE_A_STEP), "search", &[v_text.clone()], &[])?));
    'l67: for x66 in rt::iter(&rt::method(&rt::g(n::G_THEN_TAIL), "finditer", &[v_answer.clone()], &[])?)? {
        v_match = x66;
        if (!rt::truthy(&v_did_a_step) && !rt::truthy(&self::_said_back(&[v_text.clone(), rt::slice(&v_answer, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?])?)) {
            continue 'l67;
        }
        v_after = rt::strip(&rt::slice(&v_answer, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?)?;
        if rt::truthy(&v_after) {
            let _ = rt::method(&v_candidates, "append", &[rt::add(&rt::method(&rt::index(&v_after, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_after, &V::Int(1), &V::None, &V::None)?)?], &[])?;
        }
        break 'l67;
    }
    'l69: for x68 in rt::iter(&v_candidates)? {
        v_leftover = x68;
        v_low = rt::lower(&v_leftover)?;
        if (rt::lt(&V::int(rt::len(&rt::split(&v_leftover)?)?), &V::Int(6))? || rt::truthy(&rt::method(&v_low, "startswith", &[rt::g(n::G_SIGNING_OFF)], &[])?)) {
            continue 'l69;
        }
        if !rt::truthy(&crate::memory::detail::stands_alone(&[v_leftover.clone()])?) {
            continue 'l69;
        }
        if rt::truthy(&rt::method(&rt::method(&v_leftover, "rstrip", &[], &[])?, "endswith", &[rt::k(K + 8 /* ? */).clone()], &[])?) {
            continue 'l69;
        }
        if !{ let mut r70 = false;
        'g70: for x71 in rt::iter(&rt::g(n::G_A_STEP_IN_IT))? {
        let v_step = x71;
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 9 /* \\b */), &v_step)?, rt::k(K + 10 /* \\w* */))?, v_low.clone()], &[])?) { r70 = true; break 'g70; }
        }
r70 } {
            continue 'l69;
        }
        return Ok(v_leftover.clone());
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG_the_step_they_have_not_had: rt::Sig = rt::Sig { name: "the_step_they_have_not_had", params: &["text", "memory", "said"], positional: 3, vararg: false, kwarg: false };

/// True when the last reply is an earlier answer of the bot's, said again.
///
/// The memory store hands the last answer back with a short lead-in ("Sure - ...") when the person
/// asks to hear it again, and nothing in that is un-had: it is the answer they have just read.
/// After "come again?" over the Lisbon answer, the next line - a new fact about Sintra - was
/// answered with "May is warm and busy, so book the tower and the popular restaurants ahead", the
/// tail of the answer they had been given a moment before, instead of the fact being taken down.
pub fn _the_answer_again(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_turns = a[1].clone();
    let mut v_low = V::Undef;
    let mut v_one = V::Undef;
    let mut v_earlier = V::Undef;
    v_low = rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o72 = v_answer.clone(); if rt::truthy(&o72) { o72 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    'l74: for x73 in rt::iter(&rt::slice(&v_turns, &V::None, &V::Int(-1), &V::None)?)? {
        v_one = x73;
        v_earlier = rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o75 = rt::get(&v_one, rt::k(K + 5 /* bot */))?; if rt::truthy(&o75) { o75 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
        if (rt::ge(&V::int(rt::len(&rt::split(&v_earlier)?)?), &V::Int(6))? && rt::contains(&v_low, &v_earlier)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_answer_again: rt::Sig = rt::Sig { name: "_the_answer_again", params: &["answer", "turns"], positional: 2, vararg: false, kwarg: false };

/// True when the composer's own line is the answer, whatever else proposed.
pub fn takes_as_it_comes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    return Ok({ let o82 = crate::compose::fallback::reads_as_about_itself(&[v_text.clone(), v_memory.clone()])?; if rt::truthy(&o82) { o82 } else { { let o81 = crate::compose::fallback::reads_as_a_tight_week(&[v_text.clone(), v_memory.clone()])?; if rt::truthy(&o81) { o81 } else { { let o80 = crate::compose::fallback::a_continuation_of_the_tight_week(&[v_memory.clone(), v_text.clone()])?; if rt::truthy(&o80) { o80 } else { { let o79 = crate::compose::fallback::reads_as_small_talk(&[v_text.clone(), v_memory.clone()])?; if rt::truthy(&o79) { o79 } else { { let o78 = V::Bool(!rt::is_none(&crate::compose::quantity::the_figure_against_the_answer(&[v_text.clone(), v_memory.clone()])?)); if rt::truthy(&o78) { o78 } else { { let o77 = crate::compose::moving::reads_as_a_move_cheered(&[v_text.clone()])?; if rt::truthy(&o77) { o77 } else { { let o76 = crate::compose::who_to_see::replies_to_a_who_to_see(&[v_text.clone(), v_memory.clone()])?; if rt::truthy(&o76) { o76 } else { crate::compose::fallback_chain::takes_as_it_comes(&[v_text.clone(), v_memory.clone()])? } } } } } } } } } } } } } });
}
static SIG_takes_as_it_comes: rt::Sig = rt::Sig { name: "takes_as_it_comes", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_breakup, rt::import_from(crate::compose::ID, "breakup")?);
    rt::gset(n::G_fallback, rt::import_from(crate::compose::ID, "fallback")?);
    rt::gset(n::G_findout, rt::import_from(crate::compose::ID, "findout")?);
    rt::gset(n::G_gap, rt::import_from(crate::compose::ID, "gap")?);
    rt::gset(n::G_moving, rt::import_from(crate::compose::ID, "moving")?);
    rt::gset(n::G_quantity, rt::import_from(crate::compose::ID, "quantity")?);
    rt::gset(n::G_no_page, rt::import_from(crate::compose::ID, "no_page")?);
    rt::gset(n::G_the_course_of_it, rt::import_from(crate::compose::ID, "the_course_of_it")?);
    rt::gset(n::G_checking, rt::import_from(crate::compose::ID, "checking")?);
    rt::gset(n::G_goodnews, rt::import_from(crate::compose::ID, "goodnews")?);
    rt::gset(n::G_griefplea, rt::import_from(crate::compose::ID, "griefplea")?);
    rt::gset(n::G_hands, rt::import_from(crate::compose::ID, "hands")?);
    rt::gset(n::G_how_it_went, rt::import_from(crate::compose::ID, "how_it_went")?);
    rt::gset(n::G_liveask, rt::import_from(crate::compose::ID, "liveask")?);
    rt::gset(n::G_missing_half, rt::import_from(crate::compose::ID, "missing_half")?);
    rt::gset(n::G_onscreen, rt::import_from(crate::compose::ID, "onscreen")?);
    rt::gset(n::G_own_facts, rt::import_from(crate::compose::ID, "own_facts")?);
    rt::gset(n::G_plans, rt::import_from(crate::compose::ID, "plans")?);
    rt::gset(n::G_stretches, rt::import_from(crate::compose::ID, "stretches")?);
    rt::gset(n::G_safety_doubt, rt::import_from(crate::compose::ID, "safety_doubt")?);
    rt::gset(n::G_only_they_know, rt::import_from(crate::compose::ID, "only_they_know")?);
    rt::gset(n::G_rule, rt::import_from(crate::compose::ID, "rule")?);
    rt::gset(n::G_their_day, rt::import_from(crate::compose::ID, "their_day")?);
    rt::gset(n::G_their_life, rt::import_from(crate::compose::ID, "their_life")?);
    rt::gset(n::G_taste, rt::import_from(crate::compose::ID, "taste")?);
    rt::gset(n::G_the_turn_after, rt::import_from(crate::compose::ID, "the_turn_after")?);
    rt::gset(n::G_find_a_place, rt::import_from(crate::compose::ID, "find_a_place")?);
    rt::gset(n::G_onmybehalf, rt::import_from(crate::compose::ID, "onmybehalf")?);
    rt::gset(n::G_a_document_lives_with_an_office, rt::import_from(crate::compose::ID, "a_document_lives_with_an_office")?);
    rt::gset(n::G_a_place_nobody_can_see, rt::import_from(crate::compose::ID, "a_place_nobody_can_see")?);
    rt::gset(n::G_ack, rt::import_from(crate::memory::ID, "ack")?);
    rt::gset(n::G_detail, rt::import_from(crate::memory::ID, "detail")?);
    rt::gset(n::G_matters, rt::import_from(crate::memory::ID, "matters")?);
    rt::gset(n::G_obstacle, rt::import_from(crate::memory::ID, "obstacle")?);
    rt::gset(n::G_repeat, rt::import_from(crate::memory::ID, "repeat")?);
    rt::gset(n::G_too_late, rt::import_from(crate::memory::ID, "too_late")?);
    rt::gset(n::G_pleased, rt::import_from(crate::compose::ID, "pleased")?);
    rt::gset(n::G_rotten_luck, rt::import_from(crate::compose::ID, "rotten_luck")?);
    rt::gset(n::G_said_about_me, rt::import_from(crate::compose::ID, "said_about_me")?);
    rt::gset(n::G_nottheirbest, rt::import_from(crate::compose::ID, "nottheirbest")?);
    rt::gset(n::G_no_eyes, rt::import_from(crate::compose::ID, "no_eyes")?);
    rt::gset(n::G_who_to_see, rt::import_from(crate::compose::ID, "who_to_see")?);
    rt::gset(n::G_remark, rt::import_from(crate::compose::ID, "remark")?);
    rt::gset(n::G_setting_off, rt::import_from(crate::compose::ID, "setting_off")?);
    rt::gset(n::G_ack, rt::import_from(crate::memory::ID, "ack")?);
    rt::gset(n::G_back_again, rt::import_from(crate::memory::ID, "back_again")?);
    rt::gset(n::G_their_feeling, rt::import_from(crate::memory::ID, "their_feeling")?);
    rt::gset(n::G_PRIORITY, V::Int(-1000));
    rt::gset(n::G_A_REFERS_BACK, rt::pattern(rt::k(K + 11), &V::Int(0))?);
    rt::gset(n::G_NOTHING_BEFORE_IT, rt::k(K + 12).clone());
    rt::gset(n::G__a_line_pointing_back_at_nothing, rt::def(&SIG__a_line_pointing_back_at_nothing, vec![], self::_a_line_pointing_back_at_nothing));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    rt::gset(n::G_A_STEP_IN_IT, rt::k(K + 13).clone());
    rt::gset(n::G_PUSHING_BACK, rt::pattern(rt::k(K + 14 /* \\b(?:though|but|actually|still|to be honest|honestly)\\b */), &V::Int(2))?);
    rt::gset(n::G_SIGNING_OFF, rt::k(K + 15).clone());
    rt::gset(n::G_SENTENCE, rt::pattern(rt::k(K + 16 /* (?<=[.!?])\\s+ */), &V::Int(0))?);
    rt::gset(n::G_QUOTE_MARK, rt::pattern(rt::k(K + 17 /* [\\u2018\\u2019\\u201c\\u201d\\\"]|(?<![A-Za-z])'|'(?![A-Za-z]) */), &V::Int(0))?);
    rt::gset(n::G__POINTS_BACK, rt::pattern(rt::k(K + 18), &V::Int(2))?);
    rt::gset(n::G__GO_ON, rt::k(K + 19 /* Go on - what has been happening? */).clone());
    rt::gset(n::G_first_line_points_back_at_nothing, rt::def(&SIG_first_line_points_back_at_nothing, vec![], self::first_line_points_back_at_nothing));
    rt::gset(n::G_sentences_of, rt::def(&SIG_sentences_of, vec![], self::sentences_of));
    rt::gset(n::G_THEN_TAIL, rt::pattern(rt::k(K + 20 /* \\bthen\\b,?\\s* */), &V::Int(2))?);
    rt::gset(n::G_PLAIN, rt::b(B::frozenset, &[rt::split(rt::k(K + 21))?], &[])?);
    rt::gset(n::G_RESTART, rt::pattern(rt::k(K + 22), &V::Int(0))?);
    rt::gset(n::G__a_step_of_this_answer, rt::def(&SIG__a_step_of_this_answer, vec![], self::_a_step_of_this_answer));
    rt::gset(n::G_A_DETAIL_OF_IT, rt::pattern(rt::k(K + 23), &V::Int(2))?);
    rt::gset(n::G_A_FACT_OF_THEIRS, rt::pattern(rt::k(K + 24), &V::Int(2))?);
    rt::gset(n::G_DONE_A_STEP, rt::pattern(rt::k(K + 25), &V::Int(2))?);
    rt::gset(n::G_A_TIME_AHEAD, rt::pattern(rt::k(K + 26), &V::Int(2))?);
    rt::gset(n::G_A_DOING_SOON, rt::pattern(rt::k(K + 27), &V::Int(2))?);
    rt::gset(n::G_PAST_TENSE, rt::pattern(rt::k(K + 28 /* ed$ */), &V::Int(2))?);
    rt::gset(n::G_A_NEW_FACT_ABOUT_SOMEONE, rt::pattern(rt::k(K + 29), &V::Int(2))?);
    rt::gset(n::G__a_plan_for_later, rt::def(&SIG__a_plan_for_later, vec![], self::_a_plan_for_later));
    rt::gset(n::G__answers_the_line, rt::def(&SIG__answers_the_line, vec![V::Undef, V::Undef, rt::k(K + 30).clone()], self::_answers_the_line));
    rt::gset(n::G__said_back, rt::def(&SIG__said_back, vec![], self::_said_back));
    rt::gset(n::G_the_step_they_have_not_had, rt::def(&SIG_the_step_they_have_not_had, vec![], self::the_step_they_have_not_had));
    rt::gset(n::G__the_answer_again, rt::def(&SIG__the_answer_again, vec![], self::_the_answer_again));
    rt::gset(n::G_takes_as_it_comes, rt::def(&SIG_takes_as_it_comes, vec![], self::takes_as_it_comes));
    rt::gset(n::G_TAKES_AS_IT_COMES, rt::g(n::G_takes_as_it_comes));
    rt::gset(n::G__said_before, rt::import_from(crate::memory::ID, "again")?);
    rt::gset(n::G_respond, crate::memory::again::replied(&[rt::g_checked(n::G_respond, "respond")?])?);
    rt::gset(n::G__a_detail_dropped, rt::import_from(crate::compose::ID, "a_detail_dropped")?);
    rt::gset(n::G_respond, crate::compose::a_detail_dropped::turned(&[rt::g_checked(n::G_respond, "respond")?])?);
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
