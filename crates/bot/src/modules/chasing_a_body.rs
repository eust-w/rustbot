//! Generated from `bot/modules/chasing_a_body.py` by tools/py2rs.py.
//!
//! Chasing an organisation that has not done the thing (PRIORITY -997).
//!
//! A person says the body they are dealing with has gone quiet, and the bot has nothing:
//!
//!     the dwp havent replied to me                  -> "I'm listening - say more if it helps."
//!     hmrc havent sent my rebate                    -> "I'm listening - say more if it helps."
//!     the gp surgery wont give me an appointment    -> "Sorry to hear that. What would help most?"
//!     how long should i wait before i chase the council
//!                                                   -> "Citizens Advice covers this free, and a
//!                                                       call beats searching."
//!     my housing association is ignoring me         -> the search hedge
//!
//! None of those is an answer. The first three are the worst of them: a person has said what is
//! wrong and been asked to say more, which reads as a bot that did not understand. The last two
//! point at a charity and at a search engine, and a person who wanted to know how long to wait is
//! no further on.
//!
//! What the bot can say about all of them is the shape of chasing anything, which is the same
//! whatever the body is called: what decides how fast it moves is the reference and the date, the
//! ask has to be in writing with what you want and by when, and the timescale and the next stage
//! are published by the body itself. That is true of a council, a tax office, a surgery and a
//! supplier, so it can be said from here. What cannot be said is the person's own reference and
//! what their page says, and that is the honest limit, said in a few words.
//!
//! This is a module rather than a pool inside bot/compose/fallback.py because that file is over the
//! world's 1 MiB limit on main, so no pull request can change it. PRIORITY -997 puts it just above
//! the seed fallback (-1000) and below every module that can answer, so #answers' complaints cards
//! ("how do i complain to the council", "how do i complain about my energy supplier", "how do i
//! escalate a complaint") keep every line they can answer, and this only speaks where nothing else
//! did.
//!
//! The words alone are never enough:
//!
//! - An organisation named is not a problem with it: "i work for the council", "my sister works at
//!   the jobcentre", "we voted labour", "the council tax is going up" are somebody's day or a piece
//!   of news, and a page on how to chase is not an answer to any of them.
//! - What makes it a chase is that something has not happened ("havent heard", "no reply", "still
//!   waiting", "wont fix it", "ignoring me") or that the person asks how to move it along ("how do
//!   i chase", "how long should i wait", "who do i escalate to"). Both are read off the line, and a
//!   line with neither is left to the modules that own it.
//! - A question about what a thing *is* or what the rules are ("when is the council tax due", "can
//!   the council evict me") is not a chase either, and #answers and the knowledge base own those.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 437;
const K: u32 = 67334;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 33642;
    pub const G_PRIORITY: u32 = 33643;
    pub const G_A_PERSON_AFTER_THE_NAME: u32 = 33644;
    pub const G_NOT_DONE: u32 = 33645;
    pub const G_HOW_TO_CHASE: u32 = 33646;
    pub const G_ORGANISATIONS: u32 = 33647;
    pub const G_THE_SHAPE: u32 = 33648;
    pub const G_RAISED: u32 = 33649;
    pub const G_THE_SHAPE_UNNAMED: u32 = 33650;
    pub const G__the_shape_unnamed: u32 = 33651;
    pub const G_IVE_TRIED: u32 = 33652;
    pub const G_IVE_TRIED_LEAD: u32 = 33653;
    pub const G_BARE_CONTINUATION: u32 = 33654;
    pub const G_THE_TIMESCALE_ASK: u32 = 33655;
    pub const G_THE_TIMESCALE: u32 = 33656;
    pub const G_THE_NEXT_STEP: u32 = 33657;
    pub const G_THE_NEXT_STEP_UNNAMED: u32 = 33658;
    pub const G_A_PERSON_THEIRS: u32 = 33659;
    pub const G_A_REPLY_VERB: u32 = 33660;
    pub const G_A_NEGATIVE: u32 = 33661;
    pub const G_A_PERSON_OWES_A_REPLY: u32 = 33662;
    pub const G_THE_PRONOUN: u32 = 33663;
    pub const G_A_PRONOUN_OWES_A_REPLY: u32 = 33664;
    pub const G_A_PRONOUN_DID_THE_SILENT_THING: u32 = 33665;
    pub const G_ANSWERING_SOMETHING_ELSE: u32 = 33666;
    pub const G_A_PERSON_DID_THE_SILENT_THING: u32 = 33667;
    pub const G_THE_WAIT_FOR_A_PERSON: u32 = 33668;
    pub const G__the_person_before: u32 = 33669;
    pub const G__the_wait_for_a_person: u32 = 33670;
    pub const G__was_an_unnamed_chase: u32 = 33671;
    pub const G__words: u32 = 33672;
    pub const G__the_body: u32 = 33673;
    pub const G_A_PERSON_WHO_WORKS_THERE: u32 = 33674;
    pub const G_A_PERSON_NOT_A_BODY: u32 = 33675;
    pub const G__names_its_own_person: u32 = 33676;
    pub const G__the_person_it_belongs_to: u32 = 33677;
    pub const G__the_body_before: u32 = 33678;
    pub const G_respond: u32 = 33679;
    pub const G__the_timescale: u32 = 33680;
    pub const G__the_next_step: u32 = 33681;
    pub const G__the_next_step_unnamed: u32 = 33682;
    pub const G__the_shape: u32 = 33683;
}


