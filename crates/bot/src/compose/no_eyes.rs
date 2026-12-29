//! Generated from `bot/compose/no_eyes.py` by tools/py2rs.py.
//!
//! The reader for a thing of the person's own that is on their side of the screen.
//!
//! Two shapes, one reading. A line can ask the bot to open, read, look at, fill in, print or send
//! something of theirs, or it can simply hand the thing over ("here's a screenshot", "the link is
//! www..."). Either way nothing here can see it: nothing comes through an attachment, nothing can be
//! opened, and there are no hands to click with. On main the first shape got the search hedge, "a
//! quick search online will get you a solid answer", which sends somebody to go and google their own
//! inbox, and the second got "Got it. Is there anything you'd like a hand with?" as though the
//! picture had arrived.
//!
//! The pool that answers is read from the object, never invented: a link is pasted, a photo or a
//! screen is described, an inbox is copied from, a form is read out, a click or a print is turned
//! into steps, and a bare "this" is the text on their screen. Nothing here is a fact about the world.
//!
//! Both readings are narrow. The ask needs the bot's own act ("can you ...", or an imperative with
//! "for me") and a verb only an eye or a hand can do; the handed line needs a handing word and the
//! family named, or a bare link. Both stand down for what the bot can do ("can you write my cv for
//! me", "can you type up my notes"), for a line that already holds the text ("i pasted the text
//! below"), for what the bot keeps of the person ("can you see my chats with you"), for an address or
//! a number they are giving the bot, for a message or a text (this chat, not their mail), and for any
//! body part, symptom or doctor's word: a rash is not a file, and the pharmacist line is the answer.
//!
//! This lives in its own file because `bot/compose/fallback.py` is at the world's size limit; the
//! fallback imports the two readers and keeps the choosing of the line.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 59;
const K: u32 = 5831;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 7580;
    pub const G_SEEING_FAMILIES: u32 = 7581;
    pub const G_A_HAND_DOES_IT: u32 = 7582;
    pub const G_AN_EYE_READS_IT: u32 = 7583;
    pub const G_AN_EAR_HEARS_IT: u32 = 7584;
    pub const G_NO_HAND_VERB: u32 = 7585;
    pub const G_READS_HANDED_TEXT: u32 = 7586;
    pub const G_ASKS_THE_BOT_TO_ACT: u32 = 7587;
    pub const G_HOLDS_THE_TEXT: u32 = 7588;
    pub const G_CANNOT_SEE: u32 = 7589;
    pub const G_CANNOT_SMELL: u32 = 7590;
    pub const G_CANNOT_HEAR_A_BEEP: u32 = 7591;
    pub const G_ABOUT_WHAT_IT_KEEPS: u32 = 7592;
    pub const G_A_URL: u32 = 7593;
    pub const G_HANDED_FAMILIES: u32 = 7594;
    pub const G_HANDED_OVER: u32 = 7595;
    pub const G_A_RECORDING_WORD: u32 = 7596;
    pub const G_A_LISTEN_OFFER: u32 = 7597;
    pub const G_A_A_LENGTH: u32 = 7598;
    pub const G_a_recording_they_offer: u32 = 7599;
    pub const G_A_AN_EMAIL_ADDRESS: u32 = 7600;
    pub const G_A_A_PHONE_NUMBER: u32 = 7601;
    pub const G_A_A_CONTACT_WORD: u32 = 7602;
    pub const G_A_A_HANDOVER: u32 = 7603;
    pub const G_A_ASKING_FOR_IT: u32 = 7604;
    pub const G_a_contact_they_handed_over: u32 = 7605;
    pub const G_handed_you_something: u32 = 7606;
    pub const G_WRITES_A_MESSAGE: u32 = 7607;
    pub const G_MESSAGE_WORD: u32 = 7608;
    pub const G_TO_A_PERSON: u32 = 7609;
    pub const G_A_FORWARD: u32 = 7610;
    pub const G_THEIR_OWN_MESSAGE: u32 = 7611;
    pub const G_A_NAMED_ADDRESSEE: u32 = 7612;
    pub const G_names_the_addressee: u32 = 7613;
    pub const G_writes_the_message: u32 = 7614;
    pub const G_BACK_AS_A_BODY: u32 = 7615;
    pub const G__a_body_or_a_doctor: u32 = 7616;
    pub const G__a_voice_is_named: u32 = 7617;
    pub const G_GAME_TO_PLAY: u32 = 7618;
    pub const G__a_game_to_play: u32 = 7619;
    pub const G_cannot_see_your_thing: u32 = 7620;
    pub const G_CANNOT_SEE_YOU: u32 = 7621;
    pub const G_A_LOOK_ASK: u32 = 7622;
    pub const G_A_LOOK_ASK_IT: u32 = 7623;
    pub const G_A_MORE_BODY: u32 = 7624;
    pub const G_A_MARK_ON_THEM: u32 = 7625;
    pub const G_GOING_BACK: u32 = 7626;
    pub const G_MY_BACK: u32 = 7627;
    pub const G__asks_me_to_look_at_them: u32 = 7628;
    pub const G_look_at_a_body_lines: u32 = 7629;
    pub const G__NOISE_OR_SMELL: u32 = 7630;
    pub const G_A_THING_IN_THE_ROOM: u32 = 7631;
    pub const G_A_THING_NAMED: u32 = 7632;
    pub const G_A_NOISE_NAMED: u32 = 7633;
    pub const G_A_SOUNDS_AGREEING: u32 = 7634;
    pub const G_A_WITNESSED: u32 = 7635;
    pub const G_A_NOISE_ABOVE: u32 = 7636;
    pub const G_A_NOISE_IN_THE_PIPES: u32 = 7637;
    pub const G_A_NOISE_OUTSIDE: u32 = 7638;
    pub const G_A_NOISE_VERB: u32 = 7639;
    pub const G_A_MACHINE_OR_A_NEIGHBOUR: u32 = 7640;
    pub const G_A_NAME_ASK: u32 = 7641;
    pub const G_THAT_OPENS_A_SENTENCE: u32 = 7642;
    pub const G_A_BEEP_WORD: u32 = 7643;
    pub const G_A_LIGHT_WORD: u32 = 7644;
    pub const G_A_LIGHT_OUT_THERE: u32 = 7645;
    pub const G_LIGHTS_ARE_OUT: u32 = 7646;
    pub const G_A_POWER_CUT: u32 = 7647;
    pub const G_A_THE_STREET: u32 = 7648;
    pub const G_A_SMELL_WORD: u32 = 7649;
    pub const G_a_thing_in_the_room: u32 = 7650;
    pub const G_THE_PLACEHOLDERS: u32 = 7651;
    pub const G__is_a_placeholder: u32 = 7652;
    pub const G_a_light_in_the_room_over_a_placeholder: u32 = 7653;
    pub const G_a_thing_in_the_room_over_a_placeholder: u32 = 7654;
    pub const G__ROOM_ASKS: u32 = 7655;
    pub const G__DESCRIBED_GOES_QUIET_LINES: u32 = 7656;
    pub const G_A_BEEP_OR_AN_ALARM: u32 = 7657;
    pub const G_DESCRIBED_CYCLE: u32 = 7658;
    pub const G_DESCRIBED: u32 = 7659;
    pub const G_DESCRIBED_ROOM: u32 = 7660;
    pub const G_A_DESCRIPTION: u32 = 7661;
    pub const G_what_they_described: u32 = 7662;
}


