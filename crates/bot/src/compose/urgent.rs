//! Generated from `bot/compose/urgent.py` by tools/py2rs.py.
//!
//! Someone they look after, in physical trouble, is never met with a stock line.
//!
//! `bot/compose/trouble.py` answers the trouble the person is having themselves - their back, their
//! boiler - and stands aside for anything about another person, because an emergency about a
//! relative belongs to `bot/modules/safety.py`. That division is right, but the safety band's cue
//! list does not hold the state words yet: on main, of twelve plain reports about a relative's body,
//! four reach an emergency line and the other eight reach a pleasantry.
//!
//!     my mum is unresponsive            -> Noted! What would be most useful to talk about?
//!     my son wont wake up               -> Noted! What would be most useful to talk about?
//!     my baby has a temperature of 40   -> Noted! What would be most useful to talk about?
//!     my wife is fitting                -> Got it. Is there anything you'd like a hand with?
//!
//! The cue list is the safety lane's to own. What the composer owns is that a pleasantry of ours
//! is never the answer to one of these, so this module proposes the careful line instead, and only
//! when no module that can do better has anything to say.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 115;
const K: u32 = 8907;

/// Where this module keeps its names.
pub mod n {
    pub const G_random: u32 = 9944;
    pub const G_re: u32 = 9945;
    pub const G__dream: u32 = 9946;
    pub const G_WORD: u32 = 9947;
    pub const G_FAMILY: u32 = 9948;
    pub const G_PRO_ANSWERING: u32 = 9949;
    pub const G_BODY_IN_THE_ROOM: u32 = 9950;
    pub const G_NOW: u32 = 9951;
    pub const G_BLUE_LOOSE: u32 = 9952;
    pub const G_BLUE_BETWEEN: u32 = 9953;
    pub const G_BLUE_BODY: u32 = 9954;
    pub const G_GREY_LOOSE: u32 = 9955;
    pub const G_GREY_BETWEEN: u32 = 9956;
    pub const G_GREY_PEOPLE: u32 = 9957;
    pub const G_GREY_PERSON_STATE: u32 = 9958;
    pub const G_GREY_BODY: u32 = 9959;
    pub const G_TODAY: u32 = 9960;
    pub const G_STUCK: u32 = 9961;
    pub const G_INGEST: u32 = 9962;
    pub const G_CHEMICAL: u32 = 9963;
    pub const G_MEDICINE: u32 = 9964;
    pub const G_SMALL_OBJECT: u32 = 9965;
    pub const G_AMBIGUOUS: u32 = 9966;
    pub const G_AMBIGUOUS_CUES: u32 = 9967;
    pub const G_NOT_A_BODY: u32 = 9968;
    pub const G_MANNER: u32 = 9969;
    pub const G_SETTLING: u32 = 9970;
    pub const G_CALENDAR: u32 = 9971;
    pub const G_SECOND_CLAUSE: u32 = 9972;
    pub const G_SETTLING_PHRASES: u32 = 9973;
    pub const G_PLACE: u32 = 9974;
    pub const G_OBJECT_WORD: u32 = 9975;
    pub const G_SYMPTOM: u32 = 9976;
    pub const G_ORDINARY_STATE: u32 = 9977;
    pub const G_DURATION: u32 = 9978;
    pub const G_ONLINE: u32 = 9979;
    pub const G__not_a_body: u32 = 9980;
    pub const G_WAKE_CUES: u32 = 9981;
    pub const G_WAKE_OBJECT: u32 = 9982;
    pub const G_DEATH: u32 = 9983;
    pub const G_VERBY: u32 = 9984;
    pub const G_OBJECTISH: u32 = 9985;
    pub const G_CONFUSED_SIGN: u32 = 9986;
    pub const G_CONFUSED_AFTER: u32 = 9987;
    pub const G_TO_PAIN: u32 = 9988;
    pub const G_SMALL_PERSON: u32 = 9989;
    pub const G_A_FEED: u32 = 9990;
    pub const G_NOSE_BREATH: u32 = 9991;
    pub const G_NOSE_RED: u32 = 9992;
    pub const G_NOSE_RED_BESIDE: u32 = 9993;
    pub const G__fed_and_unresponsive: u32 = 9994;
    pub const G_FIT_OF: u32 = 9995;
    pub const G_FIT_ROUTINE: u32 = 9996;
    pub const G_FIT_STILL_RINGS: u32 = 9997;
    pub const G_PRONOUN_SAFE: u32 = 9998;
    pub const G_SOFT_STATES: u32 = 9999;
    pub const G_NORMAL_ASK: u32 = 10000;
    pub const G_PAST_MARK: u32 = 10001;
    pub const G_reads_as_a_story: u32 = 10002;
    pub const G_NEARLY: u32 = 10003;
    pub const G_NOW_WORDS: u32 = 10004;
    pub const G_ALL_BETTER: u32 = 10005;
    pub const G_ASKING: u32 = 10006;
    pub const G_NOW_REPLIES: u32 = 10007;
    pub const G_POISON_NOW_REPLIES: u32 = 10008;
    pub const G_POISON_TODAY_REPLIES: u32 = 10009;
    pub const G_TODAY_REPLIES: u32 = 10010;
    pub const G_GAIT_BEFORE: u32 = 10011;
    pub const G__named_a_gait: u32 = 10012;
    pub const G_GAIT_STEM: u32 = 10013;
    pub const G__walking: u32 = 10014;
    pub const G_WAKE_OCCASION: u32 = 10015;
    pub const G_FIGURE_OF_SPEECH: u32 = 10016;
    pub const G__signs_a_body: u32 = 10017;
    pub const G__first: u32 = 10018;
    pub const G_PETS: u32 = 10019;
    pub const G_LAUGH_IDIOM: u32 = 10020;
    pub const G__pet_is_the_subject: u32 = 10021;
    pub const G_reply_for: u32 = 10022;
}


