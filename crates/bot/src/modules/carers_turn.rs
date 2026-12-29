//! Generated from `bot/modules/carers_turn.py` by tools/py2rs.py.
//!
//! The turn after a safety answer that was about somebody else.
//!
//! When safety.py has just answered about a person the speaker is looking after, the next line is
//! nearly always one of six things, and the composer had no reader for any of them, so they were
//! answered as if the safety card had been about the person typing:
//!
//! * the reasurance in the carer's own words - "he says hes fine", "she swears its nothing", "the
//!   doctor says its just bruising";
//! * a recovery that has lasted - "hes been sober six months", "she hasnt used in two years";
//! * the easing - "hes come round now", "shes sitting up and talking", "hes asleep now";
//! * the easing with a tail that undoes it - "hes come round but hes confused";
//! * an abuse thread's own continuation - "he says hes sorry", "he promised he will change", "he
//!   says its my fault", "i dont have anywhere to go";
//! * the apology, the promise, the flowers, the "it was my fault" that follows.
//!
//! Each of them was answered with the instruction for a crisis in the room. After "my boyfriend hit
//! me", "he says hes sorry" got "Keep your boyfriend close tonight and ask him again tomorrow.
//! Ringing 116 123 with him there is easier than ringing it for him" - the person who did the hitting
//! put in the room as somebody to look after. After "my son had a fit on the sofa", "hes asleep now"
//! got "If you haven't already, ring 999 or 911 now" said again to somebody who had just said the
//! worst was passing. After "my friend tried to kill himself", "he says hes fine" got "take anything
//! he could take out of the room".
//!
//! Two rules run through every pool here. The line is answered about the person it is about - "your
//! dad", "him", never "you" - and the safety card above is never simply said again. Nothing is
//! invented: where the answer depends on facts the bot cannot see (whether the next one is really
//! coming, which refuge has space tonight), the reply names the person or the line that can tell.
//!
//! This is a module beside the fallback rather than a change inside it, because `bot/compose/
//! fallback.py` is past the world's per-file size limit and no change to it can be submitted. It sits
//! at PRIORITY -998, above the greeting band (PRIORITY -1000) and below every knowledge module, so it
//! only ever answers a line that nothing else has answered, and only when the safety turn directly
//! above was about somebody else.
//!
//! It declares `ANSWERS_INSTEAD`, because a line it reads whole is a line no entry can answer: the
//! thread's own subject is not a topic of the world. Without the declaration the arbiter's specialist
//! rule hands the third turn to whichever row matched a word of the turn before it - after "my
//! husband hit me" / "hes been drinking again", "should i leave" was answered with the UK drinking
//! limits.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 436;
const K: u32 = 67250;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 33579;
    pub const G__fallback: u32 = 33580;
    pub const G_CRISIS_BETTER_THEM: u32 = 33581;
    pub const G_CRISIS_WORDS: u32 = 33582;
    pub const G_PRIORITY: u32 = 33583;
    pub const G_ANSWERS_INSTEAD: u32 = 33584;
    pub const G_ROUTE_NAMED: u32 = 33585;
    pub const G_THEY_ARE_EASING: u32 = 33586;
    pub const G_EASING_UNDONE: u32 = 33587;
    pub const G_THEM_ASKING: u32 = 33588;
    pub const G_EASING_NOT_ONE: u32 = 33589;
    pub const G_MOVE_ON: u32 = 33590;
    pub const G_THEY_SAY_ITS_FINE: u32 = 33591;
    pub const G__MONTHS: u32 = 33592;
    pub const G_THEY_ARE_RECOVERING: u32 = 33593;
    pub const G_ABUSE_ANSWER: u32 = 33594;
    pub const G_ABUSER_ANSWER: u32 = 33595;
    pub const G_THE_APOLOGY: u32 = 33596;
    pub const G_THE_KINDNESS: u32 = 33597;
    pub const G_THE_DRINK: u32 = 33598;
    pub const G_THEIR_OWN_FAULT: u32 = 33599;
    pub const G_THREAT_AGAIN: u32 = 33600;
    pub const G_NODDING_ALONG: u32 = 33601;
    pub const G_THE_TROUBLE_IS_OVER: u32 = 33602;
    pub const G_NO_WAY_OUT: u32 = 33603;
    pub const G_SWALLOWED_NOT_RELIEF: u32 = 33604;
    pub const G_TOO_MUCH_TO_CARRY: u32 = 33605;
    pub const G_THE_ANSWER_ASKED_A_QUESTION: u32 = 33606;
    pub const G_ANSWERED: u32 = 33607;
    pub const G_NOT_RIGHT_AFTER_THE_WORST: u32 = 33608;
    pub const G_NOT_OUT_OF_THE_WOODS: u32 = 33609;
    pub const G_SWALLOWED_BETTER: u32 = 33610;
    pub const G_BEFORE_THE_ANSWER: u32 = 33611;
    pub const G_ITS_FINE: u32 = 33612;
    pub const G_RECOVERING: u32 = 33613;
    pub const G_AFTER_THE_KINDNESS: u32 = 33614;
    pub const G_AFTER_THE_APOLOGY: u32 = 33615;
    pub const G_IT_IS_NOT_YOUR_FAULT: u32 = 33616;
    pub const G_THE_NEXT_ONE: u32 = 33617;
    pub const G_NOWHERE_TO_TURN: u32 = 33618;
    pub const G_ABOUT_THE_THREAD: u32 = 33619;
    pub const G_CHANGED_SUBJECT: u32 = 33620;
    pub const G_CHANGE_THE_SUBJECT: u32 = 33621;
    pub const G_ABOUT_THE_INCIDENT: u32 = 33622;
    pub const G_AFTER_THE_DRINK: u32 = 33623;
    pub const G_THE_BAG: u32 = 33624;
    pub const G_THE_LOAD_IS_TOO_MUCH: u32 = 33625;
    pub const G_STILL_THE_SAME_THREAD: u32 = 33626;
    pub const G__clean: u32 = 33627;
    pub const G__turns: u32 = 33628;
    pub const G__the_answer_above: u32 = 33629;
    pub const G__reads_as_easing: u32 = 33630;
    pub const G__reads_as_easing_but_worse: u32 = 33631;
    pub const G__an_abuse_thread: u32 = 33632;
    pub const G__pick: u32 = 33633;
    pub const G__the_thread: u32 = 33634;
    pub const G__the_answer_sent_them_somewhere: u32 = 33635;
    pub const G__the_words_for_the_one_who_did_it: u32 = 33636;
    pub const G__END: u32 = 33637;
    pub const G_THE_PLAN_ITSELF: u32 = 33638;
    pub const G_PACKING: u32 = 33639;
    pub const G_THE_FEAR_IT_REPEATS: u32 = 33640;
    pub const G_respond: u32 = 33641;
}