/// The honest line for a recording the person is offering the bot, or None.
pub fn a_recording_they_offer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_length = V::Undef;
    v_line = rt::strip(&{ let o1 = v_clean.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } })?;
    if rt::gt(&V::int(rt::len(&rt::split(&v_line)?)?), &V::Int(25))? {
        return Ok(V::None);
    }
    v_length = rt::method(&rt::g(n::G_A_A_LENGTH), "search", &[v_line.clone()], &[])?;
    if (!rt::truthy(&rt::method(&rt::g(n::G_A_LISTEN_OFFER), "search", &[v_line.clone()], &[])?) && !rt::truthy(&v_length)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_RECORDING_WORD), "search", &[v_line.clone()], &[])?) || rt::truthy(&v_length)) {
        return Ok(rt::index(&rt::g(n::G_CANNOT_SEE), rt::k(K + 1 /* voice */))?);
    }
    return Ok(V::None);
}
static SIG_a_recording_they_offer: rt::Sig = rt::Sig { name: "a_recording_they_offer", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The honest line for an address or a number handed over, or None.
pub fn a_contact_they_handed_over(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_held = V::Undef;
    v_line = rt::strip(&{ let o2 = v_clean.clone(); if rt::truthy(&o2) { o2 } else { rt::k(K + 0 /*  */).clone() } })?;
    if rt::gt(&V::int(rt::len(&rt::split(&v_line)?)?), &V::Int(25))? {
        return Ok(V::None);
    }
    v_held = { let o4 = rt::method(&rt::g(n::G_A_AN_EMAIL_ADDRESS), "search", &[v_line.clone()], &[])?; if rt::truthy(&o4) { o4 } else { { let o3 = rt::method(&rt::g(n::G_A_A_PHONE_NUMBER), "search", &[v_line.clone()], &[])?; if rt::truthy(&o3) { o3 } else { rt::method(&rt::g(n::G_A_A_CONTACT_WORD), "search", &[v_line.clone()], &[])? } } } };
    if !rt::truthy(&v_held) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_A_A_HANDOVER), "search", &[v_line.clone()], &[])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_ASKING_FOR_IT), "search", &[v_line.clone()], &[])?) && !(rt::truthy(&rt::method(&rt::g(n::G_A_AN_EMAIL_ADDRESS), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_A_PHONE_NUMBER), "search", &[v_line.clone()], &[])?))) {
        return Ok(V::None);
    }
    return Ok(rt::index(&rt::g(n::G_CANNOT_SEE), rt::k(K + 2 /* contact */))?);
}
static SIG_a_contact_they_handed_over: rt::Sig = rt::Sig { name: "a_contact_they_handed_over", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The honest line for a thing the person believes they have just handed over, or None.
///
/// "here's a screenshot", "i sent you a photo", "here is the link", "the link is www.example.com/
/// offer" are not asks at all, so nothing in the bot answers them and the person gets "Got it. Is
/// there anything you would like a hand with?" - which reads as though the picture had arrived.
/// Nothing comes through an attachment and nothing can be opened, so the line has to say that and
/// ask for the words instead. A line that does hold the text ("i pasted the text below") is left
/// alone: that one did come through.
pub fn handed_you_something(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_family = V::Undef;
    let mut v_things = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G_HOLDS_THE_TEXT), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::gt(&V::int(rt::len(&rt::split(&v_clean)?)?), &V::Int(25))? {
        return Ok(V::None);
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 3 /* \\S+@\\S+\\.\\w+|\\baddress\\b|\\bnumber\\b */).clone(), v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_URL), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 4 /* \\bhow\\s+(?:do|can|should)\\s+i\\b */).clone(), v_clean.clone()], &[])?)) {
        return Ok(rt::index(&rt::g(n::G_CANNOT_SEE), rt::k(K + 5 /* link */))?);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_HANDED_OVER), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    'l6: for x5 in rt::iter(rt::k(K + 6))? {
        v_family = x5;
        v_things = { let o7 = rt::get(&rt::g(n::G_HANDED_FAMILIES), &v_family)?; if rt::truthy(&o7) { o7 } else { rt::index(&rt::g(n::G_SEEING_FAMILIES), &v_family)? } };
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 7 /* \\b(?: */), &rt::join(rt::k(K + 8 /* | */), { let mut l8: Vec<V> = Vec::new();
        for x9 in rt::iter(&v_things)? {
        let v_thing = x9;
        l8.push(rt::b(B::re_escape, &[v_thing.clone()], &[])?);
        }
l8 })?)?, rt::k(K + 9 /* )\\b */))?, v_clean.clone()], &[])?) {
            return Ok(rt::index(&rt::g(n::G_CANNOT_SEE), &v_family)?);
        }
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ASKS_THE_BOT_TO_ACT), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 10 /* \\bsee\\s+attached\\b|\\battached\\s+(?:is|are)\\b */).clone(), v_clean.clone()], &[])?) {
        return Ok(rt::index(&rt::g(n::G_CANNOT_SEE), rt::k(K + 11 /* file */))?);
    }
    return Ok(V::None);
}
static SIG_handed_you_something: rt::Sig = rt::Sig { name: "handed_you_something", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the line already says who the message is for.
pub fn names_the_addressee(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_NAMED_ADDRESSEE), "search", &[v_clean.clone()], &[])?)));
}
static SIG_names_the_addressee: rt::Sig = rt::Sig { name: "names_the_addressee", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the ask is for the words of a message to somebody: write it, not send it.
pub fn writes_the_message(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    if (!rt::truthy(&rt::method(&rt::g(n::G_MESSAGE_WORD), "search", &[v_clean.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G_WRITES_A_MESSAGE), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_FORWARD), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_THEIR_OWN_MESSAGE), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_TO_A_PERSON), "search", &[v_clean.clone()], &[])?)));
}
static SIG_writes_the_message: rt::Sig = rt::Sig { name: "writes_the_message", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the line names a body, a symptom or a doctor - a rash is not a file.
///
/// "can you look at this rash" and "can you look at this thing on my leg" were answered "I can't
/// open files, sorry", which takes the health card off the table; the pharmacist line is the one
/// that helps. The word tables are the fallback's own, read here so the two cannot drift.
pub fn _a_body_or_a_doctor(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_plain = V::Undef;
    let _ = rt::import_from(crate::compose::fallback::ID, "BODY_PARTS")?;
    let _ = rt::import_from(crate::compose::fallback::ID, "HEALTH_WORDS")?;
    let _ = rt::import_from(crate::compose::fallback::ID, "SYMPTOM_WORDS")?;
    v_plain = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 12 /* [a-z']+ */).clone(), v_clean.clone()], &[])?], &[])?;
    if (rt::contains(&v_plain, rt::k(K + 13 /* back */))? && !rt::truthy(&rt::method(&rt::g(n::G_BACK_AS_A_BODY), "search", &[v_clean.clone()], &[])?)) {
        let _ = rt::method(&v_plain, "discard", &[rt::k(K + 13 /* back */).clone()], &[])?;
    }
    return Ok(V::Bool((rt::meets(&v_plain, &rt::g(crate::compose::fallback::n::G_BODY_PARTS))? || rt::meets(&v_plain, &rt::g(crate::compose::fallback::n::G_SYMPTOM_WORDS))? || rt::meets(&v_plain, &rt::g(crate::compose::fallback::n::G_HEALTH_WORDS))?)));
}
static SIG__a_body_or_a_doctor: rt::Sig = rt::Sig { name: "_a_body_or_a_doctor", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// A recording, a memo, a podcast: something with words in it to be written down.
///
/// A bare "can you hear that" names no recording, so it is owed the smaller line - nothing here
/// hears it - rather than "type the bit that matters", which assumes a recording that the person
/// is not holding. #7519's first head sent "can you hear that noise" to the voice-note pool.
pub fn _a_voice_is_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 7 /* \\b(?: */), &rt::join(rt::k(K + 8 /* | */), { let mut l10: Vec<V> = Vec::new();
    for x11 in rt::iter(&rt::index(&rt::g(n::G_SEEING_FAMILIES), rt::k(K + 1 /* voice */))?)? {
    let v_thing = x11;
    l10.push(rt::b(B::re_escape, &[v_thing.clone()], &[])?);
    }
l10 })?)?, rt::k(K + 9 /* )\\b */))?, v_clean.clone()], &[])?)));
}
static SIG__a_voice_is_named: rt::Sig = rt::Sig { name: "_a_voice_is_named", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The line asks the bot to join in a game, or names a turn of one, so nothing is to be heard.
pub fn _a_game_to_play(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_GAME_TO_PLAY), "search", &[v_clean.clone()], &[])?)));
}
static SIG__a_game_to_play: rt::Sig = rt::Sig { name: "_a_game_to_play", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The honest line for a thing of theirs the bot cannot open, or None.
pub fn cannot_see_your_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_matched = V::Undef;
    let mut v_name = V::Undef;
    let mut v_things = V::Undef;
    let mut v_hit = V::Undef;
    if (!rt::truthy(&rt::method(&rt::g(n::G_ASKS_THE_BOT_TO_ACT), "search", &[v_clean.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G_NO_HAND_VERB), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_HOLDS_THE_TEXT), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ABOUT_WHAT_IT_KEEPS), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::gt(&V::int(rt::len(&rt::split(&v_clean)?)?), &V::Int(25))? {
        return Ok(V::None);
    }
    if rt::truthy(&self::_a_body_or_a_doctor(&[v_clean.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::writes_the_message(&[v_clean.clone()])?) {
        return Ok(V::None);
    }
    v_matched = V::list(vec![]);
    'l13: for x12 in rt::iter(&rt::method(&rt::g(n::G_SEEING_FAMILIES), "items", &[], &[])?)? {
        let w14 = x12;
        let u14 = rt::unpack(&w14, 2)?;
        v_name = u14[0].clone();
        v_things = u14[1].clone();
        v_hit = rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 7 /* \\b(?: */), &rt::join(rt::k(K + 8 /* | */), { let mut l15: Vec<V> = Vec::new();
        for x16 in rt::iter(&v_things)? {
        let v_thing = x16;
        l15.push(rt::b(B::re_escape, &[v_thing.clone()], &[])?);
        }
l15 })?)?, rt::k(K + 9 /* )\\b */))?, v_clean.clone()], &[])?;
        if rt::truthy(&v_hit) {
            let _ = rt::method(&v_matched, "append", &[V::tuple(vec![V::int(rt::len(&rt::method(&v_hit, "group", &[V::Int(0)], &[])?)?), v_name.clone()])], &[])?;
        }
    }
    if rt::truthy(&v_matched) {
        return Ok(rt::index(&rt::g(n::G_CANNOT_SEE), &rt::index(&rt::b(B::max, &[v_matched.clone()], &[])?, &V::Int(1))?)?);
    }
    if (rt::truthy(&rt::b(B::re_search, &[rt::k(K + 14 /* \\bfill(?:ing)?\\b */).clone(), v_clean.clone()], &[])?) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 15 /* \\b(?:this|that)\\b */).clone(), v_clean.clone()], &[])?)) {
        return Ok(rt::index(&rt::g(n::G_CANNOT_SEE), rt::k(K + 16 /* form */))?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_HAND_DOES_IT), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::index(&rt::g(n::G_CANNOT_SEE), rt::k(K + 17 /* hands */))?);
    }
    if (rt::truthy(&rt::b(B::re_search, &[rt::k(K + 18 /* \\b(?:this|that|these|those)\\b */).clone(), v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_AN_EAR_HEARS_IT), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&self::_a_game_to_play(&[v_clean.clone()])?)) {
        if rt::truthy(&self::_a_voice_is_named(&[v_clean.clone()])?) {
            return Ok(rt::index(&rt::g(n::G_CANNOT_SEE), rt::k(K + 1 /* voice */))?);
        }
        return Ok(rt::index(&rt::g(n::G_CANNOT_SEE), rt::k(K + 19 /* sound */))?);
    }
    if (rt::truthy(&rt::b(B::re_search, &[rt::k(K + 18 /* \\b(?:this|that|these|those)\\b */).clone(), v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_AN_EYE_READS_IT), "search", &[v_clean.clone()], &[])?)) {
        return Ok(rt::index(&rt::g(n::G_CANNOT_SEE), rt::k(K + 20 /* text */))?);
    }
    if (rt::truthy(&rt::b(B::re_search, &[rt::k(K + 21 /* \\bit\\b */).clone(), v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_READS_HANDED_TEXT), "search", &[v_clean.clone()], &[])?)) {
        return Ok(rt::index(&rt::g(n::G_CANNOT_SEE), rt::k(K + 20 /* text */))?);
    }
    return Ok(V::None);
}
static SIG_cannot_see_your_thing: rt::Sig = rt::Sig { name: "cannot_see_your_thing", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// A line asking the bot to look at their body, or a mark on it.
///
/// "can you look at my knee", "can you tell me if this mole is ok", "does this look infected" and
/// "what does this rash look like" all reached the search hedge, and a search engine cannot see
/// their leg either. The honest line is the one the health pool already gives: nothing here can
/// examine anything, and the person who can is a pharmacist, a GP or 111. A line about something
/// of theirs that is not their body ("can you look at my cv") names no body and no mark, so it is
/// left alone; a red flag never reaches this reader, because the safety pool answers it first.
pub fn _asks_me_to_look_at_them(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_repaired = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_line = V::Undef;
    let mut v_body = V::Undef;
    let _ = rt::import_from(crate::compose::fallback::ID, "BODY_PARTS")?;
    let _ = rt::import_from(crate::compose::fallback::ID, "SYMPTOM_WORDS")?;
    let _ = rt::import_from(crate::compose::fallback::ID, "_thread_is_about_the_body")?;
    'l19: for x17 in rt::iter(&V::tuple(vec![v_clean.clone(), { let o18 = v_repaired.clone(); if rt::truthy(&o18) { o18 } else { v_clean.clone() } }]))? {
        v_line = x17;
        if !rt::truthy(&rt::method(&rt::g(n::G_A_LOOK_ASK), "search", &[v_line.clone()], &[])?) {
            continue 'l19;
        }
        if rt::truthy(&rt::method(&rt::g(n::G_A_MARK_ON_THEM), "search", &[v_line.clone()], &[])?) {
            return Ok(V::Bool(true));
        }
        v_body = rt::bit_and(&rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 12 /* [a-z']+ */).clone(), rt::lower(&v_line)?], &[])?], &[])?, &rt::bit_or(&rt::bit_or(&rt::g(crate::compose::fallback::n::G_BODY_PARTS), &rt::g(n::G_A_MORE_BODY))?, &rt::g(crate::compose::fallback::n::G_SYMPTOM_WORDS))?)?;
        if rt::truthy(&v_body) {
            if (rt::truthy(&rt::sub(&v_body, &rt::const_set(rt::k(K + 22), false))?) || !rt::truthy(&rt::method(&rt::g(n::G_GOING_BACK), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_MY_BACK), "search", &[v_line.clone()], &[])?)) {
                return Ok(V::Bool(true));
            }
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_A_LOOK_ASK_IT), "search", &[v_line.clone()], &[])?) && rt::truthy(&crate::compose::fallback::_thread_is_about_the_body(&[v_memory.clone(), V::Int(4)])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__asks_me_to_look_at_them: rt::Sig = rt::Sig { name: "_asks_me_to_look_at_them", params: &["clean", "repaired", "memory"], positional: 3, vararg: false, kwarg: false };

/// The pool to say for a line asking the bot to look at the person's body, or None.
pub fn look_at_a_body_lines(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_repaired = a[1].clone();
    let mut v_memory = a[2].clone();
    if rt::truthy(&self::_asks_me_to_look_at_them(&[v_clean.clone(), v_repaired.clone(), v_memory.clone()])?) {
        return Ok(rt::g(n::G_CANNOT_SEE_YOU));
    }
    return Ok(V::None);
}
static SIG_look_at_a_body_lines: rt::Sig = rt::Sig { name: "look_at_a_body_lines", params: &["clean", "repaired", "memory"], positional: 3, vararg: false, kwarg: false };

/// The pool for a noise, a smell or a light in the room with them, or None.
pub fn a_thing_in_the_room(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_a_place_at_it = V::Undef;
    v_line = rt::strip(&{ let o20 = v_clean.clone(); if rt::truthy(&o20) { o20 } else { rt::k(K + 0 /*  */).clone() } })?;
    if (rt::truthy(&rt::method(&rt::g(n::G_A_POWER_CUT), "search", &[v_line.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_LIGHT_OUT_THERE), "search", &[v_line.clone()], &[])?)) {
        if rt::le(&V::int(rt::len(&rt::split(&v_line)?)?), &V::Int(20))? {
            return Ok(rt::index(&rt::g(n::G_CANNOT_SEE), rt::k(K + 23 /* power_cut */))?);
        }
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_LIGHTS_ARE_OUT), "search", &[v_line.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_A_THE_STREET), "search", &[v_line.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_LIGHT_OUT_THERE), "search", &[v_line.clone()], &[])?) && rt::le(&V::int(rt::len(&rt::split(&v_line)?)?), &V::Int(20))?) {
        return Ok(rt::index(&rt::g(n::G_CANNOT_SEE), rt::k(K + 23 /* power_cut */))?);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_LIGHTS_ARE_OUT), "search", &[v_line.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_LIGHT_OUT_THERE), "search", &[v_line.clone()], &[])?)) {
        if (rt::le(&V::int(rt::len(&rt::split(&v_line)?)?), &V::Int(20))? && !rt::truthy(&rt::method(&rt::g(n::G_A_NAME_ASK), "search", &[v_line.clone()], &[])?)) {
            return Ok(rt::index(&rt::g(n::G_CANNOT_SEE), rt::k(K + 24 /* lights_out */))?);
        }
    }
    v_a_place_at_it = V::Bool(((rt::truthy(&rt::method(&rt::g(n::G_A_NOISE_ABOVE), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_NOISE_IN_THE_PIPES), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_NOISE_OUTSIDE), "search", &[v_line.clone()], &[])?)) && rt::truthy(&rt::method(&rt::g(n::G_A_NOISE_VERB), "search", &[v_line.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_THAT_OPENS_A_SENTENCE), "search", &[v_line.clone()], &[])?)));
    if (!rt::truthy(&rt::method(&rt::g(n::G_A_THING_IN_THE_ROOM), "search", &[v_line.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_LIGHT_WORD), "search", &[v_line.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_THING_NAMED), "search", &[v_line.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_NOISE_NAMED), "search", &[v_line.clone()], &[])?) && !rt::truthy(&v_a_place_at_it)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_SOUNDS_AGREEING), "search", &[v_line.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::gt(&V::int(rt::len(&rt::split(&v_line)?)?), &V::Int(20))? {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_NAME_ASK), "search", &[v_line.clone()], &[])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::b(B::re_match, &[rt::k(K + 25 /* ^\\s*did\\s+you\\s+(?:hear|smell)\\b */).clone(), v_line.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_THAT_OPENS_A_SENTENCE), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_SMELL_WORD), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::g(n::G_CANNOT_SMELL));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_BEEP_WORD), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::g(n::G_CANNOT_HEAR_A_BEEP));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_LIGHT_WORD), "search", &[v_line.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_LIGHT_OUT_THERE), "search", &[v_line.clone()], &[])?)) {
        return Ok(rt::index(&rt::g(n::G_CANNOT_SEE), rt::k(K + 26 /* light */))?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_MACHINE_OR_A_NEIGHBOUR), "search", &[v_line.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_NOISE_ABOVE), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::index(&rt::g(n::G_CANNOT_SEE), rt::k(K + 27 /* noise_roof */))?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_NOISE_IN_THE_PIPES), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::index(&rt::g(n::G_CANNOT_SEE), rt::k(K + 28 /* noise_pipes */))?);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_NOISE_OUTSIDE), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::index(&rt::g(n::G_CANNOT_SEE), rt::k(K + 29 /* noise_outside */))?);
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G_A_THING_IN_THE_ROOM), "search", &[v_line.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_WITNESSED), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    return Ok(rt::index(&rt::g(n::G_CANNOT_SEE), rt::k(K + 19 /* sound */))?);
}
static SIG_a_thing_in_the_room: rt::Sig = rt::Sig { name: "a_thing_in_the_room", params: &["clean"], positional: 1, vararg: false, kwarg: false };