pub fn _the_shape_unnamed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_lowered = a[1].clone();
    let _ = rt::import_from(crate::compose::ID, "fallback")?;
    return Ok(crate::compose::fallback_chain::_choose(&[rt::g(n::G_THE_SHAPE_UNNAMED), v_memory.clone(), v_lowered.clone(), V::None])?);
}
static SIG__the_shape_unnamed: rt::Sig = rt::Sig { name: "_the_shape_unnamed", params: &["memory", "lowered"], positional: 2, vararg: false, kwarg: false };

/// Whether one of the person's own people was named in the last couple of turns.
pub fn _the_person_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_line = V::Undef;
    v_said = V::list({ let mut l1: Vec<V> = Vec::new();
    for x2 in rt::iter(&{ let o3 = rt::get(&v_memory, rt::k(K + 0 /* turns */))?; if rt::truthy(&o3) { o3 } else { V::list(vec![]) } })? {
    let v_turn = x2;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l1.push(rt::str(&{ let o4 = rt::get(&v_turn, rt::k(K + 2 /* user */))?; if rt::truthy(&o4) { o4 } else { rt::k(K + 1 /*  */).clone() } }));
    }
l1 });
    'l6: for x5 in rt::iter(&rt::slice(&v_said, &V::Int(-3), &V::None, &V::None)?)? {
        v_line = x5;
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 3 /* \\b(?:my|our)\\s+ */), &rt::g(n::G_A_PERSON_THEIRS))?, rt::k(K + 4 /* \\b */))?, v_line.clone(), V::Int(2)], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_person_before: rt::Sig = rt::Sig { name: "_the_person_before", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The wait answer for a friend who has not replied. None if nothing says they owe one.
pub fn _the_wait_for_a_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_lowered = a[1].clone();
    let mut v_said = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G_A_PERSON_OWES_A_REPLY), "search", &[v_lowered.clone()], &[])?) {
        v_said = rt::method(&rt::g(n::G_A_PERSON_OWES_A_REPLY), "search", &[v_lowered.clone()], &[])?;
    } else {
        if rt::truthy(&rt::method(&rt::g(n::G_A_PERSON_DID_THE_SILENT_THING), "search", &[v_lowered.clone()], &[])?) {
            v_said = rt::method(&rt::g(n::G_A_PERSON_DID_THE_SILENT_THING), "search", &[v_lowered.clone()], &[])?;
        } else {
            if (rt::truthy(&rt::method(&rt::g(n::G_A_PRONOUN_DID_THE_SILENT_THING), "search", &[v_lowered.clone()], &[])?) && rt::truthy(&self::_the_person_before(&[v_memory.clone()])?)) {
                v_said = rt::method(&rt::g(n::G_A_PRONOUN_DID_THE_SILENT_THING), "search", &[v_lowered.clone()], &[])?;
            } else {
                if (rt::truthy(&rt::method(&rt::g(n::G_A_PRONOUN_OWES_A_REPLY), "search", &[v_lowered.clone()], &[])?) && rt::truthy(&self::_the_person_before(&[v_memory.clone()])?)) {
                    v_said = rt::method(&rt::g(n::G_A_PRONOUN_OWES_A_REPLY), "search", &[v_lowered.clone()], &[])?;
                } else {
                    return Ok(V::None);
                }
            }
        }
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ANSWERING_SOMETHING_ELSE), "search", &[v_lowered.clone()], &[])?) {
        return Ok(V::None);
    }
    let _ = rt::import_from(crate::compose::ID, "fallback")?;
    return Ok(crate::compose::fallback_chain::_choose(&[rt::g(n::G_THE_WAIT_FOR_A_PERSON), v_memory.clone(), v_lowered.clone(), V::None])?);
}
static SIG__the_wait_for_a_person: rt::Sig = rt::Sig { name: "_the_wait_for_a_person", params: &["memory", "lowered"], positional: 2, vararg: false, kwarg: false };

