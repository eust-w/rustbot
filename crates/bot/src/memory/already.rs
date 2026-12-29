//! Generated from `bot/memory/already.py` by tools/py2rs.py.
//!
//! A line that says the step was already taken is answered with the next turn of the thread.
//!
//! "someone used my card online" / "i already called the bank" is the most useful thing a person
//! can say in an advice thread: they did the first thing, and what they want now is what comes
//! after it. Nothing read the line, so the store kept the words and the composer answered the
//! shape instead of the person: "Got it. Is there anything you'd like a hand with?", and a bare
//! "i already called the plumber" got "I'm listening - say more if it helps.", which is what
//! STYLE.md calls the therapist pattern - a line that would fit any message at all.
//!
//! So this reads the report and answers the next turn of the thread. Which reply that is depends
//! on the answer behind it:
//!
//! * where the answer still has a step after theirs, that step is the reply, read from the answer
//!   itself: "turn the water off at the isolating valve under the sink, take the handle off, and
//!   take the old part to a hardware shop" is answered with "take the handle off, and take the old
//!   part to a hardware shop". A reply of our own there would be one sentence behind the card and
//!   would ask about a result that cannot exist yet - turning the water off cannot make a dripping
//!   tap better, and bleeding the radiators does not stop a boiler losing pressure;
//! * where the answer has nothing left to say, the report gets the one thing a friend asks next:
//!   how it went. That question is named by the kind of step, because the question that follows a
//!   call is not the question that follows a repair - "what did they say?" against "is it any
//!   better since?".
//!
//! The rule is narrow on purpose:
//! * the line has to say "already" and then a step that was taken, as a past-tense verb
//!   ("called", "tried", "bled", "turned"), so "i already have a dog" - a fact about their
//!   house - is not a report on anything and is left to the store;
//! * the line must not ask anything of its own ("i already bled the radiators what next" wants
//!   the next step, not a question about this one), and it must be short: a report, not a story;
//! * a hard thread is left alone: after a death, "i already told my mum" is about the person who
//!   died, and a cheerful "what did they say?" would be grotesque.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 291;
const K: u32 = 55733;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 24089;
    pub const G_pick: u32 = 24090;
    pub const G_repeat: u32 = 24091;
    pub const G_there_is_a_chat: u32 = 24092;
    pub const G_FIRST_LINE_REPLIES: u32 = 24093;
    pub const G_SUBJECT: u32 = 24094;
    pub const G_ALREADY: u32 = 24095;
    pub const G_DID: u32 = 24096;
    pub const G_DID_STEPS: u32 = 24097;
    pub const G_DID_TAIL: u32 = 24098;
    pub const G__the_step_after_did: u32 = 24099;
    pub const G_TRAILING: u32 = 24100;
    pub const G_PAST: u32 = 24101;
    pub const G_CONTACT: u32 = 24102;
    pub const G_NOBODY_TO_ANSWER: u32 = 24103;
    pub const G_AN_APOLOGY: u32 = 24104;
    pub const G_REPAIRED: u32 = 24105;
    pub const G_CHANGED: u32 = 24106;
    pub const G_CHANGED_OF_A_THING: u32 = 24107;
    pub const G_A_LIFE_OBJECT: u32 = 24108;
    pub const G_CHANGED_NOTHING_BROKEN: u32 = 24109;
    pub const G_ASKING: u32 = 24110;
    pub const G_TO_THE_BOT: u32 = 24111;
    pub const G_MOST_WORDS: u32 = 24112;
    pub const G_SAID_TO_ME: u32 = 24113;
    pub const G_HARD: u32 = 24114;
    pub const G_CONTACT_REPLIES: u32 = 24115;
    pub const G_OVER_REPLIES: u32 = 24116;
    pub const G_OVER_A_JOB_DONE: u32 = 24117;
    pub const G_OVER_NAMED_REPLIES: u32 = 24118;
    pub const G_OVER_NAMED_JOB_REPLIES: u32 = 24119;
    pub const G_REPAIRED_REPLIES: u32 = 24120;
    pub const G_CHANGED_REPLIES: u32 = 24121;
    pub const G_REPORT_REPLIES: u32 = 24122;
    pub const G_SETTLED_REPLIES: u32 = 24123;
    pub const G__a_crisis_line_said: u32 = 24124;
    pub const G__a_hard_thread: u32 = 24125;
    pub const G_FINISHED_ACT: u32 = 24126;
    pub const G_FINISHED_ITSELF: u32 = 24127;
    pub const G_BARE_DONE: u32 = 24128;
    pub const G_DONE_THAT: u32 = 24129;
    pub const G_FINISHED_STEPS: u32 = 24130;
    pub const G_SETTLED: u32 = 24131;
    pub const G_BARE_COMPLETION: u32 = 24132;
    pub const G__the_step: u32 = 24133;
    pub const G_MORE_PADDING: u32 = 24134;
    pub const G_KEPT_UP: u32 = 24135;
    pub const G__nothing_more: u32 = 24136;
    pub const G__a_job_with_an_end: u32 = 24137;
    pub const G__the_finished_step: u32 = 24138;
    pub const G_TELLING: u32 = 24139;
    pub const G_APOLOGY_STEP: u32 = 24140;
    pub const G_APOLOGY: u32 = 24141;
    pub const G_the_step_they_took: u32 = 24142;
    pub const G_POINTS_AT: u32 = 24143;
    pub const G_IRREGULAR: u32 = 24144;
    pub const G_A_STEP_TAKEN: u32 = 24145;
    pub const G_SAME_AS_PRESENT: u32 = 24146;
    pub const G_AN_OUTCOME: u32 = 24147;
    pub const G_OVER_WORD: u32 = 24148;
    pub const G_OVER_STATE: u32 = 24149;
    pub const G_OVER_GOT: u32 = 24150;
    pub const G_OVER_PEOPLE: u32 = 24151;
    pub const G__NEGATION_STEM: u32 = 24152;
    pub const G_OVER_NOT: u32 = 24153;
    pub const G_OVER_ADJECTIVE: u32 = 24154;
    pub const G_OVER_NOT_A_THING_NAMED: u32 = 24155;
    pub const G_OVER_A_MEAL: u32 = 24156;
    pub const G_OVER_STYLED: u32 = 24157;
    pub const G_OVER_LEAD: u32 = 24158;
    pub const G_OVER_NO_THING: u32 = 24159;
    pub const G_OVER_BETWEEN: u32 = 24160;
    pub const G_OVER_STOP: u32 = 24161;
    pub const G_NOT_A_THING_SAID_BACK: u32 = 24162;
    pub const G_OVER_NEVER_A_THING: u32 = 24163;
    pub const G__the_thing_said: u32 = 24164;
    pub const G_the_thing_that_is_mended: u32 = 24165;
    pub const G_OVER_ASKING: u32 = 24166;
    pub const G__CLAUSE_BREAK: u32 = 24167;
    pub const G__the_clause: u32 = 24168;
    pub const G__the_over_word: u32 = 24169;
    pub const G_the_trouble_is_over: u32 = 24170;
    pub const G__gave_a_step: u32 = 24171;
    pub const G__the_opening_of: u32 = 24172;
    pub const G__says_the_step: u32 = 24173;
    pub const G_takes_as_it_comes: u32 = 24174;
    pub const G_STEPS_LEADS: u32 = 24175;
    pub const G_NOT_A_THING_WORD: u32 = 24176;
    pub const G_REPORT_FILLER: u32 = 24177;
    pub const G_MOST_STEPS: u32 = 24178;
    pub const G_NOT_A_STEP_START: u32 = 24179;
    pub const G_CONDITION_START: u32 = 24180;
    pub const G_SAYS_APOLOGY: u32 = 24181;
    pub const G__the_steps_after: u32 = 24182;
    pub const G__the_instruction_of: u32 = 24183;
    pub const G__with_steps: u32 = 24184;
    pub const G__the_last_answer: u32 = 24185;
    pub const G_tells_them_the_step_again: u32 = 24186;
    pub const G__of_a_thing: u32 = 24187;
    pub const G__only_finished: u32 = 24188;
    pub const G__the_part_after: u32 = 24189;
    pub const G_after_the_step_handed_back: u32 = 24190;
    pub const G_reply_for: u32 = 24191;
}


/// The step in a line that says it with "did": "i did ring them though, twice", or None.
///
/// The word after "did" is in the base form ("ring", not "rang"), so it is read against the
/// steps this module knows rather than against a past tense: only a step of `DID_STEPS` is
/// claimed here, and what follows it has to be one of the little words a report is padded with,
/// so "i did ring the council about the bins" keeps its own turn for the entries to read.
pub fn _the_step_after_did(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_low = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_step = V::Undef;
    let mut v_tail = V::Undef;
    v_match = rt::method(&rt::g(n::G_DID), "search", &[v_low.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_step = rt::method(&v_match, "group", &[V::Int(1)], &[])?;
    if !rt::contains(&rt::g(n::G_DID_STEPS), &v_step)? {
        return Ok(V::None);
    }
    v_tail = rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), rt::slice(&v_low, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?], &[])?;
    if { let mut r1 = false;
    'g1: for x2 in rt::iter(&v_tail)? {
    let v_word = x2;
    if !rt::contains(&rt::g(n::G_DID_TAIL), &v_word)? { r1 = true; break 'g1; }
    }
r1 } {
        return Ok(V::None);
    }
    return Ok(v_step.clone());
}
static SIG__the_step_after_did: rt::Sig = rt::Sig { name: "_the_step_after_did", params: &["low"], positional: 1, vararg: false, kwarg: false };

