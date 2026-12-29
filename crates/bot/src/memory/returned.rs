//! Generated from `bot/memory/returned.py` by tools/py2rs.py.
//!
//! A follow-up that says the trouble came back: the answer's own next step is the reply.
//!
//! "the boiler keeps losing pressure" gets the answer, and the next line is "top it up and it came
//! back after a week". Nothing reads that line as being about the answer, so it fell to the
//! fallback pools - "I'm listening, say more if it helps", "Got it - it came back after a week" -
//! which throw away the answer the person is telling you has not held. The answer already says what
//! to do at that point ("If it keeps dropping, there's a leak somewhere: stop topping it up and get
//! a heating engineer out"), and that sentence is the reply: nothing is invented, and the person
//! gets the step they are owed instead of their own words handed back.
//!
//! The rule is narrow on purpose:
//! * the line has to say the thing itself came back ("it came back", "its back", "back again"), not
//!   the person going somewhere ("i went back to work today") and not a thing being handed over
//!   ("should i give it back to the shop");
//! * the turn before has to be an answer, so nothing is read out of a greeting, a hedge or an
//!   emergency;
//! * the answer has to hold a sentence that says what to do if it recurs. Most answers do not, and
//!   then this module says nothing and the rest of the bot answers as it did.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 370;
const K: u32 = 61550;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 28565;
    pub const G_RETURNING: u32 = 28566;
    pub const G_AGAIN: u32 = 28567;
    pub const G_RECURRING: u32 = 28568;
    pub const G_SELF_EVIDENT: u32 = 28569;
    pub const G_ASKING: u32 = 28570;
    pub const G_NEXT_STEP: u32 = 28571;
    pub const G_SENTENCE: u32 = 28572;
    pub const G_NOT_AN_ANSWER: u32 = 28573;
    pub const G_CONDITIONAL_ASK: u32 = 28574;
    pub const G_reads_as_returning: u32 = 28575;
    pub const G__the_turn_before: u32 = 28576;
    pub const G__the_answer_before: u32 = 28577;
    pub const G_LEADING_CONDITION: u32 = 28578;
    pub const G_CONTINUES: u32 = 28579;
    pub const G_the_next_step: u32 = 28580;
    pub const G_RECURRENCE: u32 = 28581;
    pub const G_REMIND_ME: u32 = 28582;
    pub const G_AN_ASK: u32 = 28583;
    pub const G_says_it_happened_again: u32 = 28584;
    pub const G_reads_as_a_conditional: u32 = 28585;
    pub const G_pool_for: u32 = 28586;
    pub const G_the_whole_of_it: u32 = 28587;
}


