//! Generated from `bot/compose/who_to_see.py` by tools/py2rs.py.
//!
//! A bare "do i need to see anyone" is answered by the someone the answer already named.
//!
//!     my dog ate chocolate
//!       "Yes, chocolate is poisonous to dogs: the darker the chocolate, the worse it is. Ring your
//!        vet with the dog's weight and roughly how much and what kind of chocolate it ate; don't
//!        wait for symptoms."
//!     do i need to see anyone
//!       before: "That's beyond what I know well, sorry. Searching for it will turn up better sources
//!                than I can offer; tell me what you find and I'll help you weigh it up."
//!       after:  "Yes - your vet. Ring them with the dog's weight and roughly how much and what kind
//!                of chocolate it ate."
//!
//! The answer had already said who to ring, in an instruction with no fence around it, and the line
//! asks only whether somebody should be seen. Nothing in the knowledge base matches those words -
//! "anyone" is not a topic - so the turn fell to the don't-know line, which is the one reply that
//! throws away an answer the bot had just given.
//!
//! What this file is careful about:
//!
//! * The ask must be **bare**. A line that names what it is about ("do i need to see anyone about my
//!   tax return", "i need to see a doctor tomorrow") is somebody else's, and is left alone.
//! * The answer in hand must name a **person to contact**, in an instruction with no "if", "when" or
//!   "most days" in front of it - the reading `verdict._referral` already makes, so the fence rules
//!   written there are the ones used here. An answer that says "see a doctor if it is still there in
//!   three weeks" is advice for later, and the doubt about it is answered by the condition, not by
//!   this.
//! * The reply is the answer's own words, cut to the instruction. Nothing is added about the thing
//!   the answer was about, so the bot cannot say more than it already did.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 123;
const K: u32 = 9679;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 10609;
    pub const G_pick: u32 = 10610;
    pub const G_verdict: u32 = 10611;
    pub const G_ASK: u32 = 10612;
    pub const G_A_PERSON: u32 = 10613;
    pub const G_A_PLACE: u32 = 10614;
    pub const G_SOMEONE_LINES: u32 = 10615;
    pub const G_PLACE_LINES: u32 = 10616;
    pub const G_ON_THE_PHONE_LINES: u32 = 10617;
    pub const G_A_LONG_CALL: u32 = 10618;
    pub const G__clean: u32 = 10619;
    pub const G__the_answer_in_hand: u32 = 10620;
    pub const G_A_SIGN_MEANS: u32 = 10621;
    pub const G_ANYBODY: u32 = 10622;
    pub const G_AN_OBJECT_OF: u32 = 10623;
    pub const G_CONDITION_LINES: u32 = 10624;
    pub const G__the_condition: u32 = 10625;
    pub const G__the_question: u32 = 10626;
    pub const G__the_condition_reply: u32 = 10627;
    pub const G_A_SUBSET_OF_TIME: u32 = 10628;
    pub const G_SAYS_TO_DO: u32 = 10629;
    pub const G__a_sign_not_a_step: u32 = 10630;
    pub const G__a_sentence_that_names_someone: u32 = 10631;
    pub const G__the_call: u32 = 10632;
    pub const G_reply_for: u32 = 10633;
    pub const G_replies_to_a_who_to_see: u32 = 10634;
}