/// True when the bot's own last words in this stretch named a crisis line.
pub fn _a_crisis_line_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    v_turns = rt::slice(&V::list({ let mut l3: Vec<V> = Vec::new();
    for x4 in rt::iter(&{ let o5 = rt::get(&v_memory, rt::k(K + 1 /* turns */))?; if rt::truthy(&o5) { o5 } else { V::list(vec![]) } })? {
    let v_t = x4;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l3.push(v_t.clone());
    }
l3 }), &V::Int(-2), &V::None, &V::None)?;
    'l7: for x6 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_turn = x6;
        v_said = rt::lower(&rt::str(&{ let o8 = rt::get(&v_turn, rt::k(K + 3 /* bot */))?; if rt::truthy(&o8) { o8 } else { rt::k(K + 2 /*  */).clone() } }))?;
        if (rt::truthy(&v_said) && { let mut r9 = false;
        'g9: for x10 in rt::iter(&v_words)? {
        let v_word = x10;
        if rt::contains(&v_said, &v_word)? { r9 = true; break 'g9; }
        }
r9 }) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_crisis_line_said: rt::Sig = rt::Sig { name: "_a_crisis_line_said", params: &["memory", "words"], positional: 2, vararg: false, kwarg: false };

/// True when the conversation is about a death or an illness, where this reader stands down.
pub fn _a_hard_thread(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    v_turns = V::list({ let mut l11: Vec<V> = Vec::new();
    for x12 in rt::iter(&{ let o13 = rt::get(&v_memory, rt::k(K + 1 /* turns */))?; if rt::truthy(&o13) { o13 } else { V::list(vec![]) } })? {
    let v_t = x12;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l11.push(v_t.clone());
    }
l11 });
    'l15: for x14 in rt::iter(&rt::slice(&v_turns, &V::Int(-2), &V::None, &V::None)?)? {
        v_turn = x14;
        if (rt::truthy(&rt::method(&rt::g(n::G_HARD), "search", &[rt::str(&{ let o16 = rt::get(&v_turn, rt::k(K + 3 /* bot */))?; if rt::truthy(&o16) { o16 } else { rt::k(K + 2 /*  */).clone() } })], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_HARD), "search", &[rt::str(&{ let o17 = rt::get(&v_turn, rt::k(K + 4 /* user */))?; if rt::truthy(&o17) { o17 } else { rt::k(K + 2 /*  */).clone() } })], &[])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_hard_thread: rt::Sig = rt::Sig { name: "_a_hard_thread", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The step the line says was already taken, or None.
///
/// Only the word after "already" decides that it is a step: a past-tense verb, and not one of
/// the ones that only ever says what somebody has ("got", "had", "been"), because "i already
/// got one" is a fact about their house and not a report on anything the bot said.
pub fn _the_step(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_low = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_thing_after = V::Undef;
    let mut v_step = V::Undef;
    let mut v_tail = V::Undef;
    v_match = { let o18 = rt::method(&rt::g(n::G_ALREADY), "search", &[v_low.clone()], &[])?; if rt::truthy(&o18) { o18 } else { rt::method(&rt::g(n::G_TRAILING), "search", &[v_low.clone()], &[])? } };
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_thing_after = V::Bool(rt::is(&rt::getattr(&v_match, "re")?, &rt::g(n::G_ALREADY)));
    v_step = rt::method(&v_match, "group", &[V::Int(1)], &[])?;
    if (rt::contains(&rt::g(n::G_TELLING), &v_step)? && rt::truthy(&rt::method(&rt::g(n::G_APOLOGY), "search", &[v_low.clone()], &[])?)) {
        return Ok(rt::g(n::G_APOLOGY_STEP));
    }
    if (!rt::contains(&rt::g(n::G_PAST), &v_step)? && !rt::truthy(&rt::method(&v_step, "endswith", &[rt::k(K + 5 /* ed */).clone()], &[])?) && !rt::contains(&rt::g(n::G_A_STEP_TAKEN), &v_step)?) {
        return Ok(V::None);
    }
    if (rt::contains(&rt::g(n::G_SAME_AS_PRESENT), &v_step)? && rt::truthy(&v_thing_after)) {
        v_tail = V::list({ let mut l19: Vec<V> = Vec::new();
        for x20 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 6 /* [a-z0-9']+ */).clone(), rt::slice(&v_low, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?], &[])?)? {
        let v_word = x20;
        if !!rt::contains(&rt::g(n::G_POINTS_AT), &v_word)? { continue; }
        l19.push(v_word.clone());
        }
l19 });
        if !rt::truthy(&v_tail) {
            return Ok(V::None);
        }
    }
    return Ok(v_step.clone());
}
static SIG__the_step: rt::Sig = rt::Sig { name: "_the_step", params: &["low"], positional: 1, vararg: false, kwarg: false };

/// True when the job is all the line says, so the report has no second half to answer.
pub fn _nothing_more(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_low = a[0].clone();
    let mut v_match = a[1].clone();
    let mut v_tail = V::Undef;
    v_tail = rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), rt::slice(&v_low, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?], &[])?;
    return Ok(V::Bool({ let mut r21 = true;
    'g21: for x22 in rt::iter(&v_tail)? {
    let v_word = x22;
    if !rt::contains(&rt::g(n::G_MORE_PADDING), &v_word)? { r21 = false; break 'g21; }
    }
r21 }));
}
static SIG__nothing_more: rt::Sig = rt::Sig { name: "_nothing_more", params: &["low", "match"], positional: 2, vararg: false, kwarg: false };

/// True when the answer's first sentence hands over a job that finishes, not one kept up.
pub fn _a_job_with_an_end(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_first = V::Undef;
    v_first = rt::index(&rt::b(B::re_split, &[rt::k(K + 7 /* (?<=[.!?])\\s+ */).clone(), rt::strip(&rt::str(&{ let o23 = v_answer.clone(); if rt::truthy(&o23) { o23 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?, &V::Int(0))?;
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_KEPT_UP), "search", &[v_first.clone()], &[])?)));
}
static SIG__a_job_with_an_end: rt::Sig = rt::Sig { name: "_a_job_with_an_end", params: &["answer"], positional: 1, vararg: false, kwarg: false };

/// The step a report of a job finished names, or None.
///
/// The same reading as `_the_step` for the line that says the job is over without the word
/// "already": "ive fixed it" names the fix, "ive found one" the search, and "its done" says the
/// whole of it is over without naming a step at all, which is why it is read as "done".
pub fn _the_finished_step(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_low = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_step = V::Undef;
    let mut v_match = V::Undef;
    let mut v_found = V::Undef;
    v_step = V::None;
    v_match = rt::method(&rt::g(n::G_FINISHED_ACT), "search", &[v_low.clone()], &[])?;
    if rt::truthy(&v_match) {
        v_found = rt::method(&v_match, "group", &[V::Int(1)], &[])?;
        if ((rt::contains(&rt::g(n::G_FINISHED_STEPS), &v_found)? || rt::eq_str(&v_found, "did")) && rt::truthy(&self::_nothing_more(&[v_low.clone(), v_match.clone()])?)) {
            v_step = if rt::eq_str(&v_found, "did") { rt::k(K + 9 /* done */).clone() } else { v_found.clone() };
        }
    }
    if !rt::truthy(&v_step) {
        v_match = { let o25 = rt::method(&rt::g(n::G_FINISHED_ITSELF), "search", &[v_low.clone()], &[])?; if rt::truthy(&o25) { o25 } else { { let o24 = rt::method(&rt::g(n::G_BARE_DONE), "match", &[v_low.clone()], &[])?; if rt::truthy(&o24) { o24 } else { rt::method(&rt::g(n::G_DONE_THAT), "match", &[v_low.clone()], &[])? } } } };
        if rt::truthy(&v_match) {
            if !rt::truthy(&self::_nothing_more(&[v_low.clone(), v_match.clone()])?) {
                return Ok(V::None);
            }
            v_step = rt::lower(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?;
        }
    }
    if (rt::contains(&rt::g(n::G_BARE_COMPLETION), &v_step)? && !rt::truthy(&self::_a_job_with_an_end(&[self::_the_last_answer(&[{ let o27 = v_memory.clone(); if rt::truthy(&o27) { o27 } else { V::dict(rt::Dict::default()) } }])?])?)) {
        return Ok(V::None);
    }
    return Ok(v_step.clone());
}
static SIG__the_finished_step: rt::Sig = rt::Sig { name: "_the_finished_step", params: &["low", "memory"], positional: 2, vararg: false, kwarg: false };

/// The word for the step the person says they already took, or None.
///
/// Published so the store and the composer can tell this report from a fact about their house
/// with one reading, the same way the other readers in this package are shared.
pub fn the_step_they_took(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_low = V::Undef;
    let mut v_words = V::Undef;
    let mut v_over = V::Undef;
    let mut v_step = V::Undef;
    v_low = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o28 = v_text.clone(); if rt::truthy(&o28) { o28 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_low) || rt::contains(&v_low, rt::k(K + 11 /* ? */))?) {
        return Ok(V::None);
    }
    v_words = rt::split(&v_low)?;
    if rt::gt(&V::int(rt::len(&v_words)?), &rt::g(n::G_MOST_WORDS))? {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_TO_THE_BOT), "search", &[v_low.clone()], &[])?) {
        return Ok(V::None);
    }
    v_over = self::the_trouble_is_over(&[v_low.clone()])?;
    if rt::truthy(&v_over) {
        if rt::truthy(&self::_a_hard_thread(&[{ let o30 = v_memory.clone(); if rt::truthy(&o30) { o30 } else { V::dict(rt::Dict::default()) } }])?) {
            return Ok(V::None);
        }
        return Ok(v_over.clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_ASKING), "search", &[v_low.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_DID), "search", &[v_low.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_step = { let o32 = self::_the_step(&[v_low.clone()])?; if rt::truthy(&o32) { o32 } else { { let o31 = self::_the_step_after_did(&[v_low.clone()])?; if rt::truthy(&o31) { o31 } else { self::_the_finished_step(&[v_low.clone(), v_memory.clone()])? } } } };
    if !rt::truthy(&v_step) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_a_hard_thread(&[{ let o34 = v_memory.clone(); if rt::truthy(&o34) { o34 } else { V::dict(rt::Dict::default()) } }])?) {
        return Ok(V::None);
    }
    return Ok(v_step.clone());
}
static SIG_the_step_they_took: rt::Sig = rt::Sig { name: "the_step_they_took", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The thing named in front of the word at `at`, or None when the line names no thing.
///
/// "my boiler is fixed" names the boiler, "the washing machine is repaired" the washing machine,
/// and "its sorted now" names nothing at all. Only a thing, not a person or an event: the classes
/// in the frozensets above read the word as something else entirely.
pub fn _the_thing_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_low = a[0].clone();
    let mut v_at = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_raw = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_head = V::Undef;
    v_words = rt::split(&rt::slice(&v_low, &V::None, &v_at, &V::None)?)?;
    'l35: loop {
        if !(rt::truthy(&v_words) && (rt::contains(&rt::g(n::G_OVER_BETWEEN), &rt::method(&rt::index(&v_words, &V::Int(-1))?, "strip", &[rt::k(K + 12 /* .,!' */).clone()], &[])?)? || rt::contains(&rt::g(n::G_OVER_STOP), &rt::method(&rt::index(&v_words, &V::Int(-1))?, "strip", &[rt::k(K + 12 /* .,!' */).clone()], &[])?)?)) { break 'l35; }
        let _ = rt::method(&v_words, "pop", &[], &[])?;
    }
    if !rt::truthy(&v_words) {
        return Ok(V::None);
    }
    v_thing = V::list(vec![]);
    'l37: for x36 in rt::iter(&rt::b(B::reversed, &[v_words.clone()], &[])?)? {
        v_raw = x36;
        v_bare = rt::method(&v_raw, "strip", &[rt::k(K + 12 /* .,!' */).clone()], &[])?;
        if (!rt::truthy(&v_thing) && rt::contains(&rt::g(n::G_OVER_NO_THING), &v_bare)?) {
            return Ok(V::None);
        }
        if (rt::contains(&rt::g(n::G_OVER_LEAD), &v_bare)? || rt::contains(&rt::g(n::G_OVER_STOP), &v_bare)? || rt::contains(&rt::g(n::G_OVER_BETWEEN), &v_bare)? || rt::contains(&rt::g(n::G_OVER_NEVER_A_THING), &v_bare)?) {
            break 'l37;
        }
        if rt::contains(&rt::g(n::G_OVER_NO_THING), &v_bare)? {
            return Ok(V::None);
        }
        let _ = rt::method(&v_thing, "append", &[v_bare.clone()], &[])?;
        if rt::eq(&V::int(rt::len(&v_thing)?), &V::Int(2)) {
            break 'l37;
        }
    }
    if !rt::truthy(&v_thing) {
        return Ok(V::None);
    }
    v_thing = rt::method(rt::k(K + 10 /*   */), "join", &[rt::b(B::reversed, &[v_thing.clone()], &[])?], &[])?;
    if (rt::truthy(&rt::method(&rt::g(n::G_NOT_A_THING_SAID_BACK), "match", &[v_thing.clone()], &[])?) || rt::truthy(&rt::method(&rt::method(rt::k(K + 2 /*  */), "join", &[rt::split(&v_thing)?], &[])?, "isdigit", &[], &[])?)) {
        return Ok(V::None);
    }
    v_head = rt::index(&rt::split(&v_thing)?, &V::Int(-1))?;
    if (rt::contains(&rt::g(n::G_OVER_NOT_A_THING_NAMED), &v_head)? || rt::contains(&rt::g(n::G_OVER_A_MEAL), &v_head)? || rt::contains(&rt::g(n::G_OVER_STYLED), &v_head)?) {
        return Ok(V::Bool(false));
    }
    return Ok(v_thing.clone());
}
static SIG__the_thing_said: rt::Sig = rt::Sig { name: "_the_thing_said", params: &["low", "at"], positional: 2, vararg: false, kwarg: false };