/// Whether the line before this one was a silence with no organisation named in it.
pub fn _was_an_unnamed_chase(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_current = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_lowered = V::Undef;
    v_said = V::list({ let mut l7: Vec<V> = Vec::new();
    for x8 in rt::iter(&{ let o9 = rt::get(&v_memory, rt::k(K + 0 /* turns */))?; if rt::truthy(&o9) { o9 } else { V::list(vec![]) } })? {
    let v_turn = x8;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l7.push(rt::str(&{ let o10 = rt::get(&v_turn, rt::k(K + 2 /* user */))?; if rt::truthy(&o10) { o10 } else { rt::k(K + 1 /*  */).clone() } }));
    }
l7 });
    v_said = V::list({ let mut l11: Vec<V> = Vec::new();
    for x12 in rt::iter(&v_said)? {
    let v_line = x12;
    if !(rt::truthy(&rt::strip(&v_line)?) && !rt::eq(&rt::lower(&rt::strip(&v_line)?)?, &v_current)) { continue; }
    l11.push(v_line.clone());
    }
l11 });
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    v_lowered = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::index(&v_said, &V::Int(-1))?)?)?], &[])?;
    return Ok(V::Bool((rt::is_none(&self::_the_body(&[v_lowered.clone(), self::_words(&[v_lowered.clone()])?])?) && !rt::truthy(&self::_names_its_own_person(&[v_lowered.clone()])?) && (rt::truthy(&rt::method(&rt::g(n::G_RAISED), "search", &[v_lowered.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_NOT_DONE), "search", &[v_lowered.clone()], &[])?)))));
}
static SIG__was_an_unnamed_chase: rt::Sig = rt::Sig { name: "_was_an_unnamed_chase", params: &["memory", "current"], positional: 2, vararg: false, kwarg: false };

pub fn _words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 6 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o13 = v_text.clone(); if rt::truthy(&o13) { o13 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?], &[])?);
}
static SIG__words: rt::Sig = rt::Sig { name: "_words", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The organisation the line names, and the reference it goes by.
pub fn _the_body(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_lowered = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_triggers = V::Undef;
    let mut v_said = V::Undef;
    let mut v_reference = V::Undef;
    let mut v_trigger = V::Undef;
    let mut v_owner = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G_A_PERSON_WHO_WORKS_THERE), "search", &[v_lowered.clone()], &[])?) {
        return Ok(V::None);
    }
    'l15: for x14 in rt::iter(&rt::g(n::G_ORGANISATIONS))? {
        let w16 = x14;
        let u16 = rt::unpack(&w16, 3)?;
        v_triggers = u16[0].clone();
        v_said = u16[1].clone();
        v_reference = u16[2].clone();
        'l18: for x17 in rt::iter(&v_triggers)? {
            v_trigger = x17;
            if rt::contains(&v_trigger, rt::k(K + 5 /*   */))? {
                if rt::contains(&v_lowered, &v_trigger)? {
                    return Ok(V::tuple(vec![v_said.clone(), v_reference.clone()]));
                }
            } else {
                if rt::contains(&v_words, &v_trigger)? {
                    v_owner = self::_the_person_it_belongs_to(&[v_lowered.clone(), v_trigger.clone()])?;
                    if rt::truthy(&v_owner) {
                        continue 'l18;
                    }
                    return Ok(V::tuple(vec![v_said.clone(), v_reference.clone()]));
                }
            }
        }
    }
    return Ok(V::None);
}
static SIG__the_body: rt::Sig = rt::Sig { name: "_the_body", params: &["lowered", "words"], positional: 2, vararg: false, kwarg: false };

