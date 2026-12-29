//! Generated from `bot/compose/the_shape_without_the_fact.py` by tools/py2rs.py.
//!
//! The shape of the answer, when the bot has not got the fact.
//!
//! Every line here reached the very end of the composer: no knowledge card claimed it, no route to a
//! place fitted it, and nothing in the thread named who to ring. What the person got was the search
//! hedge - "I'm not sure about that one, sorry, I'd rather not guess. A quick search online will get
//! you a solid answer" - which is true of every line ever typed and tells nobody anything. Pointing
//! elsewhere is not a reply.
//!
//! There is one thing the bot still knows about a line like that, and it is the shape of the answer:
//! a pick wants the thing that decides a pick, a price wants the three things that set a price, "how
//! long" wants the range and the thing that moves it, "why" wants the causes that are worth ruling
//! out. None of that is a fact about the person's kitchen, and none of it needs to be: it is what a
//! friend says while getting to the detail, and it is the difference between "go and look it up" and
//! "here is what the answer depends on".
//!
//! `fit.wants` has already read the shape and `bot/modules/intent.py` has written it to
//! `memory["understood"]["wants"]`, so this reads that and nothing else. Every line has to work on
//! any subject at all - the subject is the one thing the bot has not got - so no line names the thing
//! and no line assumes what kind of thing it is. The last step is always the person's own detail, in
//! one short question, because that is what turns the shape into an answer.
//!
//! Where a line's own words do name the shape of thing (a job, a bill, a wait), the pool says so; the
//! word "it" is never used for the subject, because a line about a garden and a line about a debt
//! would then read the same, and the bot already has pools for subjects it can name.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 103;
const K: u32 = 8434;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 9560;
    pub const G_PICK: u32 = 9561;
    pub const G_OPTIONS: u32 = 9562;
    pub const G_AMOUNT: u32 = 9563;
    pub const G_TIME: u32 = 9564;
    pub const G_STEPS: u32 = 9565;
    pub const G_YESNO: u32 = 9566;
    pub const G_VAGUE: u32 = 9567;
    pub const G_RECALL: u32 = 9568;
    pub const G_PAPERWORK: u32 = 9569;
    pub const G_REASON: u32 = 9570;
    pub const G_ADVICE: u32 = 9571;
    pub const G_PICK_LINES: u32 = 9572;
    pub const G_PICK_LINES_NAMED: u32 = 9573;
    pub const G_OPTIONS_LINES: u32 = 9574;
    pub const G_AMOUNT_LINES: u32 = 9575;
    pub const G_TIME_LINES: u32 = 9576;
    pub const G_YESNO_LINES: u32 = 9577;
    pub const G_REASON_LINES: u32 = 9578;
    pub const G_ADVICE_LINES: u32 = 9579;
    pub const G_VAGUE_LINES: u32 = 9580;
    pub const G__A_VAGUE: u32 = 9581;
    pub const G__WHAT_TO_DO_WITH: u32 = 9582;
    pub const G__A_WHAT_WAS_IT: u32 = 9583;
    pub const G__A_THEY_SAID_SO: u32 = 9584;
    pub const G__A_FREQUENCY: u32 = 9585;
    pub const G__AN_ASK_AT_THE_FRONT: u32 = 9586;
    pub const G__WHICH_I_NEED: u32 = 9587;
    pub const G_RECALL_LINES: u32 = 9588;
    pub const G_PAPERWORK_LINES: u32 = 9589;
    pub const G__LINES: u32 = 9590;
    pub const G__HEAVY: u32 = 9591;
    pub const G__TWO_THINGS: u32 = 9592;
    pub const G__NOT_AN_OPTION: u32 = 9593;
    pub const G__the_two_things_are_on_the_table: u32 = 9594;
    pub const G__HOW_MANY: u32 = 9595;
    pub const G__NOT_THE_THING: u32 = 9596;
    pub const G__the_figures_are_in_the_thread: u32 = 9597;
    pub const G__the_bot_just_said_a_lot: u32 = 9598;
    pub const G__a_count_of_the_thing_just_named: u32 = 9599;
    pub const G__A_TIME_WORD: u32 = 9600;
    pub const G__A_FACT_ABOUT_TIME: u32 = 9601;
    pub const G__A_STORED_COUNT: u32 = 9602;
    pub const G__A_FIT_STATE: u32 = 9603;
    pub const G__A_POINTS_AT_A_THING: u32 = 9604;
    pub const G__A_VERDICT_WORD: u32 = 9605;
    pub const G__A_DECISION: u32 = 9606;
    pub const G__A_WHOSE_THING: u32 = 9607;
    pub const G__A_DATE_ON_IT: u32 = 9608;
    pub const G__THEIR_THINGS: u32 = 9609;
    pub const G__AN_ENOUGH_ASK: u32 = 9610;
    pub const G__A_PICK_ASK: u32 = 9611;
    pub const G__A_STRAIGHT_YESNO: u32 = 9612;
    pub const G__A_WORK_OUT: u32 = 9613;
    pub const G__ON_PAPER: u32 = 9614;
    pub const G__BARE_ASK: u32 = 9615;
    pub const G__LEANS_ON_THE_THREAD: u32 = 9616;
    pub const G__on_paper: u32 = 9617;
    pub const G__the_thing_is_theirs: u32 = 9618;
    pub const G__the_thread_is_heavy: u32 = 9619;
    pub const G_the_shape_without_the_fact: u32 = 9620;
    pub const G__A_HEADS: u32 = 9621;
    pub const G__a_placeholder: u32 = 9622;
    pub const G__a_thread_with_a_person_in_trouble: u32 = 9623;
    pub const G_answer_for: u32 = 9624;
}