/// The thing a line says is fixed, or None. Published so a caller can say it back.
pub fn the_thing_that_is_mended(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_word = V::Undef;
    let mut v_at = V::Undef;
    let mut v_low = V::Undef;
    let mut v_thing = V::Undef;
    let w38 = self::_the_over_word(&[v_text.clone()])?;
    let u38 = rt::unpack(&w38, 3)?;
    v_word = u38[0].clone();
    v_at = u38[1].clone();
    v_low = u38[2].clone();
    if !rt::truthy(&v_word) {
        return Ok(V::None);
    }
    v_thing = self::_the_thing_said(&[v_low.clone(), v_at.clone()])?;
    return Ok({ let o39 = v_thing.clone(); if rt::truthy(&o39) { o39 } else { V::None } });
}
static SIG_the_thing_that_is_mended: rt::Sig = rt::Sig { name: "the_thing_that_is_mended", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The clause that holds the character at `at`, cut at the joins either side of it.
///
/// A negation stands a report down only in the clause that carries the state word. Left
/// standing down the whole line, "the sink is sorted, wasnt it" and "the boiler is fixed now,
/// dont worry" lost the report of the trouble being over entirely and came back as the search
/// hedge and the boiler card.
pub fn _the_clause(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_low = a[0].clone();
    let mut v_at = a[1].clone();
    let mut v_start = V::Undef;
    let mut v_end = V::Undef;
    let mut v_match = V::Undef;
    let p40_0 = V::Int(0);
    let p40_1 = V::int(rt::len(&v_low)?);
    v_start = p40_0;
    v_end = p40_1;
    'l42: for x41 in rt::iter(&rt::method(&rt::g(n::G__CLAUSE_BREAK), "finditer", &[v_low.clone()], &[])?)? {
        v_match = x41;
        if rt::le(&rt::method(&v_match, "end", &[], &[])?, &v_at)? {
            v_start = rt::method(&v_match, "end", &[], &[])?;
        } else {
            if rt::ge(&rt::method(&v_match, "start", &[], &[])?, &v_at)? {
                v_end = rt::method(&v_match, "start", &[], &[])?;
                break 'l42;
            }
        }
    }
    return Ok(rt::slice(&v_low, &v_start, &v_end, &V::None)?);
}
static SIG__the_clause: rt::Sig = rt::Sig { name: "_the_clause", params: &["low", "at"], positional: 2, vararg: false, kwarg: false };