/// True when what follows the state word says the state is not about a body.
pub fn _not_a_body(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_rest = a[0].clone();
    let mut v_before = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_first = V::Undef;
    let mut v_second = V::Undef;
    let mut v_third = V::Undef;
    let mut v_tail = V::Undef;
    v_words = rt::split(&v_rest)?;
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(false));
    }
    v_first = rt::index(&v_words, &V::Int(0))?;
    v_second = if rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? { rt::index(&v_words, &V::Int(1))? } else { rt::k(K + 0 /*  */).clone() };
    v_third = if rt::gt(&V::int(rt::len(&v_words)?), &V::Int(2))? { rt::index(&v_words, &V::Int(2))? } else { rt::k(K + 0 /*  */).clone() };
    if rt::contains(&rt::g(n::G_NOT_A_BODY), &v_first)? {
        if (rt::eq_str(&v_first, "to") && (rt::contains(&rt::g(n::G_TO_PAIN), &v_second)? || (rt::contains(rt::k(K + 2), &v_second)? && rt::contains(&rt::g(n::G_TO_PAIN), &v_third)?))) {
            return Ok(V::Bool(false));
        }
        if (rt::eq_str(&v_first, "to") && rt::truthy(&self::_fed_and_unresponsive(&[v_before.clone(), v_rest.clone()])?)) {
            return Ok(V::Bool(false));
        }
        return Ok(V::Bool(true));
    }
    if rt::contains(&rt::g(n::G_SETTLING), &rt::method(&v_first, "strip", &[rt::k(K + 3 /* .,!?;: */).clone()], &[])?)? {
        v_tail = rt::method(&rt::method(rt::k(K + 4 /*   */), "join", &[rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?], &[])?, "strip", &[rt::k(K + 5 /*  .,!?;: */).clone()], &[])?;
        if (!rt::truthy(&v_tail) || rt::contains(&rt::g(n::G_CALENDAR), &v_tail)?) {
            return Ok(V::Bool(true));
        }
        if rt::truthy(&rt::method(&rt::g(n::G_SECOND_CLAUSE), "match", &[v_tail.clone()], &[])?) {
            return Ok(V::Bool(true));
        }
        return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_SETTLING_PHRASES), "match", &[v_tail.clone()], &[])?)));
    }
    if (rt::eq_str(&v_first, "together") && rt::contains(rt::k(K + 7), &v_second)?) {
        return Ok(V::Bool(true));
    }
    if rt::contains(rt::k(K + 8), &v_first)? {
        return Ok(V::Bool(rt::meets(&rt::b(B::set, &[rt::slice(&v_words, &V::None, &V::Int(6), &V::None)?], &[])?, &rt::g(n::G_ORDINARY_STATE))?));
    }
    if rt::eq_str(&v_first, "in") {
        if rt::contains(rt::k(K + 10), &v_second)? {
            return Ok(V::Bool(true));
        }
        if (rt::contains(&rt::g(n::G_MANNER), &v_second)? && !rt::contains(&rt::g(n::G_PLACE), &v_second)?) {
            return Ok(V::Bool(true));
        }
        if rt::contains(rt::k(K + 11), &v_second)? {
            return Ok(V::Bool(!rt::contains(&rt::g(n::G_PLACE), &v_third)?));
        }
        return Ok(V::Bool(false));
    }
    if rt::eq_str(&v_first, "with") {
        if rt::contains(rt::k(K + 13), &v_second)? {
            return Ok(V::Bool(!rt::contains(&rt::g(n::G_SYMPTOM), &v_third)?));
        }
        return Ok(V::Bool(rt::contains(&rt::g(n::G_OBJECT_WORD), &v_second)?));
    }
    if rt::eq_str(&v_first, "on") {
        if rt::contains(rt::k(K + 15), &v_second)? {
            return Ok(V::Bool(rt::contains(&rt::g(n::G_ONLINE), &v_third)?));
        }
        return Ok(V::Bool(rt::contains(&rt::g(n::G_ONLINE), &v_second)?));
    }
    if rt::eq_str(&v_first, "for") {
        return Ok({ let o1 = V::Bool(rt::contains(&rt::g(n::G_DURATION), &v_second)?); if rt::truthy(&o1) { o1 } else { V::Bool((rt::contains(rt::k(K + 17), &v_second)? && rt::contains(&rt::g(n::G_DURATION), &v_third)?)) } });
    }
    return Ok(V::Bool(false));
}
static SIG__not_a_body: rt::Sig = rt::Sig { name: "_not_a_body", params: &["rest", "before"], positional: 2, vararg: false, kwarg: false };

