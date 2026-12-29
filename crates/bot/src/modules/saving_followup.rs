//! Generated from `bot/modules/saving_followup.py` by tools/py2rs.py.
//!
//! The follow-up turns of a saving plan, answered before the general readings get them.
//!
//! A saving goal, the date for it and the rate are one question asked over three turns, and only
//! the first of the three says the word "save":
//!
//!     i want to save 2000 pounds    -> "Then start with the smallest version of it" (advice about a
//!                                      habit, which says nothing about money)
//!     by june                       -> "Got it. Is there anything you'd like a hand with?"
//!     im putting by 500 a month     -> "Got it - you're putting by 500 a month."
//!
//! Each of those lines on its own names nothing a knowledge entry can look up, so the readings that
//! answer a subjectless line took them and answered something else. Together they are arithmetic:
//! the goal, the weeks left and the rate give the figure the person actually wants.
//!
//! `bot/memory/saving.py` holds all of the reading. This module is the turn it is asked on: the
//! candidates below are tried in the order a person would ask them, and the first one that
//! recognises the line answers it. Every one of them returns "" for a line it is not about, so a
//! chat with no saving plan in it is untouched.
//!
//! The arithmetic itself is the money entry's - the goal, the date and the weekly figure are what
//! `bot/knowledge/money.py` already works out - so the question is written the way that entry reads
//! it (`saving.rate_question`) and answered in the knowledge base, rather than a second copy of the
//! sums living here.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 486;
const K: u32 = 73096;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 38828;
    pub const G_saving: u32 = 38829;
    pub const G_understand: u32 = 38830;
    pub const G_answers: u32 = 38831;
    pub const G_PRIORITY: u32 = 38832;
    pub const G_ANSWERS: u32 = 38833;
    pub const G_A_LENGTH_IN_MONTHS: u32 = 38834;
    pub const G__lower_first: u32 = 38835;
    pub const G__the_money_answer: u32 = 38836;
    pub const G__SEEN: u32 = 38837;
    pub const G__the_reply: u32 = 38838;
    pub const G_respond: u32 = 38839;
    pub const G_TAKES_AS_IT_COMES: u32 = 38840;
    pub const G__read: u32 = 38841;
    pub const G__said_before: u32 = 38842;
}


/// The answer with its first letter lowered, for a lead-in sentence to run into.
pub fn _lower_first(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::str(&{ let o1 = v_answer.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } });
    if (!rt::truthy(&v_text) || !rt::truthy(&rt::method(&rt::index(&v_text, &V::Int(0))?, "isupper", &[], &[])?) || rt::truthy(&rt::method(&rt::slice(&v_text, &V::None, &V::Int(2), &V::None)?, "isupper", &[], &[])?)) {
        return Ok(v_text.clone());
    }
    return Ok(rt::add(&rt::lower(&rt::index(&v_text, &V::Int(0))?)?, &rt::slice(&v_text, &V::Int(1), &V::None, &V::None)?)?);
}
static SIG__lower_first: rt::Sig = rt::Sig { name: "_lower_first", params: &["answer"], positional: 1, vararg: false, kwarg: false };