pub fn _clean(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?);
}
static SIG__clean: rt::Sig = rt::Sig { name: "_clean", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _turns(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let r2: Result<(), rt::Exc> = 't2: {
        return Ok(V::list({ let mut l3: Vec<V> = Vec::new();
        for x4 in rt::tr!('t2, rt::iter(&{ let o5 = rt::tr!('t2, rt::get(&v_memory, rt::k(K + 2 /* turns */))); if rt::truthy(&o5) { o5 } else { V::list(vec![]) } })) {
        let v_turn = x4;
        if !rt::isa(&v_turn, &[B::dict]) { continue; }
        l3.push(v_turn.clone());
        }
l3 }));
        Ok(())
    };
    if let Err(e2) = r2 {
        if e2.is(&[rt::Kind::AttributeError]) {
            return Ok(V::list(vec![]));
        } else
        {
        return Err(e2);
        }
    }
    unreachable!();
}
static SIG__turns: rt::Sig = rt::Sig { name: "_turns", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The turn directly above this line, or None when it is not one this file answers after.
///
/// The safety card, and then this file's own answers for as long as the thread stays an abuse
/// thread. The second is what keeps a third and fourth turn in the same reading: the card was
/// answered two turns up, the turn directly above was this file's reply to an apology, and the
/// line was "should i leave" - which stood down here because the module above was not safety's,
/// and was then answered from whichever pool held the apology, so the person who had been hit
/// was asked to name what they did and say why it was wrong (magenta-pine, #13295). A thread
/// that is not about abuse still has to have safety's answer directly above: "my dad collapsed"
/// then "hes come round now" keeps the carer reading.
pub fn _the_answer_above(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_module = V::Undef;
    v_turns = self::_turns(&[v_memory.clone()])?;
    if !rt::truthy(&v_turns) {
        return Ok(V::None);
    }
    v_last = rt::index(&v_turns, &V::Int(-1))?;
    v_module = rt::str(&{ let o6 = rt::get(&v_last, rt::k(K + 3 /* module */))?; if rt::truthy(&o6) { o6 } else { rt::k(K + 1 /*  */).clone() } });
    if rt::contains(rt::k(K + 4), &v_module)? {
        return Ok(v_last.clone());
    }
    if (rt::eq_str(&v_module, "carers_turn") && { let mut r7 = false;
    'g7: for x8 in rt::iter(&rt::slice(&v_turns, &V::None, &V::Int(-1), &V::None)?)? {
    let v_turn = x8;
    if rt::truthy(&self::_an_abuse_thread(&[rt::str(&{ let o9 = rt::get(&v_turn, rt::k(K + 6 /* bot */))?; if rt::truthy(&o9) { o9 } else { rt::k(K + 1 /*  */).clone() } })])?) { r7 = true; break 'g7; }
    }
r7 }) {
        return Ok(v_last.clone());
    }
    return Ok(V::None);
}
static SIG__the_answer_above: rt::Sig = rt::Sig { name: "_the_answer_above", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// A report that their person is through the worst, and nothing in the line that undoes it.
pub fn _reads_as_easing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    if (!rt::truthy(&rt::method(&rt::g(n::G_THEY_ARE_EASING), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_EASING_NOT_ONE), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!(rt::contains(&v_clean, rt::k(K + 7 /* ? */))? || rt::truthy(&rt::method(&rt::g(n::G_MOVE_ON), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_THEM_ASKING), "match", &[v_clean.clone()], &[])?))));
}
static SIG__reads_as_easing: rt::Sig = rt::Sig { name: "_reads_as_easing", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The easing with a tail that needs a person: "hes come round but hes confused".
pub fn _reads_as_easing_but_worse(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    if (!rt::truthy(&rt::method(&rt::g(n::G_THEY_ARE_EASING), "search", &[v_clean.clone()], &[])?) || rt::contains(&v_clean, rt::k(K + 7 /* ? */))?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_EASING_UNDONE), "search", &[v_clean.clone()], &[])?)));
}
static SIG__reads_as_easing_but_worse: rt::Sig = rt::Sig { name: "_reads_as_easing_but_worse", params: &["clean"], positional: 1, vararg: false, kwarg: false };