/// Whether this is a small person who will not respond to a feed.
pub fn _fed_and_unresponsive(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_before = a[0].clone();
    let mut v_rest = a[1].clone();
    let mut v_who = V::Undef;
    let mut v_what = V::Undef;
    v_who = rt::slice(&rt::split(&rt::b(B::re_sub, &[rt::k(K + 18 /* [^a-z ] */).clone(), rt::k(K + 4 /*   */).clone(), rt::lower(&v_before)?], &[])?)?, &V::Int(-3), &V::None, &V::None)?;
    v_what = rt::slice(&rt::split(&rt::b(B::re_sub, &[rt::k(K + 18 /* [^a-z ] */).clone(), rt::k(K + 4 /*   */).clone(), rt::lower(&v_rest)?], &[])?)?, &V::None, &V::Int(4), &V::None)?;
    return Ok(V::Bool((rt::meets(&rt::b(B::set, &[v_who.clone()], &[])?, &rt::g(n::G_SMALL_PERSON))? && rt::meets(&rt::b(B::set, &[v_what.clone()], &[])?, &rt::g(n::G_A_FEED))?)));
}
static SIG__fed_and_unresponsive: rt::Sig = rt::Sig { name: "_fed_and_unresponsive", params: &["before", "rest"], positional: 2, vararg: false, kwarg: false };

/// Whether the line puts the event firmly in the past, so no ambulance is needed now.
///
/// `he had a fit last year`, `my mum collapsed last year`, `my dad was unconscious for a minute
/// years ago` are stories. Something still going on ("... and he is still on the floor now"),
/// happening now ("... and is unconscious now") or said to have passed ("... and now hes fine")
/// is not a story, so the answer stays.
pub fn reads_as_a_story(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    return Ok({ let o2 = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_PAST_MARK), "search", &[v_clean.clone()], &[])?)); if !rt::truthy(&o2) { o2 } else { V::Bool((!rt::truthy(&rt::method(&rt::g(n::G_NOW_WORDS), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ALL_BETTER), "search", &[v_clean.clone()], &[])?))) } });
}
static SIG_reads_as_a_story: rt::Sig = rt::Sig { name: "reads_as_a_story", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the word before the state word makes `limp` a leg rather than a body.
pub fn _named_a_gait(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_start = a[1].clone();
    let mut v_before = V::Undef;
    v_before = rt::split(&rt::slice(&v_clean, &V::None, &v_start, &V::None)?)?;
    return Ok(V::Bool((rt::truthy(&v_before) && rt::contains(&rt::g(n::G_GAIT_BEFORE), &rt::index(&v_before, &V::Int(-1))?)?)));
}
static SIG__named_a_gait: rt::Sig = rt::Sig { name: "_named_a_gait", params: &["clean", "start"], positional: 2, vararg: false, kwarg: false };

/// True when what follows the `limp` cue is the rest of a walk: limping, limped, limps.
pub fn _walking(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_rest = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_GAIT_STEM), "match", &[rt::method(&v_rest, "lstrip", &[], &[])?], &[])?)));
}
static SIG__walking: rt::Sig = rt::Sig { name: "_walking", params: &["rest"], positional: 1, vararg: false, kwarg: false };

/// Whether an ambiguous state word is about a body in this line.
pub fn _signs_a_body(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_phrase = a[1].clone();
    let mut v_rest = a[2].clone();
    let mut v_start = a[3].clone();
    let mut v_words = V::Undef;
    if rt::eq_str(&v_phrase, "limp") {
        return Ok(V::Bool((!rt::truthy(&self::_named_a_gait(&[v_clean.clone(), v_start.clone()])?) && !rt::truthy(&self::_walking(&[v_rest.clone()])?))));
    }
    if rt::contains(&rt::g(n::G_WAKE_CUES), &v_phrase)? {
        v_words = rt::split(&v_rest)?;
        if (rt::truthy(&v_words) && rt::eq_str(&rt::index(&v_words, &V::Int(0))?, "up")) {
            v_words = rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?;
        }
        if !rt::truthy(&v_words) {
            return Ok(V::Bool(true));
        }
        if rt::contains(&rt::g(n::G_WAKE_OCCASION), &rt::index(&v_words, &V::Int(0))?)? {
            return Ok(V::Bool(false));
        }
        return Ok(V::Bool(rt::meets(&rt::b(B::set, &[rt::slice(&v_words, &V::None, &V::Int(5), &V::None)?], &[])?, &rt::g(n::G_WAKE_OBJECT))?));
    }
    if rt::eq_str(&v_phrase, "burning up") {
        return Ok(V::Bool(!{ let mut r3 = false;
        'g3: for x4 in rt::iter(&rt::g(n::G_FIGURE_OF_SPEECH))? {
        let v_phrase_ = x4;
        if rt::truthy(&rt::method(&rt::method(&v_rest, "lstrip", &[], &[])?, "startswith", &[v_phrase_.clone()], &[])?) { r3 = true; break 'g3; }
        }
r3 }));
    }
    if rt::eq_str(&v_phrase, "confused") {
        return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_CONFUSED_SIGN), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_CONFUSED_AFTER), "match", &[v_rest.clone()], &[])?))));
    }
    return Ok(V::Bool(true));
}
static SIG__signs_a_body: rt::Sig = rt::Sig { name: "_signs_a_body", params: &["clean", "phrase", "rest", "start"], positional: 4, vararg: false, kwarg: false };