/// The accepted word, where it starts, and the line, or (None, -1, "").
pub fn _the_over_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_words = V::Undef;
    let mut v_match = V::Undef;
    let mut v_word = V::Undef;
    let mut v_at = V::Undef;
    let mut v_after = V::Undef;
    let mut v_near = V::Undef;
    let mut v_first = V::Undef;
    let mut v_window = V::Undef;
    v_low = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o43 = v_text.clone(); if rt::truthy(&o43) { o43 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_low) || rt::contains(&v_low, rt::k(K + 11 /* ? */))? || rt::gt(&V::int(rt::len(&rt::split(&v_low)?)?), &rt::g(n::G_MOST_WORDS))?) {
        return Ok(V::tuple(vec![V::None, V::Int(-1), v_low.clone()]));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_OVER_ASKING), "search", &[v_low.clone()], &[])?) {
        return Ok(V::tuple(vec![V::None, V::Int(-1), v_low.clone()]));
    }
    v_words = rt::split(&v_low)?;
    'l45: for x44 in rt::iter(&rt::method(&rt::g(n::G_OVER_WORD), "finditer", &[v_low.clone()], &[])?)? {
        v_match = x44;
        v_word = rt::method(&v_match, "group", &[V::Int(1)], &[])?;
        v_at = V::int(rt::len(&rt::split(&rt::slice(&v_low, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?)?)?);
        v_after = if rt::lt(&rt::add(&v_at, &V::Int(1))?, &V::int(rt::len(&v_words)?))? { rt::index(&v_words, &rt::add(&v_at, &V::Int(1))?)? } else { rt::k(K + 2 /*  */).clone() };
        if rt::contains(&rt::g(n::G_OVER_ADJECTIVE), &rt::method(&v_after, "strip", &[rt::k(K + 13 /* .,! */).clone()], &[])?)? {
            continue 'l45;
        }
        v_near = V::list({ let mut l46: Vec<V> = Vec::new();
        for x47 in rt::iter(&rt::slice(&v_words, &rt::b(B::max, &[V::Int(0), rt::sub(&v_at, &V::Int(4))?], &[])?, &v_at, &V::None)?)? {
        let v_w = x47;
        l46.push(rt::method(&v_w, "strip", &[rt::k(K + 12 /* .,!' */).clone()], &[])?);
        }
l46 });
        if { let mut r48 = false;
        'g48: for x49 in rt::iter(&v_near)? {
        let v_w = x49;
        if rt::contains(&rt::g(n::G_OVER_GOT), &v_w)? { r48 = true; break 'g48; }
        }
r48 } {
            v_first = 'n50: {             for x51 in rt::iter(&rt::b(B::enumerate, &[v_near.clone()], &[])?)? {
            let u52 = rt::unpack(&x51, 2)?;
            let v_i = u52[0].clone();
            let v_w = u52[1].clone();
            if !rt::contains(&rt::g(n::G_OVER_GOT), &v_w)? { continue; }
            break 'n50 v_i.clone();
            }
rt::exhausted()? };
            v_near = V::list({ let mut l53: Vec<V> = Vec::new();
            for x54 in rt::iter(&rt::b(B::enumerate, &[v_near.clone()], &[])?)? {
            let u55 = rt::unpack(&x54, 2)?;
            let v_i = u55[0].clone();
            let v_w = u55[1].clone();
            if !(rt::ge(&v_i, &v_first)? || !rt::contains(&rt::g(n::G_OVER_PEOPLE), &v_w)?) { continue; }
            l53.push(v_w.clone());
            }
l53 });
        }
        v_window = rt::method(rt::k(K + 10 /*   */), "join", &[v_near.clone()], &[])?;
        if { let mut r56 = false;
        'g56: for x57 in rt::iter(&v_near)? {
        let v_w = x57;
        if rt::contains(&rt::g(n::G_OVER_PEOPLE), &v_w)? { r56 = true; break 'g56; }
        }
r56 } {
            continue 'l45;
        }
        if rt::truthy(&rt::method(&rt::g(n::G_OVER_NOT), "search", &[self::_the_clause(&[v_low.clone(), rt::method(&v_match, "start", &[], &[])?])?], &[])?) {
            continue 'l45;
        }
        if rt::truthy(&rt::method(&rt::g(n::G_OVER_STATE), "search", &[v_window.clone()], &[])?) {
            if rt::is(&self::_the_thing_said(&[v_low.clone(), rt::method(&v_match, "start", &[], &[])?])?, &V::Bool(false)) {
                continue 'l45;
            }
            return Ok(V::tuple(vec![v_word.clone(), rt::method(&v_match, "start", &[], &[])?, v_low.clone()]));
        }
    }
    return Ok(V::tuple(vec![V::None, V::Int(-1), v_low.clone()]));
}
static SIG__the_over_word: rt::Sig = rt::Sig { name: "_the_over_word", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The word that says the trouble is over, or None.
///
/// Only the state of a thing reads here, and only when the line is a report: short, no question,
/// nothing asked of the trouble ("can it be fixed", "how long until it is fixed" are the asks the
/// entries answer), and nothing left over of it ("still not fixed", "the landlord hasnt fixed it").
pub fn the_trouble_is_over(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::index(&self::_the_over_word(&[v_text.clone()])?, &V::Int(0))?);
}
static SIG_the_trouble_is_over: rt::Sig = rt::Sig { name: "the_trouble_is_over", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the answer handed a move over, whatever the move was.
///
/// The composer's own reading of an answer's first instruction, because the question here is
/// only whether there was a step at all: a report of the outcome is about that step, and an
/// answer that gave none is a new ask the entries should answer.
pub fn _gave_a_step(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let r58: Result<(), rt::Exc> = 't58: {
        let _ = rt::tr!('t58, rt::import_from(crate::compose::ID, "verdict"));
        return Ok(V::Bool(rt::truthy(&rt::tr!('t58, crate::compose::verdict::_an_instruction_sentence(&[v_answer.clone()])))));
        Ok(())
    };
    if let Err(e58) = r58 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__gave_a_step: rt::Sig = rt::Sig { name: "_gave_a_step", params: &["answer"], positional: 1, vararg: false, kwarg: false };

/// The first sentence of an answer, which is where the step it hands over is named.
///
/// A later sentence can use the same word in another sense: "my cat has gone missing" tells you
/// to "leave something that smells of home and water at the door ... kneel down and let it come
/// to you", and "come" there is the cat coming, not a step the person has taken. Read over the
/// whole answer it made "i already came home" a report on the bot's step.
pub fn _the_opening_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_index = V::Undef;
    let mut v_char = V::Undef;
    v_text = rt::strip(&rt::str(&{ let o59 = v_answer.clone(); if rt::truthy(&o59) { o59 } else { rt::k(K + 2 /*  */).clone() } }))?;
    'l61: for x60 in rt::iter(&rt::b(B::enumerate, &[v_text.clone()], &[])?)? {
        let w62 = x60;
        let u62 = rt::unpack(&w62, 2)?;
        v_index = u62[0].clone();
        v_char = u62[1].clone();
        if (rt::contains(rt::k(K + 14 /* .!? */), &v_char)? && rt::lt(&rt::add(&v_index, &V::Int(1))?, &V::int(rt::len(&v_text)?))? && rt::eq_str(&rt::index(&v_text, &rt::add(&v_index, &V::Int(1))?)?, " ")) {
            return Ok(rt::slice(&v_text, &V::None, &rt::add(&v_index, &V::Int(1))?, &V::None)?);
        }
    }
    return Ok(v_text.clone());
}
static SIG__the_opening_of: rt::Sig = rt::Sig { name: "_the_opening_of", params: &["answer"], positional: 1, vararg: false, kwarg: false };

/// True when the last answer is where the person got the step they have already taken.
pub fn _says_the_step(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_step = a[0].clone();
    let mut v_answer = a[1].clone();
    let mut v_word = V::Undef;
    let mut v_stem = V::Undef;
    let mut v_other = V::Undef;
    if (rt::eq(&v_step, &rt::g(n::G_APOLOGY_STEP)) || rt::truthy(&rt::method(&v_step, "startswith", &[rt::k(K + 15 /* apolog */).clone()], &[])?)) {
        return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_SAYS_APOLOGY), "search", &[rt::lower(&rt::str(&{ let o63 = v_answer.clone(); if rt::truthy(&o63) { o63 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?)));
    }
    if rt::contains(&rt::g(n::G_AN_OUTCOME), &v_step)? {
        return Ok(self::_gave_a_step(&[v_answer.clone()])?);
    }
    v_word = rt::method(&rt::g(n::G_IRREGULAR), "get", &[v_step.clone(), v_step.clone()], &[])?;
    if (rt::ge(&V::int(rt::len(&v_word)?), &V::Int(4))? && rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 5 /* ed */).clone()], &[])?)) {
        v_stem = rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)?;
    } else {
        if (rt::ge(&V::int(rt::len(&v_word)?), &V::Int(4))? && rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 16 /* e */).clone()], &[])?)) {
            v_stem = rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?;
        } else {
            v_stem = v_word.clone();
        }
    }
    'l66: for x64 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 17 /* [a-z]+ */).clone(), rt::lower(&rt::str(&{ let o65 = v_answer.clone(); if rt::truthy(&o65) { o65 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?)? {
        v_other = x64;
        if (rt::truthy(&rt::method(&v_other, "startswith", &[v_stem.clone()], &[])?) || (rt::ge(&V::int(rt::len(&v_other)?), &V::Int(4))? && rt::truthy(&rt::method(&v_word, "startswith", &[v_other.clone()], &[])?))) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__says_the_step: rt::Sig = rt::Sig { name: "_says_the_step", params: &["step", "answer"], positional: 2, vararg: false, kwarg: false };

/// True when this report should be answered as it comes, whatever else proposed.
///
/// A report that the step was already taken is not an ask, and the entry that gave the step
/// reads it as the same question again: "my boiler is making a noise" / "i already bled the
/// radiators" got the bleeding instructions a second time. So the line is claimed - but only
/// when the step is one the last answer itself named. Every other report is a new ask ("my
/// landlord wont fix the heating" / "ive already rung the council about it" is still the
/// council's answer to give) and is left to the entries.
pub fn takes_as_it_comes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_step = V::Undef;
    let r67: Result<(), rt::Exc> = 't67: {
        if !rt::truthy(&rt::tr!('t67, self::reply_for(&[v_text.clone(), v_memory.clone()]))) {
            return Ok(V::Bool(false));
        }
        v_step = rt::tr!('t67, self::the_step_they_took(&[v_text.clone(), v_memory.clone()]));
        if !rt::truthy(&v_step) {
            return Ok(V::Bool(false));
        }
        if rt::truthy(&rt::tr!('t67, self::the_trouble_is_over(&[v_text.clone()]))) {
            return Ok(V::Bool(true));
        }
        return Ok(rt::tr!('t67, self::_says_the_step(&[v_step.clone(), rt::tr!('t67, self::_the_last_answer(&[{ let o69 = v_memory.clone(); if rt::truthy(&o69) { o69 } else { V::dict(rt::Dict::default()) } }]))])));
        Ok(())
    };
    if let Err(e67) = r67 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG_takes_as_it_comes: rt::Sig = rt::Sig { name: "takes_as_it_comes", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The answer's steps after the one they took, in order, or an empty list.
///
/// The step they took is found by the words they used rather than by its verb alone: "i already
/// turned the heating off" holds "turned", and the answer's own "a quarter turn at a time" holds
/// it too, so the verb alone picks a step they have not done. The thing and the state ("water",
/// "off") say which step it was.
pub fn _the_steps_after(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_step = a[0].clone();
    let mut v_answer = a[1].clone();
    let mut v_line = a[2].clone();
    let mut v_steps = V::Undef;
    let mut v_word = V::Undef;
    let mut v_stem = V::Undef;
    let mut v_wanted = V::Undef;
    let mut v_best = V::Undef;
    let mut v_best_score = V::Undef;
    let mut v_index = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_words = V::Undef;
    let mut v_score = V::Undef;
    let mut v_after = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_in_condition = V::Undef;
    let mut v_one = V::Undef;
    let _ = rt::import_from(crate::memory::ID, "limit")?;
    let r70: Result<(), rt::Exc> = 't70: {
        v_steps = V::list({ let mut l71: Vec<V> = Vec::new();
        for x72 in rt::tr!('t70, rt::iter(&rt::tr!('t70, crate::memory::limit::_steps(&[v_answer.clone()])))) {
        let u73 = rt::tr!('t70, rt::unpack(&x72, 2));
        let v_one = u73[0].clone();
        let v__ = u73[1].clone();
        if !rt::truthy(&rt::tr!('t70, rt::strip(&rt::str(&v_one)))) { continue; }
        l71.push(rt::tr!('t70, rt::strip(&rt::str(&v_one))));
        }
l71 });
        Ok(())
    };
    if let Err(e70) = r70 {
        {
            return Ok(V::list(vec![]));
        }
    }
    if !rt::truthy(&v_steps) {
        return Ok(V::list(vec![]));
    }
    v_word = rt::lower(&rt::method(&rt::g(n::G_IRREGULAR), "get", &[v_step.clone(), v_step.clone()], &[])?)?;
    if (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(4))? && rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 5 /* ed */).clone()], &[])?)) {
        v_stem = rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)?;
    } else {
        if (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))? && rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 16 /* e */).clone()], &[])?)) {
            v_stem = rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?;
        } else {
            v_stem = v_word.clone();
        }
    }
    v_wanted = V::set({ let mut t74 = rt::Set::default();
    for x75 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o76 = v_line.clone(); if rt::truthy(&o76) { o76 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?)? {
    let v_other = x75;
    if !(!rt::contains(&rt::g(n::G_NOT_A_THING_WORD), &v_other)? && !rt::contains(&rt::g(n::G_REPORT_FILLER), &v_other)? && !rt::truthy(&rt::method(&v_other, "startswith", &[v_stem.clone()], &[])?) && rt::gt(&V::int(rt::len(&v_other)?), &V::Int(1))?) { continue; }
    let y74 = v_other.clone();
    rt::set_put(&mut t74, y74)?;
    }
t74 });
    let p77_0 = V::None;
    let p77_1 = V::Int(0);
    v_best = p77_0;
    v_best_score = p77_1;
    'l79: for x78 in rt::iter(&rt::b(B::enumerate, &[v_steps.clone()], &[])?)? {
        let w80 = x78;
        let u80 = rt::unpack(&w80, 2)?;
        v_index = u80[0].clone();
        v_sentence = u80[1].clone();
        v_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), rt::lower(&v_sentence)?], &[])?], &[])?;
        v_score = V::int(rt::len(&rt::bit_and(&v_words, &v_wanted)?)?);
        if rt::contains(&rt::lower(&v_sentence)?, &v_stem)? {
            let z81 = V::Int(1);
            rt::iadd(&mut v_score, &z81)?;
        }
        if rt::gt(&v_score, &v_best_score)? {
            let p82_0 = v_index.clone();
            let p82_1 = v_score.clone();
            v_best = p82_0;
            v_best_score = p82_1;
        }
    }
    if (rt::is_none(&v_best) || (rt::truthy(&v_wanted) && rt::lt(&v_best_score, &V::Int(2))?)) {
        return Ok(V::list(vec![]));
    }
    v_after = V::list({ let mut l83: Vec<V> = Vec::new();
    for x84 in rt::iter(&rt::slice(&v_steps, &rt::add(&v_best, &V::Int(1))?, &V::None, &V::None)?)? {
    let v_one = x84;
    l83.push(self::_the_instruction_of(&[rt::method(&rt::strip(&v_one)?, "rstrip", &[rt::k(K + 18 /*  .,; */).clone()], &[])?])?);
    }
l83 });
    v_kept = V::list(vec![]);
    v_in_condition = V::Bool(false);
    'l86: for x85 in rt::iter(&rt::b(B::enumerate, &[v_after.clone()], &[])?)? {
        let w87 = x85;
        let u87 = rt::unpack(&w87, 2)?;
        v_index = u87[0].clone();
        v_one = u87[1].clone();
        if !rt::truthy(&v_one) {
            break 'l86;
        }
        if (!rt::truthy(&v_kept) && rt::contains(&rt::g(n::G_NOT_A_STEP_START), &rt::method(&rt::lower(&rt::index(&rt::split(&v_one)?, &V::Int(0))?)?, "strip", &[rt::k(K + 19 /* ,: */).clone()], &[])?)?) {
            break 'l86;
        }
        if rt::truthy(&rt::method(&rt::slice(&v_one, &V::None, &V::Int(1), &V::None)?, "isupper", &[], &[])?) {
            if (rt::truthy(&v_in_condition) || !rt::truthy(&rt::method(&rt::g(n::G_CONDITION_START), "match", &[v_one.clone()], &[])?)) {
                break 'l86;
            }
            v_in_condition = V::Bool(true);
        }
        let _ = rt::method(&v_kept, "append", &[v_one.clone()], &[])?;
        if rt::ge(&V::int(rt::len(&v_kept)?), &rt::g(n::G_MOST_STEPS))? {
            break 'l86;
        }
    }
    return Ok(v_kept.clone());
}
static SIG__the_steps_after: rt::Sig = rt::Sig { name: "_the_steps_after", params: &["step", "answer", "line"], positional: 3, vararg: false, kwarg: false };

