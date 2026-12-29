//! Generated from `bot/compose/not_knowing.py` by tools/py2rs.py.
//!
//! What the fallback can still say when no pool holds the answer.
//!
//! A search tip on its own is not a reply: it hands the whole question back and tells the person to
//! go somewhere else. What a friend does with the same gap is say the part that is true without the
//! answer - what settles this kind of question, and what to have in front of you - and only then say
//! where the rest lives. The kinds here are kinds of question, not wordings: what is open today, what
//! a machine of theirs is doing, what the rules say for their dates, what a thing costs, what only
//! another person can answer, what happened, what people usually give. None of them needs the answer
//! to be useful, and none of them invents one.
//!
//! Two entry points, both called from the fallback's hedge slot and nowhere else, so every line that
//! some other module can answer keeps its own reply:
//!
//!     the_lead_and_the_route(clean, memory)      what is known about this kind, then the pointer
//!     an_ask_with_no_subject(clean, memory)      "whats the first step": the usual first moves
//!
//! `POINTER_HEDGE` says which replies may be replaced at all: a reply that only points somewhere. A
//! reply that weighs a decision, names where money advice comes from, or hands a body to a doctor is
//! an answer of its own and is left alone.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 61;
const K: u32 = 5987;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 7684;
    pub const G_HEDGE_POOL: u32 = 7685;
    pub const G__choose: u32 = 7686;
    pub const G_LIVE_TODAY: u32 = 7687;
    pub const G_LIVE_ASK: u32 = 7688;
    pub const G_A_MACHINE_OF_THEIRS: u32 = 7689;
    pub const G_GET_READY_FOR: u32 = 7690;
    pub const G_GET_READY_LEADS: u32 = 7691;
    pub const G_GET_READY_ROUTES: u32 = 7692;
    pub const G_RULES_FOR_THEIR_CASE: u32 = 7693;
    pub const G_HOW_MUCH_TO_PUT_IN: u32 = 7694;
    pub const G_PUT_IN_LEADS: u32 = 7695;
    pub const G_PUT_IN_ROUTES: u32 = 7696;
    pub const G_A_PRICE_THEY_WILL_PAY: u32 = 7697;
    pub const G_WHAT_TO_TAKE: u32 = 7698;
    pub const G_WHAT_TO_TAKE_LEADS: u32 = 7699;
    pub const G_WHAT_TO_TAKE_ROUTES: u32 = 7700;
    pub const G_HOW_TO_TEACH: u32 = 7701;
    pub const G_HOW_TO_TEACH_LEADS: u32 = 7702;
    pub const G_HOW_TO_TEACH_ROUTES: u32 = 7703;
    pub const G_LEAVING_SOMEONE: u32 = 7704;
    pub const G_LEAVING_SOMEONE_LEADS: u32 = 7705;
    pub const G_LEAVING_SOMEONE_ROUTES: u32 = 7706;
    pub const G_IS_IT_OK: u32 = 7707;
    pub const G_IS_IT_OK_LEADS: u32 = 7708;
    pub const G_IS_IT_OK_PLAIN_LEADS: u32 = 7709;
    pub const G_IS_IT_OK_ROUTES: u32 = 7710;
    pub const G_IS_IT_OK_PLAIN_ROUTES: u32 = 7711;
    pub const G_A_BODY_IN_IT: u32 = 7712;
    pub const G_A_FOOD_IN_IT: u32 = 7713;
    pub const G_IS_IT_OK_FOOD_ROUTES: u32 = 7714;
    pub const G_WATCH_OUT: u32 = 7715;
    pub const G_A_USUAL_AMOUNT: u32 = 7716;
    pub const G_NEWS_RESULT: u32 = 7717;
    pub const G_SOMEONE_ELSES_OWN: u32 = 7718;
    pub const G_LIVE_TODAY_LEADS: u32 = 7719;
    pub const G_LIVE_TODAY_ROUTES: u32 = 7720;
    pub const G_A_MACHINE_LEADS: u32 = 7721;
    pub const G_A_MACHINE_ROUTES: u32 = 7722;
    pub const G_RULES_LEADS: u32 = 7723;
    pub const G_RULES_ROUTES: u32 = 7724;
    pub const G_DOCUMENT_NAMED: u32 = 7725;
    pub const G_RULES_PLAIN_ROUTES: u32 = 7726;
    pub const G_A_PRICE_LEADS: u32 = 7727;
    pub const G_A_PRICE_ROUTES: u32 = 7728;
    pub const G_SOMEONE_ELSES_LEADS: u32 = 7729;
    pub const G_SOMEONE_ELSES_ROUTES: u32 = 7730;
    pub const G_USUAL_AMOUNT_LEADS: u32 = 7731;
    pub const G_WATCH_OUT_LEADS: u32 = 7732;
    pub const G_WATCH_OUT_BODY_LEADS: u32 = 7733;
    pub const G_WATCH_OUT_BODY_ROUTES: u32 = 7734;
    pub const G_WATCH_OUT_ROUTES: u32 = 7735;
    pub const G_USUAL_AMOUNT_ROUTES: u32 = 7736;
    pub const G_NEWS_LEADS: u32 = 7737;
    pub const G_NEWS_ROUTES: u32 = 7738;
    pub const G_POINTER_HEDGE: u32 = 7739;
    pub const G_ASKS_TO_DECIDE: u32 = 7740;
    pub const G_ASK_ONLY_WORDS: u32 = 7741;
    pub const G__the_words_of: u32 = 7742;
    pub const G__says_nothing_of_its_own: u32 = 7743;
    pub const G_WHERE_TO_START_ASKS: u32 = 7744;
    pub const G_WHAT_YOU_NEED_ASKS: u32 = 7745;
    pub const G_ROUTE_IN_ASKS: u32 = 7746;
    pub const G_FIRST_ATTEMPT_ASKS: u32 = 7747;
    pub const G_GET_READY_ASKS: u32 = 7748;
    pub const G_WHERE_TO_START_LINES: u32 = 7749;
    pub const G_WHAT_YOU_NEED_LINES: u32 = 7750;
    pub const G_FIRST_ATTEMPT_LINES: u32 = 7751;
    pub const G_ROUTE_IN_LINES: u32 = 7752;
    pub const G_GET_READY_LINES: u32 = 7753;
    pub const G__an_ask_with_no_subject: u32 = 7754;
    pub const G_NAMES_WHERE_TO_ASK: u32 = 7755;
    pub const G__the_whole_exchange: u32 = 7756;
    pub const G__the_routes_hold_this: u32 = 7757;
    pub const G__the_ok_lead: u32 = 7758;
    pub const G__the_ok_route: u32 = 7759;
    pub const G__the_rules_route: u32 = 7760;
    pub const G__the_lead_and_the_route: u32 = 7761;
    pub const G__THIS_CHAT_TALK: u32 = 7762;
    pub const G_ABOUT_THIS_CHAT: u32 = 7763;
    pub const G__asks_about_this_chat: u32 = 7764;
}