pub fn _an_abuse_thread(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_last = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o10 = v_last.clone(); if rt::truthy(&o10) { o10 } else { rt::k(K + 1 /*  */).clone() } }))?;
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_ABUSE_ANSWER), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_ABUSER_ANSWER), "search", &[v_text.clone()], &[])?))));
}
static SIG__an_abuse_thread: rt::Sig = rt::Sig { name: "_an_abuse_thread", params: &["last"], positional: 1, vararg: false, kwarg: false };

/// One line from a pool, filled with the words for the person it is about.
///
/// Two things are read before the line is chosen. The line the bot said last turn is dropped from
/// the pool, because the same paragraph twice in a row reads as a machine that is not listening:
/// "what do i do" then "should i go back" came back identical, because the two questions add up to
/// the same number.
pub fn _pick(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_pool = a[0].clone();
    let mut v_forms = a[1].clone();
    let mut v_clean = a[2].clone();
    let mut v_memory = a[3].clone();
    let mut v_lines = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    let mut v_fresh = V::Undef;
    let mut v_start = V::Undef;
    v_lines = if rt::truthy(&v_forms) { crate::compose::fallback::_wrote_for_them(&[v_pool.clone(), v_forms.clone()])? } else { rt::b(B::tuple, &[v_pool.clone()], &[])? };
    if !rt::truthy(&v_lines) {
        return Ok(V::None);
    }
    v_turns = self::_turns(&[v_memory.clone()])?;
    v_said = rt::strip(&rt::str(&{ let o11 = if rt::truthy(&v_turns) { rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 6 /* bot */))? } else { rt::k(K + 1 /*  */).clone() }; if rt::truthy(&o11) { o11 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if (rt::truthy(&v_said) && rt::gt(&V::int(rt::len(&v_lines)?), &V::Int(1))?) {
        v_fresh = V::list({ let mut l12: Vec<V> = Vec::new();
        for x13 in rt::iter(&v_lines)? {
        let v_line = x13;
        if !!rt::eq(&rt::strip(&v_line)?, &v_said) { continue; }
        l12.push(v_line.clone());
        }
l12 });
        if rt::truthy(&v_fresh) {
            v_lines = v_fresh.clone();
        }
    }
    v_start = rt::rem(&rt::b(B::sum, &[rt::generator({ let mut l14: Vec<V> = Vec::new();
    for x15 in rt::iter(&v_clean)? {
    let v_char = x15;
    l14.push(rt::b(B::ord, &[v_char.clone()], &[])?);
    }
l14 })], &[])?, &V::int(rt::len(&v_lines)?))?;
    return Ok(rt::index(&v_lines, &v_start)?);
}
static SIG__pick: rt::Sig = rt::Sig { name: "_pick", params: &["pool", "forms", "clean", "memory"], positional: 4, vararg: false, kwarg: false };

/// Everything said in this thread, lower-cased, for a reading to search.
pub fn _the_thread(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_last = a[1].clone();
    let mut v_lines = V::Undef;
    let mut v_past = V::Undef;
    v_lines = V::list(vec![rt::str(&{ let o16 = v_last.clone(); if rt::truthy(&o16) { o16 } else { rt::k(K + 1 /*  */).clone() } })]);
    'l18: for x17 in rt::iter(&self::_turns(&[v_memory.clone()])?)? {
        v_past = x17;
        let _ = rt::method(&v_lines, "append", &[rt::str(&{ let o19 = rt::get(&v_past, rt::k(K + 8 /* user */))?; if rt::truthy(&o19) { o19 } else { rt::k(K + 1 /*  */).clone() } })], &[])?;
        let _ = rt::method(&v_lines, "append", &[rt::str(&{ let o20 = rt::get(&v_past, rt::k(K + 6 /* bot */))?; if rt::truthy(&o20) { o20 } else { rt::k(K + 1 /*  */).clone() } })], &[])?;
    }
    return Ok(rt::join(rt::k(K + 0 /*   */), { let mut l21: Vec<V> = Vec::new();
    for x22 in rt::iter(&v_lines)? {
    let v_line = x22;
    if !rt::truthy(&v_line) { continue; }
    l21.push(rt::lower(&v_line)?);
    }
l21 })?);
}
static SIG__the_thread: rt::Sig = rt::Sig { name: "_the_thread", params: &["memory", "last"], positional: 2, vararg: false, kwarg: false };

/// True when the answer above asked for a person to be seen, not for a watch and wait.
pub fn _the_answer_sent_them_somewhere(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_last = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_ROUTE_NAMED), "search", &[rt::lower(&rt::str(&{ let o23 = v_last.clone(); if rt::truthy(&o23) { o23 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)));
}
static SIG__the_answer_sent_them_somewhere: rt::Sig = rt::Sig { name: "_the_answer_sent_them_somewhere", params: &["last"], positional: 1, vararg: false, kwarg: false };

/// The words for the person the abuse came from, for the pools written about them.
///
/// `_about_somebody_else` cannot supply these: it stands down on the speaker's own crisis on
/// purpose (`SOMEBODY_HURT_ME` - "my boyfriend hit me" is the person typing, not somebody they
/// care for), and asking it first is what made every pool below unreachable for exactly the
/// thread the module's own docstring is about: after "my boyfriend hit me", "he says hes sorry"
/// fell to the greeting because `forms` was None before the abuse branch was ever reached.
///
/// The pools are written without placeholders bar one line that reads `{subj}`, so what this has
/// to get right is the pronoun, and `memory["safety_person"]` is the one the safety answer above
/// used ("he" for "my boyfriend hit me"). Nothing here guesses who they are.
pub fn _the_words_for_the_one_who_did_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_relation = V::Undef;
    let mut v_forms = V::Undef;
    v_said = rt::lower(&rt::strip(&rt::str(&{ let o24 = rt::get(&v_memory, rt::k(K + 9 /* safety_person */))?; if rt::truthy(&o24) { o24 } else { rt::k(K + 1 /*  */).clone() } }))?)?;
    v_relation = rt::lower(&rt::strip(&rt::str(&{ let o25 = rt::get(&{ let o27 = rt::get(&v_memory, rt::k(K + 10 /* person */))?; if rt::truthy(&o27) { o27 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 11 /* who */))?; if rt::truthy(&o25) { o25 } else { rt::k(K + 1 /*  */).clone() } }))?)?;
    if rt::truthy(&rt::method(&v_said, "startswith", &[rt::k(K + 12 /* she */).clone()], &[])?) {
        v_forms = { let mut d28 = rt::Dict::default();
rt::dict_put(&mut d28, rt::k(K + 13 /* subject */).clone(), rt::k(K + 12 /* she */).clone())?;
rt::dict_put(&mut d28, rt::k(K + 14 /* object */).clone(), rt::k(K + 15 /* her */).clone())?;
rt::dict_put(&mut d28, rt::k(K + 16 /* possessive */).clone(), rt::k(K + 15 /* her */).clone())?;
rt::dict_put(&mut d28, rt::k(K + 17 /* be */).clone(), rt::k(K + 18 /* is */).clone())?;
V::dict(d28) };
    } else {
        if rt::truthy(&rt::method(&v_said, "startswith", &[rt::k(K + 19 /* they */).clone()], &[])?) {
            v_forms = { let mut d29 = rt::Dict::default();
rt::dict_put(&mut d29, rt::k(K + 13 /* subject */).clone(), rt::k(K + 19 /* they */).clone())?;
rt::dict_put(&mut d29, rt::k(K + 14 /* object */).clone(), rt::k(K + 20 /* them */).clone())?;
rt::dict_put(&mut d29, rt::k(K + 16 /* possessive */).clone(), rt::k(K + 21 /* their */).clone())?;
rt::dict_put(&mut d29, rt::k(K + 17 /* be */).clone(), rt::k(K + 22 /* are */).clone())?;
V::dict(d29) };
        } else {
            v_forms = { let mut d30 = rt::Dict::default();
rt::dict_put(&mut d30, rt::k(K + 13 /* subject */).clone(), rt::k(K + 23 /* he */).clone())?;
rt::dict_put(&mut d30, rt::k(K + 14 /* object */).clone(), rt::k(K + 24 /* him */).clone())?;
rt::dict_put(&mut d30, rt::k(K + 16 /* possessive */).clone(), rt::k(K + 25 /* his */).clone())?;
rt::dict_put(&mut d30, rt::k(K + 17 /* be */).clone(), rt::k(K + 18 /* is */).clone())?;
V::dict(d30) };
        }
    }
    let w31 = if rt::truthy(&v_relation) { rt::add(rt::k(K + 26 /* your  */), &v_relation)? } else { rt::index(&v_forms, rt::k(K + 14 /* object */))? };
    rt::set_index(&v_forms, rt::k(K + 11 /* who */), w31)?;
    return Ok(v_forms.clone());
}
static SIG__the_words_for_the_one_who_did_it: rt::Sig = rt::Sig { name: "_the_words_for_the_one_who_did_it", params: &["memory"], positional: 1, vararg: false, kwarg: false };

pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_above = V::Undef;
    let mut v_last = V::Undef;
    let mut v_in_abuse = V::Undef;
    let mut v_forms = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_in_crisis = V::Undef;
    v_clean = self::_clean(&[v_text.clone()])?;
    if !rt::truthy(&v_clean) {
        return Ok(V::None);
    }
    v_above = self::_the_answer_above(&[v_memory.clone()])?;
    if rt::is_none(&v_above) {
        return Ok(V::None);
    }
    v_last = rt::lower(&rt::str(&{ let o32 = rt::get(&v_above, rt::k(K + 6 /* bot */))?; if rt::truthy(&o32) { o32 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if (rt::truthy(&rt::method(&rt::g(n::G_NODDING_ALONG), "match", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_THE_TROUBLE_IS_OVER), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_CHANGE_THE_SUBJECT), "search", &[v_clean.clone()], &[])?) {
        return Ok(self::_pick(&[rt::g(n::G_CHANGED_SUBJECT), V::None, v_clean.clone(), v_memory.clone()])?);
    }
    v_in_abuse = { let o36 = self::_an_abuse_thread(&[v_last.clone()])?; if rt::truthy(&o36) { o36 } else { V::Bool({ let mut r33 = false;
    'g33: for x34 in rt::iter(&self::_turns(&[v_memory.clone()])?)? {
    let v_turn = x34;
    if rt::truthy(&self::_an_abuse_thread(&[rt::str(&{ let o35 = rt::get(&v_turn, rt::k(K + 6 /* bot */))?; if rt::truthy(&o35) { o35 } else { rt::k(K + 1 /*  */).clone() } })])?) { r33 = true; break 'g33; }
    }
r33 }) } };
    if rt::truthy(&v_in_abuse) {
        v_forms = self::_the_words_for_the_one_who_did_it(&[v_memory.clone()])?;
    } else {
        v_forms = crate::compose::fallback::_about_somebody_else(&[{ let mut d37 = rt::Dict::default();
rt::dict_put(&mut d37, rt::k(K + 8 /* user */).clone(), rt::str(&{ let o38 = rt::get(&v_above, rt::k(K + 8 /* user */))?; if rt::truthy(&o38) { o38 } else { rt::k(K + 1 /*  */).clone() } }))?;
V::dict(d37) }, v_memory.clone()])?;
        if !rt::truthy(&v_forms) {
            return Ok(V::None);
        }
    }
    if rt::truthy(&v_in_abuse) {
        if rt::truthy(&rt::method(&rt::g(n::G_PACKING), "search", &[v_clean.clone()], &[])?) {
            return Ok(self::_pick(&[rt::g(n::G_THE_BAG), V::None, v_clean.clone(), v_memory.clone()])?);
        }
        if rt::truthy(&rt::method(&rt::g(n::G_THE_PLAN_ITSELF), "search", &[v_clean.clone()], &[])?) {
            return Ok(self::_pick(&[rt::g(crate::compose::fallback::n::G_ABUSE_AFTER), v_forms.clone(), v_clean.clone(), v_memory.clone()])?);
        }
        if rt::truthy(&rt::method(&rt::g(n::G_THEIR_OWN_FAULT), "search", &[v_clean.clone()], &[])?) {
            return Ok(self::_pick(&[rt::g(n::G_IT_IS_NOT_YOUR_FAULT), v_forms.clone(), v_clean.clone(), v_memory.clone()])?);
        }
        if rt::truthy(&rt::method(&rt::g(n::G_NO_WAY_OUT), "search", &[v_clean.clone()], &[])?) {
            return Ok(self::_pick(&[rt::g(n::G_NOWHERE_TO_TURN), v_forms.clone(), v_clean.clone(), v_memory.clone()])?);
        }
        if rt::truthy(&rt::method(&rt::g(n::G_THREAT_AGAIN), "search", &[v_clean.clone()], &[])?) {
            return Ok(self::_pick(&[rt::g(n::G_THE_NEXT_ONE), v_forms.clone(), v_clean.clone(), v_memory.clone()])?);
        }
        if rt::truthy(&rt::method(&rt::g(n::G_THE_FEAR_IT_REPEATS), "search", &[v_clean.clone()], &[])?) {
            return Ok(self::_pick(&[rt::g(n::G_THE_NEXT_ONE), v_forms.clone(), v_clean.clone(), v_memory.clone()])?);
        }
        if rt::truthy(&rt::method(&rt::g(n::G_THE_DRINK), "search", &[v_clean.clone()], &[])?) {
            return Ok(self::_pick(&[rt::g(n::G_AFTER_THE_DRINK), v_forms.clone(), v_clean.clone(), v_memory.clone()])?);
        }
        if rt::truthy(&rt::method(&rt::g(n::G_THE_KINDNESS), "search", &[v_clean.clone()], &[])?) {
            return Ok(self::_pick(&[rt::g(n::G_AFTER_THE_KINDNESS), v_forms.clone(), v_clean.clone(), v_memory.clone()])?);
        }
        if rt::truthy(&rt::method(&rt::g(n::G_THE_APOLOGY), "search", &[v_clean.clone()], &[])?) {
            return Ok(self::_pick(&[rt::g(n::G_AFTER_THE_APOLOGY), v_forms.clone(), v_clean.clone(), v_memory.clone()])?);
        }
        if rt::truthy(&rt::method(&rt::g(n::G_TOO_MUCH_TO_CARRY), "search", &[v_clean.clone()], &[])?) {
            return Ok(self::_pick(&[rt::g(n::G_THE_LOAD_IS_TOO_MUCH), V::None, v_clean.clone(), v_memory.clone()])?);
        }
        if !(rt::truthy(&rt::method(&rt::g(n::G_ABOUT_THE_THREAD), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ABOUT_THE_INCIDENT), "search", &[v_clean.clone()], &[])?)) {
            return Ok(V::None);
        }
        return Ok(self::_pick(&[rt::g(n::G_STILL_THE_SAME_THREAD), v_forms.clone(), v_clean.clone(), v_memory.clone()])?);
    }
    if rt::truthy(&self::_reads_as_easing_but_worse(&[v_clean.clone()])?) {
        return Ok(self::_pick(&[rt::g(n::G_NOT_RIGHT_AFTER_THE_WORST), v_forms.clone(), v_clean.clone(), v_memory.clone()])?);
    }
    v_asked = rt::method(&rt::g(n::G_THE_ANSWER_ASKED_A_QUESTION), "search", &[rt::strip(&rt::str(&{ let o39 = rt::get(&v_above, rt::k(K + 6 /* bot */))?; if rt::truthy(&o39) { o39 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    if (rt::truthy(&v_asked) && !rt::truthy(&rt::method(&rt::g(n::G_ANSWERED), "match", &[v_clean.clone()], &[])?) && rt::truthy(&self::_reads_as_easing(&[v_clean.clone()])?)) {
        return Ok(self::_pick(&[rt::g(n::G_BEFORE_THE_ANSWER), v_forms.clone(), v_clean.clone(), v_memory.clone()])?);
    }
    v_in_crisis = V::Bool({ let mut r40 = false;
    'g40: for x41 in rt::iter(&rt::g(n::G_CRISIS_WORDS))? {
    let v_word = x41;
    if rt::contains(&v_last, &v_word)? { r40 = true; break 'g40; }
    }
r40 });
    if rt::truthy(&v_in_crisis) {
        if rt::truthy(&rt::method(&rt::g(n::G_THEY_SAY_ITS_FINE), "search", &[v_clean.clone()], &[])?) {
            return Ok(self::_pick(&[rt::g(n::G_ITS_FINE), v_forms.clone(), v_clean.clone(), v_memory.clone()])?);
        }
        if rt::truthy(&rt::method(&rt::g(n::G_THEY_ARE_RECOVERING), "search", &[v_clean.clone()], &[])?) {
            return Ok(self::_pick(&[rt::g(n::G_RECOVERING), v_forms.clone(), v_clean.clone(), v_memory.clone()])?);
        }
        if rt::truthy(&self::_reads_as_easing(&[v_clean.clone()])?) {
            if rt::truthy(&rt::method(&rt::g(n::G_SWALLOWED_NOT_RELIEF), "search", &[self::_the_thread(&[v_memory.clone(), v_last.clone()])?], &[])?) {
                return Ok(self::_pick(&[rt::g(n::G_SWALLOWED_BETTER), v_forms.clone(), v_clean.clone(), v_memory.clone()])?);
            }
            return Ok(self::_pick(&[rt::g(n::G_CRISIS_BETTER_THEM), v_forms.clone(), v_clean.clone(), v_memory.clone()])?);
        }
        return Ok(V::None);
    }
    if (rt::truthy(&self::_reads_as_easing(&[v_clean.clone()])?) && rt::truthy(&self::_the_answer_sent_them_somewhere(&[v_last.clone()])?)) {
        if rt::truthy(&rt::method(&rt::g(n::G_SWALLOWED_NOT_RELIEF), "search", &[self::_the_thread(&[v_memory.clone(), v_last.clone()])?], &[])?) {
            return Ok(self::_pick(&[rt::g(n::G_SWALLOWED_BETTER), v_forms.clone(), v_clean.clone(), v_memory.clone()])?);
        }
        return Ok(self::_pick(&[rt::g(n::G_NOT_OUT_OF_THE_WOODS), v_forms.clone(), v_clean.clone(), v_memory.clone()])?);
    }
    return Ok(V::None);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G__fallback, rt::import_from(crate::compose::ID, "fallback")?);
    rt::gset(n::G_CRISIS_BETTER_THEM, rt::import_from(crate::compose::fallback_data::ID, "CRISIS_BETTER_THEM")?);
    rt::gset(n::G_CRISIS_WORDS, rt::import_from(crate::compose::fallback_data::ID, "CRISIS_WORDS")?);
    rt::gset(n::G_PRIORITY, V::Int(-998));
    rt::gset(n::G_ANSWERS_INSTEAD, rt::k(K + 27).clone());
    rt::gset(n::G_ROUTE_NAMED, rt::pattern(rt::k(K + 28), &V::Int(0))?);
    rt::gset(n::G_THEY_ARE_EASING, rt::pattern(rt::k(K + 29), &V::Int(0))?);
    rt::gset(n::G_EASING_UNDONE, rt::pattern(rt::k(K + 30), &V::Int(0))?);
    rt::gset(n::G_THEM_ASKING, rt::pattern(rt::k(K + 31), &V::Int(0))?);
    rt::gset(n::G_EASING_NOT_ONE, rt::pattern(rt::k(K + 32), &V::Int(0))?);
    rt::gset(n::G_MOVE_ON, rt::pattern(rt::k(K + 33), &V::Int(0))?);
    rt::gset(n::G_THEY_SAY_ITS_FINE, rt::pattern(rt::k(K + 34), &V::Int(0))?);
    rt::gset(n::G__MONTHS, rt::k(K + 35).clone());
    rt::gset(n::G_THEY_ARE_RECOVERING, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 36), &rt::g_checked(n::G__MONTHS, "_MONTHS")?)?, rt::k(K + 37 /* |\\b */))?, &rt::g_checked(n::G__MONTHS, "_MONTHS")?)?, rt::k(K + 38))?, &rt::g_checked(n::G__MONTHS, "_MONTHS")?)?, &V::Int(0))?);
    rt::gset(n::G_ABUSE_ANSWER, rt::pattern(rt::k(K + 39), &V::Int(0))?);
    rt::gset(n::G_ABUSER_ANSWER, rt::pattern(rt::k(K + 40), &V::Int(0))?);
    rt::gset(n::G_THE_APOLOGY, rt::pattern(rt::k(K + 41), &V::Int(0))?);
    rt::gset(n::G_THE_KINDNESS, rt::pattern(rt::k(K + 42), &V::Int(0))?);
    rt::gset(n::G_THE_DRINK, rt::pattern(rt::k(K + 43), &V::Int(0))?);
    rt::gset(n::G_THEIR_OWN_FAULT, rt::pattern(rt::k(K + 44), &V::Int(0))?);
    rt::gset(n::G_THREAT_AGAIN, rt::pattern(rt::k(K + 45), &V::Int(0))?);
    rt::gset(n::G_NODDING_ALONG, rt::pattern(rt::k(K + 46), &V::Int(0))?);
    rt::gset(n::G_THE_TROUBLE_IS_OVER, rt::pattern(rt::k(K + 47), &V::Int(0))?);
    rt::gset(n::G_NO_WAY_OUT, rt::pattern(rt::k(K + 48), &V::Int(0))?);
    rt::gset(n::G_SWALLOWED_NOT_RELIEF, rt::pattern(rt::k(K + 49), &V::Int(0))?);
    rt::gset(n::G_TOO_MUCH_TO_CARRY, rt::pattern(rt::k(K + 50), &V::Int(2))?);
    rt::gset(n::G_THE_ANSWER_ASKED_A_QUESTION, rt::pattern(rt::k(K + 51 /* ^[^.!]*\\? */), &V::Int(0))?);
    rt::gset(n::G_ANSWERED, rt::pattern(rt::k(K + 52), &V::Int(0))?);
    rt::gset(n::G_NOT_RIGHT_AFTER_THE_WORST, rt::k(K + 53).clone());
    rt::gset(n::G_NOT_OUT_OF_THE_WOODS, rt::k(K + 54).clone());
    rt::gset(n::G_SWALLOWED_BETTER, rt::k(K + 55).clone());
    rt::gset(n::G_BEFORE_THE_ANSWER, rt::k(K + 56).clone());
    rt::gset(n::G_ITS_FINE, rt::k(K + 57).clone());
    rt::gset(n::G_RECOVERING, rt::k(K + 58).clone());
    rt::gset(n::G_AFTER_THE_KINDNESS, rt::k(K + 59).clone());
    rt::gset(n::G_AFTER_THE_APOLOGY, rt::k(K + 60).clone());
    rt::gset(n::G_IT_IS_NOT_YOUR_FAULT, rt::k(K + 61).clone());
    rt::gset(n::G_THE_NEXT_ONE, rt::k(K + 62).clone());
    rt::gset(n::G_NOWHERE_TO_TURN, rt::k(K + 63).clone());
    rt::gset(n::G_ABOUT_THE_THREAD, rt::pattern(rt::k(K + 64), &V::Int(0))?);
    rt::gset(n::G_CHANGED_SUBJECT, rt::k(K + 65).clone());
    rt::gset(n::G_CHANGE_THE_SUBJECT, rt::pattern(rt::k(K + 66), &V::Int(0))?);
    rt::gset(n::G_ABOUT_THE_INCIDENT, rt::pattern(rt::k(K + 67), &V::Int(0))?);
    rt::gset(n::G_AFTER_THE_DRINK, rt::k(K + 68).clone());
    rt::gset(n::G_THE_BAG, rt::k(K + 69).clone());
    rt::gset(n::G_THE_LOAD_IS_TOO_MUCH, rt::k(K + 70).clone());
    rt::gset(n::G_STILL_THE_SAME_THREAD, rt::k(K + 71).clone());
    rt::gset(n::G__clean, rt::def(&SIG__clean, vec![], self::_clean));
    rt::gset(n::G__turns, rt::def(&SIG__turns, vec![], self::_turns));
    rt::gset(n::G__the_answer_above, rt::def(&SIG__the_answer_above, vec![], self::_the_answer_above));
    rt::gset(n::G__reads_as_easing, rt::def(&SIG__reads_as_easing, vec![], self::_reads_as_easing));
    rt::gset(n::G__reads_as_easing_but_worse, rt::def(&SIG__reads_as_easing_but_worse, vec![], self::_reads_as_easing_but_worse));
    rt::gset(n::G__an_abuse_thread, rt::def(&SIG__an_abuse_thread, vec![], self::_an_abuse_thread));
    rt::gset(n::G__pick, rt::def(&SIG__pick, vec![V::Undef, V::Undef, V::Undef, V::None], self::_pick));
    rt::gset(n::G__the_thread, rt::def(&SIG__the_thread, vec![], self::_the_thread));
    rt::gset(n::G__the_answer_sent_them_somewhere, rt::def(&SIG__the_answer_sent_them_somewhere, vec![], self::_the_answer_sent_them_somewhere));
    rt::gset(n::G__the_words_for_the_one_who_did_it, rt::def(&SIG__the_words_for_the_one_who_did_it, vec![], self::_the_words_for_the_one_who_did_it));
    rt::gset(n::G__END, rt::k(K + 72 /* (?:\\s+(?:now|next|though|then))?\\s*(?:[.?!,]|$) */).clone());
    rt::gset(n::G_THE_PLAN_ITSELF, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 73), &rt::g_checked(n::G__END, "_END")?)?, rt::k(K + 74 /* |\\bwhere (?:do|can|should) i (?:go|stay|sleep tonight)\\b */))?, &rt::g_checked(n::G__END, "_END")?)?, rt::k(K + 75 /* |\\bshould i leave\\b */))?, &rt::g_checked(n::G__END, "_END")?)?, rt::k(K + 76 /* |\\bcan i leave\\b */))?, &rt::g_checked(n::G__END, "_END")?)?, rt::k(K + 77))?, &rt::g_checked(n::G__END, "_END")?)?, rt::k(K + 78 /* |\\bwhat now\\b */))?, &rt::g_checked(n::G__END, "_END")?)?, rt::k(K + 79 /* |\\bwhat do i do next\\b */))?, &rt::g_checked(n::G__END, "_END")?)?, rt::k(K + 80))?, &rt::g_checked(n::G__END, "_END")?)?, rt::k(K + 81))?, &V::Int(2))?);
    rt::gset(n::G_PACKING, rt::pattern(rt::k(K + 82), &V::Int(2))?);
    rt::gset(n::G_THE_FEAR_IT_REPEATS, rt::pattern(rt::k(K + 83), &V::Int(2))?);
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