pub fn _clean(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?);
}
static SIG__clean: rt::Sig = rt::Sig { name: "_clean", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The reply the bot gave last, or "".
pub fn _the_answer_in_hand(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    v_turns = rt::get(&{ let o3 = v_memory.clone(); if rt::truthy(&o3) { o3 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* turns */))?;
    if !rt::truthy(&v_turns) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    'l5: for x4 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_turn = x4;
        v_said = if rt::isa(&v_turn, &[B::dict]) { rt::get(&v_turn, rt::k(K + 3 /* bot */))? } else { V::None };
        if (rt::isa(&v_said, &[B::str]) && rt::truthy(&rt::strip(&v_said)?)) {
            return Ok(v_said.clone());
        }
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__the_answer_in_hand: rt::Sig = rt::Sig { name: "_the_answer_in_hand", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The answer's own sentence making a referral depend on a sign, cut to the sign.
pub fn _the_condition(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_sentence = V::Undef;
    let mut v_person = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_cut = V::Undef;
    'l8: for x6 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 4 /* (?<=[.!?])  */).clone(), rt::str(&{ let o7 = v_said.clone(); if rt::truthy(&o7) { o7 } else { rt::k(K + 1 /*  */).clone() } })], &[])?)? {
        v_sentence = x6;
        v_person = { let o9 = rt::method(&rt::g(n::G_A_PERSON), "search", &[v_sentence.clone()], &[])?; if rt::truthy(&o9) { o9 } else { rt::method(&rt::g(n::G_ANYBODY), "search", &[v_sentence.clone()], &[])? } };
        if (!rt::truthy(&v_person) || !(rt::truthy(&rt::method(&rt::g(crate::compose::verdict::n::G_NAMES_A_CLINICIAN), "search", &[v_sentence.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ANYBODY), "search", &[v_sentence.clone()], &[])?))) {
            continue 'l8;
        }
        if !(rt::truthy(&rt::method(&rt::g(n::G_A_SIGN_MEANS), "search", &[v_sentence.clone()], &[])?) || rt::truthy(&self::_a_sign_not_a_step(&[v_sentence.clone(), v_person.clone()])?)) {
            continue 'l8;
        }
        v_clause = rt::strip(&v_sentence)?;
        v_cut = rt::method(&v_clause, "rfind", &[rt::k(K + 5 /* , but  */).clone()], &[])?;
        if (rt::gt(&v_cut, &V::Int(0))? && rt::truthy(&self::_a_sign_not_a_step(&[v_clause.clone(), v_person.clone()])?)) {
            v_clause = rt::slice(&v_clause, &rt::add(&v_cut, &V::int(rt::len(rt::k(K + 5 /* , but  */))?))?, &V::None, &V::None)?;
            v_clause = rt::add(&rt::method(&rt::slice(&v_clause, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_clause, &V::Int(1), &V::None, &V::None)?)?;
        }
        return Ok(v_clause.clone());
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__the_condition: rt::Sig = rt::Sig { name: "_the_condition", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The answer's own question, if it asked one the person can answer.
pub fn _the_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_clause = a[1].clone();
    let mut v_sentence = V::Undef;
    let mut v_said_now = V::Undef;
    'l12: for x10 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 4 /* (?<=[.!?])  */).clone(), rt::str(&{ let o11 = v_said.clone(); if rt::truthy(&o11) { o11 } else { rt::k(K + 1 /*  */).clone() } })], &[])?)? {
        v_sentence = x10;
        v_said_now = rt::strip(&v_sentence)?;
        if (rt::truthy(&v_said_now) && !rt::contains(&v_clause, &v_said_now)? && (rt::truthy(&rt::method(&v_said_now, "endswith", &[rt::k(K + 6 /* ? */).clone()], &[])?) || rt::contains(&v_said_now, rt::k(K + 7 /* ?  */))?)) {
            if rt::contains(&v_said_now, rt::k(K + 6 /* ? */))? {
                return Ok(rt::slice(&v_said_now, &V::None, &rt::add(&rt::method(&v_said_now, "index", &[rt::k(K + 6 /* ? */).clone()], &[])?, &V::Int(1))?, &V::None)?);
            }
        }
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__the_question: rt::Sig = rt::Sig { name: "_the_question", params: &["said", "clause"], positional: 2, vararg: false, kwarg: false };

pub fn _the_condition_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clause = V::Undef;
    let mut v_written = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_question = V::Undef;
    v_clause = self::_the_condition(&[v_said.clone()])?;
    if !rt::truthy(&v_clause) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_written = rt::add(&rt::method(&v_clause, "rstrip", &[rt::k(K + 8 /*  . */).clone()], &[])?, rt::k(K + 9 /* . */))?;
    v_reply = rt::method(&crate::compose::pick(&[rt::g(n::G_CONDITION_LINES), v_memory.clone(), v_clause.clone()])?, "replace", &[rt::k(K + 10 /* {clause} */).clone(), v_written.clone()], &[])?;
    v_question = self::_the_question(&[v_said.clone(), v_clause.clone()])?;
    if (rt::truthy(&v_question) && !rt::contains(&v_reply, &v_question)?) {
        v_reply = rt::add(&rt::add(&rt::method(&v_reply, "rstrip", &[], &[])?, rt::k(K + 0 /*   */))?, &v_question)?;
    }
    return Ok(v_reply.clone());
}
static SIG__the_condition_reply: rt::Sig = rt::Sig { name: "_the_condition_reply", params: &["said", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when what comes before the named person makes the referral depend on a sign.
pub fn _a_sign_not_a_step(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_person = a[1].clone();
    let mut v_before = V::Undef;
    if rt::is_none(&v_person) {
        return Ok(V::Bool(false));
    }
    v_before = rt::slice(&rt::str(&{ let o13 = v_said.clone(); if rt::truthy(&o13) { o13 } else { rt::k(K + 1 /*  */).clone() } }), &V::None, &rt::method(&v_person, "start", &[], &[])?, &V::None)?;
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_A_SIGN_MEANS), "search", &[v_before.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_SUBSET_OF_TIME), "search", &[v_before.clone()], &[])?))));
}
static SIG__a_sign_not_a_step: rt::Sig = rt::Sig { name: "_a_sign_not_a_step", params: &["said", "person"], positional: 2, vararg: false, kwarg: false };

/// The answer's own sentence naming somebody to contact, if it is advice and not a condition.
pub fn _a_sentence_that_names_someone(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_sentence = V::Undef;
    'l16: for x14 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 4 /* (?<=[.!?])  */).clone(), rt::str(&{ let o15 = v_said.clone(); if rt::truthy(&o15) { o15 } else { rt::k(K + 1 /*  */).clone() } })], &[])?)? {
        v_sentence = x14;
        if !rt::truthy(&rt::method(&rt::g(crate::compose::verdict::n::G_NAMES_A_CLINICIAN), "search", &[v_sentence.clone()], &[])?) {
            continue 'l16;
        }
        if rt::truthy(&rt::method(&rt::g(crate::compose::verdict::n::G_FENCED_IN_SENTENCE), "search", &[v_sentence.clone()], &[])?) {
            continue 'l16;
        }
        if rt::truthy(&self::_a_sign_not_a_step(&[v_sentence.clone(), rt::method(&rt::g(n::G_A_PERSON), "search", &[v_sentence.clone()], &[])?])?) {
            continue 'l16;
        }
        if rt::truthy(&rt::method(&rt::g(n::G_SAYS_TO_DO), "search", &[v_sentence.clone()], &[])?) {
            return Ok(v_sentence.clone());
        }
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__a_sentence_that_names_someone: rt::Sig = rt::Sig { name: "_a_sentence_that_names_someone", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The instruction in the answer that names somebody to contact, and who it names.
pub fn _the_call(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_sentence = V::Undef;
    let mut v_person_in_it = V::Undef;
    let mut v_text = V::Undef;
    let mut v_call = V::Undef;
    let mut v_head = V::Undef;
    let mut v_person = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_breaks = V::Undef;
    v_sentence = crate::compose::verdict::_the_referral_sentence(&[v_said.clone()])?;
    v_person_in_it = if rt::truthy(&v_sentence) { rt::method(&rt::g(n::G_A_PERSON), "search", &[v_sentence.clone()], &[])? } else { V::None };
    if (rt::truthy(&v_sentence) && (rt::is_none(&v_person_in_it) || rt::truthy(&self::_a_sign_not_a_step(&[v_sentence.clone(), v_person_in_it.clone()])?))) {
        v_sentence = rt::k(K + 1 /*  */).clone();
    }
    if (!rt::truthy(&v_sentence) || rt::is_none(&crate::compose::verdict::_referral(&[v_said.clone()])?)) {
        v_sentence = self::_a_sentence_that_names_someone(&[v_said.clone()])?;
        if !rt::truthy(&v_sentence) {
            return Ok(rt::k(K + 11).clone());
        }
    }
    v_text = rt::strip(&rt::str(&v_sentence))?;
    v_call = v_text.clone();
    v_head = rt::strip(&rt::index(&rt::method(&v_text, "split", &[rt::k(K + 12 /* ; */).clone()], &[])?, &V::Int(0))?)?;
    if rt::truthy(&rt::method(&rt::g(n::G_A_PERSON), "search", &[v_head.clone()], &[])?) {
        v_call = v_head.clone();
    }
    if rt::gt(&V::int(rt::len(&rt::split(&v_call)?)?), &rt::g(n::G_A_LONG_CALL))? {
        v_person = rt::method(&rt::g(n::G_A_PERSON), "search", &[v_call.clone()], &[])?;
        v_tail = if rt::truthy(&v_person) { rt::slice(&v_call, &rt::method(&v_person, "end", &[], &[])?, &V::None, &V::None)? } else { rt::k(K + 1 /*  */).clone() };
        v_breaks = V::list({ let mut l17: Vec<V> = Vec::new();
        for x18 in rt::iter(rt::k(K + 13))? {
        let v_mark = x18;
        if !rt::contains(&v_tail, &v_mark)? { continue; }
        l17.push(rt::method(&v_tail, "index", &[v_mark.clone()], &[])?);
        }
l17 });
        if rt::truthy(&v_breaks) {
            v_call = rt::strip(&rt::slice(&v_call, &V::None, &rt::add(&rt::method(&v_person, "end", &[], &[])?, &rt::b(B::min, &[v_breaks.clone()], &[])?)?, &V::None)?)?;
        }
    }
    v_call = rt::method(&v_call, "rstrip", &[rt::k(K + 14 /*  .;:, */).clone()], &[])?;
    if (!rt::truthy(&v_call) || !rt::truthy(&rt::method(&rt::g(n::G_A_PERSON), "search", &[v_call.clone()], &[])?)) {
        return Ok(rt::k(K + 11).clone());
    }
    return Ok(V::tuple(vec![rt::add(&rt::lower(&rt::index(&v_call, &V::Int(0))?)?, &rt::slice(&v_call, &V::Int(1), &V::None, &V::None)?)?, rt::method(&rt::g(n::G_A_PERSON), "search", &[v_call.clone()], &[])?]));
}
static SIG__the_call: rt::Sig = rt::Sig { name: "_the_call", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The reply to a bare "do i need to see someone", or None.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_call = V::Undef;
    let mut v_person = V::Undef;
    let mut v_named = V::Undef;
    let mut v_on_the_phone = V::Undef;
    let mut v_a_place = V::Undef;
    let mut v_said_again = V::Undef;
    let mut v_after = V::Undef;
    let mut v_place = V::Undef;
    let mut v_noun = V::Undef;
    let mut v_pronoun = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_line = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G_ASK), "match", &[self::_clean(&[v_text.clone()])?], &[])?) {
        return Ok(V::None);
    }
    v_said = self::_the_answer_in_hand(&[v_memory.clone()])?;
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    let w19 = self::_the_call(&[v_said.clone()])?;
    let u19 = rt::unpack(&w19, 2)?;
    v_call = u19[0].clone();
    v_person = u19[1].clone();
    if (!rt::truthy(&v_call) || rt::is_none(&v_person)) {
        return Ok({ let o20 = self::_the_condition_reply(&[v_said.clone(), v_memory.clone()])?; if rt::truthy(&o20) { o20 } else { V::None } });
    }
    v_named = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::method(&v_person, "group", &[V::Int(0)], &[])?)?], &[])?;
    v_on_the_phone = V::Bool(rt::contains(rt::k(K + 15), &rt::lower(&rt::method(&v_named, "strip", &[rt::k(K + 16 /* the  */).clone()], &[])?)?)?);
    v_a_place = { let o21 = v_on_the_phone.clone(); if rt::truthy(&o21) { o21 } else { V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_PLACE), "match", &[v_named.clone()], &[])?)) } };
    if rt::truthy(&v_a_place) {
        v_said_again = v_call.clone();
    } else {
        if !rt::truthy(&rt::method(&rt::g(n::G_AN_OBJECT_OF), "search", &[rt::slice(&v_call, &V::None, &rt::method(&v_person, "start", &[], &[])?, &V::None)?], &[])?) {
            v_said_again = v_call.clone();
        } else {
            v_after = rt::slice(&v_call, &rt::method(&v_person, "end", &[], &[])?, &V::None, &V::None)?;
            v_place = rt::b(B::re_match, &[rt::k(K + 17 /* \\s*(appointments?|visits?|checks?)\\b */).clone(), v_after.clone()], &[])?;
            if rt::truthy(&v_place) {
                v_noun = rt::method(&v_place, "group", &[V::Int(1)], &[])?;
                v_pronoun = if rt::truthy(&rt::method(&v_noun, "startswith", &[rt::k(K + 18 /* appointment */).clone()], &[])?) { rt::k(K + 19 /* an appointment */).clone() } else { rt::add(rt::k(K + 20 /* a  */), &rt::method(&v_noun, "rstrip", &[rt::k(K + 21 /* s */).clone()], &[])?)? };
                v_said_again = rt::strip(&rt::add(&rt::add(&rt::add(&rt::method(&rt::slice(&v_call, &V::None, &rt::method(&v_person, "start", &[], &[])?, &V::None)?, "rstrip", &[], &[])?, rt::k(K + 0 /*   */))?, &v_pronoun)?, &rt::method(&rt::slice(&v_after, &rt::method(&v_place, "end", &[], &[])?, &V::None, &V::None)?, "rstrip", &[], &[])?)?)?;
            } else {
                v_said_again = rt::strip(&rt::add(&rt::add(&rt::method(&rt::slice(&v_call, &V::None, &rt::method(&v_person, "start", &[], &[])?, &V::None)?, "rstrip", &[], &[])?, rt::k(K + 22 /*  them  */))?, &rt::method(&v_after, "lstrip", &[], &[])?)?)?;
            }
        }
    }
    v_pool = if rt::truthy(&v_on_the_phone) { rt::g(n::G_ON_THE_PHONE_LINES) } else { if rt::truthy(&v_a_place) { rt::g(n::G_PLACE_LINES) } else { rt::g(n::G_SOMEONE_LINES) } };
    v_line = rt::method(&crate::compose::pick(&[v_pool.clone(), v_memory.clone(), v_call.clone()])?, "replace", &[rt::k(K + 23 /* {person} */).clone(), v_named.clone()], &[])?;
    v_said_again = rt::add(&rt::add(&rt::method(&rt::slice(&v_said_again, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_said_again, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 9 /* . */))?;
    return Ok(rt::method(&rt::method(&v_line, "replace", &[rt::k(K + 24 /* {call} */).clone(), v_said_again.clone()], &[])?, "replace", &[rt::k(K + 25 /* {call_lower} */).clone(), rt::add(&rt::lower(&rt::slice(&v_said_again, &V::None, &V::Int(1), &V::None)?)?, &rt::slice(&v_said_again, &V::Int(1), &V::None, &V::None)?)?], &[])?);
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when this file has the line, for the module that declares the claim.
pub fn replies_to_a_who_to_see(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let r22: Result<(), rt::Exc> = 't22: {
        return Ok(V::Bool(rt::truthy(&rt::tr!('t22, self::reply_for(&[v_text.clone(), v_memory.clone()])))));
        Ok(())
    };
    if let Err(e22) = r22 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG_replies_to_a_who_to_see: rt::Sig = rt::Sig { name: "replies_to_a_who_to_see", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_verdict, rt::import_from(crate::compose::ID, "verdict")?);
    rt::gset(n::G_ASK, rt::pattern(rt::k(K + 26), &V::Int(0))?);
    rt::gset(n::G_A_PERSON, rt::pattern(rt::k(K + 27), &V::Int(2))?);
    rt::gset(n::G_A_PLACE, rt::pattern(rt::k(K + 28), &V::Int(2))?);
    rt::gset(n::G_SOMEONE_LINES, rt::k(K + 29).clone());
    rt::gset(n::G_PLACE_LINES, rt::k(K + 30).clone());
    rt::gset(n::G_ON_THE_PHONE_LINES, rt::k(K + 31).clone());
    rt::gset(n::G_A_LONG_CALL, V::Int(16));
    rt::gset(n::G__clean, rt::def(&SIG__clean, vec![], self::_clean));
    rt::gset(n::G__the_answer_in_hand, rt::def(&SIG__the_answer_in_hand, vec![], self::_the_answer_in_hand));
    rt::gset(n::G_A_SIGN_MEANS, rt::pattern(rt::k(K + 32), &V::Int(2))?);
    rt::gset(n::G_ANYBODY, rt::pattern(rt::k(K + 33 /* \\b(?:someone|somebody|anyone|anybody|a\\s+professional)\\b */), &V::Int(2))?);
    rt::gset(n::G_AN_OBJECT_OF, rt::pattern(rt::k(K + 34), &V::Int(2))?);
    rt::gset(n::G_CONDITION_LINES, rt::k(K + 35).clone());
    rt::gset(n::G__the_condition, rt::def(&SIG__the_condition, vec![], self::_the_condition));
    rt::gset(n::G__the_question, rt::def(&SIG__the_question, vec![V::Undef, rt::k(K + 1 /*  */).clone()], self::_the_question));
    rt::gset(n::G__the_condition_reply, rt::def(&SIG__the_condition_reply, vec![], self::_the_condition_reply));
    rt::gset(n::G_A_SUBSET_OF_TIME, rt::pattern(rt::k(K + 36 /* \\b(?:that|which|who)\\b */), &V::Int(2))?);
    rt::gset(n::G_SAYS_TO_DO, rt::pattern(rt::k(K + 37), &V::Int(2))?);
    rt::gset(n::G__a_sign_not_a_step, rt::def(&SIG__a_sign_not_a_step, vec![], self::_a_sign_not_a_step));
    rt::gset(n::G__a_sentence_that_names_someone, rt::def(&SIG__a_sentence_that_names_someone, vec![], self::_a_sentence_that_names_someone));
    rt::gset(n::G__the_call, rt::def(&SIG__the_call, vec![], self::_the_call));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![], self::reply_for));
    rt::gset(n::G_replies_to_a_who_to_see, rt::def(&SIG_replies_to_a_who_to_see, vec![], self::replies_to_a_who_to_see));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