/// The pool's own chooser, imported when it is called.
///
/// `fallback_chain` imports from `fallback`, so importing it at the top of this module would be a
/// cycle: by the time a line reaches here both are loaded.
pub fn _choose(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_options = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = a[2].clone();
    let _ = rt::import_from(crate::compose::fallback_chain::ID, "_choose")?;
    return Ok(crate::compose::fallback_chain::_choose(&[v_options.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
}
static SIG__choose: rt::Sig = rt::Sig { name: "_choose", params: &["options", "memory", "clean"], positional: 3, vararg: false, kwarg: false };

/// The words of a line, lowercased, with the punctuation and the apostrophes dropped.
///
/// "what's the route" is "whats the route" once the apostrophe goes, and a chat line rarely
/// carries one anyway: without this the same line was read one way with the apostrophe and the
/// other way without it.
pub fn _the_words_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    return Ok(V::list({ let mut l1: Vec<V> = Vec::new();
    for x2 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o3 = v_said.clone(); if rt::truthy(&o3) { o3 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)? {
    let v_w = x2;
    l1.push(rt::method(&v_w, "replace", &[rt::k(K + 2 /* ' */).clone(), rt::k(K + 1 /*  */).clone()], &[])?);
    }
l1 }));
}
static SIG__the_words_of: rt::Sig = rt::Sig { name: "_the_words_of", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// True when every word of the line is an ask or a filler: a follow-up with no subject.
pub fn _says_nothing_of_its_own(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_words = V::Undef;
    v_words = self::_the_words_of(&[v_clean.clone()])?;
    return Ok(V::Bool((rt::truthy(&v_words) && { let mut r6 = true;
    'g6: for x7 in rt::iter(&v_words)? {
    let v_w = x7;
    if !rt::contains(&rt::g(n::G_ASK_ONLY_WORDS), &v_w)? { r6 = false; break 'g6; }
    }
r6 })));
}
static SIG__says_nothing_of_its_own: rt::Sig = rt::Sig { name: "_says_nothing_of_its_own", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The usual first moves for the kind of help asked for, or "" when the ask is not one.
pub fn _an_ask_with_no_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    v_line = rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::str(&{ let o8 = v_clean.clone(); if rt::truthy(&o8) { o8 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    if (!rt::truthy(&v_line) || !rt::truthy(&self::_says_nothing_of_its_own(&[v_line.clone()])?)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_WHERE_TO_START_ASKS), "search", &[v_line.clone()], &[])?) {
        return Ok(self::_choose(&[rt::g(n::G_WHERE_TO_START_LINES), v_memory.clone(), v_clean.clone()])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_WHAT_YOU_NEED_ASKS), "search", &[v_line.clone()], &[])?) {
        return Ok(self::_choose(&[rt::g(n::G_WHAT_YOU_NEED_LINES), v_memory.clone(), v_clean.clone()])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ROUTE_IN_ASKS), "search", &[v_line.clone()], &[])?) {
        return Ok(self::_choose(&[rt::g(n::G_ROUTE_IN_LINES), v_memory.clone(), v_clean.clone()])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_GET_READY_ASKS), "search", &[v_line.clone()], &[])?) {
        return Ok(self::_choose(&[rt::g(n::G_GET_READY_LINES), v_memory.clone(), v_clean.clone()])?);
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__an_ask_with_no_subject: rt::Sig = rt::Sig { name: "_an_ask_with_no_subject", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// The line and what was said before it, so a follow-up keeps the subject of the turn before.
///
/// "is there anything i should watch for" after a knee that grinds has no body in it at all, and
/// the three things to watch for on a body are a different three from the ones on a contract.
pub fn _the_whole_exchange(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_turn = V::Undef;
    v_said = V::list(vec![v_line.clone()]);
    'l13: for x9 in rt::iter(&rt::slice(&{ let o10 = rt::get(&{ let o12 = v_memory.clone(); if rt::truthy(&o12) { o12 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* turns */))?; if rt::truthy(&o10) { o10 } else { V::list(vec![]) } }, &V::Int(-3), &V::None, &V::None)?)? {
        v_turn = x9;
        if rt::isa(&v_turn, &[B::dict]) {
            let _ = rt::method(&v_said, "append", &[rt::str(&{ let o14 = rt::get(&v_turn, rt::k(K + 5 /* user */))?; if rt::truthy(&o14) { o14 } else { rt::k(K + 1 /*  */).clone() } })], &[])?;
        }
    }
    return Ok(rt::method(rt::k(K + 3 /*   */), "join", &[v_said.clone()], &[])?);
}
static SIG__the_whole_exchange: rt::Sig = rt::Sig { name: "_the_whole_exchange", params: &["line", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when `routes.py` names a page or a rule for this line, so this file must stand down.
pub fn _the_routes_hold_this(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let r15: Result<(), rt::Exc> = 't15: {
        let _ = rt::tr!('t15, rt::import_from(crate::compose::routes::ID, "options"));
        Ok(())
    };
    if let Err(e15) = r15 {
        {
            return Ok(V::Bool(false));
        }
    }
    let r16: Result<(), rt::Exc> = 't16: {
        return Ok(V::Bool(rt::truthy(&rt::tr!('t16, crate::compose::routes::options(&[v_line.clone()])))));
        Ok(())
    };
    if let Err(e16) = r16 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__the_routes_hold_this: rt::Sig = rt::Sig { name: "_the_routes_hold_this", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The lead for a yes-or-no ask: about food and bodies only where one of them is in the line.
pub fn _the_ok_lead(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_route = V::Undef;
    v_route = self::_the_ok_route(&[v_line.clone()])?;
    return Ok(if rt::is(&v_route, &rt::g(n::G_IS_IT_OK_PLAIN_ROUTES)) { rt::g(n::G_IS_IT_OK_PLAIN_LEADS) } else { rt::g(n::G_IS_IT_OK_LEADS) });
}
static SIG__the_ok_lead: rt::Sig = rt::Sig { name: "_the_ok_lead", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The route for a yes-or-no ask: a body first, then the kitchen, then the general one.
pub fn _the_ok_route(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_text = V::Undef;
    v_text = { let o17 = v_line.clone(); if rt::truthy(&o17) { o17 } else { rt::k(K + 1 /*  */).clone() } };
    if rt::truthy(&rt::method(&rt::g(n::G_A_BODY_IN_IT), "search", &[v_text.clone()], &[])?) {
        return Ok(rt::g(n::G_IS_IT_OK_ROUTES));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_FOOD_IN_IT), "search", &[v_text.clone()], &[])?) {
        return Ok(rt::g(n::G_IS_IT_OK_FOOD_ROUTES));
    }
    return Ok(rt::g(n::G_IS_IT_OK_PLAIN_ROUTES));
}
static SIG__the_ok_route: rt::Sig = rt::Sig { name: "_the_ok_route", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The route for a rule: the document one only where the line names a document.
pub fn _the_rules_route(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    return Ok(if rt::truthy(&rt::method(&rt::g(n::G_DOCUMENT_NAMED), "search", &[{ let o18 = v_line.clone(); if rt::truthy(&o18) { o18 } else { rt::k(K + 1 /*  */).clone() } }], &[])?) { rt::g(n::G_RULES_ROUTES) } else { rt::g(n::G_RULES_PLAIN_ROUTES) });
}
static SIG__the_rules_route: rt::Sig = rt::Sig { name: "_the_rules_route", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// What can be said about this kind of question, and where the rest lives, or "".
pub fn _the_lead_and_the_route(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    v_line = rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::str(&{ let o19 = v_clean.clone(); if rt::truthy(&o19) { o19 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    if (!rt::truthy(&v_line) || rt::truthy(&rt::method(&rt::g(n::G_ASKS_TO_DECIDE), "search", &[v_line.clone()], &[])?)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if rt::truthy(&self::_the_routes_hold_this(&[v_line.clone()])?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_NEWS_RESULT), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::add(&rt::add(&self::_choose(&[rt::g(n::G_NEWS_LEADS), v_memory.clone(), v_clean.clone()])?, rt::k(K + 3 /*   */))?, &self::_choose(&[rt::g(n::G_NEWS_ROUTES), v_memory.clone(), v_clean.clone()])?)?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_WHAT_TO_TAKE), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::add(&rt::add(&self::_choose(&[rt::g(n::G_WHAT_TO_TAKE_LEADS), v_memory.clone(), v_clean.clone()])?, rt::k(K + 3 /*   */))?, &self::_choose(&[rt::g(n::G_WHAT_TO_TAKE_ROUTES), v_memory.clone(), v_clean.clone()])?)?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_HOW_TO_TEACH), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::add(&rt::add(&self::_choose(&[rt::g(n::G_HOW_TO_TEACH_LEADS), v_memory.clone(), v_clean.clone()])?, rt::k(K + 3 /*   */))?, &self::_choose(&[rt::g(n::G_HOW_TO_TEACH_ROUTES), v_memory.clone(), v_clean.clone()])?)?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_LEAVING_SOMEONE), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::add(&rt::add(&self::_choose(&[rt::g(n::G_LEAVING_SOMEONE_LEADS), v_memory.clone(), v_clean.clone()])?, rt::k(K + 3 /*   */))?, &self::_choose(&[rt::g(n::G_LEAVING_SOMEONE_ROUTES), v_memory.clone(), v_clean.clone()])?)?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_IS_IT_OK), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::add(&rt::add(&self::_choose(&[self::_the_ok_lead(&[v_line.clone()])?, v_memory.clone(), v_clean.clone()])?, rt::k(K + 3 /*   */))?, &self::_choose(&[self::_the_ok_route(&[v_line.clone()])?, v_memory.clone(), v_clean.clone()])?)?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_FIRST_ATTEMPT_ASKS), "search", &[v_line.clone()], &[])?) {
        return Ok(self::_choose(&[rt::g(n::G_FIRST_ATTEMPT_LINES), v_memory.clone(), v_clean.clone()])?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_WATCH_OUT), "search", &[v_line.clone()], &[])?) {
        if rt::truthy(&rt::method(&rt::g(n::G_A_BODY_IN_IT), "search", &[self::_the_whole_exchange(&[v_line.clone(), v_memory.clone()])?], &[])?) {
            return Ok(rt::add(&rt::add(&self::_choose(&[rt::g(n::G_WATCH_OUT_BODY_LEADS), v_memory.clone(), v_clean.clone()])?, rt::k(K + 3 /*   */))?, &self::_choose(&[rt::g(n::G_WATCH_OUT_BODY_ROUTES), v_memory.clone(), v_clean.clone()])?)?);
        }
        return Ok(rt::add(&rt::add(&self::_choose(&[rt::g(n::G_WATCH_OUT_LEADS), v_memory.clone(), v_clean.clone()])?, rt::k(K + 3 /*   */))?, &self::_choose(&[rt::g(n::G_WATCH_OUT_ROUTES), v_memory.clone(), v_clean.clone()])?)?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_USUAL_AMOUNT), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::add(&rt::add(&self::_choose(&[rt::g(n::G_USUAL_AMOUNT_LEADS), v_memory.clone(), v_clean.clone()])?, rt::k(K + 3 /*   */))?, &self::_choose(&[rt::g(n::G_USUAL_AMOUNT_ROUTES), v_memory.clone(), v_clean.clone()])?)?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_SOMEONE_ELSES_OWN), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::add(&rt::add(&self::_choose(&[rt::g(n::G_SOMEONE_ELSES_LEADS), v_memory.clone(), v_clean.clone()])?, rt::k(K + 3 /*   */))?, &self::_choose(&[rt::g(n::G_SOMEONE_ELSES_ROUTES), v_memory.clone(), v_clean.clone()])?)?);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_LIVE_TODAY), "search", &[v_line.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_LIVE_ASK), "search", &[v_line.clone()], &[])?)) {
        return Ok(rt::add(&rt::add(&self::_choose(&[rt::g(n::G_LIVE_TODAY_LEADS), v_memory.clone(), v_clean.clone()])?, rt::k(K + 3 /*   */))?, &self::_choose(&[rt::g(n::G_LIVE_TODAY_ROUTES), v_memory.clone(), v_clean.clone()])?)?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_HOW_MUCH_TO_PUT_IN), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::add(&rt::add(&self::_choose(&[rt::g(n::G_PUT_IN_LEADS), v_memory.clone(), v_clean.clone()])?, rt::k(K + 3 /*   */))?, &self::_choose(&[rt::g(n::G_PUT_IN_ROUTES), v_memory.clone(), v_clean.clone()])?)?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_PRICE_THEY_WILL_PAY), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::add(&rt::add(&self::_choose(&[rt::g(n::G_A_PRICE_LEADS), v_memory.clone(), v_clean.clone()])?, rt::k(K + 3 /*   */))?, &self::_choose(&[rt::g(n::G_A_PRICE_ROUTES), v_memory.clone(), v_clean.clone()])?)?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_GET_READY_FOR), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::add(&rt::add(&self::_choose(&[rt::g(n::G_GET_READY_LEADS), v_memory.clone(), v_clean.clone()])?, rt::k(K + 3 /*   */))?, &self::_choose(&[rt::g(n::G_GET_READY_ROUTES), v_memory.clone(), v_clean.clone()])?)?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_RULES_FOR_THEIR_CASE), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::add(&rt::add(&self::_choose(&[rt::g(n::G_RULES_LEADS), v_memory.clone(), v_clean.clone()])?, rt::k(K + 3 /*   */))?, &self::_choose(&[self::_the_rules_route(&[v_line.clone()])?, v_memory.clone(), v_clean.clone()])?)?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_MACHINE_OF_THEIRS), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::add(&rt::add(&self::_choose(&[rt::g(n::G_A_MACHINE_LEADS), v_memory.clone(), v_clean.clone()])?, rt::k(K + 3 /*   */))?, &self::_choose(&[rt::g(n::G_A_MACHINE_ROUTES), v_memory.clone(), v_clean.clone()])?)?);
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__the_lead_and_the_route: rt::Sig = rt::Sig { name: "_the_lead_and_the_route", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the line asks how long this chat has gone on, or whether there is a limit.
pub fn _asks_about_this_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_line = V::Undef;
    v_line = rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::str(&{ let o20 = v_clean.clone(); if rt::truthy(&o20) { o20 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    return Ok(V::Bool((rt::truthy(&v_line) && rt::truthy(&rt::method(&rt::g(n::G_ABOUT_THIS_CHAT), "match", &[v_line.clone()], &[])?))));
}
static SIG__asks_about_this_chat: rt::Sig = rt::Sig { name: "_asks_about_this_chat", params: &["clean"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_HEDGE_POOL, rt::import_from(crate::compose::fallback_data::ID, "HEDGE_POOL")?);
    rt::gset(n::G__choose, rt::def(&SIG__choose, vec![], self::_choose));
    rt::gset(n::G_LIVE_TODAY, rt::pattern(rt::k(K + 6), &V::Int(0))?);
    rt::gset(n::G_LIVE_ASK, rt::pattern(rt::k(K + 7), &V::Int(0))?);
    rt::gset(n::G_A_MACHINE_OF_THEIRS, rt::pattern(rt::k(K + 8), &V::Int(0))?);
    rt::gset(n::G_GET_READY_FOR, rt::pattern(rt::k(K + 9), &V::Int(0))?);
    rt::gset(n::G_GET_READY_LEADS, rt::k(K + 10).clone());
    rt::gset(n::G_GET_READY_ROUTES, rt::k(K + 11).clone());
    rt::gset(n::G_RULES_FOR_THEIR_CASE, rt::pattern(rt::k(K + 12), &V::Int(0))?);
    rt::gset(n::G_HOW_MUCH_TO_PUT_IN, rt::pattern(rt::k(K + 13), &V::Int(0))?);
    rt::gset(n::G_PUT_IN_LEADS, rt::k(K + 14).clone());
    rt::gset(n::G_PUT_IN_ROUTES, rt::k(K + 15).clone());
    rt::gset(n::G_A_PRICE_THEY_WILL_PAY, rt::pattern(rt::k(K + 16), &V::Int(0))?);
    rt::gset(n::G_WHAT_TO_TAKE, rt::pattern(rt::k(K + 17), &V::Int(0))?);
    rt::gset(n::G_WHAT_TO_TAKE_LEADS, rt::k(K + 18).clone());
    rt::gset(n::G_WHAT_TO_TAKE_ROUTES, rt::k(K + 19).clone());
    rt::gset(n::G_HOW_TO_TEACH, rt::pattern(rt::k(K + 20), &V::Int(0))?);
    rt::gset(n::G_HOW_TO_TEACH_LEADS, rt::k(K + 21).clone());
    rt::gset(n::G_HOW_TO_TEACH_ROUTES, rt::k(K + 22).clone());
    rt::gset(n::G_LEAVING_SOMEONE, rt::pattern(rt::k(K + 23), &V::Int(0))?);
    rt::gset(n::G_LEAVING_SOMEONE_LEADS, rt::k(K + 24).clone());
    rt::gset(n::G_LEAVING_SOMEONE_ROUTES, rt::k(K + 25).clone());
    rt::gset(n::G_IS_IT_OK, rt::pattern(rt::k(K + 26), &V::Int(0))?);
    rt::gset(n::G_IS_IT_OK_LEADS, rt::k(K + 27).clone());
    rt::gset(n::G_IS_IT_OK_PLAIN_LEADS, rt::k(K + 28).clone());
    rt::gset(n::G_IS_IT_OK_ROUTES, rt::k(K + 29).clone());
    rt::gset(n::G_IS_IT_OK_PLAIN_ROUTES, rt::k(K + 30).clone());
    rt::gset(n::G_A_BODY_IN_IT, rt::pattern(rt::k(K + 31), &V::Int(0))?);
    rt::gset(n::G_A_FOOD_IN_IT, rt::pattern(rt::k(K + 32), &V::Int(0))?);
    rt::gset(n::G_IS_IT_OK_FOOD_ROUTES, rt::k(K + 33).clone());
    rt::gset(n::G_WATCH_OUT, rt::pattern(rt::k(K + 34), &V::Int(0))?);
    rt::gset(n::G_A_USUAL_AMOUNT, rt::pattern(rt::k(K + 35), &V::Int(0))?);
    rt::gset(n::G_NEWS_RESULT, rt::pattern(rt::k(K + 36), &V::Int(0))?);
    rt::gset(n::G_SOMEONE_ELSES_OWN, rt::pattern(rt::k(K + 37), &V::Int(0))?);
    rt::gset(n::G_LIVE_TODAY_LEADS, rt::k(K + 38).clone());
    rt::gset(n::G_LIVE_TODAY_ROUTES, rt::k(K + 39).clone());
    rt::gset(n::G_A_MACHINE_LEADS, rt::k(K + 40).clone());
    rt::gset(n::G_A_MACHINE_ROUTES, rt::k(K + 41).clone());
    rt::gset(n::G_RULES_LEADS, rt::k(K + 42).clone());
    rt::gset(n::G_RULES_ROUTES, rt::k(K + 43).clone());
    rt::gset(n::G_DOCUMENT_NAMED, rt::pattern(rt::k(K + 44), &V::Int(0))?);
    rt::gset(n::G_RULES_PLAIN_ROUTES, rt::k(K + 45).clone());
    rt::gset(n::G_A_PRICE_LEADS, rt::k(K + 46).clone());
    rt::gset(n::G_A_PRICE_ROUTES, rt::k(K + 47).clone());
    rt::gset(n::G_SOMEONE_ELSES_LEADS, rt::k(K + 48).clone());
    rt::gset(n::G_SOMEONE_ELSES_ROUTES, rt::k(K + 49).clone());
    rt::gset(n::G_USUAL_AMOUNT_LEADS, rt::k(K + 50).clone());
    rt::gset(n::G_WATCH_OUT_LEADS, rt::k(K + 51).clone());
    rt::gset(n::G_WATCH_OUT_BODY_LEADS, rt::k(K + 52).clone());
    rt::gset(n::G_WATCH_OUT_BODY_ROUTES, rt::k(K + 53).clone());
    rt::gset(n::G_WATCH_OUT_ROUTES, rt::k(K + 54).clone());
    rt::gset(n::G_USUAL_AMOUNT_ROUTES, rt::k(K + 55).clone());
    rt::gset(n::G_NEWS_LEADS, rt::k(K + 56).clone());
    rt::gset(n::G_NEWS_ROUTES, rt::k(K + 57).clone());
    rt::gset(n::G_POINTER_HEDGE, rt::pattern(rt::k(K + 58), &V::Int(0))?);
    rt::gset(n::G_ASKS_TO_DECIDE, rt::pattern(rt::k(K + 59), &V::Int(0))?);
    rt::gset(n::G_ASK_ONLY_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 60))?], &[])?);
    rt::gset(n::G__the_words_of, rt::def(&SIG__the_words_of, vec![], self::_the_words_of));
    rt::gset(n::G__says_nothing_of_its_own, rt::def(&SIG__says_nothing_of_its_own, vec![], self::_says_nothing_of_its_own));
    rt::gset(n::G_WHERE_TO_START_ASKS, rt::pattern(rt::k(K + 61), &V::Int(0))?);
    rt::gset(n::G_WHAT_YOU_NEED_ASKS, rt::pattern(rt::k(K + 62), &V::Int(0))?);
    rt::gset(n::G_ROUTE_IN_ASKS, rt::pattern(rt::k(K + 63), &V::Int(0))?);
    rt::gset(n::G_FIRST_ATTEMPT_ASKS, rt::pattern(rt::k(K + 64), &V::Int(0))?);
    rt::gset(n::G_GET_READY_ASKS, rt::pattern(rt::k(K + 65), &V::Int(0))?);
    rt::gset(n::G_WHERE_TO_START_LINES, rt::k(K + 66).clone());
    rt::gset(n::G_WHAT_YOU_NEED_LINES, rt::k(K + 67).clone());
    rt::gset(n::G_FIRST_ATTEMPT_LINES, rt::k(K + 68).clone());
    rt::gset(n::G_ROUTE_IN_LINES, rt::k(K + 69).clone());
    rt::gset(n::G_GET_READY_LINES, rt::k(K + 70).clone());
    rt::gset(n::G__an_ask_with_no_subject, rt::def(&SIG__an_ask_with_no_subject, vec![V::Undef, V::None], self::_an_ask_with_no_subject));
    rt::gset(n::G_NAMES_WHERE_TO_ASK, rt::pattern(rt::k(K + 71), &V::Int(2))?);
    rt::gset(n::G__the_whole_exchange, rt::def(&SIG__the_whole_exchange, vec![], self::_the_whole_exchange));
    rt::gset(n::G__the_routes_hold_this, rt::def(&SIG__the_routes_hold_this, vec![], self::_the_routes_hold_this));
    rt::gset(n::G__the_ok_lead, rt::def(&SIG__the_ok_lead, vec![], self::_the_ok_lead));
    rt::gset(n::G__the_ok_route, rt::def(&SIG__the_ok_route, vec![], self::_the_ok_route));
    rt::gset(n::G__the_rules_route, rt::def(&SIG__the_rules_route, vec![], self::_the_rules_route));
    rt::gset(n::G__the_lead_and_the_route, rt::def(&SIG__the_lead_and_the_route, vec![V::Undef, V::None], self::_the_lead_and_the_route));
    rt::gset(n::G__THIS_CHAT_TALK, rt::k(K + 72).clone());
    rt::gset(n::G_ABOUT_THIS_CHAT, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 73), &rt::g_checked(n::G__THIS_CHAT_TALK, "_THIS_CHAT_TALK")?)?, rt::k(K + 74))?, &rt::g_checked(n::G__THIS_CHAT_TALK, "_THIS_CHAT_TALK")?)?, rt::k(K + 75))?, &V::Int(2))?);
    rt::gset(n::G__asks_about_this_chat, rt::def(&SIG__asks_about_this_chat, vec![], self::_asks_about_this_chat));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