/// Whether the line is about one of the person's own people rather than an organisation.
pub fn _names_its_own_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_lowered = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_PERSON_NOT_A_BODY), "search", &[v_lowered.clone()], &[])?)));
}
static SIG__names_its_own_person: rt::Sig = rt::Sig { name: "_names_its_own_person", params: &["lowered"], positional: 1, vararg: false, kwarg: false };

/// The person's own relation said straight after the body's name ("doctor brother"), or None.
///
/// Only the two words after the trigger are read, so "the bank hasnt rung my sister back" is still
/// the bank: the relation has to sit where the body's name is, which is the noun a person puts
/// after it to say whose it is ("bank manager mum", "hospital doctor mate of mine").
pub fn _the_person_it_belongs_to(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_lowered = a[0].clone();
    let mut v_trigger = a[1].clone();
    let mut v_found = V::Undef;
    let mut v_after = V::Undef;
    v_found = rt::b(B::re_search, &[rt::rem(rt::k(K + 7 /* \\b%s\\s+(?:(\\w+)\\s+)?(\\w+) */), &rt::b(B::re_escape, &[v_trigger.clone()], &[])?)?, v_lowered.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    'l20: for x19 in rt::iter(&rt::method(&v_found, "groups", &[], &[])?)? {
        v_after = x19;
        if (rt::truthy(&v_after) && rt::contains(&rt::g(n::G_A_PERSON_AFTER_THE_NAME), &v_after)?) {
            return Ok(v_after.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_person_it_belongs_to: rt::Sig = rt::Sig { name: "_the_person_it_belongs_to", params: &["lowered", "trigger"], positional: 2, vararg: false, kwarg: false };

/// The body a follow-up is about, from the person's own lines before this one.
///
/// The current line is skipped by its text rather than by position: whether the memory already
/// holds this turn when a module is asked depends on where in the turn the module runs, and
/// dropping the last entry either way loses the body when it has not been stored yet.
pub fn _the_body_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_current = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_line = V::Undef;
    let mut v_lowered = V::Undef;
    let mut v_body = V::Undef;
    v_said = V::list({ let mut l21: Vec<V> = Vec::new();
    for x22 in rt::iter(&{ let o23 = rt::get(&v_memory, rt::k(K + 0 /* turns */))?; if rt::truthy(&o23) { o23 } else { V::list(vec![]) } })? {
    let v_turn = x22;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l21.push(rt::str(&{ let o24 = rt::get(&v_turn, rt::k(K + 2 /* user */))?; if rt::truthy(&o24) { o24 } else { rt::k(K + 1 /*  */).clone() } }));
    }
l21 });
    v_said = V::list({ let mut l25: Vec<V> = Vec::new();
    for x26 in rt::iter(&v_said)? {
    let v_line = x26;
    if !(rt::truthy(&rt::strip(&v_line)?) && !rt::eq(&rt::lower(&rt::strip(&v_line)?)?, &v_current)) { continue; }
    l25.push(v_line.clone());
    }
l25 });
    'l28: for x27 in rt::iter(&rt::slice(&v_said, &V::None, &V::None, &V::Int(-1))?)? {
        v_line = x27;
        v_lowered = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&v_line)?)?], &[])?;
        v_body = self::_the_body(&[v_lowered.clone(), self::_words(&[v_lowered.clone()])?])?;
        if !rt::is_none(&v_body) {
            return Ok(v_body.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_body_before: rt::Sig = rt::Sig { name: "_the_body_before", params: &["memory", "current"], positional: 2, vararg: false, kwarg: false };

/// What moves a chase along, for a body that has gone quiet. None for every other line.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_lowered = V::Undef;
    let mut v_body = V::Undef;
    let mut v_before = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_person_wait = V::Undef;
    v_lowered = rt::method(rt::k(K + 5 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o29 = v_text.clone(); if rt::truthy(&o29) { o29 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_lowered) {
        return Ok(V::None);
    }
    if !rt::isa(&v_memory, &[B::dict]) {
        v_memory = V::dict(rt::Dict::default());
    }
    v_body = self::_the_body(&[v_lowered.clone(), self::_words(&[v_lowered.clone()])?])?;
    if !rt::is_none(&v_body) {
        if !(rt::truthy(&rt::method(&rt::g(n::G_NOT_DONE), "search", &[v_lowered.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_HOW_TO_CHASE), "search", &[v_lowered.clone()], &[])?)) {
            return Ok(V::None);
        }
        return Ok(self::_the_shape(&[v_body.clone(), v_memory.clone(), v_lowered.clone()])?);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_THE_TIMESCALE_ASK), "search", &[v_lowered.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_BARE_CONTINUATION), "match", &[v_lowered.clone()], &[])?)) {
        v_before = self::_the_body_before(&[v_memory.clone(), v_lowered.clone()])?;
        if !rt::is_none(&v_before) {
            return Ok(self::_the_timescale(&[v_before.clone(), v_memory.clone(), v_lowered.clone()])?);
        }
    }
    if rt::truthy(&rt::method(&rt::g(n::G_BARE_CONTINUATION), "match", &[v_lowered.clone()], &[])?) {
        v_before = self::_the_body_before(&[v_memory.clone(), v_lowered.clone()])?;
        if !rt::is_none(&v_before) {
            return Ok(self::_the_next_step(&[v_before.clone(), v_memory.clone(), v_lowered.clone()])?);
        }
        if rt::truthy(&self::_was_an_unnamed_chase(&[v_memory.clone(), v_lowered.clone()])?) {
            return Ok(self::_the_next_step_unnamed(&[v_memory.clone(), v_lowered.clone()])?);
        }
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_IVE_TRIED), "search", &[v_lowered.clone()], &[])?) {
        v_before = self::_the_body_before(&[v_memory.clone(), v_lowered.clone()])?;
        if !rt::is_none(&v_before) {
            let _ = rt::import_from(crate::compose::ID, "fallback")?;
            v_lead = crate::compose::fallback_chain::_choose(&[rt::g(n::G_IVE_TRIED_LEAD), v_memory.clone(), v_lowered.clone(), V::None])?;
            return Ok(rt::rem(rt::k(K + 8 /* %s %s */), &V::tuple(vec![v_lead.clone(), self::_the_shape(&[v_before.clone(), v_memory.clone(), v_lowered.clone()])?]))?);
        }
    }
    v_person_wait = self::_the_wait_for_a_person(&[v_memory.clone(), v_lowered.clone()])?;
    if !rt::is_none(&v_person_wait) {
        return Ok(v_person_wait.clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_RAISED), "search", &[v_lowered.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_NOT_DONE), "search", &[v_lowered.clone()], &[])?) && !rt::truthy(&self::_names_its_own_person(&[v_lowered.clone()])?)) {
        return Ok(self::_the_shape_unnamed(&[v_memory.clone(), v_lowered.clone()])?);
    }
    return Ok(V::None);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// How long to leave it, for a chase asked again without the body's name.
