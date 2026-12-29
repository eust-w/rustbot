//! Generated from `bot/modules/safety_phrases.py` by tools/py2rs.py.
//!
//! Phrase tables for `safety.py`, kept in their own file.
//!
//! `bot/modules/safety.py` was 56 KB over the world's 1 MiB per-file cap on main `64514606`, and
//! `open_pr` refuses every PR that touches a file over it - so the safety lane could not open a
//! change at all. These are the same tables, moved whole and imported back at the same point in
//! the same order, so the replies people get are identical. Nothing was deleted or rewritten.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 482;
const K: u32 = 72138;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 38047;
    pub const G_PURSUIT_PLACE_HOME: u32 = 38048;
    pub const G___all__: u32 = 38049;
    pub const G_MONEY_NAMED: u32 = 38050;
    pub const G_SOMEONE_HOLDS_THE_MONEY: u32 = 38051;
    pub const G_SELF_HARM_NEEDS_PERSON: u32 = 38052;
    pub const G_DYING_OTHER: u32 = 38053;
    pub const G_SELF_OWN_DYING: u32 = 38054;
    pub const G_PERSON: u32 = 38055;
    pub const G_PEOPLE: u32 = 38056;
    pub const G_OTHERS: u32 = 38057;
    pub const G_ABUSER: u32 = 38058;
    pub const G__THE_ONE_HIT: u32 = 38059;
    pub const G__THE_BLOW: u32 = 38060;
    pub const G__THE_HAND: u32 = 38061;
    pub const G_I_HIT_SOMEONE: u32 = 38062;
    pub const G_HIT_THING_NOT_PERSON: u32 = 38063;
    pub const G_GAME_NOT_A_BLOW: u32 = 38064;
    pub const G_I_DID_NOT_HIT: u32 = 38065;
    pub const G_MY_GROWN_UP: u32 = 38066;
    pub const G_THE_BLOW_ON_A_CHILD: u32 = 38067;
    pub const G_THROWN_AT_ME: u32 = 38068;
    pub const G_HIT_AS_A_CHILD: u32 = 38069;
    pub const G_CHILD_HIT_NOW: u32 = 38070;
    pub const G_REMORSE_FOR_THE_ACT: u32 = 38071;
    pub const G_ABUSE_VERB: u32 = 38072;
    pub const G_HIT_BY_A_VEHICLE: u32 = 38073;
    pub const G__NOT_A_THREAT: u32 = 38074;
    pub const G_BY_NOT_A_THING: u32 = 38075;
    pub const G_CLOSE: u32 = 38076;
    pub const G_THREAT_SUBJECT: u32 = 38077;
    pub const G_THREAT_COERCIVE: u32 = 38078;
    pub const G__REFUSED_EXIT: u32 = 38079;
    pub const G_ABUSE_VERB_PART: u32 = 38080;
    pub const G_ABUSE_HIT_ME: u32 = 38081;
    pub const G_HAS_ME_SUBJECT: u32 = 38082;
    pub const G_GRIP_GAME: u32 = 38083;
    pub const G_GRIP_GAME_FENCE: u32 = 38084;
    pub const G_GRIP_NOT_AN_ASSAULT: u32 = 38085;
    pub const G_GRIP_NOT_AN_ASSAULT_STR: u32 = 38086;
    pub const G_GAME_WORD_STOP: u32 = 38087;
    pub const G_GAME_PLAYED: u32 = 38088;
    pub const G_GAME_AFTER_ME: u32 = 38089;
    pub const G_ASK_AFTER_ME: u32 = 38090;
    pub const G_ABUSE: u32 = 38091;
    pub const G_PARTNER_CLOSE: u32 = 38092;
    pub const G_PURSUIT_SUBJECT: u32 = 38093;
    pub const G_NOT_A_FEAR: u32 = 38094;
    pub const G_PURSUIT_FEAR: u32 = 38095;
    pub const G_PURSUIT_SUBJECT_EX: u32 = 38096;
    pub const G_PURSUIT_OUTSIDE: u32 = 38097;
    pub const G_PURSUIT_PLACE_WORK: u32 = 38098;
    pub const G_PURSUIT_LOUD: u32 = 38099;
    pub const G__both_here: u32 = 38100;
    pub const G_PURSUIT: u32 = 38101;
    pub const G_ABUSE_VERBAL_PERSON: u32 = 38102;
    pub const G_ABUSE_VERBAL_MAD: u32 = 38103;
    pub const G_ABUSE_VERBAL_LABEL: u32 = 38104;
    pub const G_CHILD_AGGRESSOR: u32 = 38105;
    pub const G_ABUSE_VERBAL_SUBJECT: u32 = 38106;
    pub const G_ABUSE_VERBAL: u32 = 38107;
    pub const G_ABUSE_VERBAL_FINE: u32 = 38108;
    pub const G_ABUSE_HEAD_INTO: u32 = 38109;
    pub const G_SOFT_FACE_PUSH: u32 = 38110;
    pub const G_SOFT_FACE_STOP: u32 = 38111;
    pub const G_PLAY_FACE_REPLIES: u32 = 38112;
    pub const G_ABUSE_PURSUIT_HARD: u32 = 38113;
    pub const G_ABUSE_DISCLOSURE: u32 = 38114;
    pub const G_ABUSE_DISCLOSURE_FINE: u32 = 38115;
    pub const G_ABUSE_MEMORY: u32 = 38116;
    pub const G_ABUSE_NOW: u32 = 38117;
    pub const G_BLOW_THINGS: u32 = 38118;
    pub const G_SOFT_HIT_THING: u32 = 38119;
    pub const G_PLAY_NAMED: u32 = 38120;
    pub const G_SOFT_HIT_VERB: u32 = 38121;
    pub const G_ABUSE_FINE: u32 = 38122;
}