/// A step without the explanation hung on the end of it.
///
/// The steps are cut from the answer at its own punctuation, and an instruction often carries
/// its reason after a colon: "ask for an affordable payment plan: most councils will spread the
/// arrears over the rest of the year". Handing that back says the whole paragraph again - the
/// person asked what to do next, not why - so the step is the part before the colon, and the
/// reason stays in the answer they were already given.
pub fn _the_instruction_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_step = a[0].clone();
    let mut v_head = V::Undef;
    let mut v_colon = V::Undef;
    let mut v_tail = V::Undef;
    let w89 = rt::method(&rt::str(&{ let o88 = v_step.clone(); if rt::truthy(&o88) { o88 } else { rt::k(K + 2 /*  */).clone() } }), "partition", &[rt::k(K + 20 /* : */).clone()], &[])?;
    let u89 = rt::unpack(&w89, 3)?;
    v_head = u89[0].clone();
    v_colon = u89[1].clone();
    v_tail = u89[2].clone();
    if (!rt::truthy(&v_colon) || rt::lt(&V::int(rt::len(&rt::split(&v_head)?)?), &V::Int(2))?) {
        return Ok(v_step.clone());
    }
    return Ok(rt::method(&rt::strip(&v_head)?, "rstrip", &[rt::k(K + 18 /*  .,; */).clone()], &[])?);
}
static SIG__the_instruction_of: rt::Sig = rt::Sig { name: "_the_instruction_of", params: &["step"], positional: 1, vararg: false, kwarg: false };

/// The remaining steps said as what to do next.
pub fn _with_steps(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_after = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::join(rt::k(K + 21 /* ,  */), { let mut l90: Vec<V> = Vec::new();
    for x91 in rt::iter(&v_after)? {
    let v_step = x91;
    l90.push(if rt::truthy(&rt::method(&rt::index(&v_step, &V::Int(0))?, "isupper", &[], &[])?) { rt::add(&rt::lower(&rt::index(&v_step, &V::Int(0))?)?, &rt::slice(&v_step, &V::Int(1), &V::None, &V::None)?)? } else { v_step.clone() });
    }
l90 })?;
    v_said = rt::method(&v_said, "rstrip", &[rt::k(K + 22 /*  . */).clone()], &[])?;
    v_said = rt::b(B::re_sub, &[rt::k(K + 23 /* ^(?:and\\s+)?then\\s+ */).clone(), rt::k(K + 2 /*  */).clone(), v_said.clone()], &[("flags", V::Int(2))])?;
    let _ = rt::import_from(crate::compose::ID, "fallback")?;
    return Ok(rt::method(&crate::compose::fallback_chain::_choose(&[rt::g(n::G_STEPS_LEADS), { let o93 = v_memory.clone(); if rt::truthy(&o93) { o93 } else { V::dict(rt::Dict::default()) } }, v_said.clone(), V::None])?, "format", &[], &[("said", v_said.clone())])?);
}
static SIG__with_steps: rt::Sig = rt::Sig { name: "_with_steps", params: &["after", "memory"], positional: 2, vararg: false, kwarg: false };