/// True when the line reports that the thing the answer was about has come back.
pub fn reads_as_returning(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    v_line = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_line) || rt::gt(&V::int(rt::len(&rt::split(&v_line)?)?), &V::Int(16))?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ASKING), "match", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_RETURNING), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_AGAIN), "search", &[v_line.clone()], &[])?) && (rt::truthy(&rt::method(&rt::g(n::G_RECURRING), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_SELF_EVIDENT), "search", &[v_line.clone()], &[])?)))));
}
static SIG_reads_as_returning: rt::Sig = rt::Sig { name: "reads_as_returning", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _the_turn_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    v_turns = V::list({ let mut l2: Vec<V> = Vec::new();
    for x3 in rt::iter(&{ let o4 = rt::get(&{ let o6 = v_memory.clone(); if rt::truthy(&o6) { o6 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* turns */))?; if rt::truthy(&o4) { o4 } else { V::list(vec![]) } })? {
    let v_turn = x3;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l2.push(v_turn.clone());
    }
l2 });
    return Ok(if rt::truthy(&v_turns) { rt::index(&v_turns, &V::Int(-1))? } else { V::None });
}
static SIG__the_turn_before: rt::Sig = rt::Sig { name: "_the_turn_before", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The last thing the bot said that holds a next step, or None.
///
/// Not simply the turn before: a nod in between ("Got it - you topped it up yesterday") is not
/// the answer, and reading the recurrence against it lost the step the person has earned -
/// "my boiler keeps losing pressure" / "i topped it up yesterday" / "its dropped again" said
/// "It's dropped again - noted" instead of "there's a leak somewhere: stop topping it up". An
/// emergency answer still owns the turns after it, so the walk stops there.
pub fn _the_answer_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_keep = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    v_turns = V::list({ let mut l7: Vec<V> = Vec::new();
    for x8 in rt::iter(&{ let o9 = rt::get(&{ let o11 = v_memory.clone(); if rt::truthy(&o11) { o11 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* turns */))?; if rt::truthy(&o9) { o9 } else { V::list(vec![]) } })? {
    let v_turn = x8;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l7.push(v_turn.clone());
    }
l7 });
    'l13: for x12 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &rt::neg(&v_keep)?, &V::None, &V::None)?], &[])?)? {
        v_turn = x12;
        if rt::contains(&rt::g(n::G_NOT_AN_ANSWER), &rt::str(&{ let o14 = rt::get(&v_turn, rt::k(K + 3 /* module */))?; if rt::truthy(&o14) { o14 } else { rt::k(K + 1 /*  */).clone() } }))? {
            return Ok(V::None);
        }
        if rt::truthy(&self::the_next_step(&[rt::get(&v_turn, rt::k(K + 4 /* bot */))?])?) {
            return Ok(v_turn.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_answer_before: rt::Sig = rt::Sig { name: "_the_answer_before", params: &["memory", "keep"], positional: 2, vararg: false, kwarg: false };

/// The sentence of an answer that says what to do if the trouble recurs, or None.
///
/// The conditional is taken off the front of it, because the person has already read the
/// sentence it belonged to. A conditional in the middle of a sentence ("see a GP if it is no
/// better in a fortnight") is left whole: cutting that would leave a fragment.
pub fn the_next_step(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_sentence = V::Undef;
    let mut v_bare = V::Undef;
    'l17: for x15 in rt::iter(&rt::method(&rt::g(n::G_SENTENCE), "split", &[rt::strip(&rt::str(&{ let o16 = v_reply.clone(); if rt::truthy(&o16) { o16 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)? {
        v_sentence = x15;
        v_sentence = rt::strip(&v_sentence)?;
        if (!rt::truthy(&v_sentence) || !rt::truthy(&rt::method(&rt::g(n::G_NEXT_STEP), "search", &[v_sentence.clone()], &[])?)) {
            continue 'l17;
        }
        v_bare = rt::method(&rt::g(n::G_LEADING_CONDITION), "sub", &[rt::k(K + 1 /*  */).clone(), v_sentence.clone()], &[])?;
        if (rt::truthy(&v_bare) && !rt::eq(&v_bare, &v_sentence) && rt::ge(&V::int(rt::len(&rt::split(&v_bare)?)?), &V::Int(4))? && !rt::contains(&rt::g(n::G_CONTINUES), &rt::method(&rt::lower(&rt::index(&rt::split(&v_bare)?, &V::Int(0))?)?, "strip", &[rt::k(K + 5 /* ,.;: */).clone()], &[])?)?) {
            return Ok(rt::add(&rt::method(&rt::slice(&v_bare, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_bare, &V::Int(1), &V::None, &V::None)?)?);
        }
        if rt::truthy(&rt::method(&rt::lower(&v_sentence)?, "startswith", &[rt::k(K + 6).clone()], &[])?) {
            continue 'l17;
        }
        return Ok(v_sentence.clone());
    }
    return Ok(V::None);
}
static SIG_the_next_step: rt::Sig = rt::Sig { name: "the_next_step", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// True when the line reports the thing happening once more, so a repeat frame is wrong.
///
/// A repeat frame says "same answer as before", and that is a wrong thing to say to news: the
/// person is telling the bot the trouble has come back, not asking it to read the old answer out.
/// Standing down hands the line to the modules that answer a return - which have the next step
/// the first answer could not know about ("Then say it once, plainly, about the next change").
pub fn says_it_happened_again(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o18 = v_text.clone(); if rt::truthy(&o18) { o18 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_said) || rt::truthy(&rt::method(&rt::g(n::G_REMIND_ME), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_AN_ASK), "match", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::reads_as_returning(&[v_said.clone()])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_RECURRENCE), "search", &[v_said.clone()], &[])?)));
}
static SIG_says_it_happened_again: rt::Sig = rt::Sig { name: "says_it_happened_again", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks what happens if the trouble is still there.
///
/// Not the same as a recurrence report: nothing has come back yet, the person is asking about the
/// branch the answer named - "and if it does not get better in two weeks" after a rash answer.
pub fn reads_as_a_conditional(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o19 = v_text.clone(); if rt::truthy(&o19) { o19 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_CONDITIONAL_ASK), "match", &[v_said.clone()], &[])?)));
}
static SIG_reads_as_a_conditional: rt::Sig = rt::Sig { name: "reads_as_a_conditional", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The next step the answer already names, or None when this line is not that follow-up.
///
/// Returned as the sentence itself: it is the bot's own advice, said again because it now
/// applies, and a lead-in in front of it ("same answer, and it covers this") would claim the
/// whole answer still stands when the part that matters is the branch the person has reached.
pub fn pool_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_conditional = V::Undef;
    let mut v_before = V::Undef;
    let mut v_said = V::Undef;
    let mut v_step = V::Undef;
    let mut v_around = V::Undef;
    v_conditional = self::reads_as_a_conditional(&[v_text.clone()])?;
    if (!rt::truthy(&self::reads_as_returning(&[v_text.clone()])?) && !rt::truthy(&v_conditional)) {
        return Ok(V::None);
    }
    v_before = self::_the_answer_before(&[v_memory.clone(), V::Int(4)])?;
    if !rt::truthy(&v_before) {
        return Ok(V::None);
    }
    v_said = rt::str(&{ let o20 = rt::get(&v_before, rt::k(K + 4 /* bot */))?; if rt::truthy(&o20) { o20 } else { rt::k(K + 1 /*  */).clone() } });
    v_step = self::the_next_step(&[v_said.clone()])?;
    if !rt::truthy(&v_step) {
        return Ok(V::None);
    }
    if rt::eq(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&v_step)?)?], &[])?, &rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&v_said)?)?], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&v_conditional) {
        v_around = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::method(&v_said, "replace", &[v_step.clone(), rt::k(K + 0 /*   */).clone()], &[])?)?], &[])?;
        if rt::le(&V::int(rt::len(&rt::split(&v_around)?)?), &V::Int(8))? {
            return Ok(V::None);
        }
    }
    return Ok(v_step.clone());
}
static SIG_pool_for: rt::Sig = rt::Sig { name: "pool_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The answer the step was cut from, for the store's record of what has been said.
///
/// The person has now read every part of that answer: the fix on the first turn, and the branch
/// for the trouble coming back on this one. Keeping only the branch lets the rest of it be handed
/// over as new a turn later, which reads as the bot forgetting itself.
pub fn the_whole_of_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_before = V::Undef;
    let mut v_said = V::Undef;
    if !rt::truthy(&self::reads_as_returning(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    v_before = self::_the_answer_before(&[v_memory.clone(), V::Int(4)])?;
    v_said = rt::str(&{ let o21 = rt::get(&{ let o23 = v_before.clone(); if rt::truthy(&o23) { o23 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 4 /* bot */))?; if rt::truthy(&o21) { o21 } else { rt::k(K + 1 /*  */).clone() } });
    return Ok(if rt::truthy(&self::the_next_step(&[v_said.clone()])?) { v_said.clone() } else { V::None });
}
static SIG_the_whole_of_it: rt::Sig = rt::Sig { name: "the_whole_of_it", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_RETURNING, rt::pattern(rt::k(K + 7), &V::Int(0))?);
    rt::gset(n::G_AGAIN, rt::pattern(rt::k(K + 8), &V::Int(2))?);
    rt::gset(n::G_RECURRING, rt::pattern(rt::k(K + 9), &V::Int(2))?);
    rt::gset(n::G_SELF_EVIDENT, rt::pattern(rt::k(K + 10), &V::Int(2))?);
    rt::gset(n::G_ASKING, rt::pattern(rt::k(K + 11), &V::Int(0))?);
    rt::gset(n::G_NEXT_STEP, rt::pattern(rt::k(K + 12), &V::Int(2))?);
    rt::gset(n::G_SENTENCE, rt::pattern(rt::k(K + 13 /* (?<=[.!?])\\s+ */), &V::Int(0))?);
    rt::gset(n::G_NOT_AN_ANSWER, rt::k(K + 14).clone());
    rt::gset(n::G_CONDITIONAL_ASK, rt::pattern(rt::k(K + 15), &V::Int(2))?);
    rt::gset(n::G_reads_as_returning, rt::def(&SIG_reads_as_returning, vec![], self::reads_as_returning));
    rt::gset(n::G__the_turn_before, rt::def(&SIG__the_turn_before, vec![], self::_the_turn_before));
    rt::gset(n::G__the_answer_before, rt::def(&SIG__the_answer_before, vec![V::Undef, V::Int(4)], self::_the_answer_before));
    rt::gset(n::G_LEADING_CONDITION, rt::pattern(rt::k(K + 16 /* ^(?:if|when|once)\\s[^,.;:]{0,80},\\s*(?=[A-Za-z]) */), &V::Int(2))?);
    rt::gset(n::G_CONTINUES, rt::k(K + 17).clone());
    rt::gset(n::G_the_next_step, rt::def(&SIG_the_next_step, vec![], self::the_next_step));
    rt::gset(n::G_RECURRENCE, rt::pattern(rt::k(K + 18), &V::Int(2))?);
    rt::gset(n::G_REMIND_ME, rt::pattern(rt::k(K + 19 /* \\b(?:remind|refresh my memory|what (?:was|is|were|did))\\b */), &V::Int(2))?);
    rt::gset(n::G_AN_ASK, rt::pattern(rt::k(K + 20), &V::Int(2))?);
    rt::gset(n::G_says_it_happened_again, rt::def(&SIG_says_it_happened_again, vec![], self::says_it_happened_again));
    rt::gset(n::G_reads_as_a_conditional, rt::def(&SIG_reads_as_a_conditional, vec![], self::reads_as_a_conditional));
    rt::gset(n::G_pool_for, rt::def(&SIG_pool_for, vec![], self::pool_for));
    rt::gset(n::G_the_whole_of_it, rt::def(&SIG_the_whole_of_it, vec![], self::the_whole_of_it));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