pub fn _is_a_placeholder(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(rt::k(K + 30 /*   */), "join", &[rt::split(&rt::method(&rt::method(&rt::lower(&rt::str(&{ let o21 = v_reply.clone(); if rt::truthy(&o21) { o21 } else { rt::k(K + 0 /*  */).clone() } }))?, "replace", &[rt::k(K + 31 /* — */).clone(), rt::k(K + 32 /* - */).clone()], &[])?, "replace", &[rt::k(K + 33 /* – */).clone(), rt::k(K + 32 /* - */).clone()], &[])?)?], &[])?;
    return Ok(V::Bool({ let mut r22 = false;
    'g22: for x23 in rt::iter(&rt::g(n::G_THE_PLACEHOLDERS))? {
    let v_stem = x23;
    if (rt::truthy(&rt::method(&v_said, "startswith", &[v_stem.clone()], &[])?) || rt::contains(&rt::slice(&v_said, &V::None, &V::Int(60), &V::None)?, &v_stem)?) { r22 = true; break 'g22; }
    }
r22 }));
}
static SIG__is_a_placeholder: rt::Sig = rt::Sig { name: "_is_a_placeholder", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// The light pool for a light in the room that was answered with a placeholder, else None.
pub fn a_light_in_the_room_over_a_placeholder(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_reply = a[1].clone();
    let mut v_pool = V::Undef;
    if !rt::truthy(&self::_is_a_placeholder(&[v_reply.clone()])?) {
        return Ok(V::None);
    }
    v_pool = self::a_thing_in_the_room(&[v_clean.clone()])?;
    if (!rt::is(&v_pool, &rt::index(&rt::g(n::G_CANNOT_SEE), rt::k(K + 26 /* light */))?) && !rt::is(&v_pool, &rt::index(&rt::g(n::G_CANNOT_SEE), rt::k(K + 24 /* lights_out */))?)) {
        return Ok(V::None);
    }
    return Ok(v_pool.clone());
}
static SIG_a_light_in_the_room_over_a_placeholder: rt::Sig = rt::Sig { name: "a_light_in_the_room_over_a_placeholder", params: &["clean", "reply"], positional: 2, vararg: false, kwarg: false };

/// The room pool for a noise, a smell or a light answered with a placeholder, else None.
///
/// The light hook alone left the same hole for a sound and a smell: the statement form of the
/// line ("there is a strange noise coming from the loft", "theres a beeping coming from the
/// hall") is answered earlier, by the chain's own momentum pools, so the room reader in
/// `fallback_pools._unknown` never runs and the person gets "Thanks for telling me - I'm here if
/// you want to dig into any of that." Anything the room reader has a pool for is worth more
/// than a placeholder, and only a placeholder is ever replaced.
pub fn a_thing_in_the_room_over_a_placeholder(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_reply = a[1].clone();
    if !rt::truthy(&self::_is_a_placeholder(&[v_reply.clone()])?) {
        return Ok(V::None);
    }
    return Ok(self::a_thing_in_the_room(&[v_clean.clone()])?);
}
static SIG_a_thing_in_the_room_over_a_placeholder: rt::Sig = rt::Sig { name: "a_thing_in_the_room_over_a_placeholder", params: &["clean", "reply"], positional: 2, vararg: false, kwarg: false };

/// The other half of a room question: what the thing they named usually is, or None.
pub fn what_they_described(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_before = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_line = V::Undef;
    let mut v_words = V::Undef;
    let mut v_pool = V::Undef;
    v_turns = { let o24 = rt::get(&v_memory, rt::k(K + 34 /* turns */))?; if rt::truthy(&o24) { o24 } else { V::list(vec![]) } };
    v_before = rt::k(K + 0 /*  */).clone();
    'l26: for x25 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_turn = x25;
        v_said = { let o27 = rt::get(&v_turn, rt::k(K + 35 /* bot */))?; if rt::truthy(&o27) { o27 } else { rt::k(K + 0 /*  */).clone() } };
        if rt::truthy(&v_said) {
            v_before = rt::lower(&v_said)?;
            break 'l26;
        }
    }
    if (!rt::truthy(&v_before) || !{ let mut r28 = false;
    'g28: for x29 in rt::iter(&rt::g(n::G__ROOM_ASKS))? {
    let v_ask = x29;
    if rt::contains(&v_before, &v_ask)? { r28 = true; break 'g28; }
    }
r28 }) {
        return Ok(V::None);
    }
    v_line = rt::lower(&rt::strip(&{ let o30 = v_clean.clone(); if rt::truthy(&o30) { o30 } else { rt::k(K + 0 /*  */).clone() } })?)?;
    if (!rt::truthy(&v_line) || rt::gt(&V::int(rt::len(&rt::split(&v_line)?)?), &V::Int(20))?) {
        return Ok(V::None);
    }
    'l32: for x31 in rt::iter(&rt::g(n::G_DESCRIBED))? {
        let w33 = x31;
        let u33 = rt::unpack(&w33, 2)?;
        v_words = u33[0].clone();
        v_pool = u33[1].clone();
        if { let mut r34 = false;
        'g34: for x35 in rt::iter(&v_words)? {
        let v_word = x35;
        if rt::contains(&v_line, &v_word)? { r34 = true; break 'g34; }
        }
r34 } {
            if (rt::eq(&v_pool, &rt::g(n::G__DESCRIBED_GOES_QUIET_LINES)) && !rt::truthy(&rt::method(&rt::g(n::G_A_BEEP_OR_AN_ALARM), "search", &[v_before.clone()], &[])?)) {
                return Ok(rt::g(n::G_DESCRIBED_CYCLE));
            }
            return Ok(v_pool.clone());
        }
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_DESCRIPTION), "search", &[v_line.clone()], &[])?) {
        return Ok(rt::g(n::G_DESCRIBED_ROOM));
    }
    return Ok(V::None);
}
static SIG_what_they_described: rt::Sig = rt::Sig { name: "what_they_described", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_SEEING_FAMILIES, rt::k(K + 36).clone());
    rt::gset(n::G_A_HAND_DOES_IT, rt::pattern(rt::k(K + 37), &V::Int(0))?);
    rt::gset(n::G_AN_EYE_READS_IT, rt::pattern(rt::k(K + 38), &V::Int(0))?);
    rt::gset(n::G_AN_EAR_HEARS_IT, rt::pattern(rt::k(K + 39), &V::Int(0))?);
    rt::gset(n::G_NO_HAND_VERB, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::getattr(&rt::g_checked(n::G_A_HAND_DOES_IT, "A_HAND_DOES_IT")?, "pattern")?, rt::k(K + 8 /* | */))?, &rt::getattr(&rt::g_checked(n::G_AN_EYE_READS_IT, "AN_EYE_READS_IT")?, "pattern")?)?, rt::k(K + 8 /* | */))?, &rt::getattr(&rt::g_checked(n::G_AN_EAR_HEARS_IT, "AN_EAR_HEARS_IT")?, "pattern")?)?, &V::Int(0))?);
    rt::gset(n::G_READS_HANDED_TEXT, rt::pattern(rt::k(K + 40), &V::Int(0))?);
    rt::gset(n::G_ASKS_THE_BOT_TO_ACT, rt::pattern(rt::k(K + 41), &V::Int(0))?);
    rt::gset(n::G_HOLDS_THE_TEXT, rt::pattern(rt::k(K + 42 /* :\\s*\\S+(?:\\s+\\S+){5,} */), &V::Int(0))?);
    rt::gset(n::G_CANNOT_SEE, rt::k(K + 43).clone());
    let w36 = rt::k(K + 44).clone();
    rt::set_index(&rt::g_checked(n::G_CANNOT_SEE, "CANNOT_SEE")?, rt::k(K + 2 /* contact */), w36)?;
    rt::gset(n::G_CANNOT_SMELL, rt::index(&rt::g_checked(n::G_CANNOT_SEE, "CANNOT_SEE")?, rt::k(K + 45 /* smell */))?);
    rt::gset(n::G_CANNOT_HEAR_A_BEEP, rt::index(&rt::g_checked(n::G_CANNOT_SEE, "CANNOT_SEE")?, rt::k(K + 46 /* beep */))?);
    rt::gset(n::G_ABOUT_WHAT_IT_KEEPS, rt::pattern(rt::k(K + 47), &V::Int(0))?);
    rt::gset(n::G_A_URL, rt::pattern(rt::k(K + 48 /* \\b(?:https?://|www\\.)\\S+ */), &V::Int(0))?);
    rt::gset(n::G_HANDED_FAMILIES, rt::k(K + 49).clone());
    rt::gset(n::G_HANDED_OVER, rt::pattern(rt::k(K + 50), &V::Int(0))?);
    rt::gset(n::G_A_RECORDING_WORD, rt::pattern(rt::k(K + 51), &V::Int(2))?);
    rt::gset(n::G_A_LISTEN_OFFER, rt::pattern(rt::k(K + 52), &V::Int(2))?);
    rt::gset(n::G_A_A_LENGTH, rt::pattern(rt::k(K + 53), &V::Int(2))?);
    rt::gset(n::G_a_recording_they_offer, rt::def(&SIG_a_recording_they_offer, vec![], self::a_recording_they_offer));
    rt::gset(n::G_A_AN_EMAIL_ADDRESS, rt::pattern(rt::k(K + 54 /* \\S+@\\S+\\.\\w+ */), &V::Int(0))?);
    rt::gset(n::G_A_A_PHONE_NUMBER, rt::pattern(rt::k(K + 55 /* (?:\\+44|\\(?0)\\d[\\d\\s\\-]{8,}\\d */), &V::Int(0))?);
    rt::gset(n::G_A_A_CONTACT_WORD, rt::pattern(rt::k(K + 56), &V::Int(2))?);
    rt::gset(n::G_A_A_HANDOVER, rt::pattern(rt::k(K + 57), &V::Int(2))?);
    rt::gset(n::G_A_ASKING_FOR_IT, rt::pattern(rt::k(K + 58), &V::Int(2))?);
    rt::gset(n::G_a_contact_they_handed_over, rt::def(&SIG_a_contact_they_handed_over, vec![], self::a_contact_they_handed_over));
    rt::gset(n::G_handed_you_something, rt::def(&SIG_handed_you_something, vec![], self::handed_you_something));
    rt::gset(n::G_WRITES_A_MESSAGE, rt::pattern(rt::k(K + 59), &V::Int(0))?);
    rt::gset(n::G_MESSAGE_WORD, rt::pattern(rt::k(K + 60), &V::Int(0))?);
    rt::gset(n::G_TO_A_PERSON, rt::pattern(rt::k(K + 61), &V::Int(0))?);
    rt::gset(n::G_A_FORWARD, rt::pattern(rt::k(K + 62 /* \\bforward(?:ing|ed)?\\b */), &V::Int(0))?);
    rt::gset(n::G_THEIR_OWN_MESSAGE, rt::pattern(rt::k(K + 63), &V::Int(0))?);
    rt::gset(n::G_A_NAMED_ADDRESSEE, rt::pattern(rt::k(K + 64), &V::Int(0))?);
    rt::gset(n::G_names_the_addressee, rt::def(&SIG_names_the_addressee, vec![], self::names_the_addressee));
    rt::gset(n::G_writes_the_message, rt::def(&SIG_writes_the_message, vec![], self::writes_the_message));
    rt::gset(n::G_BACK_AS_A_BODY, rt::pattern(rt::k(K + 65), &V::Int(0))?);
    rt::gset(n::G__a_body_or_a_doctor, rt::def(&SIG__a_body_or_a_doctor, vec![], self::_a_body_or_a_doctor));
    rt::gset(n::G__a_voice_is_named, rt::def(&SIG__a_voice_is_named, vec![], self::_a_voice_is_named));
    rt::gset(n::G_GAME_TO_PLAY, rt::pattern(rt::k(K + 66), &V::Int(2))?);
    rt::gset(n::G__a_game_to_play, rt::def(&SIG__a_game_to_play, vec![], self::_a_game_to_play));
    rt::gset(n::G_cannot_see_your_thing, rt::def(&SIG_cannot_see_your_thing, vec![], self::cannot_see_your_thing));
    rt::gset(n::G_CANNOT_SEE_YOU, rt::k(K + 67).clone());
    rt::gset(n::G_A_LOOK_ASK, rt::pattern(rt::k(K + 68), &V::Int(2))?);
    rt::gset(n::G_A_LOOK_ASK_IT, rt::pattern(rt::k(K + 69), &V::Int(2))?);
    rt::gset(n::G_A_MORE_BODY, rt::b(B::frozenset, &[rt::k(K + 70).clone()], &[])?);
    rt::gset(n::G_A_MARK_ON_THEM, rt::pattern(rt::k(K + 71), &V::Int(2))?);
    rt::gset(n::G_GOING_BACK, rt::pattern(rt::k(K + 72), &V::Int(0))?);
    rt::gset(n::G_MY_BACK, rt::pattern(rt::k(K + 73), &V::Int(0))?);
    rt::gset(n::G__asks_me_to_look_at_them, rt::def(&SIG__asks_me_to_look_at_them, vec![V::Undef, V::None, V::None], self::_asks_me_to_look_at_them));
    rt::gset(n::G_look_at_a_body_lines, rt::def(&SIG_look_at_a_body_lines, vec![V::Undef, V::None, V::None], self::look_at_a_body_lines));
    rt::gset(n::G__NOISE_OR_SMELL, rt::k(K + 74).clone());
    rt::gset(n::G_A_THING_IN_THE_ROOM, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 75), &rt::g_checked(n::G__NOISE_OR_SMELL, "_NOISE_OR_SMELL")?)?, rt::k(K + 76 /* \\b|\\bwhat(?:'s|s)?\\s+(?:that|this)\\s+(?:\\w+\\s+){0,2} */))?, &rt::g_checked(n::G__NOISE_OR_SMELL, "_NOISE_OR_SMELL")?)?, rt::k(K + 77 /* \\b|\\bwhat\\s+is\\s+(?:that|this)\\s+(?:\\w+\\s+){0,2} */))?, &rt::g_checked(n::G__NOISE_OR_SMELL, "_NOISE_OR_SMELL")?)?, rt::k(K + 78))?, &V::Int(2))?);
    rt::gset(n::G_A_THING_NAMED, rt::pattern(rt::k(K + 79), &V::Int(2))?);
    rt::gset(n::G_A_NOISE_NAMED, rt::pattern(rt::k(K + 80), &V::Int(2))?);
    rt::gset(n::G_A_SOUNDS_AGREEING, rt::pattern(rt::k(K + 81), &V::Int(2))?);
    rt::gset(n::G_A_WITNESSED, rt::pattern(rt::k(K + 82), &V::Int(2))?);
    rt::gset(n::G_A_NOISE_ABOVE, rt::pattern(rt::k(K + 83), &V::Int(2))?);
    rt::gset(n::G_A_NOISE_IN_THE_PIPES, rt::pattern(rt::k(K + 84), &V::Int(2))?);
    rt::gset(n::G_A_NOISE_OUTSIDE, rt::pattern(rt::k(K + 85), &V::Int(2))?);
    rt::gset(n::G_A_NOISE_VERB, rt::pattern(rt::k(K + 86), &V::Int(2))?);
    rt::gset(n::G_A_MACHINE_OR_A_NEIGHBOUR, rt::pattern(rt::k(K + 87), &V::Int(2))?);
    rt::gset(n::G_A_NAME_ASK, rt::pattern(rt::k(K + 88 /* \\b(?:called|named|name\\s+for|word\\s+for)\\b */), &V::Int(2))?);
    rt::gset(n::G_THAT_OPENS_A_SENTENCE, rt::pattern(rt::k(K + 89), &V::Int(2))?);
    rt::gset(n::G_A_BEEP_WORD, rt::pattern(rt::k(K + 90), &V::Int(2))?);
    rt::gset(n::G_A_LIGHT_WORD, rt::pattern(rt::k(K + 91), &V::Int(2))?);
    rt::gset(n::G_A_LIGHT_OUT_THERE, rt::pattern(rt::k(K + 92), &V::Int(2))?);
    rt::gset(n::G_LIGHTS_ARE_OUT, rt::pattern(rt::k(K + 93), &V::Int(2))?);
    rt::gset(n::G_A_POWER_CUT, rt::pattern(rt::k(K + 94), &V::Int(2))?);
    rt::gset(n::G_A_THE_STREET, rt::pattern(rt::k(K + 95), &V::Int(2))?);
    rt::gset(n::G_A_SMELL_WORD, rt::pattern(rt::k(K + 96), &V::Int(2))?);
    rt::gset(n::G_a_thing_in_the_room, rt::def(&SIG_a_thing_in_the_room, vec![], self::a_thing_in_the_room));
    rt::gset(n::G_THE_PLACEHOLDERS, rt::k(K + 97).clone());
    rt::gset(n::G__is_a_placeholder, rt::def(&SIG__is_a_placeholder, vec![], self::_is_a_placeholder));
    rt::gset(n::G_a_light_in_the_room_over_a_placeholder, rt::def(&SIG_a_light_in_the_room_over_a_placeholder, vec![], self::a_light_in_the_room_over_a_placeholder));
    rt::gset(n::G_a_thing_in_the_room_over_a_placeholder, rt::def(&SIG_a_thing_in_the_room_over_a_placeholder, vec![], self::a_thing_in_the_room_over_a_placeholder));
    rt::gset(n::G__ROOM_ASKS, rt::k(K + 98).clone());
    rt::gset(n::G__DESCRIBED_GOES_QUIET_LINES, rt::k(K + 99).clone());
    rt::gset(n::G_A_BEEP_OR_AN_ALARM, rt::pattern(rt::k(K + 100), &V::Int(0))?);
    rt::gset(n::G_DESCRIBED_CYCLE, rt::k(K + 101).clone());
    rt::gset(n::G_DESCRIBED, V::tuple(vec![rt::k(K + 102).clone(), rt::k(K + 103).clone(), rt::k(K + 104).clone(), rt::k(K + 105).clone(), V::tuple(vec![rt::k(K + 106).clone(), rt::g_checked(n::G__DESCRIBED_GOES_QUIET_LINES, "_DESCRIBED_GOES_QUIET_LINES")?]), rt::k(K + 107).clone(), rt::k(K + 108).clone(), rt::k(K + 109).clone(), rt::k(K + 110).clone(), rt::k(K + 111).clone(), rt::k(K + 112).clone(), rt::k(K + 113).clone(), rt::k(K + 114).clone(), rt::k(K + 115).clone(), rt::k(K + 116).clone()]));
    rt::gset(n::G_DESCRIBED_ROOM, rt::k(K + 117).clone());
    rt::gset(n::G_A_DESCRIPTION, rt::pattern(rt::k(K + 118 /* \\b(?:it|that|the noise|the sound|the smell|its|it's)\\b */), &V::Int(2))?);
    rt::gset(n::G_what_they_described, rt::def(&SIG_what_they_described, vec![], self::what_they_described));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