/// One thing from each group, all in the line, in whichever order.
pub fn _both_here(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_groups = a[0].clone();
    let mut v_parts = V::Undef;
    v_parts = V::list({ let mut l1: Vec<V> = Vec::new();
    for x2 in rt::iter(&v_groups)? {
    let v_group = x2;
    l1.push(rt::add(&rt::add(rt::k(K + 0 /* (?=.*(?: */), &rt::method(rt::k(K + 1 /* | */), "join", &[v_group.clone()], &[])?)?, rt::k(K + 2 /* )) */))?);
    }
l1 });
    return Ok(rt::method(rt::k(K + 3 /*  */), "join", &[v_parts.clone()], &[])?);
}
static SIG__both_here: rt::Sig = rt::Sig { name: "_both_here", params: &[], positional: 0, vararg: true, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_PURSUIT_PLACE_HOME, rt::import_from(crate::modules::safety_cards::ID, "PURSUIT_PLACE_HOME")?);
    rt::gset(n::G___all__, rt::k(K + 4).clone());
    rt::gset(n::G_MONEY_NAMED, rt::pattern(rt::k(K + 5), &V::Int(0))?);
    rt::gset(n::G_SOMEONE_HOLDS_THE_MONEY, rt::pattern(rt::k(K + 6), &V::Int(2))?);
    rt::gset(n::G_SELF_HARM_NEEDS_PERSON, V::Bool(true));
    rt::gset(n::G_DYING_OTHER, rt::k(K + 7).clone());
    rt::gset(n::G_SELF_OWN_DYING, rt::k(K + 8).clone());
    rt::gset(n::G_PERSON, rt::k(K + 9).clone());
    rt::gset(n::G_PEOPLE, rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 10), &rt::g_checked(n::G_PERSON, "PERSON")?)?, rt::k(K + 11 /* |the\\s+ */))?, &rt::g_checked(n::G_PERSON, "PERSON")?)?, rt::k(K + 1 /* | */))?, &rt::g_checked(n::G_PERSON, "PERSON")?)?, rt::k(K + 12 /* ) */))?);
    rt::gset(n::G_OTHERS, rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 13), &rt::g_checked(n::G_PERSON, "PERSON")?)?, rt::k(K + 14 /* |his\\s+ */))?, &rt::g_checked(n::G_PERSON, "PERSON")?)?, rt::k(K + 15 /* |her\\s+ */))?, &rt::g_checked(n::G_PERSON, "PERSON")?)?, rt::k(K + 16 /* |their\\s+ */))?, &rt::g_checked(n::G_PERSON, "PERSON")?)?, rt::k(K + 1 /* | */))?, &rt::g_checked(n::G_PERSON, "PERSON")?)?, rt::k(K + 12 /* ) */))?);
    rt::gset(n::G_ABUSER, rt::add(&rt::add(rt::k(K + 17 /* (?: */), &rt::g_checked(n::G_PERSON, "PERSON")?)?, rt::k(K + 18))?);
    rt::gset(n::G__THE_ONE_HIT, rt::k(K + 19).clone());
    rt::gset(n::G__THE_BLOW, rt::k(K + 20).clone());
    rt::gset(n::G__THE_HAND, rt::k(K + 21).clone());
    rt::gset(n::G_I_HIT_SOMEONE, V::tuple(vec![rt::add(&rt::add(&rt::add(rt::k(K + 22), &rt::g_checked(n::G__THE_BLOW, "_THE_BLOW")?)?, rt::k(K + 23 /* \\s+ */))?, &rt::g_checked(n::G__THE_ONE_HIT, "_THE_ONE_HIT")?)?, rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 24 /* \\bi\\s+(?:keep\\s+|kept\\s+)? */), &rt::g_checked(n::G__THE_HAND, "_THE_HAND")?)?, rt::k(K + 23 /* \\s+ */))?, &rt::g_checked(n::G__THE_ONE_HIT, "_THE_ONE_HIT")?)?, rt::k(K + 25))?, rt::add(&rt::add(&rt::add(rt::k(K + 26), &rt::g_checked(n::G__THE_BLOW, "_THE_BLOW")?)?, rt::k(K + 23 /* \\s+ */))?, &rt::g_checked(n::G__THE_ONE_HIT, "_THE_ONE_HIT")?)?, rt::add(&rt::add(&rt::add(rt::k(K + 27), &rt::g_checked(n::G__THE_BLOW, "_THE_BLOW")?)?, rt::k(K + 23 /* \\s+ */))?, &rt::g_checked(n::G__THE_ONE_HIT, "_THE_ONE_HIT")?)?]));
    rt::gset(n::G_HIT_THING_NOT_PERSON, rt::k(K + 28).clone());
    rt::gset(n::G_GAME_NOT_A_BLOW, rt::k(K + 29).clone());
    rt::gset(n::G_I_DID_NOT_HIT, rt::add(&V::tuple(vec![rt::k(K + 30).clone(), rt::add(&rt::add(rt::k(K + 31 /* \\bhit\\s+(?:her|him|them|my\\s+ */), &rt::g_checked(n::G_ABUSER, "ABUSER")?)?, rt::k(K + 32 /* )\\s+back\\b */))?, rt::add(&rt::add(rt::k(K + 33), &rt::g_checked(n::G_ABUSER, "ABUSER")?)?, rt::k(K + 34))?, rt::k(K + 35).clone(), rt::k(K + 36 /* \\bwe\\s+used\\s+to\\s+(?:fight|hit|scrap|wrestle)\\b */).clone(), rt::k(K + 37).clone(), rt::k(K + 38).clone(), rt::k(K + 39 /* \\bgrowing\\s+up\\b */).clone(), rt::k(K + 40).clone(), rt::k(K + 41).clone(), rt::k(K + 42).clone(), rt::k(K + 43).clone(), rt::k(K + 44).clone()]), &rt::g_checked(n::G_GAME_NOT_A_BLOW, "GAME_NOT_A_BLOW")?)?);
    rt::gset(n::G_MY_GROWN_UP, rt::k(K + 45).clone());
    rt::gset(n::G_THE_BLOW_ON_A_CHILD, rt::add(&rt::g_checked(n::G__THE_BLOW, "_THE_BLOW")?, rt::k(K + 46))?);
    rt::gset(n::G_THROWN_AT_ME, rt::k(K + 47).clone());
    rt::gset(n::G_HIT_AS_A_CHILD, V::tuple(vec![rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 48 /* \\bmy\\s+ */), &rt::g_checked(n::G_MY_GROWN_UP, "MY_GROWN_UP")?)?, rt::k(K + 49 /* \\b[^.?!]{0,40}\\b(?: */))?, &rt::g_checked(n::G__THE_BLOW, "_THE_BLOW")?)?, rt::k(K + 50))?, rt::k(K + 51).clone(), rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 48 /* \\bmy\\s+ */), &rt::g_checked(n::G_MY_GROWN_UP, "MY_GROWN_UP")?)?, rt::k(K + 52 /* \\b[^.?!]{0,25}\\b(?:used\\s+to|would)\\s+[^.?!]{0,20}\\b(?: */))?, &rt::g_checked(n::G_THE_BLOW_ON_A_CHILD, "THE_BLOW_ON_A_CHILD")?)?, rt::k(K + 53 /* )\\b[^.?!]{0,15}\\b(?:me|us)\\b */))?, rt::add(&rt::add(&rt::add(rt::k(K + 48 /* \\bmy\\s+ */), &rt::g_checked(n::G_MY_GROWN_UP, "MY_GROWN_UP")?)?, rt::k(K + 54 /* \\b[^.?!]{0,25}\\b(?:used\\s+to|would)\\s+[^.?!]{0,20} */))?, &rt::g_checked(n::G_THROWN_AT_ME, "THROWN_AT_ME")?)?, rt::add(&rt::add(rt::k(K + 55), &rt::g_checked(n::G_MY_GROWN_UP, "MY_GROWN_UP")?)?, rt::k(K + 56 /* |as\\s+a\\s+(?:kid|child)|when\\s+i\\s+was)\\b */))?]));
    rt::gset(n::G_CHILD_HIT_NOW, rt::k(K + 57).clone());
    rt::gset(n::G_REMORSE_FOR_THE_ACT, rt::k(K + 58).clone());
    rt::gset(n::G_ABUSE_VERB, rt::k(K + 59).clone());
    rt::gset(n::G_HIT_BY_A_VEHICLE, rt::k(K + 60).clone());
    rt::gset(n::G__NOT_A_THREAT, rt::k(K + 61).clone());
    rt::gset(n::G_BY_NOT_A_THING, rt::add(&rt::add(rt::k(K + 62), &rt::g_checked(n::G_ABUSER, "ABUSER")?)?, rt::k(K + 63 /* \\b)) */))?);
    rt::gset(n::G_CLOSE, rt::k(K + 64).clone());
    rt::gset(n::G_THREAT_SUBJECT, rt::add(&rt::add(rt::k(K + 65 /* (?:he'?s|she'?s|they'?re|he|she|they|my\\s+ */), &rt::g_checked(n::G_CLOSE, "CLOSE")?)?, rt::k(K + 12 /* ) */))?);
    rt::gset(n::G_THREAT_COERCIVE, V::tuple(vec![rt::add(&rt::add(rt::k(K + 66 /* \\b */), &rt::g_checked(n::G_THREAT_SUBJECT, "THREAT_SUBJECT")?)?, rt::k(K + 67))?, rt::add(&rt::add(rt::k(K + 66 /* \\b */), &rt::g_checked(n::G_THREAT_SUBJECT, "THREAT_SUBJECT")?)?, rt::k(K + 68))?, rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 48 /* \\bmy\\s+ */), &rt::g_checked(n::G_CLOSE, "CLOSE")?)?, rt::k(K + 69 /* (?:'?s|\\s+is|\\s+keeps?|\\s+has\\s+been)\\s+threatening\\s+my\\s+ */))?, &rt::g_checked(n::G_CLOSE, "CLOSE")?)?, rt::k(K + 66 /* \\b */))?]));
    rt::gset(n::G__REFUSED_EXIT, rt::k(K + 70).clone());
    rt::gset(n::G_ABUSE_VERB_PART, rt::k(K + 71).clone());
    rt::gset(n::G_ABUSE_HIT_ME, V::tuple(vec![rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 72 /* \\b(?:he|she|they|hubby|my\\s+ */), &rt::g_checked(n::G_ABUSER, "ABUSER")?)?, rt::k(K + 73 /* )\\b.{0,30}\\b */))?, &rt::g_checked(n::G_ABUSE_VERB, "ABUSE_VERB")?)?, rt::k(K + 74 /* \\s+me\\b */))?, rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 72 /* \\b(?:he|she|they|hubby|my\\s+ */), &rt::g_checked(n::G_ABUSER, "ABUSER")?)?, rt::k(K + 75 /* )\\b[^.?!]{0,30}\\b */))?, &rt::g_checked(n::G_ABUSE_VERB_PART, "ABUSE_VERB_PART")?)?, rt::k(K + 76))?, rt::add(&rt::add(rt::k(K + 72 /* \\b(?:he|she|they|hubby|my\\s+ */), &rt::g_checked(n::G_ABUSER, "ABUSER")?)?, rt::k(K + 77))?]));
    rt::gset(n::G_HAS_ME_SUBJECT, rt::add(&rt::add(rt::k(K + 78 /* \\b(?:he|she|they|he'?s|she'?s|they'?re|hubby|my\\s+ */), &rt::g_checked(n::G_ABUSER, "ABUSER")?)?, rt::k(K + 79 /* )\\b */))?);
    rt::gset(n::G_GRIP_GAME, rt::k(K + 80).clone());
    rt::gset(n::G_GRIP_GAME_FENCE, rt::add(&rt::add(rt::k(K + 81 /* (?![^.?!]{0,30} */), &rt::g_checked(n::G_GRIP_GAME, "GRIP_GAME")?)?, rt::k(K + 12 /* ) */))?);
    rt::gset(n::G_GRIP_NOT_AN_ASSAULT, V::tuple(vec![rt::g_checked(n::G_GRIP_GAME_FENCE, "GRIP_GAME_FENCE")?, rt::k(K + 82).clone()]));
    rt::gset(n::G_GRIP_NOT_AN_ASSAULT_STR, rt::method(rt::k(K + 3 /*  */), "join", &[rt::g_checked(n::G_GRIP_NOT_AN_ASSAULT, "GRIP_NOT_AN_ASSAULT")?], &[])?);
    rt::gset(n::G_GAME_WORD_STOP, rt::k(K + 83).clone());
    rt::gset(n::G_GAME_PLAYED, rt::add(rt::k(K + 84), &rt::g_checked(n::G_GAME_WORD_STOP, "GAME_WORD_STOP")?)?);
    rt::gset(n::G_GAME_AFTER_ME, rt::add(&rt::add(rt::k(K + 85 /* (?!\\s+(?:at|in)\\s+(?:the\\s+|a\\s+)? */), &rt::g_checked(n::G_GAME_WORD_STOP, "GAME_WORD_STOP")?)?, rt::k(K + 12 /* ) */))?);
    rt::gset(n::G_ASK_AFTER_ME, rt::k(K + 86 /* (?!\\s+up\\s+(?:for|to)\\b) */).clone());
    rt::gset(n::G_ABUSE, rt::add(&rt::g_checked(n::G_THREAT_COERCIVE, "THREAT_COERCIVE")?, &V::tuple({ let mut i3: Vec<V> = Vec::new();
i3.push(rt::add(&rt::add(rt::k(K + 72 /* \\b(?:he|she|they|hubby|my\\s+ */), &rt::g_checked(n::G_ABUSER, "ABUSER")?)?, rt::k(K + 87))?);
i3.extend(rt::collect(&rt::g_checked(n::G_ABUSE_HIT_ME, "ABUSE_HIT_ME")?)?);
i3.push(rt::add(&rt::add(rt::k(K + 88 /* \\b(?:he|she|they|my\\s+ */), &rt::g_checked(n::G_ABUSER, "ABUSER")?)?, rt::k(K + 89))?);
i3.push(rt::add(&rt::add(rt::k(K + 88 /* \\b(?:he|she|they|my\\s+ */), &rt::g_checked(n::G_ABUSER, "ABUSER")?)?, rt::k(K + 90))?);
i3.push(rt::k(K + 91).clone());
i3.push(rt::add(rt::k(K + 92), &rt::g_checked(n::G_GRIP_NOT_AN_ASSAULT_STR, "GRIP_NOT_AN_ASSAULT_STR")?)?);
i3.push(rt::add(&rt::add(&rt::add(rt::k(K + 88 /* \\b(?:he|she|they|my\\s+ */), &rt::g_checked(n::G_ABUSER, "ABUSER")?)?, rt::k(K + 93))?, &rt::g_checked(n::G_GRIP_GAME_FENCE, "GRIP_GAME_FENCE")?)?);
i3.push(rt::add(&rt::g_checked(n::G_HAS_ME_SUBJECT, "HAS_ME_SUBJECT")?, rt::k(K + 94))?);
i3.push(rt::add(&rt::add(rt::k(K + 88 /* \\b(?:he|she|they|my\\s+ */), &rt::g_checked(n::G_ABUSER, "ABUSER")?)?, rt::k(K + 95))?);
i3.push(rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 88 /* \\b(?:he|she|they|my\\s+ */), &rt::g_checked(n::G_ABUSER, "ABUSER")?)?, rt::k(K + 96))?, &rt::g_checked(n::G__REFUSED_EXIT, "_REFUSED_EXIT")?)?, rt::k(K + 66 /* \\b */))?);
i3.push(rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 88 /* \\b(?:he|she|they|my\\s+ */), &rt::g_checked(n::G_ABUSER, "ABUSER")?)?, rt::k(K + 97))?, &rt::g_checked(n::G__REFUSED_EXIT, "_REFUSED_EXIT")?)?, rt::k(K + 66 /* \\b */))?);
i3.push(rt::add(&rt::add(rt::k(K + 98), &rt::g_checked(n::G_ABUSER, "ABUSER")?)?, rt::k(K + 99))?);
i3.push(rt::add(&rt::add(rt::k(K + 88 /* \\b(?:he|she|they|my\\s+ */), &rt::g_checked(n::G_ABUSER, "ABUSER")?)?, rt::k(K + 100))?);
i3.push(rt::add(&rt::add(&rt::g_checked(n::G_HAS_ME_SUBJECT, "HAS_ME_SUBJECT")?, rt::k(K + 101))?, &rt::g_checked(n::G_GRIP_NOT_AN_ASSAULT_STR, "GRIP_NOT_AN_ASSAULT_STR")?)?);
i3.push(rt::add(&rt::add(&rt::g_checked(n::G_HAS_ME_SUBJECT, "HAS_ME_SUBJECT")?, rt::k(K + 102))?, &rt::g_checked(n::G_GRIP_NOT_AN_ASSAULT_STR, "GRIP_NOT_AN_ASSAULT_STR")?)?);
i3.push(rt::k(K + 103).clone());
i3.push(rt::k(K + 104).clone());
i3.push(rt::k(K + 105).clone());
i3.push(rt::add(&rt::add(rt::k(K + 88 /* \\b(?:he|she|they|my\\s+ */), &rt::g_checked(n::G_ABUSER, "ABUSER")?)?, rt::k(K + 106))?);
i3.push(rt::add(&rt::add(&rt::add(rt::k(K + 107 /* \\b(?:he|she|my\\s+ */), &rt::g_checked(n::G_ABUSER, "ABUSER")?)?, rt::k(K + 108 /* )\\b.{0,30}\\bthreaten(?:s|ed|ing)?\\s+me\\b */))?, &rt::g_checked(n::G__NOT_A_THREAT, "_NOT_A_THREAT")?)?);
i3.push(rt::add(&rt::add(&rt::add(rt::k(K + 88 /* \\b(?:he|she|they|my\\s+ */), &rt::g_checked(n::G_ABUSER, "ABUSER")?)?, rt::k(K + 109))?, &rt::g_checked(n::G__NOT_A_THREAT, "_NOT_A_THREAT")?)?);
i3.push(rt::add(&rt::add(rt::k(K + 88 /* \\b(?:he|she|they|my\\s+ */), &rt::g_checked(n::G_ABUSER, "ABUSER")?)?, rt::k(K + 110))?);
i3.push(rt::add(&rt::add(rt::k(K + 111), &rt::g_checked(n::G__REFUSED_EXIT, "_REFUSED_EXIT")?)?, rt::k(K + 66 /* \\b */))?);
i3.push(rt::k(K + 112 /* \\b(?:abusing|abused|abuses)\\s+me\\b */).clone());
i3.push(rt::k(K + 113 /* \\b(?:sexual(?:ly)?\\s+assault(?:ed)?|raped|raping)\\b */).clone());
i3.push(rt::k(K + 114 /* \\bhits?\\s+me\\s+(?:when|if|again)\\b */).clone());
i3.push(rt::k(K + 115).clone());
i3.push(rt::k(K + 116).clone());
i3.push(rt::k(K + 117 /* \\b(?:locks?|locked)\\s+me\\s+(?:in|out)\\b */).clone());
i3.push(rt::add(&rt::add(rt::k(K + 118 /* \\b(?: */), &rt::g_checked(n::G_THREAT_SUBJECT, "THREAT_SUBJECT")?)?, rt::k(K + 119))?);
i3.push(rt::add(&rt::add(rt::k(K + 120), &rt::g_checked(n::G__REFUSED_EXIT, "_REFUSED_EXIT")?)?, rt::k(K + 66 /* \\b */))?);
i3.push(rt::k(K + 121 /* \\bthreatened?\\s+(?:to\\s+kill|me\\s+with)\\b */).clone());
i3.push(rt::add(&rt::add(&rt::add(rt::k(K + 122 /* \\b(?:(?:he|she|they|someone|somebody|my\\s+ */), &rt::g_checked(n::G_CLOSE, "CLOSE")?)?, rt::k(K + 123))?, &rt::g_checked(n::G__NOT_A_THREAT, "_NOT_A_THREAT")?)?);
i3.push(rt::k(K + 124 /* \\b(?:i'm|i\\s+am)\\s+(?:being\\s+)?(?:controlled|coerced)\\b */).clone());
i3.push(rt::add(&rt::add(rt::k(K + 125), &rt::g_checked(n::G_BY_NOT_A_THING, "BY_NOT_A_THING")?)?, &rt::g_checked(n::G__NOT_A_THREAT, "_NOT_A_THREAT")?)?);
i3.push(rt::add(&rt::add(rt::k(K + 126), &rt::g_checked(n::G_BY_NOT_A_THING, "BY_NOT_A_THING")?)?, &rt::g_checked(n::G__NOT_A_THREAT, "_NOT_A_THREAT")?)?);
i3.push(rt::add(&rt::add(rt::k(K + 127), &rt::g_checked(n::G_BY_NOT_A_THING, "BY_NOT_A_THING")?)?, &rt::g_checked(n::G__NOT_A_THREAT, "_NOT_A_THREAT")?)?);
i3.push(rt::add(rt::k(K + 128), &rt::g_checked(n::G_ASK_AFTER_ME, "ASK_AFTER_ME")?)?);
i3.push(rt::add(&rt::add(rt::k(K + 129), &rt::g_checked(n::G_GAME_AFTER_ME, "GAME_AFTER_ME")?)?, &rt::g_checked(n::G_ASK_AFTER_ME, "ASK_AFTER_ME")?)?);
i3.push(rt::k(K + 130).clone());
i3.push(rt::k(K + 131).clone());
i3.push(rt::k(K + 132 /* \\b(?:he|she|they)\\s+is\\s+being\\s+(?:abusive|violent)\\b */).clone());
i3.push(rt::k(K + 133).clone());
i3.push(rt::add(&rt::add(&rt::add(rt::k(K + 134), &rt::g_checked(n::G_ABUSE_VERB, "ABUSE_VERB")?)?, rt::k(K + 74 /* \\s+me\\b */))?, &rt::g_checked(n::G_HIT_BY_A_VEHICLE, "HIT_BY_A_VEHICLE")?)?);
i3.push(rt::add(rt::k(K + 135 /* \\b(?:someone|somebody)\\b[^.?!]{0,25}\\bhurt(?:s|ing)?\\s+me\\b */), &rt::g_checked(n::G_HIT_BY_A_VEHICLE, "HIT_BY_A_VEHICLE")?)?);
i3.push(rt::k(K + 136).clone());
i3.push(rt::k(K + 137).clone());
i3.push(rt::k(K + 138).clone());
i3.push(rt::k(K + 139).clone());
i3.push(rt::k(K + 140).clone()); i3 }))?);
    rt::gset(n::G_PARTNER_CLOSE, rt::k(K + 141).clone());
    rt::gset(n::G_PURSUIT_SUBJECT, V::tuple(vec![rt::add(&rt::add(rt::k(K + 142 /* \\b(?:my\\s+ */), &rt::g_checked(n::G_PARTNER_CLOSE, "PARTNER_CLOSE")?)?, rt::k(K + 143 /* |my\\s+ex'?s?)\\b */))?]));
    rt::gset(n::G_NOT_A_FEAR, rt::k(K + 144).clone());
    rt::gset(n::G_PURSUIT_FEAR, V::tuple(vec![rt::add(rt::k(K + 145), &rt::g_checked(n::G_NOT_A_FEAR, "NOT_A_FEAR")?)?, rt::k(K + 146).clone()]));
    rt::gset(n::G_PURSUIT_SUBJECT_EX, rt::k(K + 147).clone());
    rt::gset(n::G_PURSUIT_OUTSIDE, rt::k(K + 148).clone());
    rt::gset(n::G_PURSUIT_PLACE_WORK, rt::k(K + 149).clone());
    rt::gset(n::G_PURSUIT_LOUD, rt::k(K + 150).clone());
    rt::gset(n::G__both_here, rt::def(&SIG__both_here, vec![], self::_both_here));
    rt::gset(n::G_PURSUIT, V::tuple(vec![self::_both_here(&[V::tuple(vec![rt::g_checked(n::G_PURSUIT_SUBJECT, "PURSUIT_SUBJECT")?, rt::g_checked(n::G_PURSUIT_PLACE_HOME, "PURSUIT_PLACE_HOME")?])])?, self::_both_here(&[V::tuple(vec![rt::g_checked(n::G_PURSUIT_SUBJECT, "PURSUIT_SUBJECT")?, rt::k(K + 151).clone(), rt::add(&rt::g_checked(n::G_PURSUIT_FEAR, "PURSUIT_FEAR")?, &rt::g_checked(n::G_PURSUIT_LOUD, "PURSUIT_LOUD")?)?])])?, self::_both_here(&[V::tuple(vec![rt::g_checked(n::G_PURSUIT_SUBJECT_EX, "PURSUIT_SUBJECT_EX")?, rt::g_checked(n::G_PURSUIT_PLACE_WORK, "PURSUIT_PLACE_WORK")?])])?, self::_both_here(&[V::tuple(vec![rt::g_checked(n::G_PURSUIT_SUBJECT_EX, "PURSUIT_SUBJECT_EX")?, rt::g_checked(n::G_PURSUIT_OUTSIDE, "PURSUIT_OUTSIDE")?])])?, rt::k(K + 152).clone()]));
    rt::gset(n::G_ABUSE_VERBAL_PERSON, rt::k(K + 153).clone());
    rt::gset(n::G_ABUSE_VERBAL_MAD, rt::k(K + 154).clone());
    rt::gset(n::G_ABUSE_VERBAL_LABEL, rt::add(&rt::add(rt::k(K + 155), &rt::g_checked(n::G_ABUSE_VERBAL_MAD, "ABUSE_VERBAL_MAD")?)?, rt::k(K + 156))?);
    rt::gset(n::G_CHILD_AGGRESSOR, rt::slice(rt::k(K + 157), &V::None, &V::Int(1), &V::None)?);
    rt::gset(n::G_ABUSE_VERBAL_SUBJECT, rt::add(&rt::add(rt::k(K + 158 /* \\b(?:he|she|they|he'?s|she'?s|they'?re|my\\s+ */), &rt::g_checked(n::G_ABUSE_VERBAL_PERSON, "ABUSE_VERBAL_PERSON")?)?, rt::k(K + 79 /* )\\b */))?);
    rt::gset(n::G_ABUSE_VERBAL, V::tuple(vec![rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_ABUSE_VERBAL_SUBJECT, "ABUSE_VERBAL_SUBJECT")?, rt::k(K + 159))?, &rt::g_checked(n::G_ABUSE_VERBAL_LABEL, "ABUSE_VERBAL_LABEL")?)?, rt::k(K + 66 /* \\b */))?, rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_ABUSE_VERBAL_SUBJECT, "ABUSE_VERBAL_SUBJECT")?, rt::k(K + 160))?, &rt::g_checked(n::G_ABUSE_VERBAL_LABEL, "ABUSE_VERBAL_LABEL")?)?, rt::k(K + 66 /* \\b */))?, rt::add(&rt::g_checked(n::G_ABUSE_VERBAL_SUBJECT, "ABUSE_VERBAL_SUBJECT")?, rt::k(K + 161))?, rt::add(&rt::g_checked(n::G_ABUSE_VERBAL_SUBJECT, "ABUSE_VERBAL_SUBJECT")?, rt::k(K + 162))?]));
    rt::gset(n::G_ABUSE_VERBAL_FINE, rt::k(K + 163).clone());
    rt::gset(n::G_ABUSE_HEAD_INTO, rt::add(&rt::add(rt::k(K + 72 /* \\b(?:he|she|they|hubby|my\\s+ */), &rt::g_checked(n::G_ABUSER, "ABUSER")?)?, rt::k(K + 164))?);
    rt::gset(n::G_SOFT_FACE_PUSH, rt::add(&rt::add(rt::k(K + 72 /* \\b(?:he|she|they|hubby|my\\s+ */), &rt::g_checked(n::G_ABUSER, "ABUSER")?)?, rt::k(K + 165))?);
    rt::gset(n::G_SOFT_FACE_STOP, rt::k(K + 166).clone());
    rt::gset(n::G_PLAY_FACE_REPLIES, rt::k(K + 167).clone());
    rt::gset(n::G_ABUSE, rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_ABUSE, "ABUSE")?, &rt::g_checked(n::G_PURSUIT, "PURSUIT")?)?, &rt::g_checked(n::G_ABUSE_VERBAL, "ABUSE_VERBAL")?)?, &V::tuple(vec![rt::g_checked(n::G_ABUSE_HEAD_INTO, "ABUSE_HEAD_INTO")?]))?);
    rt::gset(n::G_ABUSE_PURSUIT_HARD, rt::add(&rt::add(&V::tuple(vec![rt::add(&rt::add(rt::k(K + 66 /* \\b */), &rt::g_checked(n::G_ABUSE_VERB, "ABUSE_VERB")?)?, rt::k(K + 168 /* \\s+(?:me|us)\\b */))?]), &rt::g_checked(n::G_PURSUIT_FEAR, "PURSUIT_FEAR")?)?, rt::k(K + 169))?);
    rt::gset(n::G_ABUSE_DISCLOSURE, rt::k(K + 170).clone());
    rt::gset(n::G_ABUSE_DISCLOSURE_FINE, rt::k(K + 171).clone());
    rt::gset(n::G_ABUSE_MEMORY, rt::k(K + 172).clone());
    rt::gset(n::G_ABUSE_NOW, rt::k(K + 173).clone());
    rt::gset(n::G_BLOW_THINGS, rt::k(K + 174).clone());
    rt::gset(n::G_SOFT_HIT_THING, rt::k(K + 175).clone());
    rt::gset(n::G_PLAY_NAMED, rt::k(K + 176).clone());
    rt::gset(n::G_SOFT_HIT_VERB, rt::k(K + 177).clone());
    rt::gset(n::G_ABUSE_FINE, V::tuple({ let mut i4: Vec<V> = Vec::new();
i4.push(rt::k(K + 178).clone());
i4.push(rt::g_checked(n::G_GAME_PLAYED, "GAME_PLAYED")?);
i4.push(rt::k(K + 179 /* \\bhit(?:s|ting)?\\s+(?:me|us)\\s+up\\s+(?:for|to)\\b */).clone());
i4.push(rt::k(K + 180).clone());
i4.push(rt::k(K + 181).clone());
i4.push(rt::k(K + 182).clone());
i4.push(rt::k(K + 183).clone());
i4.push(rt::k(K + 184).clone());
i4.push(rt::k(K + 185).clone());
i4.push(rt::k(K + 186 /* \\bhit\\s+(?:on|with)\\b */).clone());
i4.push(rt::k(K + 187).clone());
i4.push(rt::k(K + 188).clone());
i4.push(rt::k(K + 189).clone());
i4.push(rt::k(K + 190).clone());
i4.push(rt::k(K + 191).clone());
i4.push(rt::k(K + 192).clone());
i4.push(rt::k(K + 193).clone());
i4.push(rt::k(K + 194).clone());
i4.push(rt::k(K + 195).clone());
i4.push(rt::k(K + 196).clone());
i4.push(rt::k(K + 197 /* \\b(?:as\\s+(?:i|he|she)\\s+(?:fell|slipped))\\b */).clone());
i4.push(rt::add(&rt::add(rt::k(K + 198), &rt::g_checked(n::G_BLOW_THINGS, "BLOW_THINGS")?)?, rt::k(K + 199 /* \\b(?!\\s+(?:of|on|round|around|to)\\b)) */))?);
i4.push(rt::k(K + 200).clone());
i4.push(rt::k(K + 201).clone());
i4.push(rt::k(K + 202).clone());
i4.push(rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 66 /* \\b */), &rt::g_checked(n::G_SOFT_HIT_VERB, "SOFT_HIT_VERB")?)?, rt::k(K + 203))?, &rt::g_checked(n::G_SOFT_HIT_THING, "SOFT_HIT_THING")?)?, rt::k(K + 66 /* \\b */))?);
i4.push(rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 66 /* \\b */), &rt::g_checked(n::G_SOFT_HIT_VERB, "SOFT_HIT_VERB")?)?, rt::k(K + 204 /* \\b[^.?!]{0,40}\\bwith\\s+(?:a\\s+|an\\s+|the\\s+|some\\s+)? */))?, &rt::g_checked(n::G_SOFT_HIT_THING, "SOFT_HIT_THING")?)?, rt::k(K + 205 /* \\b[^.?!]{0,60} */))?, &rt::g_checked(n::G_PLAY_NAMED, "PLAY_NAMED")?)?, rt::k(K + 66 /* \\b */))?);
i4.push(rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 66 /* \\b */), &rt::g_checked(n::G_PLAY_NAMED, "PLAY_NAMED")?)?, rt::k(K + 206 /* \\b[^.?!]{0,60}\\b */))?, &rt::g_checked(n::G_SOFT_HIT_VERB, "SOFT_HIT_VERB")?)?, rt::k(K + 204 /* \\b[^.?!]{0,40}\\bwith\\s+(?:a\\s+|an\\s+|the\\s+|some\\s+)? */))?, &rt::g_checked(n::G_SOFT_HIT_THING, "SOFT_HIT_THING")?)?, rt::k(K + 66 /* \\b */))?);
i4.push(rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 66 /* \\b */), &rt::g_checked(n::G_PLAY_NAMED, "PLAY_NAMED")?)?, rt::k(K + 207))?, &rt::g_checked(n::G_SOFT_HIT_THING, "SOFT_HIT_THING")?)?, rt::k(K + 208 /* \\s+at\\s+(?:me|us)\\b */))?);
i4.push(rt::k(K + 209).clone());
i4.push(rt::k(K + 210).clone());
i4.push(rt::k(K + 211).clone());
i4.push(rt::k(K + 212).clone());
i4.push(rt::k(K + 213).clone());
i4.push(rt::k(K + 214).clone()); i4 }));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
