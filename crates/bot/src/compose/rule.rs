//! Generated from `bot/compose/rule.py` by tools/py2rs.py.
//!
//! The rule is not the bot's to state: whose it is, and where it is written.
//!
//! STYLE.md draws the line this module sits on. Asked whether something is allowed, the bot must
//! not invent the rule, and it must not shrug either:
//!
//!     is it against the law to park on the pavement
//!     Different councils, different rules - yours is the only one that counts here. It is on their
//!     site, and the council themselves will tell you where you stand if you ring.
//!
//! Two things make that reply worth more than "a quick search online will get you a solid answer":
//! it names **who owns the rule** (the council, the court's office, the government) and it does not
//! guess at the wording. Nothing in this file states a rule, a penalty or a deadline, and nothing in
//! it is a fact about the world that could go out of date - the same reason a live price or a
//! surgery's opening hours are not here.
//!
//! Three owners are read, and no more:
//!
//! * a **court thing** - a court date, an ignored letter, a summons, a tribunal. The office named on
//!   the letter knows its own dates, and the reference is what gets a person through.
//! * a **local rule** - parking, bins, a shed, planning permission, a licence. The council writes it,
//!   it changes from one street to the next, and their own site has the exact wording.
//! * **the law in general** - cash, recording a call, points on a licence. It is published on gov.uk
//!   before it is guessed at, and Citizens Advice reads it against the person's own case.
//!
//! What is *not* here is as deliberate. A body or a medicine stands the whole file down, so
//! "am i allowed to take these tablets with my antibiotics" stays a pharmacist's question. A court
//! you play on is not a court of law, so "how long is the tennis court open" keeps its own answer.
//!
//! This is a last resort, and it is asked like one: `bot/modules/greeting.py` asks it only when the
//! composer's reply is already a hedge, so a card, a module or a line of the composer's own never
//! loses a turn to it. What it can lose is a search hedge nobody wanted, and it cannot invent a fact
//! to fill the gap.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 88;
const K: u32 = 7830;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 9096;
    pub const G_pick: u32 = 9097;
    pub const G_A_COURT_THING: u32 = 9098;
    pub const G_A_GAME_COURT: u32 = 9099;
    pub const G_A_LOCAL_RULE: u32 = 9100;
    pub const G_LAW_ASKED: u32 = 9101;
    pub const G_NOT_A_RULE_ASK: u32 = 9102;
    pub const G_A_FOLLOW_UP: u32 = 9103;
    pub const G_UNKNOWN_THE_LAW: u32 = 9104;
    pub const G_UNKNOWN_A_LOCAL_RULE: u32 = 9105;
    pub const G_UNKNOWN_A_COURT_THING: u32 = 9106;
    pub const G__said: u32 = 9107;
    pub const G__a_court_of_law: u32 = 9108;
    pub const G__the_thread_said: u32 = 9109;
    pub const G__a_court_of_law_in_the_thread: u32 = 9110;
    pub const G_PERMISSION_ASKED: u32 = 9111;
    pub const G_WHO_OWNS_IT: u32 = 9112;
    pub const G_A_PENALTY: u32 = 9113;
    pub const G__said_a_local_rule_recently: u32 = 9114;
    pub const G__a_rule_ask_in_the_thread: u32 = 9115;
    pub const G_pool_for: u32 = 9116;
    pub const G_answer_for: u32 = 9117;
}