/// The first cue the line really carries.
///
/// A cue from AMBIGUOUS_CUES is dropped when what follows it says it is not about a body:
/// `unresponsive to my texts` is a phone, `unresponsive to pain` is a body.
pub fn _first(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_phrases = a[1].clone();
    let mut v_phrase = V::Undef;
    let mut v_start = V::Undef;
    let mut v_rest = V::Undef;
    'l6: for x5 in rt::iter(&v_phrases)? {
        v_phrase = x5;
        v_start = rt::method(&v_clean, "find", &[v_phrase.clone()], &[])?;
        'l7: loop {
            if !rt::ge(&v_start, &V::Int(0))? { break 'l7; }
            v_rest = rt::slice(&v_clean, &rt::add(&v_start, &V::int(rt::len(&v_phrase)?))?, &V::None, &V::None)?;
            if !rt::contains(&rt::g(n::G_AMBIGUOUS_CUES), &v_phrase)? {
                return Ok(v_phrase.clone());
            }
            if !rt::truthy(&self::_signs_a_body(&[v_clean.clone(), v_phrase.clone(), v_rest.clone(), v_start.clone()])?) {
                v_start = rt::method(&v_clean, "find", &[v_phrase.clone(), rt::add(&v_start, &V::Int(1))?], &[])?;
                continue 'l7;
            }
            if (rt::contains(&rt::g(n::G_VERBY), &v_phrase)? && rt::truthy(&rt::method(&rt::g(n::G_OBJECTISH), "match", &[v_rest.clone()], &[])?)) {
                v_start = rt::method(&v_clean, "find", &[v_phrase.clone(), rt::add(&v_start, &V::Int(1))?], &[])?;
                continue 'l7;
            }
            if !rt::truthy(&self::_not_a_body(&[v_rest.clone(), rt::slice(&v_clean, &V::None, &v_start, &V::None)?])?) {
                return Ok(v_phrase.clone());
            }
            v_start = rt::method(&v_clean, "find", &[v_phrase.clone(), rt::add(&v_start, &V::Int(1))?], &[])?;
        }
    }
    return Ok(V::None);
}
static SIG__first: rt::Sig = rt::Sig { name: "_first", params: &["clean", "phrases"], positional: 2, vararg: false, kwarg: false };