/// True when the person or the bot has already said what the choice is between.
pub fn _the_two_things_are_on_the_table(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_text = V::Undef;
    let mut v_left = V::Undef;
    let mut v_right = V::Undef;
    v_said = V::list(vec![rt::str(&{ let o2 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o2) { o2 } else { { let o1 = rt::get(&v_understood, rt::k(K + 1 /* text */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } } } })]);
    'l5: for x3 in rt::iter(&rt::slice(&{ let o4 = rt::get(&v_memory, rt::k(K + 3 /* turns */))?; if rt::truthy(&o4) { o4 } else { V::list(vec![]) } }, &V::Int(-4), &V::None, &V::None)?)? {
        v_turn = x3;
        if rt::isa(&v_turn, &[B::dict]) {
            let _ = rt::method(&v_said, "append", &[rt::str(&{ let o6 = rt::get(&v_turn, rt::k(K + 4 /* user */))?; if rt::truthy(&o6) { o6 } else { rt::k(K + 0 /*  */).clone() } })], &[])?;
            let _ = rt::method(&v_said, "append", &[rt::str(&{ let o7 = rt::get(&v_turn, rt::k(K + 5 /* bot */))?; if rt::truthy(&o7) { o7 } else { rt::k(K + 0 /*  */).clone() } })], &[])?;
        }
    }
    'l9: for x8 in rt::iter(&v_said)? {
        v_text = x8;
        'l11: for x10 in rt::iter(&rt::method(&rt::g(n::G__TWO_THINGS), "findall", &[rt::lower(&v_text)?], &[])?)? {
            let w12 = x10;
            let u12 = rt::unpack(&w12, 2)?;
            v_left = u12[0].clone();
            v_right = u12[1].clone();
            if (!rt::contains(&rt::g(n::G__NOT_AN_OPTION), &v_left)? && !rt::contains(&rt::g(n::G__NOT_AN_OPTION), &v_right)?) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_two_things_are_on_the_table: rt::Sig = rt::Sig { name: "_the_two_things_are_on_the_table", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

/// The person has already given the numbers, so a reply asking for them is a daft reply.
pub fn _the_figures_are_in_the_thread(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_source = V::Undef;
    v_turns = V::list({ let mut l13: Vec<V> = Vec::new();
    for x14 in rt::iter(&{ let o15 = rt::get(&v_memory, rt::k(K + 3 /* turns */))?; if rt::truthy(&o15) { o15 } else { V::list(vec![]) } })? {
    let v_t = x14;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l13.push(v_t.clone());
    }
l13 });
    'l17: for x16 in rt::iter(&rt::slice(&v_turns, &V::Int(-2), &V::None, &V::None)?)? {
        v_turn = x16;
        'l21: for x18 in rt::iter(&V::tuple(vec![rt::str(&{ let o19 = rt::get(&v_turn, rt::k(K + 4 /* user */))?; if rt::truthy(&o19) { o19 } else { rt::k(K + 0 /*  */).clone() } }), rt::str(&{ let o20 = rt::get(&v_turn, rt::k(K + 5 /* bot */))?; if rt::truthy(&o20) { o20 } else { rt::k(K + 0 /*  */).clone() } })]))? {
            v_source = x18;
            if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 6 /* \\d */).clone(), v_source.clone()], &[])?) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_figures_are_in_the_thread: rt::Sig = rt::Sig { name: "_the_figures_are_in_the_thread", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The previous answer gave the person something to work with, not just a line back.
pub fn _the_bot_just_said_a_lot(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_bot = V::Undef;
    v_turns = V::list({ let mut l22: Vec<V> = Vec::new();
    for x23 in rt::iter(&{ let o24 = rt::get(&v_memory, rt::k(K + 3 /* turns */))?; if rt::truthy(&o24) { o24 } else { V::list(vec![]) } })? {
    let v_t = x23;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l22.push(v_t.clone());
    }
l22 });
    'l26: for x25 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &V::Int(-2), &V::None, &V::None)?], &[])?)? {
        v_turn = x25;
        v_bot = rt::str(&{ let o27 = rt::get(&v_turn, rt::k(K + 5 /* bot */))?; if rt::truthy(&o27) { o27 } else { rt::k(K + 0 /*  */).clone() } });
        if rt::ge(&V::int(rt::len(&rt::split(&v_bot)?)?), &V::Int(25))? {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_bot_just_said_a_lot: rt::Sig = rt::Sig { name: "_the_bot_just_said_a_lot", params: &["memory"], positional: 1, vararg: false, kwarg: false };

pub fn _a_count_of_the_thing_just_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_match = V::Undef;
    let mut v_word = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_source = V::Undef;
    v_match = rt::method(&rt::g(n::G__HOW_MANY), "match", &[rt::strip(&rt::lower(&rt::str(&{ let o28 = v_clean.clone(); if rt::truthy(&o28) { o28 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::Bool(false));
    }
    v_word = rt::method(&v_match, "group", &[V::Int(1)], &[])?;
    if rt::contains(&rt::g(n::G__NOT_THE_THING), &v_word)? {
        return Ok(V::Bool(false));
    }
    v_turns = rt::slice(&V::list({ let mut l29: Vec<V> = Vec::new();
    for x30 in rt::iter(&{ let o31 = rt::get(&v_memory, rt::k(K + 3 /* turns */))?; if rt::truthy(&o31) { o31 } else { V::list(vec![]) } })? {
    let v_t = x30;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l29.push(v_t.clone());
    }
l29 }), &V::Int(-4), &V::None, &V::None)?;
    if !rt::truthy(&v_turns) {
        return Ok(V::Bool(false));
    }
    'l33: for x32 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_turn = x32;
        'l37: for x34 in rt::iter(&V::tuple(vec![rt::str(&{ let o35 = rt::get(&v_turn, rt::k(K + 5 /* bot */))?; if rt::truthy(&o35) { o35 } else { rt::k(K + 0 /*  */).clone() } }), rt::str(&{ let o36 = rt::get(&v_turn, rt::k(K + 4 /* user */))?; if rt::truthy(&o36) { o36 } else { rt::k(K + 0 /*  */).clone() } })]))? {
            v_source = x34;
            if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 7 /* (?<![a-z]) */), &rt::b(B::re_escape, &[rt::method(&v_word, "rstrip", &[rt::k(K + 8 /* s */).clone()], &[])?], &[])?)?, rt::k(K + 9 /* [a-z]{0,2}(?![a-z]) */))?, rt::lower(&v_source)?], &[])?) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_count_of_the_thing_just_named: rt::Sig = rt::Sig { name: "_a_count_of_the_thing_just_named", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when a paper named in the line or the last few turns holds the date or the figure.
///
/// A policy's renewal date, a licence's expiry, a bill's total: the person has the document and
/// the answer is printed on it. Nothing here is a job whose length or cost is being weighed, so
/// a shape pool that asks what the figure is built from is off the subject.
pub fn _on_paper(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_turn = V::Undef;
    v_said = V::list(vec![rt::str(&{ let o38 = v_line.clone(); if rt::truthy(&o38) { o38 } else { rt::k(K + 0 /*  */).clone() } })]);
    'l41: for x39 in rt::iter(&rt::slice(&{ let o40 = rt::get(&v_memory, rt::k(K + 3 /* turns */))?; if rt::truthy(&o40) { o40 } else { V::list(vec![]) } }, &V::Int(-4), &V::None, &V::None)?)? {
        v_turn = x39;
        if rt::isa(&v_turn, &[B::dict]) {
            let z42 = V::list(vec![rt::str(&{ let o43 = rt::get(&v_turn, rt::k(K + 4 /* user */))?; if rt::truthy(&o43) { o43 } else { rt::k(K + 0 /*  */).clone() } }), rt::str(&{ let o44 = rt::get(&v_turn, rt::k(K + 5 /* bot */))?; if rt::truthy(&o44) { o44 } else { rt::k(K + 0 /*  */).clone() } })]);
            rt::iadd(&mut v_said, &z42)?;
        }
    }
    return Ok(V::Bool({ let mut r45 = false;
    'g45: for x46 in rt::iter(&v_said)? {
    let v_text = x46;
    if !rt::truthy(&v_text) { continue; }
    if rt::truthy(&rt::method(&rt::g(n::G__ON_PAPER), "search", &[rt::lower(&v_text)?], &[])?) { r45 = true; break 'g45; }
    }
r45 }));
}
static SIG__on_paper: rt::Sig = rt::Sig { name: "_on_paper", params: &["line", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the thread has a thing of their own in it that a date could belong to.
///
/// "ok and when does it run out" carries no noun at all, so the noun has to come from what they
/// said: "my car insurance is up for renewal in march". A bare "when does the season start" after
/// nothing of theirs stays a world fact.
pub fn _the_thing_is_theirs(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    'l49: for x47 in rt::iter(&rt::slice(&{ let o48 = rt::get(&v_memory, rt::k(K + 3 /* turns */))?; if rt::truthy(&o48) { o48 } else { V::list(vec![]) } }, &V::Int(-3), &V::None, &V::None)?)? {
        v_turn = x47;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l49;
        }
        v_said = rt::lower(&rt::str(&{ let o50 = rt::get(&v_turn, rt::k(K + 4 /* user */))?; if rt::truthy(&o50) { o50 } else { rt::k(K + 0 /*  */).clone() } }))?;
        if (rt::truthy(&rt::method(&rt::g(n::G__A_WHOSE_THING), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__THEIR_THINGS), "search", &[v_said.clone()], &[])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_thing_is_theirs: rt::Sig = rt::Sig { name: "_the_thing_is_theirs", params: &["memory"], positional: 1, vararg: false, kwarg: false };

pub fn _the_thread_is_heavy(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turn = V::Undef;
    'l53: for x51 in rt::iter(&rt::slice(&{ let o52 = rt::get(&v_memory, rt::k(K + 3 /* turns */))?; if rt::truthy(&o52) { o52 } else { V::list(vec![]) } }, &V::Int(-3), &V::None, &V::None)?)? {
        v_turn = x51;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l53;
        }
        if rt::truthy(&rt::method(&rt::g(n::G__HEAVY), "search", &[rt::lower(&rt::str(&{ let o54 = rt::get(&v_turn, rt::k(K + 4 /* user */))?; if rt::truthy(&o54) { o54 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_thread_is_heavy: rt::Sig = rt::Sig { name: "_the_thread_is_heavy", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The pool for the shape of answer this line wants, or None when it wants none of these.
///
/// The shape is the one the intent module already wrote; a line with no shape of its own is left
/// to the composer, because there is nothing about it the bot could say that would be true.
pub fn the_shape_without_the_fact(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_want = V::Undef;
    let mut v_line = V::Undef;
    let mut v__turns = V::Undef;
    let mut v_pool = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::None);
    }
    v_want = rt::get(&v_understood, rt::k(K + 10 /* wants */))?;
    v_line = rt::lower(&rt::str(&{ let o56 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o56) { o56 } else { { let o55 = rt::get(&v_understood, rt::k(K + 1 /* text */))?; if rt::truthy(&o55) { o55 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    if (rt::eq(&v_want, &rt::g(n::G_STEPS)) && rt::truthy(&rt::method(&rt::g(n::G__A_PICK_ASK), "match", &[rt::strip(&v_line)?], &[])?)) {
        v_want = rt::g(n::G_PICK);
    }
    if (rt::eq(&v_want, &rt::g(n::G_STEPS)) && rt::truthy(&rt::method(&rt::g(n::G__A_WORK_OUT), "search", &[v_line.clone()], &[])?)) {
        v_want = rt::g(n::G_AMOUNT);
    } else {
        if (rt::eq(&v_want, &rt::g(n::G_STEPS)) && rt::truthy(&rt::method(&rt::g(n::G__A_STRAIGHT_YESNO), "match", &[rt::strip(&v_line)?], &[])?)) {
            v_want = rt::g(n::G_YESNO);
        }
    }
    if (rt::eq(&v_want, &rt::g(n::G_AMOUNT)) && rt::truthy(&rt::method(&rt::g(n::G__A_TIME_WORD), "search", &[v_line.clone()], &[])?)) {
        v_want = rt::g(n::G_TIME);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__A_DATE_ON_IT), "search", &[v_line.clone()], &[])?) && (rt::truthy(&rt::method(&rt::g(n::G__A_WHOSE_THING), "search", &[v_line.clone()], &[])?) || rt::truthy(&self::_the_thing_is_theirs(&[v_memory.clone()])?))) {
        v_want = rt::g(n::G_PAPERWORK);
    }
    if (rt::contains(&V::tuple(vec![rt::g(n::G_AMOUNT), rt::g(n::G_TIME)]), &v_want)? && rt::truthy(&rt::method(&rt::g(n::G__A_FREQUENCY), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::contains(&V::tuple(vec![rt::g(n::G_PICK), rt::g(n::G_OPTIONS)]), &v_want)? && !rt::truthy(&rt::method(&rt::g(n::G__AN_ASK_AT_THE_FRONT), "match", &[rt::strip(&v_line)?], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__TWO_THINGS), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    } else {
        if (rt::contains(&V::tuple(vec![rt::g(n::G_TIME), rt::g(n::G_AMOUNT)]), &v_want)? && rt::truthy(&rt::method(&rt::g(n::G__A_FACT_ABOUT_TIME), "search", &[v_line.clone()], &[])?)) {
            return Ok(V::None);
        }
    }
    if (rt::eq(&v_want, &rt::g(n::G_AMOUNT)) && rt::truthy(&rt::method(&rt::g(n::G__A_STORED_COUNT), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    v__turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 3 /* turns */))? } else { V::None };
    if (rt::truthy(&rt::method(&rt::g(n::G__A_WHAT_WAS_IT), "search", &[v_line.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__A_THEY_SAID_SO), "search", &[v_line.clone()], &[])?) && !rt::truthy(&v__turns)) {
        v_want = rt::g(n::G_RECALL);
    } else {
        if (rt::truthy(&rt::method(&rt::g(n::G__A_WHAT_WAS_IT), "search", &[v_line.clone()], &[])?) && rt::truthy(&v__turns)) {
            return Ok(V::None);
        }
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_VAGUE), "match", &[rt::strip(&v_line)?], &[])?) {
        v_want = rt::g(n::G_VAGUE);
    }
    if (rt::contains(&V::tuple(vec![rt::g(n::G_PICK), rt::g(n::G_OPTIONS)]), &v_want)? && rt::truthy(&rt::method(&rt::g(n::G__WHICH_I_NEED), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::contains(&V::tuple(vec![rt::g(n::G_PICK), rt::g(n::G_OPTIONS)]), &v_want)? && rt::truthy(&rt::method(&rt::g(n::G__WHAT_TO_DO_WITH), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    if !rt::contains(&rt::g(n::G__LINES), &v_want)? {
        return Ok(V::None);
    }
    if rt::truthy(&self::_the_thread_is_heavy(&[{ let o58 = v_memory.clone(); if rt::truthy(&o58) { o58 } else { V::dict(rt::Dict::default()) } }])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&v_memory) && rt::truthy(&rt::get(&v_memory, rt::k(K + 3 /* turns */))?)) {
        if (!rt::eq(&v_want, &rt::g(n::G_YESNO)) && rt::truthy(&rt::method(&rt::g(n::G__LEANS_ON_THE_THREAD), "match", &[rt::strip(&v_line)?], &[])?)) {
            return Ok(V::None);
        }
        if (rt::contains(&V::tuple(vec![rt::g(n::G_PICK), rt::g(n::G_STEPS), rt::g(n::G_OPTIONS)]), &v_want)? && rt::truthy(&rt::method(&rt::g(n::G__BARE_ASK), "match", &[rt::strip(&v_line)?], &[])?) && rt::truthy(&self::_the_bot_just_said_a_lot(&[v_memory.clone()])?)) {
            return Ok(V::None);
        }
    }
    if (rt::eq(&v_want, &rt::g(n::G_YESNO)) && rt::truthy(&rt::method(&rt::g(n::G__AN_ENOUGH_ASK), "search", &[v_line.clone()], &[])?)) {
        let p59_0 = rt::g(n::G_AMOUNT);
        let p59_1 = rt::index(&rt::g(n::G__LINES), &rt::g(n::G_AMOUNT))?;
        v_want = p59_0;
        v_pool = p59_1;
        return Ok(v_pool.clone());
    }
    if (rt::eq(&v_want, &rt::g(n::G_YESNO)) && rt::truthy(&rt::method(&rt::g(n::G__A_FIT_STATE), "search", &[v_line.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__A_POINTS_AT_A_THING), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::eq(&v_want, &rt::g(n::G_YESNO)) && rt::truthy(&rt::method(&rt::g(n::G__LEANS_ON_THE_THREAD), "match", &[rt::strip(&v_line)?], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__A_VERDICT_WORD), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::eq(&v_want, &rt::g(n::G_YESNO)) && !rt::truthy(&rt::method(&rt::g(n::G__A_DECISION), "search", &[v_line.clone()], &[])?) && !(rt::truthy(&v_memory) && rt::truthy(&rt::get(&v_memory, rt::k(K + 3 /* turns */))?))) {
        return Ok(V::None);
    }
    if (rt::contains(&V::tuple(vec![rt::g(n::G_AMOUNT), rt::g(n::G_TIME)]), &v_want)? && rt::truthy(&self::_on_paper(&[v_line.clone(), { let o61 = v_memory.clone(); if rt::truthy(&o61) { o61 } else { V::dict(rt::Dict::default()) } }])?)) {
        return Ok(V::None);
    }
    if (rt::contains(&V::tuple(vec![rt::g(n::G_AMOUNT), rt::g(n::G_TIME)]), &v_want)? && rt::truthy(&self::_the_figures_are_in_the_thread(&[{ let o63 = v_memory.clone(); if rt::truthy(&o63) { o63 } else { V::dict(rt::Dict::default()) } }])?)) {
        return Ok(V::None);
    }
    v_pool = rt::get(&rt::g(n::G__LINES), &v_want)?;
    if (rt::eq(&v_want, &rt::g(n::G_PICK)) && rt::truthy(&self::_the_two_things_are_on_the_table(&[v_understood.clone(), { let o65 = v_memory.clone(); if rt::truthy(&o65) { o65 } else { V::dict(rt::Dict::default()) } }])?)) {
        v_pool = rt::g(n::G_PICK_LINES_NAMED);
    }
    if rt::truthy(&self::_a_count_of_the_thing_just_named(&[{ let o66 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o66) { o66 } else { rt::get(&v_understood, rt::k(K + 1 /* text */))? } }, { let o68 = v_memory.clone(); if rt::truthy(&o68) { o68 } else { V::dict(rt::Dict::default()) } }])?) {
        return Ok(V::None);
    }
    return Ok(v_pool.clone());
}
static SIG_the_shape_without_the_fact: rt::Sig = rt::Sig { name: "the_shape_without_the_fact", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the line says nothing about this turn: a plain hedge or a bare receipt.
pub fn _a_placeholder(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_fallback = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(rt::k(K + 11 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o69 = v_reply.clone(); if rt::truthy(&o69) { o69 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&v_fallback, "_in_a_pool", &[v_reply.clone(), V::tuple(vec![rt::getattr(&v_fallback, "NEUTRAL")?])], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::contains(&V::list({ let mut l70: Vec<V> = Vec::new();
    for x71 in rt::iter(&rt::getattr(&v_fallback, "UNKNOWN")?)? {
    let v_line = x71;
    l70.push(rt::slice(&rt::lower(&v_line)?, &V::None, &rt::g(n::G__A_HEADS), &V::None)?);
    }
l70 }), &rt::slice(&v_said, &V::None, &rt::g(n::G__A_HEADS), &V::None)?)?));
}
static SIG__a_placeholder: rt::Sig = rt::Sig { name: "_a_placeholder", params: &["reply", "fallback"], positional: 2, vararg: false, kwarg: false };

/// A worry about somebody's health, a death, a crisis, or a line about the body.
///
/// A general frame about how to weigh a choice is the wrong thing to say to somebody whose mother
/// is in hospital, and the bot has readers of its own for those turns.
pub fn _a_thread_with_a_person_in_trouble(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_fallback = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_reader = V::Undef;
    'l73: for x72 in rt::iter(rt::k(K + 12))? {
        v_reader = x72;
        let r74: Result<(), rt::Exc> = 't74: {
            if rt::truthy(&rt::tr!('t74, rt::call(&rt::tr!('t74, rt::b(B::getattr_, &[v_fallback.clone(), v_reader.clone()], &[])), &[v_memory.clone()], &[]))) {
                return Ok(V::Bool(true));
            }
            Ok(())
        };
        if let Err(e74) = r74 {
            {
                continue 'l73;
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_thread_with_a_person_in_trouble: rt::Sig = rt::Sig { name: "_a_thread_with_a_person_in_trouble", params: &["fallback", "memory"], positional: 2, vararg: false, kwarg: false };

/// The pool to say in place of a placeholder reply, or None to leave the reply alone.
///
/// `reply` is the line this turn already has, so this is asked last: after every card, place
/// route, gap reader and the composer's own lines. Only a reply that says nothing about the line
/// is replaced - one of the three plain hedges or a bare receipt - which is why the shape of an
/// answer never stands over a turn the lane can already answer.
pub fn answer_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_reply = a[2].clone();
    let mut v_understood = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_clean = V::Undef;
    let _ = rt::import_from(crate::compose::ID, "fallback")?;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_understood = rt::get(&v_memory, rt::k(K + 13 /* understood */))?;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_a_placeholder(&[v_reply.clone(), V::Module(crate::compose::fallback::ID)])?) {
        return Ok(V::None);
    }
    v_pool = self::the_shape_without_the_fact(&[v_understood.clone(), v_memory.clone()])?;
    if rt::is_none(&v_pool) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_a_thread_with_a_person_in_trouble(&[V::Module(crate::compose::fallback::ID), v_memory.clone()])?) {
        return Ok(V::None);
    }
    v_clean = { let o76 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o76) { o76 } else { rt::method(rt::k(K + 11 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o75 = v_text.clone(); if rt::truthy(&o75) { o75 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])? } };
    return Ok(crate::compose::fallback_chain::_choose(&[v_pool.clone(), v_memory.clone(), v_clean.clone(), V::None])?);
}
static SIG_answer_for: rt::Sig = rt::Sig { name: "answer_for", params: &["text", "memory", "reply"], positional: 3, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_PICK, rt::k(K + 14 /* pick */).clone());
    rt::gset(n::G_OPTIONS, rt::k(K + 15 /* options */).clone());
    rt::gset(n::G_AMOUNT, rt::k(K + 16 /* amount */).clone());
    rt::gset(n::G_TIME, rt::k(K + 17 /* time */).clone());
    rt::gset(n::G_STEPS, rt::k(K + 18 /* steps */).clone());
    rt::gset(n::G_YESNO, rt::k(K + 19 /* yesno */).clone());
    rt::gset(n::G_VAGUE, rt::k(K + 20 /* vague */).clone());
    rt::gset(n::G_RECALL, rt::k(K + 21 /* recall */).clone());
    rt::gset(n::G_PAPERWORK, rt::k(K + 22 /* paperwork */).clone());
    rt::gset(n::G_REASON, rt::k(K + 23 /* reason */).clone());
    rt::gset(n::G_ADVICE, rt::k(K + 24 /* advice */).clone());
    rt::gset(n::G_PICK_LINES, rt::k(K + 25).clone());
    rt::gset(n::G_PICK_LINES_NAMED, V::tuple({ let mut l77: Vec<V> = Vec::new();
    for x78 in rt::iter(&rt::g_checked(n::G_PICK_LINES, "PICK_LINES")?)? {
    let v_line = x78;
    if !!rt::contains(&v_line, rt::k(K + 26 /* choosing between */))? { continue; }
    l77.push(v_line.clone());
    }
l77 }));
    rt::gset(n::G_OPTIONS_LINES, rt::k(K + 27).clone());
    rt::gset(n::G_AMOUNT_LINES, rt::k(K + 28).clone());
    rt::gset(n::G_TIME_LINES, rt::k(K + 29).clone());
    rt::gset(n::G_YESNO_LINES, rt::k(K + 30).clone());
    rt::gset(n::G_REASON_LINES, rt::k(K + 31).clone());
    rt::gset(n::G_ADVICE_LINES, rt::k(K + 32).clone());
    rt::gset(n::G_VAGUE_LINES, rt::k(K + 33).clone());
    rt::gset(n::G__A_VAGUE, rt::pattern(rt::k(K + 34), &V::Int(0))?);
    rt::gset(n::G__WHAT_TO_DO_WITH, rt::pattern(rt::k(K + 35), &V::Int(0))?);
    rt::gset(n::G__A_WHAT_WAS_IT, rt::pattern(rt::k(K + 36), &V::Int(0))?);
    rt::gset(n::G__A_THEY_SAID_SO, rt::pattern(rt::k(K + 37), &V::Int(0))?);
    rt::gset(n::G__A_FREQUENCY, rt::pattern(rt::k(K + 38), &V::Int(0))?);
    rt::gset(n::G__AN_ASK_AT_THE_FRONT, rt::pattern(rt::k(K + 39), &V::Int(0))?);
    rt::gset(n::G__WHICH_I_NEED, rt::pattern(rt::k(K + 40), &V::Int(0))?);
    rt::gset(n::G_RECALL_LINES, rt::k(K + 41).clone());
    rt::gset(n::G_PAPERWORK_LINES, rt::k(K + 42).clone());
    rt::gset(n::G__LINES, { let mut d79 = rt::Dict::default();
rt::dict_put(&mut d79, rt::g_checked(n::G_PICK, "PICK")?, rt::g_checked(n::G_PICK_LINES, "PICK_LINES")?)?;
rt::dict_put(&mut d79, rt::g_checked(n::G_OPTIONS, "OPTIONS")?, rt::g_checked(n::G_OPTIONS_LINES, "OPTIONS_LINES")?)?;
rt::dict_put(&mut d79, rt::g_checked(n::G_AMOUNT, "AMOUNT")?, rt::g_checked(n::G_AMOUNT_LINES, "AMOUNT_LINES")?)?;
rt::dict_put(&mut d79, rt::g_checked(n::G_TIME, "TIME")?, rt::g_checked(n::G_TIME_LINES, "TIME_LINES")?)?;
rt::dict_put(&mut d79, rt::g_checked(n::G_YESNO, "YESNO")?, rt::g_checked(n::G_YESNO_LINES, "YESNO_LINES")?)?;
rt::dict_put(&mut d79, rt::g_checked(n::G_VAGUE, "VAGUE")?, rt::g_checked(n::G_VAGUE_LINES, "VAGUE_LINES")?)?;
rt::dict_put(&mut d79, rt::g_checked(n::G_RECALL, "RECALL")?, rt::g_checked(n::G_RECALL_LINES, "RECALL_LINES")?)?;
rt::dict_put(&mut d79, rt::g_checked(n::G_PAPERWORK, "PAPERWORK")?, rt::g_checked(n::G_PAPERWORK_LINES, "PAPERWORK_LINES")?)?;
rt::dict_put(&mut d79, rt::g_checked(n::G_REASON, "REASON")?, rt::g_checked(n::G_REASON_LINES, "REASON_LINES")?)?;
rt::dict_put(&mut d79, rt::g_checked(n::G_ADVICE, "ADVICE")?, rt::g_checked(n::G_ADVICE_LINES, "ADVICE_LINES")?)?;
V::dict(d79) });
    rt::gset(n::G__HEAVY, rt::pattern(rt::k(K + 43), &V::Int(0))?);
    rt::gset(n::G__TWO_THINGS, rt::pattern(rt::k(K + 44 /* (\\w[\\w'-]*)\\W{0,2}\\s+or\\s+\\W{0,2}(\\w[\\w'-]*) */), &V::Int(0))?);
    rt::gset(n::G__NOT_AN_OPTION, rt::b(B::frozenset, &[rt::split(rt::k(K + 45))?], &[])?);
    rt::gset(n::G__the_two_things_are_on_the_table, rt::def(&SIG__the_two_things_are_on_the_table, vec![], self::_the_two_things_are_on_the_table));
    rt::gset(n::G__HOW_MANY, rt::pattern(rt::k(K + 46), &V::Int(0))?);
    rt::gset(n::G__NOT_THE_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 47))?], &[])?);
    rt::gset(n::G__the_figures_are_in_the_thread, rt::def(&SIG__the_figures_are_in_the_thread, vec![], self::_the_figures_are_in_the_thread));
    rt::gset(n::G__the_bot_just_said_a_lot, rt::def(&SIG__the_bot_just_said_a_lot, vec![], self::_the_bot_just_said_a_lot));
    rt::gset(n::G__a_count_of_the_thing_just_named, rt::def(&SIG__a_count_of_the_thing_just_named, vec![], self::_a_count_of_the_thing_just_named));
    rt::gset(n::G__A_TIME_WORD, rt::pattern(rt::k(K + 48), &V::Int(0))?);
    rt::gset(n::G__A_FACT_ABOUT_TIME, rt::pattern(rt::k(K + 49), &V::Int(0))?);
    rt::gset(n::G__A_STORED_COUNT, rt::pattern(rt::k(K + 50), &V::Int(0))?);
    rt::gset(n::G__A_FIT_STATE, rt::pattern(rt::k(K + 51), &V::Int(0))?);
    rt::gset(n::G__A_POINTS_AT_A_THING, rt::pattern(rt::k(K + 52 /* \\b(?:it|that|this|those|these|they|them|the|mine|ours)\\b */), &V::Int(0))?);
    rt::gset(n::G__A_VERDICT_WORD, rt::pattern(rt::k(K + 53), &V::Int(0))?);
    rt::gset(n::G__A_DECISION, rt::pattern(rt::k(K + 54), &V::Int(0))?);
    rt::gset(n::G__A_WHOSE_THING, rt::pattern(rt::k(K + 55 /* \\b(?:my|our|mine|his|her|their)\\b */), &V::Int(0))?);
    rt::gset(n::G__A_DATE_ON_IT, rt::pattern(rt::k(K + 56), &V::Int(0))?);
    rt::gset(n::G__THEIR_THINGS, rt::pattern(rt::k(K + 57), &V::Int(0))?);
    rt::gset(n::G__AN_ENOUGH_ASK, rt::pattern(rt::k(K + 58 /* \\b(?:is|are|will|would|do|does|did)\\b[^?.!]{0,15}?\\benough\\b */), &V::Int(0))?);
    rt::gset(n::G__A_PICK_ASK, rt::pattern(rt::k(K + 59), &V::Int(0))?);
    rt::gset(n::G__A_STRAIGHT_YESNO, rt::pattern(rt::k(K + 60), &V::Int(0))?);
    rt::gset(n::G__A_WORK_OUT, rt::pattern(rt::k(K + 61), &V::Int(0))?);
    rt::gset(n::G__ON_PAPER, rt::pattern(rt::k(K + 62), &V::Int(0))?);
    rt::gset(n::G__BARE_ASK, rt::pattern(rt::k(K + 63), &V::Int(0))?);
    rt::gset(n::G__LEANS_ON_THE_THREAD, rt::pattern(rt::k(K + 64), &V::Int(0))?);
    rt::gset(n::G__on_paper, rt::def(&SIG__on_paper, vec![], self::_on_paper));
    rt::gset(n::G__the_thing_is_theirs, rt::def(&SIG__the_thing_is_theirs, vec![], self::_the_thing_is_theirs));
    rt::gset(n::G__the_thread_is_heavy, rt::def(&SIG__the_thread_is_heavy, vec![], self::_the_thread_is_heavy));
    rt::gset(n::G_the_shape_without_the_fact, rt::def(&SIG_the_shape_without_the_fact, vec![V::Undef, V::None], self::the_shape_without_the_fact));
    rt::gset(n::G__A_HEADS, V::Int(40));
    rt::gset(n::G__a_placeholder, rt::def(&SIG__a_placeholder, vec![], self::_a_placeholder));
    rt::gset(n::G__a_thread_with_a_person_in_trouble, rt::def(&SIG__a_thread_with_a_person_in_trouble, vec![], self::_a_thread_with_a_person_in_trouble));
    rt::gset(n::G_answer_for, rt::def(&SIG_answer_for, vec![], self::answer_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