/// The knowledge base's answer to the money question the line really is, or "".
///
/// Two rates asked in a row are two figures with the same closing sentence both times, which is
/// the answer above coming back with a new number sewn onto it, so the part already on the screen
/// is left off (`saving.without_what_was_just_said`).
pub fn _the_money_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_question = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_was = V::Undef;
    let mut v_answer = V::Undef;
    if !rt::truthy(&v_question) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_was = rt::get(&v_memory, rt::k(K + 1 /* understood */))?;
    let f2: Result<Option<V>, rt::Exc> = 't2: {
        let w3 = rt::tr!('t2, crate::understanding::understand(&[v_question.clone(), v_memory.clone()]));
        rt::tr!('t2, rt::set_index(&v_memory, rt::k(K + 1 /* understood */), w3));
        v_answer = { let o4 = rt::tr!('t2, crate::modules::answers::_respond(&[v_question.clone(), v_memory.clone()])); if rt::truthy(&o4) { o4 } else { rt::k(K + 0 /*  */).clone() } };
        Ok(None)
    };
    if rt::is_none(&v_was) {
        let _ = rt::method(&v_memory, "pop", &[rt::k(K + 1 /* understood */).clone(), V::None], &[])?;
    } else {
        let w5 = v_was.clone();
        rt::set_index(&v_memory, rt::k(K + 1 /* understood */), w5)?;
    }
    match f2 {
    Ok(None) => {}
    Ok(Some(v)) => {
    return Ok(v);
    }
    Err(e) => {
    return Err(e);
    }
    }
    if !rt::truthy(&v_answer) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok({ let o6 = crate::memory::saving::without_what_was_just_said(&[v_answer.clone(), v_memory.clone()])?; if rt::truthy(&o6) { o6 } else { v_answer.clone() } });
}
static SIG__the_money_answer: rt::Sig = rt::Sig { name: "_the_money_answer", params: &["question", "memory"], positional: 2, vararg: false, kwarg: false };

/// The reply this line asks for, or "" - read once per line per chat length.
pub fn _the_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_key = V::Undef;
    let mut v_reply = V::Undef;
    let r7: Result<(), rt::Exc> = 't7: {
        v_turns = { let o8 = rt::tr!('t7, rt::get(&v_memory, rt::k(K + 3 /* turns */))); if rt::truthy(&o8) { o8 } else { rt::k(K + 2).clone() } };
        v_key = V::tuple(vec![rt::tr!('t7, rt::b(B::id, &[v_memory.clone()], &[])), rt::str(&{ let o9 = v_text.clone(); if rt::truthy(&o9) { o9 } else { rt::k(K + 0 /*  */).clone() } }), V::int(rt::tr!('t7, rt::len(&v_turns))), if rt::truthy(&v_turns) { rt::str(&{ let o10 = rt::tr!('t7, rt::get(&{ let o12 = rt::tr!('t7, rt::index(&v_turns, &V::Int(-1))); if rt::truthy(&o12) { o12 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* user */))); if rt::truthy(&o10) { o10 } else { rt::k(K + 0 /*  */).clone() } }) } else { rt::k(K + 0 /*  */).clone() }]);
        Ok(())
    };
    if let Err(e7) = r7 {
        {
            v_key = V::None;
        }
    }
    if (!rt::is_none(&v_key) && rt::contains(&rt::g(n::G__SEEN), &v_key)?) {
        return Ok(rt::index(&rt::g(n::G__SEEN), &v_key)?);
    }
    v_reply = { let o13 = self::_read(&[v_text.clone(), v_memory.clone()])?; if rt::truthy(&o13) { o13 } else { rt::k(K + 0 /*  */).clone() } };
    if !rt::is_none(&v_key) {
        if rt::gt(&V::int(rt::len(&rt::g(n::G__SEEN))?), &V::Int(32))? {
            let _ = rt::method(&rt::g(n::G__SEEN), "clear", &[], &[])?;
        }
        let w14 = v_reply.clone();
        rt::set_index(&rt::g(n::G__SEEN), &v_key, w14)?;
    }
    return Ok(v_reply.clone());
}
static SIG__the_reply: rt::Sig = rt::Sig { name: "_the_reply", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The reply this line asks for as part of a saving plan, or None.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    return Ok({ let o15 = self::_the_reply(&[v_text.clone(), v_memory.clone()])?; if rt::truthy(&o15) { o15 } else { V::None } });
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// This line is a saving-plan follow-up, read whole, so it is answered as it comes.
///
/// Without the hook the specialist rule hands the turn to the knowledge base: "and if i cut the
/// gym thats another 40" is read as money *and* fitness, the money entry declares both, and the
/// £40 answer about a pot nobody asked about wins on the fit. The claim says what is true - this
/// line is the rate half of a question this module has already read in full.
pub fn TAKES_AS_IT_COMES(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&self::_the_reply(&[v_text.clone(), v_memory.clone()])?)));
}
static SIG_TAKES_AS_IT_COMES: rt::Sig = rt::Sig { name: "TAKES_AS_IT_COMES", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The reply this line asks for as part of a saving plan, or "".
pub fn _read(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_gap = V::Undef;
    let mut v_position = V::Undef;
    let mut v_more_a_month = V::Undef;
    let mut v_same_figure = V::Undef;
    let mut v_enough = V::Undef;
    let mut v_need_a_date = V::Undef;
    let mut v_raised = V::Undef;
    let mut v_restated = V::Undef;
    let mut v_put_in = V::Undef;
    let mut v_at_the_chat_rate = V::Undef;
    let mut v_answer = V::Undef;
    let mut v_no_price = V::Undef;
    let mut v_price = V::Undef;
    let mut v_a_rate_given = V::Undef;
    let mut v_length = V::Undef;
    let mut v_pot_alone = V::Undef;
    let mut v_whole = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_pot = V::Undef;
    let mut v_plain = V::Undef;
    let mut v_other = V::Undef;
    let mut v_fresh = V::Undef;
    let mut v_settled = V::Undef;
    let mut v_money_question = V::Undef;
    let mut v_again = V::Undef;
    v_gap = crate::memory::saving::the_gap_left(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_gap) {
        return Ok(v_gap.clone());
    }
    v_position = crate::memory::saving::the_pot_position(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_position) {
        return Ok(v_position.clone());
    }
    v_more_a_month = crate::memory::saving::the_extra_a_month_asked(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_more_a_month) {
        return Ok(v_more_a_month.clone());
    }
    v_same_figure = crate::memory::saving::the_same_figure_a_month(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_same_figure) {
        return Ok(v_same_figure.clone());
    }
    v_enough = crate::memory::saving::a_yes_no_about_the_rate(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_enough) {
        return Ok(v_enough.clone());
    }
    v_need_a_date = crate::memory::saving::a_rate_with_no_date(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_need_a_date) {
        return Ok(v_need_a_date.clone());
    }
    v_raised = crate::memory::saving::a_rate_raised(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_raised) {
        return Ok(v_raised.clone());
    }
    v_restated = crate::memory::saving::a_rate_restated(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_restated) {
        return Ok(v_restated.clone());
    }
    v_put_in = crate::memory::saving::a_rate_put_in_with_a_verb(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_put_in) {
        return Ok(v_put_in.clone());
    }
    v_at_the_chat_rate = crate::memory::saving::a_length_at_the_rate_in_the_chat(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_at_the_chat_rate) {
        v_answer = self::_the_money_answer(&[v_at_the_chat_rate.clone(), v_memory.clone()])?;
        if rt::truthy(&v_answer) {
            return Ok(v_answer.clone());
        }
    }
    v_no_price = crate::memory::saving::a_length_with_no_price(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_no_price) {
        return Ok(v_no_price.clone());
    }
    v_price = crate::memory::saving::a_price_in_an_answer(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_price) {
        return Ok(v_price.clone());
    }
    v_a_rate_given = crate::memory::saving::a_rate_for_the_goal(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_a_rate_given) {
        return Ok(v_a_rate_given.clone());
    }
    if rt::truthy(&crate::memory::saving::asks_how_long(&[v_text.clone()])?) {
        v_length = crate::memory::saving::how_long_it_takes(&[v_memory.clone()])?;
        if rt::truthy(&v_length) {
            return Ok(v_length.clone());
        }
    }
    v_pot_alone = crate::memory::saving::the_pot_said_alone(&[v_text.clone()])?;
    if rt::truthy(&v_pot_alone) {
        v_whole = crate::memory::saving::_the_goal_in_the_chat(&[v_memory.clone()])?;
        if rt::gt(&v_whole, &v_pot_alone)? {
            v_rest = rt::sub(&v_whole, &v_pot_alone)?;
            v_answer = self::_the_money_answer(&[crate::memory::saving::rate_question_for(&[v_rest.clone(), rt::default(crate::memory::saving::n::G_rate_question_for, 1)])?, v_memory.clone()])?;
            if rt::truthy(&v_answer) {
                return Ok(rt::rem(rt::k(K + 5 /* £%s still to find: %s */), &V::tuple(vec![rt::b(B::format, &[v_rest.clone(), rt::k(K + 6 /* , */).clone()], &[])?, self::_lower_first(&[crate::memory::saving::without_the_pot_opener(&[v_answer.clone()])?])?]))?);
            }
        }
    }
    if (rt::truthy(&crate::memory::saving::asks_about_saving(&[v_text.clone()])?) && rt::truthy(&crate::memory::saving::_names_a_goal(&[v_text.clone()])?)) {
        let w16 = crate::memory::saving::the_pot_and_the_rest(&[v_text.clone()])?;
        let u16 = rt::unpack(&w16, 2)?;
        v_pot = u16[0].clone();
        v_rest = u16[1].clone();
        v_answer = rt::k(K + 0 /*  */).clone();
        if (rt::truthy(&rt::index(&crate::memory::saving::_a_rate_said(&[v_text.clone()])?, &V::Int(0))?) || rt::truthy(&crate::memory::saving::a_length_was_said(&[v_text.clone()])?)) {
            v_plain = self::_the_money_answer(&[v_text.clone(), v_memory.clone()])?;
            if (rt::truthy(&v_plain) && rt::truthy(&rt::method(&rt::g(n::G_A_LENGTH_IN_MONTHS), "search", &[v_plain.clone()], &[])?)) {
                v_answer = v_plain.clone();
            }
        }
        if !rt::truthy(&v_answer) {
            v_answer = self::_the_money_answer(&[crate::memory::saving::rate_question(&[v_text.clone(), v_memory.clone()])?, v_memory.clone()])?;
        }
        if rt::truthy(&v_answer) {
            if (rt::truthy(&v_pot) && rt::truthy(&v_rest)) {
                return Ok(rt::rem(rt::k(K + 7 /* £%s to find on top of the £%s you already have: %s */), &V::tuple(vec![rt::b(B::format, &[v_rest.clone(), rt::k(K + 6 /* , */).clone()], &[])?, rt::b(B::format, &[v_pot.clone(), rt::k(K + 6 /* , */).clone()], &[])?, self::_lower_first(&[crate::memory::saving::without_the_pot_opener(&[v_answer.clone()])?])?]))?);
            }
            return Ok(v_answer.clone());
        }
    }
    if rt::truthy(&crate::memory::saving::asks_the_rate(&[v_text.clone(), v_memory.clone()])?) {
        v_answer = self::_the_money_answer(&[crate::memory::saving::rate_question(&[v_text.clone(), v_memory.clone()])?, v_memory.clone()])?;
        if (rt::truthy(&v_answer) && rt::truthy(&crate::memory::saving::said_already(&[v_answer.clone(), v_memory.clone()])?)) {
            v_other = crate::memory::saving::a_figure_each_week(&[v_memory.clone()])?;
            if (!rt::truthy(&v_other) || rt::truthy(&crate::memory::saving::said_already(&[v_other.clone(), v_memory.clone()])?)) {
                v_fresh = crate::memory::saving::the_figure_a_week(&[v_memory.clone()])?;
                v_other = if rt::truthy(&v_fresh) { self::_the_money_answer(&[v_fresh.clone(), v_memory.clone()])? } else { rt::k(K + 0 /*  */).clone() };
            }
            if (rt::truthy(&v_other) && !rt::truthy(&crate::memory::saving::said_already(&[v_other.clone(), v_memory.clone()])?)) {
                v_answer = v_other.clone();
            }
        }
        if rt::truthy(&v_answer) {
            return Ok(v_answer.clone());
        }
    }
    if rt::truthy(&crate::memory::saving::is_only_a_date(&[v_text.clone()])?) {
        v_settled = crate::memory::saving::a_date_on_a_settled_rate(&[v_text.clone(), v_memory.clone()])?;
        if rt::truthy(&v_settled) {
            return Ok(v_settled.clone());
        }
        v_money_question = crate::memory::saving::rate_question(&[v_text.clone(), v_memory.clone()])?;
        if rt::truthy(&v_money_question) {
            v_answer = self::_the_money_answer(&[v_money_question.clone(), v_memory.clone()])?;
            if rt::truthy(&v_answer) {
                return Ok(v_answer.clone());
            }
        }
    }
    v_again = crate::memory::saving::another_sum_asked(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_again) {
        v_fresh = rt::b(B::dict, &[v_memory.clone()], &[])?;
        let _ = rt::method(&v_fresh, "pop", &[rt::k(K + 1 /* understood */).clone(), V::None], &[])?;
        v_answer = self::_the_money_answer(&[crate::memory::saving::rate_question(&[v_again.clone(), v_fresh.clone()])?, v_fresh.clone()])?;
        if !rt::truthy(&v_answer) {
            v_answer = self::_the_money_answer(&[v_again.clone(), v_fresh.clone()])?;
        }
        if rt::truthy(&v_answer) {
            return Ok(v_answer.clone());
        }
    }
    return Ok(V::None);
}
static SIG__read: rt::Sig = rt::Sig { name: "_read", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_saving, rt::import_from(crate::memory::ID, "saving")?);
    rt::gset(n::G_understand, rt::import_from(crate::understanding::ID, "understand")?);
    rt::gset(n::G_answers, rt::import_from(crate::modules::ID, "answers")?);
    rt::gset(n::G_PRIORITY, V::Int(1100));
    rt::gset(n::G_ANSWERS, rt::k(K + 8).clone());
    rt::gset(n::G_A_LENGTH_IN_MONTHS, rt::pattern(rt::k(K + 9), &V::Int(2))?);
    rt::gset(n::G__lower_first, rt::def(&SIG__lower_first, vec![], self::_lower_first));
    rt::gset(n::G__the_money_answer, rt::def(&SIG__the_money_answer, vec![], self::_the_money_answer));
    rt::gset(n::G__SEEN, V::dict(rt::Dict::default()));
    rt::gset(n::G__the_reply, rt::def(&SIG__the_reply, vec![], self::_the_reply));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    rt::gset(n::G_TAKES_AS_IT_COMES, rt::def(&SIG_TAKES_AS_IT_COMES, vec![], self::TAKES_AS_IT_COMES));
    rt::gset(n::G__read, rt::def(&SIG__read, vec![], self::_read));
    rt::gset(n::G__said_before, rt::import_from(crate::memory::ID, "again")?);
    rt::gset(n::G_respond, crate::memory::again::replied(&[rt::g_checked(n::G_respond, "respond")?])?);
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