pub fn _the_timescale(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_body = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_lowered = a[2].clone();
    let mut v_the_body = V::Undef;
    let mut v__reference = V::Undef;
    let mut v_said = V::Undef;
    let w31 = v_body.clone();
    let u31 = rt::unpack(&w31, 2)?;
    v_the_body = u31[0].clone();
    v__reference = u31[1].clone();
    let _ = rt::import_from(crate::compose::ID, "fallback")?;
    v_said = rt::method(&crate::compose::fallback_chain::_choose(&[rt::g(n::G_THE_TIMESCALE), v_memory.clone(), v_lowered.clone(), V::None])?, "replace", &[rt::k(K + 9 /* {body} */).clone(), v_the_body.clone()], &[])?;
    v_said = rt::add(&rt::method(&rt::index(&v_said, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?;
    return Ok(rt::b(B::re_sub, &[rt::k(K + 10 /* (?<=[.!?] )([a-z]) */).clone(), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["hit"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_hit = a[0].clone();
    Ok(rt::method(&rt::method(&v_hit, "group", &[V::Int(1)], &[])?, "upper", &[], &[])?)
}) }, v_said.clone()], &[])?);
}
static SIG__the_timescale: rt::Sig = rt::Sig { name: "_the_timescale", params: &["body", "memory", "lowered"], positional: 3, vararg: false, kwarg: false };

/// What to do now, for a bare continuation after a chase.
pub fn _the_next_step(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_body = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_lowered = a[2].clone();
    let mut v_the_body = V::Undef;
    let mut v_reference = V::Undef;
    let mut v_said = V::Undef;
    let w32 = v_body.clone();
    let u32 = rt::unpack(&w32, 2)?;
    v_the_body = u32[0].clone();
    v_reference = u32[1].clone();
    let _ = rt::import_from(crate::compose::ID, "fallback")?;
    v_said = crate::compose::fallback_chain::_choose(&[rt::g(n::G_THE_NEXT_STEP), v_memory.clone(), v_lowered.clone(), V::None])?;
    v_said = rt::method(&rt::method(&v_said, "replace", &[rt::k(K + 11 /* {reference} */).clone(), v_reference.clone()], &[])?, "replace", &[rt::k(K + 9 /* {body} */).clone(), v_the_body.clone()], &[])?;
    v_said = rt::add(&rt::method(&rt::index(&v_said, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?;
    return Ok(rt::b(B::re_sub, &[rt::k(K + 10 /* (?<=[.!?] )([a-z]) */).clone(), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["hit"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_hit = a[0].clone();
    Ok(rt::method(&rt::method(&v_hit, "group", &[V::Int(1)], &[])?, "upper", &[], &[])?)
}) }, v_said.clone()], &[])?);
}
static SIG__the_next_step: rt::Sig = rt::Sig { name: "_the_next_step", params: &["body", "memory", "lowered"], positional: 3, vararg: false, kwarg: false };

/// What to do now, for a bare continuation after a chase with no body named.
pub fn _the_next_step_unnamed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_lowered = a[1].clone();
    let mut v_said = V::Undef;
    let _ = rt::import_from(crate::compose::ID, "fallback")?;
    v_said = crate::compose::fallback_chain::_choose(&[rt::g(n::G_THE_NEXT_STEP_UNNAMED), v_memory.clone(), v_lowered.clone(), V::None])?;
    v_said = rt::add(&rt::method(&rt::index(&v_said, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?;
    return Ok(rt::b(B::re_sub, &[rt::k(K + 10 /* (?<=[.!?] )([a-z]) */).clone(), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["hit"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_hit = a[0].clone();
    Ok(rt::method(&rt::method(&v_hit, "group", &[V::Int(1)], &[])?, "upper", &[], &[])?)
}) }, v_said.clone()], &[])?);
}
static SIG__the_next_step_unnamed: rt::Sig = rt::Sig { name: "_the_next_step_unnamed", params: &["memory", "lowered"], positional: 2, vararg: false, kwarg: false };

/// The sentence for a body: the reference to have, the ask, the timescale, the limit.
pub fn _the_shape(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_body = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_lowered = a[2].clone();
    let mut v_the_body = V::Undef;
    let mut v_reference = V::Undef;
    let mut v_shape = V::Undef;
    let mut v_said = V::Undef;
    let w33 = v_body.clone();
    let u33 = rt::unpack(&w33, 2)?;
    v_the_body = u33[0].clone();
    v_reference = u33[1].clone();
    let _ = rt::import_from(crate::compose::ID, "fallback")?;
    v_shape = crate::compose::fallback_chain::_choose(&[rt::g(n::G_THE_SHAPE), v_memory.clone(), v_lowered.clone(), V::None])?;
    v_said = rt::method(&rt::method(&v_shape, "replace", &[rt::k(K + 11 /* {reference} */).clone(), v_reference.clone()], &[])?, "replace", &[rt::k(K + 9 /* {body} */).clone(), v_the_body.clone()], &[])?;
    v_said = rt::add(&rt::method(&rt::index(&v_said, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?;
    v_said = rt::b(B::re_sub, &[rt::k(K + 10 /* (?<=[.!?] )([a-z]) */).clone(), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["hit"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_hit = a[0].clone();
    Ok(rt::method(&rt::method(&v_hit, "group", &[V::Int(1)], &[])?, "upper", &[], &[])?)
}) }, v_said.clone()], &[])?;
    return Ok(v_said.clone());
}
static SIG__the_shape: rt::Sig = rt::Sig { name: "_the_shape", params: &["body", "memory", "lowered"], positional: 3, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_PRIORITY, V::Int(-997));
    rt::gset(n::G_A_PERSON_AFTER_THE_NAME, rt::b(B::frozenset, &[rt::split(rt::k(K + 12))?], &[])?);
    rt::gset(n::G_NOT_DONE, rt::pattern(rt::k(K + 13), &V::Int(0))?);
    rt::gset(n::G_HOW_TO_CHASE, rt::pattern(rt::k(K + 14), &V::Int(0))?);
    rt::gset(n::G_ORGANISATIONS, rt::k(K + 15).clone());
    rt::gset(n::G_THE_SHAPE, rt::k(K + 16).clone());
    rt::gset(n::G_RAISED, rt::pattern(rt::k(K + 17), &V::Int(0))?);
    rt::gset(n::G_THE_SHAPE_UNNAMED, rt::k(K + 18).clone());
    rt::gset(n::G__the_shape_unnamed, rt::def(&SIG__the_shape_unnamed, vec![], self::_the_shape_unnamed));
    rt::gset(n::G_IVE_TRIED, rt::pattern(rt::k(K + 19), &V::Int(0))?);
    rt::gset(n::G_IVE_TRIED_LEAD, rt::k(K + 20).clone());
    rt::gset(n::G_BARE_CONTINUATION, rt::pattern(rt::k(K + 21), &V::Int(0))?);
    rt::gset(n::G_THE_TIMESCALE_ASK, rt::pattern(rt::k(K + 22), &V::Int(0))?);
    rt::gset(n::G_THE_TIMESCALE, rt::k(K + 23).clone());
    rt::gset(n::G_THE_NEXT_STEP, rt::k(K + 24).clone());
    rt::gset(n::G_THE_NEXT_STEP_UNNAMED, rt::k(K + 25).clone());
    rt::gset(n::G_A_PERSON_THEIRS, rt::k(K + 26).clone());
    rt::gset(n::G_A_REPLY_VERB, rt::k(K + 27).clone());
    rt::gset(n::G_A_NEGATIVE, rt::k(K + 28).clone());
    rt::gset(n::G_A_PERSON_OWES_A_REPLY, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 29 /* \\b(?:my|our)\\s+(?:\\w+\\s+){0,1} */), &rt::g_checked(n::G_A_PERSON_THEIRS, "A_PERSON_THEIRS")?)?, rt::k(K + 30 /* \\b[^.?!]{0,40}?\\b */))?, &rt::g_checked(n::G_A_NEGATIVE, "A_NEGATIVE")?)?, rt::k(K + 31 /* \\s+(?:\\w+\\s+){0,2} */))?, &rt::g_checked(n::G_A_REPLY_VERB, "A_REPLY_VERB")?)?, rt::k(K + 32 /* \\b(?:\\s+(?:me|us|back)){0,2} */))?, &V::Int(2))?);
    rt::gset(n::G_THE_PRONOUN, rt::k(K + 33 /* (?:(?:he|she|they)(?:s|'s|re|'re|ve|'ve)?) */).clone());
    rt::gset(n::G_A_PRONOUN_OWES_A_REPLY, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 34 /* ^\\W*(?:(?:so|and|but|then|ok|okay|well)\\s+)* */), &rt::g_checked(n::G_THE_PRONOUN, "THE_PRONOUN")?)?, rt::k(K + 35 /* \\b[^.?!]{0,30}?\\b */))?, rt::k(K + 36 /* (?: */))?, &rt::g_checked(n::G_A_NEGATIVE, "A_NEGATIVE")?)?, rt::k(K + 37 /* |\\bnot)\\s+(?:\\w+\\s+){0,2} */))?, &rt::g_checked(n::G_A_REPLY_VERB, "A_REPLY_VERB")?)?, rt::k(K + 32 /* \\b(?:\\s+(?:me|us|back)){0,2} */))?, &V::Int(2))?);
    rt::gset(n::G_A_PRONOUN_DID_THE_SILENT_THING, rt::pattern(&rt::add(&rt::add(rt::k(K + 34 /* ^\\W*(?:(?:so|and|but|then|ok|okay|well)\\s+)* */), &rt::g_checked(n::G_THE_PRONOUN, "THE_PRONOUN")?)?, rt::k(K + 38))?, &V::Int(2))?);
    rt::gset(n::G_ANSWERING_SOMETHING_ELSE, rt::pattern(rt::k(K + 39 /* \\b(?:the\\s+)?(?:door|doorbell|buzzer|intercom|gate)\\b */), &V::Int(2))?);
    rt::gset(n::G_A_PERSON_DID_THE_SILENT_THING, rt::pattern(&rt::add(&rt::add(rt::k(K + 29 /* \\b(?:my|our)\\s+(?:\\w+\\s+){0,1} */), &rt::g_checked(n::G_A_PERSON_THEIRS, "A_PERSON_THEIRS")?)?, rt::k(K + 38))?, &V::Int(2))?);
    rt::gset(n::G_THE_WAIT_FOR_A_PERSON, rt::k(K + 40).clone());
    rt::gset(n::G__the_person_before, rt::def(&SIG__the_person_before, vec![], self::_the_person_before));
    rt::gset(n::G__the_wait_for_a_person, rt::def(&SIG__the_wait_for_a_person, vec![], self::_the_wait_for_a_person));
    rt::gset(n::G__was_an_unnamed_chase, rt::def(&SIG__was_an_unnamed_chase, vec![], self::_was_an_unnamed_chase));
    rt::gset(n::G__words, rt::def(&SIG__words, vec![], self::_words));
    rt::gset(n::G__the_body, rt::def(&SIG__the_body, vec![], self::_the_body));
    rt::gset(n::G_A_PERSON_WHO_WORKS_THERE, rt::pattern(&rt::add(&rt::add(rt::k(K + 29 /* \\b(?:my|our)\\s+(?:\\w+\\s+){0,1} */), &rt::g_checked(n::G_A_PERSON_THEIRS, "A_PERSON_THEIRS")?)?, rt::k(K + 41))?, &V::Int(2))?);
    rt::gset(n::G_A_PERSON_NOT_A_BODY, rt::pattern(rt::k(K + 42), &V::Int(0))?);
    rt::gset(n::G__names_its_own_person, rt::def(&SIG__names_its_own_person, vec![], self::_names_its_own_person));
    rt::gset(n::G__the_person_it_belongs_to, rt::def(&SIG__the_person_it_belongs_to, vec![], self::_the_person_it_belongs_to));
    rt::gset(n::G__the_body_before, rt::def(&SIG__the_body_before, vec![], self::_the_body_before));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    rt::gset(n::G__the_timescale, rt::def(&SIG__the_timescale, vec![], self::_the_timescale));
    rt::gset(n::G__the_next_step, rt::def(&SIG__the_next_step, vec![], self::_the_next_step));
    rt::gset(n::G__the_next_step_unnamed, rt::def(&SIG__the_next_step_unnamed, vec![], self::_the_next_step_unnamed));
    rt::gset(n::G__the_shape, rt::def(&SIG__the_shape, vec![], self::_the_shape));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