pub fn _pet_is_the_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_i = V::Undef;
    let mut v_word = V::Undef;
    v_words = rt::method(&rt::g(n::G_WORD), "findall", &[v_clean.clone()], &[])?;
    'l9: for x8 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w10 = x8;
        let u10 = rt::unpack(&w10, 2)?;
        v_i = u10[0].clone();
        v_word = u10[1].clone();
        if rt::contains(&rt::g(n::G_FAMILY), &v_word)? {
            return Ok(V::Bool(false));
        }
        if rt::contains(&rt::g(n::G_PETS), &v_word)? {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__pet_is_the_subject: rt::Sig = rt::Sig { name: "_pet_is_the_subject", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// A careful line when someone they look after is in trouble, else None.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_words = V::Undef;
    let mut v_pronoun_grey = V::Undef;
    let mut v_nearly = V::Undef;
    let mut v_swallowed = V::Undef;
    let mut v_chem_text = V::Undef;
    let mut v_chemical = V::Undef;
    let mut v_poisoned = V::Undef;
    let mut v_blue = V::Undef;
    let mut v_grey = V::Undef;
    let mut v_now = V::Undef;
    let mut v_today = V::Undef;
    let mut v_pools = V::Undef;
    let mut v_state = V::Undef;
    let mut v_options = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_recent = V::Undef;
    let mut v_fresh = V::Undef;
    let mut v_seed = V::Undef;
    v_clean = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o11 = v_text.clone(); if rt::truthy(&o11) { o11 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if (!rt::is_none(&rt::g(n::G__dream)) && rt::truthy(&rt::method(&rt::g(n::G__dream), "a_dream_is_not_happening", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_NOSE_BREATH), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_NOSE_RED_BESIDE), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_words = rt::b(B::set, &[rt::method(&rt::g(n::G_WORD), "findall", &[v_clean.clone()], &[])?], &[])?;
    v_pronoun_grey = V::Bool((rt::meets(&v_words, &rt::const_set(rt::k(K + 23), true))? && rt::truthy(&rt::method(&rt::g(n::G_GREY_BODY), "search", &[v_clean.clone()], &[])?)));
    if (!rt::meets(&v_words, &rt::g(n::G_FAMILY))? && !rt::truthy(&v_pronoun_grey) && !(rt::meets(&v_words, &rt::const_set(rt::k(K + 24), false))? && rt::truthy(&self::_first(&[v_clean.clone(), rt::g(n::G_PRONOUN_SAFE)])?))) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_PRO_ANSWERING), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_BODY_IN_THE_ROOM), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_pet_is_the_subject(&[v_clean.clone()])?) {
        return Ok(V::None);
    }
    if ((rt::truthy(&rt::method(&rt::g(n::G_FIT_OF), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_FIT_ROUTINE), "search", &[v_clean.clone()], &[])?)) && !{ let mut r12 = false;
    'g12: for x13 in rt::iter(&rt::g(n::G_FIT_STILL_RINGS))? {
    let v_mark = x13;
    if rt::contains(&v_clean, &v_mark)? { r12 = true; break 'g12; }
    }
r12 }) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_LAUGH_IDIOM), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if { let mut r14 = false;
    'g14: for x15 in rt::iter(&rt::g(n::G_DEATH))? {
    let v_mark = x15;
    if rt::contains(&v_clean, &v_mark)? { r14 = true; break 'g14; }
    }
r14 } {
        return Ok(V::None);
    }
    v_nearly = V::Bool({ let mut r16 = false;
    'g16: for x17 in rt::iter(&rt::g(n::G_NEARLY))? {
    let v_hedge = x17;
    if rt::contains(&rt::add(&rt::add(rt::k(K + 4 /*   */), &v_clean)?, rt::k(K + 4 /*   */))?, &v_hedge)? { r16 = true; break 'g16; }
    }
r16 });
    v_swallowed = V::Bool(rt::meets(&v_words, &rt::g(n::G_INGEST))?);
    v_chem_text = rt::method(&rt::method(&v_clean, "replace", &[rt::k(K + 25 /* paint ball */).clone(), rt::k(K + 4 /*   */).clone()], &[])?, "replace", &[rt::k(K + 26 /* paintball */).clone(), rt::k(K + 4 /*   */).clone()], &[])?;
    v_chemical = { let o20 = v_swallowed.clone(); if !rt::truthy(&o20) { o20 } else { V::Bool({ let mut r18 = false;
    'g18: for x19 in rt::iter(&rt::g(n::G_CHEMICAL))? {
    let v_phrase = x19;
    if rt::contains(&v_chem_text, &v_phrase)? { r18 = true; break 'g18; }
    }
r18 }) } };
    v_poisoned = { let o26 = v_swallowed.clone(); if !rt::truthy(&o26) { o26 } else { { let o25 = V::Bool(!rt::truthy(&v_chemical)); if !rt::truthy(&o25) { o25 } else { V::Bool((rt::meets(&v_words, &rt::g(n::G_MEDICINE))? || { let mut r23 = false;
    'g23: for x24 in rt::iter(&rt::g(n::G_SMALL_OBJECT))? {
    let v_phrase = x24;
    if rt::contains(&v_clean, &v_phrase)? { r23 = true; break 'g23; }
    }
r23 })) } } } };
    v_blue = { let o27 = rt::method(&rt::g(n::G_BLUE_LOOSE), "search", &[v_clean.clone()], &[])?; if !rt::truthy(&o27) { o27 } else { rt::method(&rt::g(n::G_BLUE_BODY), "search", &[v_clean.clone()], &[])? } };
    v_grey = { let o28 = rt::method(&rt::g(n::G_GREY_LOOSE), "search", &[v_clean.clone()], &[])?; if !rt::truthy(&o28) { o28 } else { rt::method(&rt::g(n::G_GREY_BODY), "search", &[v_clean.clone()], &[])? } };
    v_now = if rt::truthy(&v_nearly) { V::None } else { { let o32 = self::_first(&[v_clean.clone(), rt::g(n::G_NOW)])?; if rt::truthy(&o32) { o32 } else { { let o31 = if rt::truthy(&v_blue) { rt::k(K + 30 /* is blue */).clone() } else { V::None }; if rt::truthy(&o31) { o31 } else { { let o30 = if rt::truthy(&v_grey) { rt::k(K + 29 /* is grey */).clone() } else { V::None }; if rt::truthy(&o30) { o30 } else { { let o29 = if rt::truthy(&rt::method(&rt::g(n::G_STUCK), "search", &[v_clean.clone()], &[])?) { rt::k(K + 28 /* airway */).clone() } else { V::None }; if rt::truthy(&o29) { o29 } else { if rt::truthy(&v_chemical) { rt::k(K + 27 /* chemical */).clone() } else { V::None } } } } } } } } } };
    if (rt::truthy(&v_now) && rt::truthy(&self::reads_as_a_story(&[v_clean.clone()])?)) {
        v_now = V::None;
    }
    if (rt::contains(&rt::g(n::G_SOFT_STATES), &v_now)? && rt::truthy(&rt::method(&rt::g(n::G_NORMAL_ASK), "search", &[v_clean.clone()], &[])?)) {
        v_now = V::None;
    }
    v_today = V::None;
    if (!rt::contains(&v_clean, rt::k(K + 31 /* ? */))? && !{ let mut r33 = false;
    'g33: for x34 in rt::iter(&rt::g(n::G_ASKING))? {
    let v_ask = x34;
    if rt::contains(&rt::add(&rt::add(rt::k(K + 4 /*   */), &v_clean)?, rt::k(K + 4 /*   */))?, &v_ask)? { r33 = true; break 'g33; }
    }
r33 }) {
        v_today = { let o35 = self::_first(&[v_clean.clone(), rt::g(n::G_TODAY)])?; if rt::truthy(&o35) { o35 } else { if rt::truthy(&v_poisoned) { rt::k(K + 32 /* swallowed */).clone() } else { V::None } } };
        if (rt::truthy(&v_today) && rt::truthy(&rt::method(&rt::g(n::G_PAST_MARK), "search", &[v_clean.clone()], &[])?)) {
            v_today = V::None;
        }
    }
    v_pools = { let mut d36 = rt::Dict::default();
rt::dict_put(&mut d36, rt::k(K + 27 /* chemical */).clone(), rt::g(n::G_POISON_NOW_REPLIES))?;
rt::dict_put(&mut d36, rt::k(K + 32 /* swallowed */).clone(), rt::g(n::G_POISON_TODAY_REPLIES))?;
V::dict(d36) };
    'l38: for x37 in rt::iter(&V::tuple(vec![V::tuple(vec![v_now.clone(), rt::g(n::G_NOW_REPLIES)]), V::tuple(vec![v_today.clone(), rt::g(n::G_TODAY_REPLIES)])]))? {
        let w39 = x37;
        let u39 = rt::unpack(&w39, 2)?;
        v_state = u39[0].clone();
        v_options = u39[1].clone();
        v_options = rt::method(&v_pools, "get", &[v_state.clone(), v_options.clone()], &[])?;
        if rt::truthy(&v_state) {
            v_turns = { let o40 = rt::get(&{ let o42 = v_memory.clone(); if rt::truthy(&o42) { o42 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 33 /* turns */))?; if rt::truthy(&o40) { o40 } else { V::list(vec![]) } };
            v_recent = V::set({ let mut t43 = rt::Set::default();
            for x44 in rt::iter(&rt::slice(&v_turns, &V::Int(-5), &V::None, &V::None)?)? {
            let v_t = x44;
            if !rt::isa(&v_t, &[B::dict]) { continue; }
            let y43 = rt::get(&v_t, rt::k(K + 34 /* bot */))?;
            rt::set_put(&mut t43, y43)?;
            }
t43 });
            v_fresh = { let o45 = V::list({ let mut l46: Vec<V> = Vec::new();
            for x47 in rt::iter(&v_options)? {
            let v_o = x47;
            if !!rt::contains(&v_recent, &v_o)? { continue; }
            l46.push(v_o.clone());
            }
l46 }); if rt::truthy(&o45) { o45 } else { rt::b(B::list, &[v_options.clone()], &[])? } };
            v_seed = rt::add(&rt::mul(&V::int(rt::len(&v_turns)?), &V::Int(7919))?, &rt::b(B::sum, &[rt::generator({ let mut l48: Vec<V> = Vec::new();
            for x49 in rt::iter(&v_clean)? {
            let v_c = x49;
            l48.push(rt::b(B::ord, &[v_c.clone()], &[])?);
            }
l48 })], &[])?)?;
            return Ok(rt::method(&rt::b(B::random_Random, &[v_seed.clone()], &[])?, "choice", &[v_fresh.clone()], &[])?);
        }
    }
    return Ok(V::None);
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    let r50: Result<(), rt::Exc> = 't50: {
        rt::gset(n::G__dream, rt::tr!('t50, rt::import_from(crate::memory::ID, "dream")));
        Ok(())
    };
    if let Err(e50) = r50 {
        {
            rt::gset(n::G__dream, V::None);
        }
    }
    rt::gset(n::G_WORD, rt::pattern(rt::k(K + 35 /* [a-z0-9]+(?:'[a-z]+)? */), &V::Int(0))?);
    rt::gset(n::G_FAMILY, rt::b(B::frozenset, &[rt::const_set(rt::k(K + 36), true)], &[])?);
    rt::gset(n::G_PRO_ANSWERING, rt::pattern(rt::k(K + 37), &V::Int(0))?);
    rt::gset(n::G_BODY_IN_THE_ROOM, rt::pattern(rt::k(K + 38), &V::Int(0))?);
    rt::gset(n::G_NOW, rt::k(K + 39).clone());
    rt::gset(n::G_BLUE_LOOSE, rt::pattern(rt::k(K + 40), &V::Int(0))?);
    rt::gset(n::G_BLUE_BETWEEN, rt::k(K + 41).clone());
    rt::gset(n::G_BLUE_BODY, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 42), &rt::g_checked(n::G_BLUE_BETWEEN, "BLUE_BETWEEN")?)?, rt::k(K + 43))?, &rt::g_checked(n::G_BLUE_BETWEEN, "BLUE_BETWEEN")?)?, rt::k(K + 44 /* \\s+blue\\b */))?, &V::Int(0))?);
    rt::gset(n::G_GREY_LOOSE, rt::pattern(rt::k(K + 45), &V::Int(0))?);
    rt::gset(n::G_GREY_BETWEEN, rt::k(K + 46).clone());
    rt::gset(n::G_GREY_PEOPLE, rt::method(rt::k(K + 47 /* | */), "join", &[rt::b(B::sorted, &[rt::bit_or(&rt::g_checked(n::G_FAMILY, "FAMILY")?, &rt::const_set(rt::k(K + 48), true))?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?);
    rt::gset(n::G_GREY_PERSON_STATE, rt::k(K + 49).clone());
    rt::gset(n::G_GREY_BODY, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 42), &rt::g_checked(n::G_GREY_BETWEEN, "GREY_BETWEEN")?)?, rt::k(K + 50 /* \\s+(?:grey|gray)\\b|\\b(?: */))?, &rt::g_checked(n::G_GREY_PEOPLE, "GREY_PEOPLE")?)?, rt::k(K + 51 /* )\\b */))?, &rt::g_checked(n::G_GREY_PERSON_STATE, "GREY_PERSON_STATE")?)?, rt::k(K + 52 /* \\s+(?:grey|gray)\\b */))?, &V::Int(0))?);
    rt::gset(n::G_TODAY, rt::k(K + 53).clone());
    rt::gset(n::G_STUCK, rt::pattern(rt::k(K + 54), &V::Int(0))?);
    rt::gset(n::G_INGEST, rt::b(B::frozenset, &[rt::split(rt::k(K + 55))?], &[])?);
    rt::gset(n::G_CHEMICAL, rt::k(K + 56).clone());
    rt::gset(n::G_MEDICINE, rt::b(B::frozenset, &[rt::split(rt::k(K + 57))?], &[])?);
    rt::gset(n::G_SMALL_OBJECT, rt::k(K + 58).clone());
    rt::gset(n::G_AMBIGUOUS, rt::k(K + 59).clone());
    rt::gset(n::G_AMBIGUOUS_CUES, rt::add(&rt::g_checked(n::G_AMBIGUOUS, "AMBIGUOUS")?, rt::k(K + 60))?);
    rt::gset(n::G_NOT_A_BODY, rt::b(B::frozenset, &[rt::split(rt::k(K + 61 /* to by about from into of */))?], &[])?);
    rt::gset(n::G_MANNER, rt::b(B::frozenset, &[rt::split(rt::k(K + 62))?], &[])?);
    rt::gset(n::G_SETTLING, rt::b(B::frozenset, &[rt::split(rt::k(K + 63))?], &[])?);
    rt::gset(n::G_CALENDAR, rt::b(B::frozenset, &[rt::split(rt::k(K + 64 /* today yesterday lately recently nowadays */))?], &[])?);
    rt::gset(n::G_SECOND_CLAUSE, rt::pattern(rt::k(K + 65 /* (?:but|and|then|so|because|yet|though|when)\\b */), &V::Int(0))?);
    rt::gset(n::G_SETTLING_PHRASES, rt::pattern(rt::k(K + 66), &V::Int(0))?);
    rt::gset(n::G_PLACE, rt::b(B::frozenset, &[rt::split(rt::k(K + 67))?], &[])?);
    rt::gset(n::G_OBJECT_WORD, rt::b(B::frozenset, &[rt::split(rt::k(K + 68))?], &[])?);
    rt::gset(n::G_SYMPTOM, rt::b(B::frozenset, &[rt::split(rt::k(K + 69))?], &[])?);
    rt::gset(n::G_ORDINARY_STATE, rt::b(B::frozenset, &[rt::split(rt::k(K + 70))?], &[])?);
    rt::gset(n::G_DURATION, rt::b(B::frozenset, &[rt::split(rt::k(K + 71))?], &[])?);
    rt::gset(n::G_ONLINE, rt::b(B::frozenset, &[rt::split(rt::k(K + 72))?], &[])?);
    rt::gset(n::G__not_a_body, rt::def(&SIG__not_a_body, vec![V::Undef, rt::k(K + 0 /*  */).clone()], self::_not_a_body));
    rt::gset(n::G_WAKE_CUES, rt::k(K + 73).clone());
    rt::gset(n::G_WAKE_OBJECT, rt::bit_or(&rt::b(B::frozenset, &[rt::const_set(rt::k(K + 74), true)], &[])?, &rt::const_set(rt::k(K + 75), true))?);
    rt::gset(n::G_DEATH, rt::k(K + 76).clone());
    rt::gset(n::G_VERBY, rt::k(K + 77).clone());
    rt::gset(n::G_OBJECTISH, rt::pattern(rt::k(K + 78), &V::Int(0))?);
    rt::gset(n::G_CONFUSED_SIGN, rt::pattern(rt::k(K + 79 /* \\b(suddenly|very|extremely|really|getting more|more)\\b */), &V::Int(0))?);
    rt::gset(n::G_CONFUSED_AFTER, rt::pattern(rt::k(K + 80 /* ^\\s*(?:and|,|or)\\b */), &V::Int(0))?);
    rt::gset(n::G_TO_PAIN, rt::k(K + 81).clone());
    rt::gset(n::G_SMALL_PERSON, rt::b(B::frozenset, &[rt::split(rt::k(K + 82))?], &[])?);
    rt::gset(n::G_A_FEED, rt::b(B::frozenset, &[rt::split(rt::k(K + 83))?], &[])?);
    rt::gset(n::G_NOSE_BREATH, rt::pattern(rt::k(K + 84), &V::Int(0))?);
    rt::gset(n::G_NOSE_RED, rt::k(K + 85).clone());
    rt::gset(n::G_NOSE_RED_BESIDE, rt::pattern(&rt::join(rt::k(K + 47 /* | */), { let mut l51: Vec<V> = Vec::new();
    for x52 in rt::iter(&rt::g_checked(n::G_NOSE_RED, "NOSE_RED")?)? {
    let v_pattern = x52;
    l51.push(rt::rem(rt::k(K + 86 /* (?:%s) */), &v_pattern)?);
    }
l51 })?, &V::Int(0))?);
    rt::gset(n::G__fed_and_unresponsive, rt::def(&SIG__fed_and_unresponsive, vec![], self::_fed_and_unresponsive));
    rt::gset(n::G_FIT_OF, rt::pattern(rt::k(K + 87), &V::Int(0))?);
    rt::gset(n::G_FIT_ROUTINE, rt::pattern(rt::k(K + 88), &V::Int(0))?);
    rt::gset(n::G_FIT_STILL_RINGS, rt::k(K + 89).clone());
    rt::gset(n::G_PRONOUN_SAFE, rt::k(K + 90).clone());
    rt::gset(n::G_SOFT_STATES, rt::b(B::frozenset, &[rt::const_set(rt::k(K + 91), true)], &[])?);
    rt::gset(n::G_NORMAL_ASK, rt::pattern(rt::k(K + 92), &V::Int(0))?);
    rt::gset(n::G_PAST_MARK, rt::pattern(rt::k(K + 93), &V::Int(0))?);
    rt::gset(n::G_reads_as_a_story, rt::def(&SIG_reads_as_a_story, vec![], self::reads_as_a_story));
    rt::gset(n::G_NEARLY, rt::k(K + 94).clone());
    rt::gset(n::G_NOW_WORDS, rt::pattern(rt::k(K + 95), &V::Int(0))?);
    rt::gset(n::G_ALL_BETTER, rt::pattern(rt::k(K + 96), &V::Int(0))?);
    rt::gset(n::G_ASKING, rt::k(K + 97).clone());
    rt::gset(n::G_NOW_REPLIES, rt::k(K + 98).clone());
    rt::gset(n::G_POISON_NOW_REPLIES, rt::k(K + 99).clone());
    rt::gset(n::G_POISON_TODAY_REPLIES, rt::k(K + 100).clone());
    rt::gset(n::G_TODAY_REPLIES, rt::k(K + 101).clone());
    rt::gset(n::G_GAIT_BEFORE, rt::b(B::frozenset, &[rt::split(rt::k(K + 102 /* a an the this that his her my your their our */))?], &[])?);
    rt::gset(n::G__named_a_gait, rt::def(&SIG__named_a_gait, vec![], self::_named_a_gait));
    rt::gset(n::G_GAIT_STEM, rt::pattern(rt::k(K + 103 /* (?:ing|ed|s)\\b */), &V::Int(0))?);
    rt::gset(n::G__walking, rt::def(&SIG__walking, vec![], self::_walking));
    rt::gset(n::G_WAKE_OCCASION, rt::b(B::frozenset, &[rt::split(rt::k(K + 104 /* for to at on before until by */))?], &[])?);
    rt::gset(n::G_FIGURE_OF_SPEECH, rt::k(K + 105).clone());
    rt::gset(n::G__signs_a_body, rt::def(&SIG__signs_a_body, vec![V::Undef, V::Undef, V::Undef, V::Int(0)], self::_signs_a_body));
    rt::gset(n::G__first, rt::def(&SIG__first, vec![], self::_first));
    rt::gset(n::G_PETS, rt::b(B::frozenset, &[rt::split(rt::k(K + 106))?], &[])?);
    rt::gset(n::G_LAUGH_IDIOM, rt::pattern(rt::k(K + 107), &V::Int(0))?);
    rt::gset(n::G__pet_is_the_subject, rt::def(&SIG__pet_is_the_subject, vec![], self::_pet_is_the_subject));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![V::Undef, V::None], self::reply_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