/// The line, lowercased and with its spacing tidied.
pub fn _said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?);
}
static SIG__said: rt::Sig = rt::Sig { name: "_said", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when a court word in the line means a court of law rather than a place you play.
///
/// "how long is the tennis court open" and "how far is the tennis court" are the leisure
/// centre's hours and the walk there. A line that asks about the law as well keeps the court
/// arm, so a tennis court that has brought the council round is still read as both.
pub fn _a_court_of_law(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    if !rt::truthy(&rt::method(&rt::g(n::G_A_COURT_THING), "search", &[{ let o2 = v_said.clone(); if rt::truthy(&o2) { o2 } else { rt::k(K + 1 /*  */).clone() } }], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!(rt::truthy(&rt::method(&rt::g(n::G_A_GAME_COURT), "search", &[{ let o3 = v_said.clone(); if rt::truthy(&o3) { o3 } else { rt::k(K + 1 /*  */).clone() } }], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_LAW_ASKED), "search", &[{ let o4 = v_said.clone(); if rt::truthy(&o4) { o4 } else { rt::k(K + 1 /*  */).clone() } }], &[])?))));
}
static SIG__a_court_of_law: rt::Sig = rt::Sig { name: "_a_court_of_law", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// True when one of the last few things the person said matched `pattern`.
pub fn _the_thread_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_pattern = a[1].clone();
    let mut v_look_back = a[2].clone();
    let mut v_turns = V::Undef;
    v_turns = V::list({ let mut l5: Vec<V> = Vec::new();
    for x6 in rt::iter(&{ let o7 = rt::get(&{ let o9 = v_memory.clone(); if rt::truthy(&o9) { o9 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* turns */))?; if rt::truthy(&o7) { o7 } else { V::list(vec![]) } })? {
    let v_t = x6;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l5.push(v_t.clone());
    }
l5 });
    return Ok(V::Bool({ let mut r10 = false;
    'g10: for x11 in rt::iter(&rt::slice(&v_turns, &rt::neg(&v_look_back)?, &V::None, &V::None)?)? {
    let v_turn = x11;
    if rt::truthy(&rt::method(&v_pattern, "search", &[self::_said(&[rt::get(&v_turn, rt::k(K + 3 /* user */))?])?], &[])?) { r10 = true; break 'g10; }
    }
r10 }));
}
static SIG__the_thread_said: rt::Sig = rt::Sig { name: "_the_thread_said", params: &["memory", "pattern", "look_back"], positional: 3, vararg: false, kwarg: false };

/// True when one of the last few lines named a court of law.
///
/// "my ex is taking me to court" then "what happens if i ignore the letter": the line says only
/// "the letter", and the letter is the court's.
pub fn _a_court_of_law_in_the_thread(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_look_back = a[1].clone();
    let mut v_turns = V::Undef;
    v_turns = V::list({ let mut l12: Vec<V> = Vec::new();
    for x13 in rt::iter(&{ let o14 = rt::get(&{ let o16 = v_memory.clone(); if rt::truthy(&o16) { o16 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* turns */))?; if rt::truthy(&o14) { o14 } else { V::list(vec![]) } })? {
    let v_t = x13;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l12.push(v_t.clone());
    }
l12 });
    return Ok(V::Bool({ let mut r17 = false;
    'g17: for x18 in rt::iter(&rt::slice(&v_turns, &rt::neg(&v_look_back)?, &V::None, &V::None)?)? {
    let v_turn = x18;
    if rt::truthy(&self::_a_court_of_law(&[self::_said(&[rt::get(&v_turn, rt::k(K + 3 /* user */))?])?])?) { r17 = true; break 'g17; }
    }
r17 }));
}
static SIG__a_court_of_law_in_the_thread: rt::Sig = rt::Sig { name: "_a_court_of_law_in_the_thread", params: &["memory", "look_back"], positional: 2, vararg: false, kwarg: false };

/// True when the last few lines named something a council sets a rule about.
pub fn _said_a_local_rule_recently(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_look_back = a[1].clone();
    let mut v_turns = V::Undef;
    v_turns = V::list({ let mut l19: Vec<V> = Vec::new();
    for x20 in rt::iter(&{ let o21 = rt::get(&{ let o23 = v_memory.clone(); if rt::truthy(&o23) { o23 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* turns */))?; if rt::truthy(&o21) { o21 } else { V::list(vec![]) } })? {
    let v_t = x20;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l19.push(v_t.clone());
    }
l19 });
    return Ok(V::Bool({ let mut r24 = false;
    'g24: for x25 in rt::iter(&rt::slice(&v_turns, &rt::neg(&v_look_back)?, &V::None, &V::None)?)? {
    let v_turn = x25;
    if rt::truthy(&rt::method(&rt::g(n::G_A_LOCAL_RULE), "search", &[self::_said(&[rt::get(&v_turn, rt::k(K + 3 /* user */))?])?], &[])?) { r24 = true; break 'g24; }
    }
r24 }));
}
static SIG__said_a_local_rule_recently: rt::Sig = rt::Sig { name: "_said_a_local_rule_recently", params: &["memory", "look_back"], positional: 2, vararg: false, kwarg: false };

/// True when one of the last few lines was itself a rule ask.
///
/// "i put my bin out early" then "will they fine me" is the same rule. "small back garden with
/// clay soil" then "can i do it from seed" is gardening, and the word that matched is "garden".
pub fn _a_rule_ask_in_the_thread(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_look_back = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_earlier = V::Undef;
    v_turns = V::list({ let mut l26: Vec<V> = Vec::new();
    for x27 in rt::iter(&{ let o28 = rt::get(&{ let o30 = v_memory.clone(); if rt::truthy(&o30) { o30 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* turns */))?; if rt::truthy(&o28) { o28 } else { V::list(vec![]) } })? {
    let v_t = x27;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l26.push(v_t.clone());
    }
l26 });
    'l32: for x31 in rt::iter(&rt::slice(&v_turns, &rt::neg(&v_look_back)?, &V::None, &V::None)?)? {
        v_turn = x31;
        v_earlier = self::_said(&[rt::get(&v_turn, rt::k(K + 3 /* user */))?])?;
        if (!rt::truthy(&v_earlier) || rt::truthy(&rt::method(&rt::g(n::G_NOT_A_RULE_ASK), "search", &[v_earlier.clone()], &[])?)) {
            continue 'l32;
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_LAW_ASKED), "search", &[v_earlier.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_WHO_OWNS_IT), "search", &[v_earlier.clone()], &[])?)) {
            return Ok(V::Bool(true));
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_A_LOCAL_RULE), "search", &[v_earlier.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_PERMISSION_ASKED), "search", &[v_earlier.clone()], &[])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_rule_ask_in_the_thread: rt::Sig = rt::Sig { name: "_a_rule_ask_in_the_thread", params: &["memory", "look_back"], positional: 2, vararg: false, kwarg: false };

/// The pool that names who owns this rule, or None when the line is not about one.
pub fn pool_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    v_said = self::_said(&[v_text.clone()])?;
    if (!rt::truthy(&v_said) || rt::truthy(&rt::method(&rt::g(n::G_NOT_A_RULE_ASK), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&self::_a_court_of_law(&[v_said.clone()])?) || rt::truthy(&self::_a_court_of_law_in_the_thread(&[v_memory.clone(), V::Int(2)])?)) {
        return Ok(rt::g(n::G_UNKNOWN_A_COURT_THING));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_LAW_ASKED), "search", &[v_said.clone()], &[])?) {
        if rt::truthy(&rt::method(&rt::g(n::G_A_LOCAL_RULE), "search", &[v_said.clone()], &[])?) {
            return Ok(rt::g(n::G_UNKNOWN_A_LOCAL_RULE));
        }
        return Ok(rt::g(n::G_UNKNOWN_THE_LAW));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_FOLLOW_UP), "search", &[v_said.clone()], &[])?) && rt::truthy(&self::_said_a_local_rule_recently(&[v_memory.clone(), V::Int(2)])?)) {
        if (rt::truthy(&rt::method(&rt::g(n::G_A_PENALTY), "search", &[v_said.clone()], &[])?) || rt::truthy(&self::_a_rule_ask_in_the_thread(&[v_memory.clone(), V::Int(2)])?)) {
            return Ok(rt::g(n::G_UNKNOWN_A_LOCAL_RULE));
        }
    }
    return Ok(V::None);
}
static SIG_pool_for: rt::Sig = rt::Sig { name: "pool_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// One line naming the rule's owner, or None when the line is not a rule ask.
pub fn answer_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_pool = V::Undef;
    v_said = self::_said(&[v_text.clone()])?;
    v_pool = self::pool_for(&[v_said.clone(), v_memory.clone()])?;
    if !rt::truthy(&v_pool) {
        return Ok(V::None);
    }
    return Ok(crate::compose::pick(&[v_pool.clone(), if rt::isa(&v_memory, &[B::dict]) { v_memory.clone() } else { V::dict(rt::Dict::default()) }, v_said.clone()])?);
}
static SIG_answer_for: rt::Sig = rt::Sig { name: "answer_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_A_COURT_THING, rt::pattern(rt::k(K + 4), &V::Int(0))?);
    rt::gset(n::G_A_GAME_COURT, rt::pattern(rt::k(K + 5), &V::Int(0))?);
    rt::gset(n::G_A_LOCAL_RULE, rt::pattern(rt::k(K + 6), &V::Int(0))?);
    rt::gset(n::G_LAW_ASKED, rt::pattern(rt::k(K + 7), &V::Int(0))?);
    rt::gset(n::G_NOT_A_RULE_ASK, rt::pattern(rt::k(K + 8), &V::Int(0))?);
    rt::gset(n::G_A_FOLLOW_UP, rt::pattern(rt::k(K + 9), &V::Int(0))?);
    rt::gset(n::G_UNKNOWN_THE_LAW, rt::k(K + 10).clone());
    rt::gset(n::G_UNKNOWN_A_LOCAL_RULE, rt::k(K + 11).clone());
    rt::gset(n::G_UNKNOWN_A_COURT_THING, rt::k(K + 12).clone());
    rt::gset(n::G__said, rt::def(&SIG__said, vec![], self::_said));
    rt::gset(n::G__a_court_of_law, rt::def(&SIG__a_court_of_law, vec![], self::_a_court_of_law));
    rt::gset(n::G__the_thread_said, rt::def(&SIG__the_thread_said, vec![V::Undef, V::Undef, V::Int(2)], self::_the_thread_said));
    rt::gset(n::G__a_court_of_law_in_the_thread, rt::def(&SIG__a_court_of_law_in_the_thread, vec![V::Undef, V::Int(2)], self::_a_court_of_law_in_the_thread));
    rt::gset(n::G_PERMISSION_ASKED, rt::pattern(rt::k(K + 13), &V::Int(0))?);
    rt::gset(n::G_WHO_OWNS_IT, rt::pattern(rt::k(K + 14), &V::Int(0))?);
    rt::gset(n::G_A_PENALTY, rt::pattern(rt::k(K + 15), &V::Int(0))?);
    rt::gset(n::G__said_a_local_rule_recently, rt::def(&SIG__said_a_local_rule_recently, vec![V::Undef, V::Int(2)], self::_said_a_local_rule_recently));
    rt::gset(n::G__a_rule_ask_in_the_thread, rt::def(&SIG__a_rule_ask_in_the_thread, vec![V::Undef, V::Int(2)], self::_a_rule_ask_in_the_thread));
    rt::gset(n::G_pool_for, rt::def(&SIG_pool_for, vec![V::Undef, V::None], self::pool_for));
    rt::gset(n::G_answer_for, rt::def(&SIG_answer_for, vec![V::Undef, V::None], self::answer_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