/// The bot's last reply, which is the answer a report is about.
///
/// When that reply was one step of an answer rather than the answer ("Start with this: Turn the
/// water off at the isolating valve under the sink. There are three steps in all."), the answer
/// it came from is what is read: the step alone has nothing after it, and "ive already turned the
/// water off" would be told there is nothing left to do.
pub fn _the_last_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    v_turns = V::list({ let mut l94: Vec<V> = Vec::new();
    for x95 in rt::iter(&{ let o96 = rt::get(&v_memory, rt::k(K + 1 /* turns */))?; if rt::truthy(&o96) { o96 } else { V::list(vec![]) } })? {
    let v_t = x95;
    if !(rt::isa(&v_t, &[B::dict]) && rt::truthy(&rt::get(&v_t, rt::k(K + 3 /* bot */))?)) { continue; }
    l94.push(v_t.clone());
    }
l94 });
    v_last = if rt::truthy(&v_turns) { rt::str(&rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 3 /* bot */))?) } else { rt::k(K + 2 /*  */).clone() };
    let _ = rt::import_from(crate::memory::ID, "plan")?;
    let r97: Result<(), rt::Exc> = 't97: {
        return Ok({ let o98 = rt::tr!('t97, crate::memory::plan::the_answer_in_hand(&[v_memory.clone()])); if rt::truthy(&o98) { o98 } else { v_last.clone() } });
        Ok(())
    };
    if let Err(e97) = r97 {
        {
            return Ok(v_last.clone());
        }
    }
    unreachable!();
}
static SIG__the_last_answer: rt::Sig = rt::Sig { name: "_the_last_answer", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when `reply` still tells the person to do the step they have just reported doing.
///
/// Published for the arbiter, which has to decide whether a card on the line's topic has read the
/// report or answered the question above it. After "my boiler is making a noise" / "i already
/// bled the radiators" the radiators entry read the bleeding instructions out a second time, and
/// a card that still says "bleed the radiators" has not seen the line at all: the person has just
/// told it they did. The reading is this module's own (`the_step_they_took` is the same reading
/// that claims the turn), so the arbiter keeps no vocabulary of its own.
pub fn tells_them_the_step_again(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_step = V::Undef;
    let r99: Result<(), rt::Exc> = 't99: {
        v_step = rt::tr!('t99, self::the_step_they_took(&[v_text.clone(), v_memory.clone()]));
        Ok(())
    };
    if let Err(e99) = r99 {
        {
            return Ok(V::Bool(false));
        }
    }
    if !rt::truthy(&v_step) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::the_trouble_is_over(&[v_text.clone()])?) {
        return Ok(V::Bool(true));
    }
    let r100: Result<(), rt::Exc> = 't100: {
        return Ok(rt::tr!('t100, self::_says_the_step(&[v_step.clone(), v_reply.clone()])));
        Ok(())
    };
    if let Err(e100) = r100 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG_tells_them_the_step_again: rt::Sig = rt::Sig { name: "tells_them_the_step_again", params: &["reply", "text", "memory"], positional: 3, vararg: false, kwarg: false };

/// True when the step was done to something in the house rather than to the person's life.
///
/// The step words themselves say nothing about it - "changed" is in `CHANGED` for "i changed my
/// routine" and it read "i changed the washer" the same way - so the object decides. A life
/// object named after the step makes it a life change; anything else ("the washer", "the
/// filter", "the bulb") is a thing that got mended, and the question after it is whether it
/// is any better since. A person, a creature or the laundry is the third case: nothing was
/// broken, so nothing is asked after it (`CHANGED_NOTHING_BROKEN`).
pub fn _of_a_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_step = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_at = V::Undef;
    let mut v_after = V::Undef;
    if !rt::contains(&rt::g(n::G_CHANGED_OF_A_THING), &v_step)? {
        return Ok(V::Bool(false));
    }
    v_words = rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o101 = v_text.clone(); if rt::truthy(&o101) { o101 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?;
    let r102: Result<(), rt::Exc> = 't102: {
        v_at = rt::tr!('t102, rt::method(&v_words, "index", &[v_step.clone()], &[]));
        Ok(())
    };
    if let Err(e102) = r102 {
        if e102.is(&[rt::Kind::ValueError]) {
            return Ok(V::Bool(false));
        } else
        {
        return Err(e102);
        }
    }
    v_after = rt::slice(&v_words, &rt::add(&v_at, &V::Int(1))?, &V::None, &V::None)?;
    if { let mut r103 = false;
    'g103: for x104 in rt::iter(&v_after)? {
    let v_word = x104;
    if rt::contains(&rt::g(n::G_CHANGED_NOTHING_BROKEN), &v_word)? { r103 = true; break 'g103; }
    }
r103 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!{ let mut r105 = false;
    'g105: for x106 in rt::iter(&v_after)? {
    let v_word = x106;
    if rt::contains(&rt::g(n::G_A_LIFE_OBJECT), &v_word)? { r105 = true; break 'g105; }
    }
r105 }));
}
static SIG__of_a_thing: rt::Sig = rt::Sig { name: "_of_a_thing", params: &["step", "text"], positional: 2, vararg: false, kwarg: false };

/// True when the finished reading is the only reading of the line, and not the word "already".
pub fn _only_finished(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_low = V::Undef;
    v_low = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o107 = v_text.clone(); if rt::truthy(&o107) { o107 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?;
    if (rt::truthy(&self::_the_step(&[v_low.clone()])?) || rt::truthy(&self::_the_step_after_did(&[v_low.clone()])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&self::_the_finished_step(&[v_low.clone(), V::None])?)));
}
static SIG__only_finished: rt::Sig = rt::Sig { name: "_only_finished", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The answer's own next instruction after the step it has just handed back, or [].
///
/// `_the_steps_after` finds the step from the verb the person used ("bleed"), and that is the
/// right reading when they say the step themselves. Here the person says only that it has not
/// worked ("its still noisy"), so the step is the one the bot handed back last turn - the
/// pressure gauge, not the bleeding - and the piece that follows it is a whole instruction of
/// the answer, often opening on "and" ("and if it carries on get a heating engineer"). Read as
/// prose, that "and" is the answer wandering off, so this one matches the instruction by its
/// words and takes the piece after it, minus the joining word.
pub fn _the_part_after(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_step_text = a[1].clone();
    let mut v_pieces = V::Undef;
    let mut v_wanted = V::Undef;
    let mut v_best = V::Undef;
    let mut v_best_score = V::Undef;
    let mut v_index = V::Undef;
    let mut v_piece = V::Undef;
    let mut v_score = V::Undef;
    let _ = rt::import_from(crate::memory::ID, "limit")?;
    let r108: Result<(), rt::Exc> = 't108: {
        v_pieces = V::list({ let mut l109: Vec<V> = Vec::new();
        for x110 in rt::tr!('t108, rt::iter(&rt::tr!('t108, crate::memory::limit::_steps(&[v_answer.clone()])))) {
        let u111 = rt::tr!('t108, rt::unpack(&x110, 2));
        let v_one = u111[0].clone();
        let v__ = u111[1].clone();
        if !rt::truthy(&rt::tr!('t108, rt::strip(&rt::str(&v_one)))) { continue; }
        l109.push(rt::tr!('t108, rt::strip(&rt::str(&v_one))));
        }
l109 });
        Ok(())
    };
    if let Err(e108) = r108 {
        {
            return Ok(V::list(vec![]));
        }
    }
    if !rt::truthy(&v_pieces) {
        return Ok(V::list(vec![]));
    }
    v_wanted = V::set({ let mut t112 = rt::Set::default();
    for x113 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o114 = v_step_text.clone(); if rt::truthy(&o114) { o114 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?)? {
    let v_word = x113;
    if !(rt::gt(&V::int(rt::len(&v_word)?), &V::Int(1))? && !rt::contains(&rt::g(n::G_NOT_A_THING_WORD), &v_word)?) { continue; }
    let y112 = v_word.clone();
    rt::set_put(&mut t112, y112)?;
    }
t112 });
    let p115_0 = V::None;
    let p115_1 = V::Int(0);
    v_best = p115_0;
    v_best_score = p115_1;
    'l117: for x116 in rt::iter(&rt::b(B::enumerate, &[v_pieces.clone()], &[])?)? {
        let w118 = x116;
        let u118 = rt::unpack(&w118, 2)?;
        v_index = u118[0].clone();
        v_piece = u118[1].clone();
        v_score = V::int(rt::len(&rt::bit_and(&rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), rt::lower(&v_piece)?], &[])?], &[])?, &v_wanted)?)?);
        if rt::gt(&v_score, &v_best_score)? {
            let p119_0 = v_index.clone();
            let p119_1 = v_score.clone();
            v_best = p119_0;
            v_best_score = p119_1;
        }
    }
    if (rt::is_none(&v_best) || rt::lt(&v_best_score, &V::Int(2))?) {
        return Ok(V::list(vec![]));
    }
    'l121: for x120 in rt::iter(&rt::slice(&v_pieces, &rt::add(&v_best, &V::Int(1))?, &V::None, &V::None)?)? {
        v_piece = x120;
        v_piece = rt::method(&rt::strip(&rt::b(B::re_sub, &[rt::k(K + 24 /* ^(?:and|then|but|so)\\s+ */).clone(), rt::k(K + 2 /*  */).clone(), v_piece.clone()], &[("flags", V::Int(2))])?)?, "rstrip", &[rt::k(K + 18 /*  .,; */).clone()], &[])?;
        if !rt::truthy(&v_piece) {
            continue 'l121;
        }
        if rt::truthy(&rt::method(&rt::g(n::G_CONDITION_START), "match", &[v_piece.clone()], &[])?) {
            return Ok(V::list(vec![v_piece.clone()]));
        }
        if rt::truthy(&rt::method(&rt::slice(&v_piece, &V::None, &V::Int(1), &V::None)?, "isupper", &[], &[])?) {
            break 'l121;
        }
    }
    return Ok(V::list(vec![]));
}
static SIG__the_part_after: rt::Sig = rt::Sig { name: "_the_part_after", params: &["answer", "step_text"], positional: 2, vararg: false, kwarg: false };

/// The answer's own next step when the step it handed back did not do it, or None.
///
/// "the boiler is making a noise" / "i bled the radiators" / "its still noisy": the answer gave
/// the bleeding, then the pressure, and "still noisy" says the pressure was not the end of it.
/// Nothing here knows a better step than the answer did, so the answer's own next sentence is
/// the reply ("if it carries on get a heating engineer to look at the pump") - where the store
/// would otherwise ask the person to watch it happen again.
pub fn after_the_step_handed_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_step = V::Undef;
    let mut v_answer = V::Undef;
    let mut v_after = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_turns = V::list({ let mut l122: Vec<V> = Vec::new();
    for x123 in rt::iter(&{ let o124 = rt::get(&v_memory, rt::k(K + 1 /* turns */))?; if rt::truthy(&o124) { o124 } else { V::list(vec![]) } })? {
    let v_t = x123;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l122.push(v_t.clone());
    }
l122 });
    if !rt::truthy(&v_turns) {
        return Ok(V::None);
    }
    v_step = rt::str(&{ let o125 = rt::get(&v_memory, rt::k(K + 25 /* handed_back_text */))?; if rt::truthy(&o125) { o125 } else { rt::k(K + 2 /*  */).clone() } });
    v_answer = rt::str(&{ let o126 = rt::get(&v_memory, rt::k(K + 26 /* handed_back_answer */))?; if rt::truthy(&o126) { o126 } else { rt::k(K + 2 /*  */).clone() } });
    if (!rt::truthy(&v_step) || !rt::truthy(&v_answer) || !rt::eq(&rt::get(&v_memory, rt::k(K + 27 /* handed_back_step */))?, &rt::sub(&V::int(rt::len(&v_turns)?), &V::Int(1))?)) {
        return Ok(V::None);
    }
    let _ = rt::import_from(crate::memory::ID, "tried")?;
    let r127: Result<(), rt::Exc> = 't127: {
        if !rt::truthy(&rt::tr!('t127, crate::memory::tried::still_the_state(&[v_text.clone(), v_memory.clone()]))) {
            return Ok(V::None);
        }
        v_after = rt::tr!('t127, self::_the_part_after(&[v_answer.clone(), v_step.clone()]));
        Ok(())
    };
    if let Err(e127) = r127 {
        {
            return Ok(V::None);
        }
    }
    if !rt::truthy(&v_after) {
        return Ok(V::None);
    }
    return Ok(self::_with_steps(&[v_after.clone(), v_memory.clone()])?);
}
static SIG_after_the_step_handed_back: rt::Sig = rt::Sig { name: "after_the_step_handed_back", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The next turn of the thread for a report that the step was already taken, or None.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_step = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_job = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_said = V::Undef;
    let mut v_after = V::Undef;
    let mut v_last = V::Undef;
    let r128: Result<(), rt::Exc> = 't128: {
        v_step = rt::tr!('t128, self::the_step_they_took(&[v_text.clone(), v_memory.clone()]));
        Ok(())
    };
    if let Err(e128) = r128 {
        {
            return Ok(V::None);
        }
    }
    if !rt::truthy(&v_step) {
        return Ok(self::after_the_step_handed_back(&[v_text.clone(), v_memory.clone()])?);
    }
    if (!rt::truthy(&self::_the_last_answer(&[{ let o130 = v_memory.clone(); if rt::truthy(&o130) { o130 } else { V::dict(rt::Dict::default()) } }])?) && rt::truthy(&self::_only_finished(&[v_text.clone()])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&self::the_trouble_is_over(&[v_text.clone()])?) {
        let _ = rt::import_from(crate::compose::ID, "fallback")?;
        if rt::truthy(&self::_a_crisis_line_said(&[{ let o132 = v_memory.clone(); if rt::truthy(&o132) { o132 } else { V::dict(rt::Dict::default()) } }, rt::g(crate::compose::fallback::n::G_CRISIS_WORDS)])?) {
            return Ok(V::None);
        }
        v_thing = self::the_thing_that_is_mended(&[v_text.clone()])?;
        if rt::truthy(&v_thing) {
            v_job = V::Bool(rt::contains(&rt::g(n::G_OVER_A_JOB_DONE), &self::the_trouble_is_over(&[v_text.clone()])?)?);
            v_pool = if rt::truthy(&v_job) { rt::g(n::G_OVER_NAMED_JOB_REPLIES) } else { rt::g(n::G_OVER_NAMED_REPLIES) };
            v_said = crate::compose::fallback_chain::_choose(&[v_pool.clone(), { let o134 = v_memory.clone(); if rt::truthy(&o134) { o134 } else { V::dict(rt::Dict::default()) } }, crate::compose::fallback::memory_bot(&[{ let o136 = v_memory.clone(); if rt::truthy(&o136) { o136 } else { V::dict(rt::Dict::default()) } }])?, v_text.clone()])?;
            return Ok(rt::method(&v_said, "replace", &[rt::k(K + 28 /* {thing} */).clone(), v_thing.clone()], &[])?);
        }
        return Ok(crate::compose::fallback_chain::_choose(&[rt::g(n::G_OVER_REPLIES), { let o138 = v_memory.clone(); if rt::truthy(&o138) { o138 } else { V::dict(rt::Dict::default()) } }, crate::compose::fallback::memory_bot(&[{ let o140 = v_memory.clone(); if rt::truthy(&o140) { o140 } else { V::dict(rt::Dict::default()) } }])?, v_text.clone()])?);
    }
    if (rt::contains(&rt::g(n::G_SAID_TO_ME), &v_step)? && !rt::truthy(&crate::memory::there_is_a_chat(&[{ let o142 = v_memory.clone(); if rt::truthy(&o142) { o142 } else { V::dict(rt::Dict::default()) } }])?)) {
        return Ok(crate::compose::pick(&[rt::g(n::G_FIRST_LINE_REPLIES), { let o144 = v_memory.clone(); if rt::truthy(&o144) { o144 } else { V::dict(rt::Dict::default()) } }, rt::str(&{ let o145 = v_text.clone(); if rt::truthy(&o145) { o145 } else { rt::k(K + 2 /*  */).clone() } })])?);
    }
    let r146: Result<(), rt::Exc> = 't146: {
        if (!rt::tr!('t146, rt::contains(&rt::g(n::G_BARE_COMPLETION), &v_step)) && rt::truthy(&rt::tr!('t146, crate::memory::repeat::_tried(&[v_text.clone()]))) && rt::truthy(&rt::tr!('t146, crate::memory::repeat::_later_part(&[v_text.clone(), rt::tr!('t146, self::_the_last_answer(&[{ let o148 = v_memory.clone(); if rt::truthy(&o148) { o148 } else { V::dict(rt::Dict::default()) } }]))])))) {
            return Ok(V::None);
        }
        Ok(())
    };
    if let Err(e146) = r146 {
        {
        }
    }
    let r149: Result<(), rt::Exc> = 't149: {
        if rt::tr!('t149, rt::contains(&rt::g(n::G_BARE_COMPLETION), &v_step)) {
            v_after = V::list(vec![]);
        } else {
            v_after = rt::tr!('t149, self::_the_steps_after(&[v_step.clone(), rt::tr!('t149, self::_the_last_answer(&[{ let o151 = v_memory.clone(); if rt::truthy(&o151) { o151 } else { V::dict(rt::Dict::default()) } }])), rt::str(&{ let o152 = v_text.clone(); if rt::truthy(&o152) { o152 } else { rt::k(K + 2 /*  */).clone() } })]));
        }
        Ok(())
    };
    if let Err(e149) = r149 {
        {
            v_after = V::list(vec![]);
        }
    }
    if rt::truthy(&v_after) {
        return Ok(self::_with_steps(&[v_after.clone(), v_memory.clone()])?);
    }
    if (rt::contains(&rt::g(n::G_A_STEP_TAKEN), &v_step)? && !rt::contains(&rt::g(n::G_CONTACT), &v_step)? && !rt::contains(&rt::g(n::G_TELLING), &v_step)? && rt::truthy(&self::_the_last_answer(&[{ let o154 = v_memory.clone(); if rt::truthy(&o154) { o154 } else { V::dict(rt::Dict::default()) } }])?)) {
        if !rt::truthy(&self::_says_the_step(&[v_step.clone(), self::_the_opening_of(&[self::_the_last_answer(&[{ let o156 = v_memory.clone(); if rt::truthy(&o156) { o156 } else { V::dict(rt::Dict::default()) } }])?])?])?) {
            return Ok(V::None);
        }
    }
    if (rt::contains(&rt::g(n::G_NOBODY_TO_ANSWER), &v_step)? || (rt::contains(&rt::g(n::G_CONTACT), &v_step)? && rt::truthy(&rt::method(&rt::g(n::G_AN_APOLOGY), "search", &[rt::str(&{ let o157 = v_text.clone(); if rt::truthy(&o157) { o157 } else { rt::k(K + 2 /*  */).clone() } })], &[])?))) {
        v_pool = rt::g(n::G_REPORT_REPLIES);
    } else {
        if rt::contains(&rt::g(n::G_CONTACT), &v_step)? {
            v_pool = rt::g(n::G_CONTACT_REPLIES);
        } else {
            if (rt::contains(&rt::g(n::G_REPAIRED), &v_step)? || rt::truthy(&self::_of_a_thing(&[v_step.clone(), v_text.clone()])?)) {
                v_pool = rt::g(n::G_REPAIRED_REPLIES);
            } else {
                if rt::contains(&rt::g(n::G_CHANGED), &v_step)? {
                    v_pool = rt::g(n::G_CHANGED_REPLIES);
                } else {
                    if rt::contains(&rt::g(n::G_SETTLED), &v_step)? {
                        v_pool = rt::g(n::G_SETTLED_REPLIES);
                    } else {
                        v_pool = rt::g(n::G_REPORT_REPLIES);
                    }
                }
            }
        }
    }
    let _ = rt::import_from(crate::compose::ID, "fallback")?;
    v_last = crate::compose::fallback::memory_bot(&[{ let o159 = v_memory.clone(); if rt::truthy(&o159) { o159 } else { V::dict(rt::Dict::default()) } }])?;
    return Ok(crate::compose::fallback_chain::_choose(&[v_pool.clone(), { let o161 = v_memory.clone(); if rt::truthy(&o161) { o161 } else { V::dict(rt::Dict::default()) } }, v_last.clone(), V::None])?);
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_repeat, rt::import_from(crate::memory::ID, "repeat")?);
    rt::gset(n::G_there_is_a_chat, rt::import_from(crate::memory::ID, "there_is_a_chat")?);
    rt::gset(n::G_FIRST_LINE_REPLIES, rt::import_from(crate::memory::warmth::ID, "FIRST_LINE_REPLIES")?);
    rt::gset(n::G_SUBJECT, rt::k(K + 29 /* (?:i|we|ive|i've|weve|we've|i have|we have|i had|we had) */).clone());
    rt::gset(n::G_ALREADY, rt::pattern(&rt::add(&rt::add(rt::k(K + 30), &rt::g_checked(n::G_SUBJECT, "SUBJECT")?)?, rt::k(K + 31 /* \\W+)?already\\W+(\\w+) */))?, &V::Int(2))?);
    rt::gset(n::G_DID, rt::pattern(rt::k(K + 32), &V::Int(2))?);
    rt::gset(n::G_DID_STEPS, rt::b(B::frozenset, &[rt::split(rt::k(K + 33))?], &[])?);
    rt::gset(n::G_DID_TAIL, rt::b(B::frozenset, &[rt::split(rt::k(K + 34))?], &[])?);
    rt::gset(n::G__the_step_after_did, rt::def(&SIG__the_step_after_did, vec![], self::_the_step_after_did));
    rt::gset(n::G_TRAILING, rt::pattern(rt::k(K + 35), &V::Int(2))?);
    rt::gset(n::G_PAST, rt::b(B::frozenset, &[rt::split(rt::k(K + 36))?], &[])?);
    rt::gset(n::G_CONTACT, rt::b(B::frozenset, &[rt::split(rt::k(K + 37))?], &[])?);
    rt::gset(n::G_NOBODY_TO_ANSWER, rt::b(B::frozenset, &[rt::split(rt::k(K + 38))?], &[])?);
    rt::gset(n::G_AN_APOLOGY, rt::pattern(rt::k(K + 39 /* \\b(?:sorry|apolog\\w*)\\b */), &V::Int(2))?);
    rt::gset(n::G_REPAIRED, rt::b(B::frozenset, &[rt::split(rt::k(K + 40))?], &[])?);
    rt::gset(n::G_CHANGED, rt::b(B::frozenset, &[rt::split(rt::k(K + 41))?], &[])?);
    rt::gset(n::G_CHANGED_OF_A_THING, rt::b(B::frozenset, &[rt::k(K + 42).clone()], &[])?);
    rt::gset(n::G_A_LIFE_OBJECT, rt::b(B::frozenset, &[rt::split(rt::k(K + 43))?], &[])?);
    rt::gset(n::G_CHANGED_NOTHING_BROKEN, rt::b(B::frozenset, &[rt::split(rt::k(K + 44))?], &[])?);
    rt::gset(n::G_ASKING, rt::pattern(rt::k(K + 45), &V::Int(2))?);
    rt::gset(n::G_TO_THE_BOT, rt::pattern(rt::k(K + 46 /* \\b(?:you|u|your|yours|youse)\\b */), &V::Int(2))?);
    rt::gset(n::G_MOST_WORDS, V::Int(9));
    rt::gset(n::G_SAID_TO_ME, rt::b(B::frozenset, &[rt::k(K + 47).clone()], &[])?);
    rt::gset(n::G_HARD, rt::pattern(rt::k(K + 48), &V::Int(2))?);
    rt::gset(n::G_CONTACT_REPLIES, rt::k(K + 49).clone());
    rt::gset(n::G_OVER_REPLIES, rt::k(K + 50).clone());
    rt::gset(n::G_OVER_A_JOB_DONE, rt::b(B::frozenset, &[rt::k(K + 51).clone()], &[])?);
    rt::gset(n::G_OVER_NAMED_REPLIES, rt::k(K + 52).clone());
    rt::gset(n::G_OVER_NAMED_JOB_REPLIES, rt::k(K + 53).clone());
    rt::gset(n::G_REPAIRED_REPLIES, rt::k(K + 54).clone());
    rt::gset(n::G_CHANGED_REPLIES, rt::k(K + 55).clone());
    rt::gset(n::G_REPORT_REPLIES, rt::k(K + 56).clone());
    rt::gset(n::G_SETTLED_REPLIES, rt::k(K + 57).clone());
    rt::gset(n::G__a_crisis_line_said, rt::def(&SIG__a_crisis_line_said, vec![], self::_a_crisis_line_said));
    rt::gset(n::G__a_hard_thread, rt::def(&SIG__a_hard_thread, vec![], self::_a_hard_thread));
    rt::gset(n::G_FINISHED_ACT, rt::pattern(rt::k(K + 58), &V::Int(2))?);
    rt::gset(n::G_FINISHED_ITSELF, rt::pattern(rt::k(K + 59), &V::Int(2))?);
    rt::gset(n::G_BARE_DONE, rt::pattern(rt::k(K + 60), &V::Int(2))?);
    rt::gset(n::G_DONE_THAT, rt::pattern(rt::k(K + 61), &V::Int(2))?);
    rt::gset(n::G_FINISHED_STEPS, rt::b(B::frozenset, &[rt::split(rt::k(K + 62))?], &[])?);
    rt::gset(n::G_SETTLED, rt::b(B::frozenset, &[rt::split(rt::k(K + 63))?], &[])?);
    rt::gset(n::G_BARE_COMPLETION, rt::b(B::frozenset, &[rt::k(K + 64).clone()], &[])?);
    rt::gset(n::G__the_step, rt::def(&SIG__the_step, vec![], self::_the_step));
    rt::gset(n::G_MORE_PADDING, rt::bit_or(&rt::g_checked(n::G_DID_TAIL, "DID_TAIL")?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 65))?], &[])?)?);
    rt::gset(n::G_KEPT_UP, rt::pattern(rt::k(K + 66), &V::Int(2))?);
    rt::gset(n::G__nothing_more, rt::def(&SIG__nothing_more, vec![], self::_nothing_more));
    rt::gset(n::G__a_job_with_an_end, rt::def(&SIG__a_job_with_an_end, vec![], self::_a_job_with_an_end));
    rt::gset(n::G__the_finished_step, rt::def(&SIG__the_finished_step, vec![V::Undef, V::None], self::_the_finished_step));
    rt::gset(n::G_TELLING, rt::b(B::frozenset, &[rt::k(K + 67).clone()], &[])?);
    rt::gset(n::G_APOLOGY_STEP, rt::k(K + 68 /* apologise */).clone());
    rt::gset(n::G_APOLOGY, rt::pattern(rt::k(K + 69 /* \\b(?:apolog\\w*|sorry)\\b */), &V::Int(0))?);
    rt::gset(n::G_the_step_they_took, rt::def(&SIG_the_step_they_took, vec![V::Undef, V::None], self::the_step_they_took));
    rt::gset(n::G_POINTS_AT, rt::b(B::frozenset, &[rt::split(rt::k(K + 70))?], &[])?);
    rt::gset(n::G_IRREGULAR, rt::k(K + 71).clone());
    rt::gset(n::G_A_STEP_TAKEN, rt::sub(&rt::b(B::frozenset, &[rt::g_checked(n::G_IRREGULAR, "IRREGULAR")?], &[])?, &rt::b(B::frozenset, &[rt::k(K + 72).clone()], &[])?)?);
    rt::gset(n::G_SAME_AS_PRESENT, rt::freeze({ let mut t162 = rt::Set::default();
    for x163 in rt::iter(&rt::method(&rt::g_checked(n::G_IRREGULAR, "IRREGULAR")?, "items", &[], &[])?)? {
    let u164 = rt::unpack(&x163, 2)?;
    let v_word = u164[0].clone();
    let v_now = u164[1].clone();
    if !rt::eq(&v_word, &v_now) { continue; }
    let y162 = v_word.clone();
    rt::set_put(&mut t162, y162)?;
    }
t162 }));
    rt::gset(n::G_AN_OUTCOME, rt::b(B::frozenset, &[rt::split(rt::k(K + 73 /* fixed mended repaired sorted done finished */))?], &[])?);
    rt::gset(n::G_OVER_WORD, rt::pattern(rt::k(K + 74), &V::Int(2))?);
    rt::gset(n::G_OVER_STATE, rt::pattern(rt::k(K + 75 /* \\b(?:is|are|was|were|'s|been|got|now|still|its|it's)\\b */), &V::Int(2))?);
    rt::gset(n::G_OVER_GOT, rt::b(B::frozenset, &[rt::k(K + 76).clone()], &[])?);
    rt::gset(n::G_OVER_PEOPLE, rt::b(B::frozenset, &[rt::split(rt::k(K + 77))?], &[])?);
    rt::gset(n::G__NEGATION_STEM, rt::k(K + 78).clone());
    rt::gset(n::G_OVER_NOT, rt::pattern(&rt::add(&rt::add(rt::k(K + 79), &rt::g_checked(n::G__NEGATION_STEM, "_NEGATION_STEM")?)?, rt::k(K + 80 /* n'?t\\b */))?, &V::Int(2))?);
    rt::gset(n::G_OVER_ADJECTIVE, rt::b(B::frozenset, &[rt::split(rt::k(K + 81))?], &[])?);
    rt::gset(n::G_OVER_NOT_A_THING_NAMED, rt::b(B::frozenset, &[rt::split(rt::k(K + 82))?], &[])?);
    rt::gset(n::G_OVER_A_MEAL, rt::b(B::frozenset, &[rt::split(rt::k(K + 83))?], &[])?);
    rt::gset(n::G_OVER_STYLED, rt::b(B::frozenset, &[rt::split(rt::k(K + 84))?], &[])?);
    rt::gset(n::G_OVER_LEAD, rt::b(B::frozenset, &[rt::split(rt::k(K + 85))?], &[])?);
    rt::gset(n::G_OVER_NO_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 86))?], &[])?);
    rt::gset(n::G_OVER_BETWEEN, rt::b(B::frozenset, &[rt::split(rt::k(K + 87))?], &[])?);
    rt::gset(n::G_OVER_STOP, rt::b(B::frozenset, &[rt::split(rt::k(K + 88))?], &[])?);
    rt::gset(n::G_NOT_A_THING_SAID_BACK, rt::pattern(rt::k(K + 89), &V::Int(2))?);
    rt::gset(n::G_OVER_NEVER_A_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 90))?], &[])?);
    rt::gset(n::G__the_thing_said, rt::def(&SIG__the_thing_said, vec![], self::_the_thing_said));
    rt::gset(n::G_the_thing_that_is_mended, rt::def(&SIG_the_thing_that_is_mended, vec![], self::the_thing_that_is_mended));
    rt::gset(n::G_OVER_ASKING, rt::pattern(rt::k(K + 91), &V::Int(2))?);
    rt::gset(n::G__CLAUSE_BREAK, rt::pattern(&rt::add(&rt::add(rt::k(K + 92 /* [,;:\\u2014\\u2013]|\\b(?: */), &rt::method(rt::k(K + 93 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_OVER_STOP, "OVER_STOP")?], &[])?], &[])?)?, rt::k(K + 94 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G__the_clause, rt::def(&SIG__the_clause, vec![], self::_the_clause));
    rt::gset(n::G__the_over_word, rt::def(&SIG__the_over_word, vec![], self::_the_over_word));
    rt::gset(n::G_the_trouble_is_over, rt::def(&SIG_the_trouble_is_over, vec![], self::the_trouble_is_over));
    rt::gset(n::G__gave_a_step, rt::def(&SIG__gave_a_step, vec![], self::_gave_a_step));
    rt::gset(n::G__the_opening_of, rt::def(&SIG__the_opening_of, vec![], self::_the_opening_of));
    rt::gset(n::G__says_the_step, rt::def(&SIG__says_the_step, vec![], self::_says_the_step));
    rt::gset(n::G_takes_as_it_comes, rt::def(&SIG_takes_as_it_comes, vec![], self::takes_as_it_comes));
    rt::gset(n::G_STEPS_LEADS, rt::k(K + 95).clone());
    rt::gset(n::G_NOT_A_THING_WORD, rt::b(B::frozenset, &[rt::split(rt::k(K + 96))?], &[])?);
    rt::gset(n::G_REPORT_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 97))?], &[])?);
    rt::gset(n::G_MOST_STEPS, V::Int(4));
    rt::gset(n::G_NOT_A_STEP_START, rt::b(B::frozenset, &[rt::split(rt::k(K + 98))?], &[])?);
    rt::gset(n::G_CONDITION_START, rt::pattern(rt::k(K + 99 /* ^(?:if|when|once|should)\\b */), &V::Int(2))?);
    rt::gset(n::G_SAYS_APOLOGY, rt::pattern(rt::k(K + 100), &V::Int(0))?);
    rt::gset(n::G__the_steps_after, rt::def(&SIG__the_steps_after, vec![V::Undef, V::Undef, rt::k(K + 2 /*  */).clone()], self::_the_steps_after));
    rt::gset(n::G__the_instruction_of, rt::def(&SIG__the_instruction_of, vec![], self::_the_instruction_of));
    rt::gset(n::G__with_steps, rt::def(&SIG__with_steps, vec![], self::_with_steps));
    rt::gset(n::G__the_last_answer, rt::def(&SIG__the_last_answer, vec![], self::_the_last_answer));
    rt::gset(n::G_tells_them_the_step_again, rt::def(&SIG_tells_them_the_step_again, vec![], self::tells_them_the_step_again));
    rt::gset(n::G__of_a_thing, rt::def(&SIG__of_a_thing, vec![], self::_of_a_thing));
    rt::gset(n::G__only_finished, rt::def(&SIG__only_finished, vec![], self::_only_finished));
    rt::gset(n::G__the_part_after, rt::def(&SIG__the_part_after, vec![], self::_the_part_after));
    rt::gset(n::G_after_the_step_handed_back, rt::def(&SIG_after_the_step_handed_back, vec![], self::after_the_step_handed_back));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![], self::reply_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
