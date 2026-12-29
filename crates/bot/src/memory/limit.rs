//! Generated from `bot/memory/limit.py` by tools/py2rs.py.
//!
//! A follow-up that puts a limit on the answer just given.
//!
//! "how do i unblock the sink" is answered with a plunger and then the trap underneath. The next line
//! - "i dont have a plunger" - is not news about the person and not a new question: it is about the
//! answer they have just been given, and the answer already holds the steps that still work. The same
//! goes for "i ran out of oven cleaner" after the oven answer, and for "ive got a cat" after the ants
//! answer, where nothing is missing but one step has become unsafe.
//!
//! So this module answers from the words of the previous answer: it cuts the answer into steps, drops
//! the ones the limit rules out, and says the rest back with the limit as the reason. It never asks the
//! knowledge base again with the limit on the end of the question - "how do i get rid of ants with a
//! cat in the house" reaches the rehoming-a-pet entry, which is not what the person asked.
//!
//! It answers only a short line that names a limit, and only the turn after an answer. Everything else
//! is passed on, unchanged, to the modules that were going to answer it.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 330;
const K: u32 = 58781;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 26451;
    pub const G_understanding: u32 = 26452;
    pub const G_pick: u32 = 26453;
    pub const G_topics: u32 = 26454;
    pub const G_tried: u32 = 26455;
    pub const G_OUT_OF: u32 = 26456;
    pub const G_NOT_HAVE: u32 = 26457;
    pub const G_A_DETAIL_OF_THE_FAULT: u32 = 26458;
    pub const G_A_HEATING_FAULT: u32 = 26459;
    pub const G_A_LEAKING_FAULT: u32 = 26460;
    pub const G_NOT_A_THING: u32 = 26461;
    pub const G_IN_THE_HOUSE_WORDS: u32 = 26462;
    pub const G_IN_THE_HOUSE: u32 = 26463;
    pub const G_ALSO_THERE: u32 = 26464;
    pub const G_NOT_WITH_A_PET: u32 = 26465;
    pub const G_ASKS: u32 = 26466;
    pub const G_ASKS_A_CHOICE: u32 = 26467;
    pub const G_CLAUSE_STARTS: u32 = 26468;
    pub const G_STEP: u32 = 26469;
    pub const G_AND_STEP: u32 = 26470;
    pub const G_LEADS: u32 = 26471;
    pub const G_LONGEST: u32 = 26472;
    pub const G_words_of: u32 = 26473;
    pub const G_A_FAULT_IN_A_NAMED_THING: u32 = 26474;
    pub const G__a_fault_in_the_thing: u32 = 26475;
    pub const G__shown: u32 = 26476;
    pub const G_A_REASON: u32 = 26477;
    pub const G_WHERE_IT_IS: u32 = 26478;
    pub const G__without_a_reason: u32 = 26479;
    pub const G_A_PET_IN_THE_REASON: u32 = 26480;
    pub const G__a_pet_in_the_reason: u32 = 26481;
    pub const G__bare: u32 = 26482;
    pub const G__the_read: u32 = 26483;
    pub const G_reads_as_a_limit: u32 = 26484;
    pub const G__MOVE_WORDS: u32 = 26485;
    pub const G__LIMIT_FRAME: u32 = 26486;
    pub const G__LEAVES_IT_OUT: u32 = 26487;
    pub const G_only_a_limit: u32 = 26488;
    pub const G__everyone_in_the_house: u32 = 26489;
    pub const G__pieces: u32 = 26490;
    pub const G__steps: u32 = 26491;
    pub const G_JOINING: u32 = 26492;
    pub const G__names: u32 = 26493;
    pub const G__first_with: u32 = 26494;
    pub const G_SAID_OF_IT: u32 = 26495;
    pub const G_MEASURED: u32 = 26496;
    pub const G_MEASURED_PARTS: u32 = 26497;
    pub const G_AN_AMOUNT: u32 = 26498;
    pub const G__the_amount_of_it: u32 = 26499;
    pub const G__among_measured_things: u32 = 26500;
    pub const G_is_a_thing_on_a_list: u32 = 26501;
    pub const G_after_an_answer: u32 = 26502;
    pub const G__last_answer: u32 = 26503;
    pub const G_reads_the_answer: u32 = 26504;
    pub const G__the_line_answered: u32 = 26505;
    pub const G__a_fault_in_the_line_answered: u32 = 26506;
    pub const G__about_the_job: u32 = 26507;
    pub const G_reply_for: u32 = 26508;
    pub const G_MOVE: u32 = 26509;
    pub const G_move_after_a_limit: u32 = 26510;
    pub const G__names_no_thing: u32 = 26511;
    pub const G_MOVE_ASKS: u32 = 26512;
    pub const G__steps_the_limit_left: u32 = 26513;
    pub const G_a_detail_of_a_fault: u32 = 26514;
    pub const G_APPLIANCES: u32 = 26515;
    pub const G_NO_APPLIANCE: u32 = 26516;
    pub const G__without_the_appliance: u32 = 26517;
    pub const G__limit_reply: u32 = 26518;
    pub const G_HOLDS_ON: u32 = 26519;
    pub const G_WORDS_IN_A_REPLY: u32 = 26520;
    pub const G_WHO_TO_CALL: u32 = 26521;
    pub const G__kept: u32 = 26522;
    pub const G_TIME_TAIL: u32 = 26523;
    pub const G_A_TIME: u32 = 26524;
    pub const G__without_a_repeated_time: u32 = 26525;
    pub const G__up_to_words: u32 = 26526;
    pub const G__holds_on: u32 = 26527;
    pub const G__needs_it: u32 = 26528;
    pub const G__bare_phrase: u32 = 26529;
    pub const G__with_a_pet: u32 = 26530;
    pub const G__say: u32 = 26531;
    pub const G__tidy: u32 = 26532;
}


pub fn words_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?);
}
static SIG_words_of: rt::Sig = rt::Sig { name: "words_of", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the words before the lack name the thing that lacks it.
///
/// "my shower has no water pressure" is a shower that is doing something wrong, and the shower's
/// own card is the answer. It is not a person running out of a product, so nothing is cut out of
/// the answer above.
pub fn _a_fault_in_the_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_found = a[1].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_FAULT_IN_A_NAMED_THING), "search", &[rt::slice(&rt::str(&{ let o2 = v_said.clone(); if rt::truthy(&o2) { o2 } else { rt::k(K + 1 /*  */).clone() } }), &V::None, &rt::method(&v_found, "start", &[], &[])?, &V::None)?], &[])?)));
}
static SIG__a_fault_in_the_thing: rt::Sig = rt::Sig { name: "_a_fault_in_the_thing", params: &["said", "found"], positional: 2, vararg: false, kwarg: false };

/// The thing a limit names, as said, without a trailing weight, and as it is named.
///
/// The three are not the same: "i ran out of oven cleaner for that" says the thing as "oven
/// cleaner", and "i dont have ants anymore" is a phrase whose last word says the line is not about
/// having a thing at all, so that word has to be read before it is thrown away.
pub fn _shown(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    let mut v_group = V::Undef;
    let mut v_raw = V::Undef;
    let mut v_said = V::Undef;
    'l4: for x3 in rt::iter(rt::k(K + 2))? {
        v_group = x3;
        if rt::truthy(&rt::get(&rt::method(&v_match, "groupdict", &[], &[])?, &v_group)?) {
            v_raw = rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::method(&v_match, "group", &[v_group.clone()], &[])?)?], &[])?;
            v_said = rt::method(&rt::b(B::re_sub, &[rt::k(K + 4).clone(), rt::k(K + 1 /*  */).clone(), v_raw.clone()], &[("flags", V::Int(2))])?, "strip", &[rt::k(K + 5 /*  .,!?;:'\" */).clone()], &[])?;
            v_said = rt::index(&rt::b(B::re_split, &[rt::k(K + 6).clone(), v_said.clone()], &[("flags", V::Int(2))])?, &V::Int(0))?;
            v_said = self::_without_a_reason(&[v_said.clone()])?;
            v_said = rt::method(&v_said, "strip", &[rt::k(K + 5 /*  .,!?;:'\" */).clone()], &[])?;
            v_said = rt::method(&rt::method(&rt::g(n::G_WHERE_IT_IS), "sub", &[rt::k(K + 1 /*  */).clone(), v_said.clone()], &[])?, "strip", &[rt::k(K + 5 /*  .,!?;:'\" */).clone()], &[])?;
            return Ok(V::tuple(vec![v_said.clone(), self::_bare(&[v_said.clone()])?, v_raw.clone()]));
        }
    }
    return Ok(rt::k(K + 7).clone());
}
static SIG__shown: rt::Sig = rt::Sig { name: "_shown", params: &["match"], positional: 1, vararg: false, kwarg: false };

/// The thing without the reason they said after it: "fan" from "fan because the dog chews".
pub fn _without_a_reason(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    return Ok(rt::method(&rt::method(&rt::g(n::G_A_REASON), "sub", &[rt::k(K + 1 /*  */).clone(), v_said.clone()], &[])?, "strip", &[rt::k(K + 5 /*  .,!?;:'\" */).clone()], &[])?);
}
static SIG__without_a_reason: rt::Sig = rt::Sig { name: "_without_a_reason", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The animal or child the limit was explained by, or "" when the reason names none.
pub fn _a_pet_in_the_reason(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_found = a[1].clone();
    let mut v_rest = V::Undef;
    let mut v_hit = V::Undef;
    v_rest = rt::str(&{ let o5 = v_said.clone(); if rt::truthy(&o5) { o5 } else { rt::k(K + 1 /*  */).clone() } });
    v_hit = rt::method(&rt::g(n::G_A_PET_IN_THE_REASON), "search", &[v_rest.clone()], &[])?;
    return Ok(if rt::truthy(&v_hit) { rt::method(&v_hit, "group", &[rt::k(K + 8 /* who */).clone()], &[])? } else { rt::k(K + 1 /*  */).clone() });
}
static SIG__a_pet_in_the_reason: rt::Sig = rt::Sig { name: "_a_pet_in_the_reason", params: &["said", "found"], positional: 2, vararg: false, kwarg: false };

/// "oven cleaner" from "the oven cleaner", "some white spirit" from "white spirit".
pub fn _bare(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l6: Vec<V> = Vec::new();
    for x7 in rt::iter(&rt::split(&v_said)?)? {
    let v_word = x7;
    if !!rt::contains(rt::k(K + 9), &rt::lower(&v_word)?)? { continue; }
    l6.push(v_word.clone());
    }
l6 });
    return Ok({ let o8 = rt::method(rt::k(K + 3 /*   */), "join", &[v_words.clone()], &[])?; if rt::truthy(&o8) { o8 } else { v_said.clone() } });
}
static SIG__bare: rt::Sig = rt::Sig { name: "_bare", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The reading of the line, from the turn that already made one, or a fresh one.
pub fn _the_read(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_read = V::Undef;
    v_read = rt::get(&{ let o10 = v_memory.clone(); if rt::truthy(&o10) { o10 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 10 /* understood */))?;
    if (rt::isa(&v_read, &[B::dict]) && rt::eq(&rt::method(&rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::str(&{ let o11 = rt::get(&v_read, rt::k(K + 11 /* text */))?; if rt::truthy(&o11) { o11 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?, "strip", &[rt::k(K + 12 /*  .,!;: */).clone()], &[])?, &v_said)) {
        return Ok(v_read.clone());
    }
    return Ok({ let o13 = crate::understanding::understand(&[v_said.clone(), V::dict(rt::Dict::default())])?; if rt::truthy(&o13) { o13 } else { V::dict(rt::Dict::default()) } });
}
static SIG__the_read: rt::Sig = rt::Sig { name: "_the_read", params: &["said", "memory"], positional: 2, vararg: false, kwarg: false };

/// (kind, the thing as said, the thing as named) for a line that limits the last answer.
pub fn reads_as_a_limit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_found = V::Undef;
    let mut v_who = V::Undef;
    let mut v_shown = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_raw = V::Undef;
    let mut v_answer = V::Undef;
    let mut v_said_as = V::Undef;
    v_said = rt::method(&rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::str(&{ let o15 = v_text.clone(); if rt::truthy(&o15) { o15 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?, "strip", &[rt::k(K + 12 /*  .,!;: */).clone()], &[])?;
    if (!rt::truthy(&v_said) || rt::gt(&V::int(rt::len(&self::words_of(&[v_said.clone()])?)?), &rt::g(n::G_LONGEST))?) {
        return Ok(V::None);
    }
    if rt::contains(&{ let o16 = rt::get(&self::_the_read(&[v_said.clone(), v_memory.clone()])?, rt::k(K + 14 /* asks */))?; if rt::truthy(&o16) { o16 } else { rt::k(K + 13).clone() } }, rt::k(K + 15 /* recommend */))? {
        return Ok(V::None);
    }
    'l18: for x17 in rt::iter(&V::tuple(vec![V::tuple(vec![rt::k(K + 16 /* ran_out */).clone(), rt::g(n::G_OUT_OF)]), V::tuple(vec![rt::k(K + 17 /* not_have */).clone(), rt::g(n::G_NOT_HAVE)]), V::tuple(vec![rt::k(K + 18 /* pet */).clone(), rt::g(n::G_IN_THE_HOUSE)])]))? {
        let w19 = x17;
        let u19 = rt::unpack(&w19, 2)?;
        v_kind = u19[0].clone();
        v_pattern = u19[1].clone();
        v_found = rt::method(&v_pattern, "search", &[v_said.clone()], &[])?;
        if !rt::truthy(&v_found) {
            continue 'l18;
        }
        if rt::eq_str(&v_kind, "pet") {
            v_who = self::_everyone_in_the_house(&[v_said.clone(), v_found.clone()])?;
            return Ok(V::tuple(vec![rt::k(K + 18 /* pet */).clone(), v_who.clone(), v_who.clone()]));
        }
        if rt::truthy(&rt::method(&rt::g(n::G_ASKS), "search", &[rt::method(&v_said, "replace", &[rt::method(&v_found, "group", &[V::Int(0)], &[])?, rt::k(K + 3 /*   */).clone()], &[])?], &[])?) {
            return Ok(V::None);
        }
        if rt::truthy(&rt::method(&rt::g(n::G_ASKS_A_CHOICE), "search", &[rt::method(&v_said, "replace", &[rt::method(&v_found, "group", &[V::Int(0)], &[])?, rt::k(K + 3 /*   */).clone()], &[])?], &[])?) {
            return Ok(V::None);
        }
        if rt::truthy(&self::_a_fault_in_the_thing(&[v_said.clone(), v_found.clone()])?) {
            return Ok(V::None);
        }
        let w20 = self::_shown(&[v_found.clone()])?;
        let u20 = rt::unpack(&w20, 3)?;
        v_shown = u20[0].clone();
        v_bare = u20[1].clone();
        v_raw = u20[2].clone();
        if (rt::truthy(&v_raw) && rt::contains(&rt::g(n::G_CLAUSE_STARTS), &rt::method(&rt::lower(&rt::index(&rt::split(&v_raw)?, &V::Int(0))?)?, "strip", &[rt::k(K + 19 /* .,! */).clone()], &[])?)?) {
            return Ok(V::None);
        }
        if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 20 /* \\b(?:is|are|was|were|isn'?t|aren'?t)\\b */).clone(), { let o21 = v_bare.clone(); if rt::truthy(&o21) { o21 } else { rt::k(K + 1 /*  */).clone() } }, V::Int(2)], &[])?) {
            return Ok(V::None);
        }
        if (!rt::truthy(&v_bare) || rt::truthy(&rt::method(&rt::g(n::G_NOT_A_THING), "search", &[v_bare.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NOT_A_THING), "search", &[v_raw.clone()], &[])?)) {
            return Ok(V::None);
        }
        if rt::truthy(&rt::method(&rt::g(n::G_ASKS), "search", &[v_bare.clone()], &[])?) {
            return Ok(V::None);
        }
        v_who = self::_a_pet_in_the_reason(&[v_said.clone(), v_found.clone()])?;
        if rt::truthy(&v_who) {
            v_answer = if rt::isa(&v_memory, &[B::dict]) { rt::index(&self::_last_answer(&[v_memory.clone()])?, &V::Int(0))? } else { rt::k(K + 1 /*  */).clone() };
            if (rt::truthy(&v_answer) && rt::truthy(&rt::method(&rt::g(n::G_NOT_WITH_A_PET), "search", &[v_answer.clone()], &[])?)) {
                v_said_as = if (rt::truthy(&rt::method(&v_who, "endswith", &[rt::k(K + 21 /* s */).clone()], &[])?) || rt::eq_str(&v_who, "children")) { v_who.clone() } else { rt::add(rt::k(K + 23 /* a  */), &v_who)? };
                return Ok(V::tuple(vec![rt::k(K + 18 /* pet */).clone(), v_said_as.clone(), v_said_as.clone()]));
            }
        }
        return Ok(V::tuple(vec![v_kind.clone(), v_shown.clone(), v_bare.clone()]));
    }
    return Ok(V::None);
}
static SIG_reads_as_a_limit: rt::Sig = rt::Sig { name: "reads_as_a_limit", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when every word of the line is the limit and none of it is a subject of its own.
pub fn only_a_limit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    let r22: Result<(), rt::Exc> = 't22: {
        let _ = rt::tr!('t22, rt::import_from(crate::memory::facts::ID, "a_limit_on_the_plan"));
        Ok(())
    };
    if let Err(e22) = r22 {
        {
            return Ok(V::Bool(false));
        }
    }
    v_said = rt::method(&rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::str(&{ let o23 = v_text.clone(); if rt::truthy(&o23) { o23 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?, "strip", &[rt::k(K + 12 /*  .,!;: */).clone()], &[])?;
    if (!rt::truthy(&v_said) || rt::gt(&V::int(rt::len(&self::words_of(&[v_said.clone()])?)?), &rt::g(n::G_LONGEST))?) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G__LEAVES_IT_OUT), "match", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    let r24: Result<(), rt::Exc> = 't24: {
        if !rt::eq_str(&rt::tr!('t24, crate::memory::facts::a_limit_on_the_plan(&[v_said.clone()])), "move") {
            return Ok(V::Bool(false));
        }
        Ok(())
    };
    if let Err(e24) = r24 {
        {
            return Ok(V::Bool(false));
        }
    }
    v_words = V::list({ let mut l25: Vec<V> = Vec::new();
    for x26 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), rt::lower(&v_said)?], &[])?)? {
    let v_word = x26;
    l25.push(rt::method(&v_word, "strip", &[rt::k(K + 25 /* ' */).clone()], &[])?);
    }
l25 });
    return Ok(V::Bool((rt::truthy(&v_words) && { let mut r29 = true;
    'g29: for x30 in rt::iter(&v_words)? {
    let v_word = x30;
    if !(rt::contains(&rt::g(n::G__MOVE_WORDS), &v_word)? || rt::contains(&rt::g(n::G__LIMIT_FRAME), &v_word)?) { r29 = false; break 'g29; }
    }
r29 })));
}
static SIG_only_a_limit: rt::Sig = rt::Sig { name: "only_a_limit", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// "a dog and a toddler" from a line that names both of them.
pub fn _everyone_in_the_house(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_found = a[1].clone();
    let mut v_names = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_more = V::Undef;
    let mut v_seen = V::Undef;
    let mut v_out = V::Undef;
    let mut v_name = V::Undef;
    v_names = V::list(vec![{ let o32 = rt::get(&rt::method(&v_found, "groupdict", &[], &[])?, rt::k(K + 8 /* who */))?; if rt::truthy(&o32) { o32 } else { { let o31 = rt::get(&rt::method(&v_found, "groupdict", &[], &[])?, rt::k(K + 26 /* who2 */))?; if rt::truthy(&o31) { o31 } else { rt::k(K + 1 /*  */).clone() } } } }]);
    v_rest = rt::slice(&v_line, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?;
    'l33: loop {
        v_more = rt::method(&rt::g(n::G_ALSO_THERE), "match", &[v_rest.clone()], &[])?;
        if !rt::truthy(&v_more) {
            break 'l33;
        }
        let _ = rt::method(&v_names, "append", &[rt::method(&v_more, "group", &[rt::k(K + 27 /* who3 */).clone()], &[])?], &[])?;
        v_rest = rt::slice(&v_rest, &rt::method(&v_more, "end", &[], &[])?, &V::None, &V::None)?;
    }
    let p34_0 = rt::b(B::set, &[], &[])?;
    let p34_1 = V::list(vec![]);
    v_seen = p34_0;
    v_out = p34_1;
    'l36: for x35 in rt::iter(&v_names)? {
        v_name = x35;
        v_name = rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&v_name)?], &[])?;
        if (!rt::truthy(&v_name) || rt::contains(&v_seen, &rt::lower(&v_name)?)?) {
            continue 'l36;
        }
        let _ = rt::method(&v_seen, "add", &[rt::lower(&v_name)?], &[])?;
        let _ = rt::method(&v_out, "append", &[if (rt::truthy(&rt::method(&v_name, "endswith", &[rt::k(K + 21 /* s */).clone()], &[])?) || rt::contains(rt::k(K + 28), &v_name)?) { v_name.clone() } else { rt::add(rt::k(K + 23 /* a  */), &v_name)? }], &[])?;
    }
    return Ok(rt::method(rt::k(K + 29 /*  and  */), "join", &[v_out.clone()], &[])?);
}
static SIG__everyone_in_the_house: rt::Sig = rt::Sig { name: "_everyone_in_the_house", params: &["line", "found"], positional: 2, vararg: false, kwarg: false };

/// The answer as sentences, each split at the commas that open a new step.
pub fn _pieces(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_pieces = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_clauses = V::Undef;
    v_pieces = V::list(vec![]);
    'l39: for x37 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 30 /* (?<=[.!?])\\s+ */).clone(), rt::str(&{ let o38 = v_answer.clone(); if rt::truthy(&o38) { o38 } else { rt::k(K + 1 /*  */).clone() } })], &[])?)? {
        v_sentence = x37;
        v_sentence = rt::strip(&v_sentence)?;
        if !rt::truthy(&v_sentence) {
            continue 'l39;
        }
        v_clauses = V::list({ let mut l40: Vec<V> = Vec::new();
        for x41 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 31 /* ,\\s+(?=[a-z]) */).clone(), v_sentence.clone()], &[])?)? {
        let v_clause = x41;
        if !rt::truthy(&rt::strip(&v_clause)?) { continue; }
        l40.push(rt::strip(&v_clause)?);
        }
l40 });
        let _ = rt::method(&v_pieces, "append", &[V::tuple(vec![v_sentence.clone(), v_clauses.clone()])], &[])?;
    }
    return Ok(v_pieces.clone());
}
static SIG__pieces: rt::Sig = rt::Sig { name: "_pieces", params: &["answer"], positional: 1, vararg: false, kwarg: false };

/// [(clause, sentence)] - the steps of an answer, in the order they were given.
pub fn _steps(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_clauses = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_step = V::Undef;
    v_out = V::list(vec![]);
    'l43: for x42 in rt::iter(&self::_pieces(&[v_answer.clone()])?)? {
        let w44 = x42;
        let u44 = rt::unpack(&w44, 2)?;
        v_sentence = u44[0].clone();
        v_clauses = u44[1].clone();
        'l46: for x45 in rt::iter(&v_clauses)? {
            v_clause = x45;
            'l48: for x47 in rt::iter(&rt::b(B::re_split, &[rt::g(n::G_AND_STEP), v_clause.clone()], &[])?)? {
                v_step = x47;
                v_step = rt::method(&v_step, "strip", &[rt::k(K + 32 /*  .,;: */).clone()], &[])?;
                if rt::truthy(&v_step) {
                    let _ = rt::method(&v_out, "append", &[V::tuple(vec![v_step.clone(), v_sentence.clone()])], &[])?;
                }
            }
        }
    }
    return Ok(v_out.clone());
}
static SIG__steps: rt::Sig = rt::Sig { name: "_steps", params: &["answer"], positional: 1, vararg: false, kwarg: false };

/// Whether a clause names the thing, by that thing's own forms: "oven cleaner" and "cleaner".
///
/// A two-word thing is also found with the joining word left out, and with the words the other way
/// round, because a person says "bicarbonate of soda" and a thing's bare form drops the "of".
pub fn _names(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    let mut v_thing = a[1].clone();
    let mut v_forms = V::Undef;
    let mut v_words = V::Undef;
    let mut v_want = V::Undef;
    let mut v_got = V::Undef;
    let mut v_start = V::Undef;
    let mut v_window = V::Undef;
    v_forms = crate::memory::topics::forms(&[v_thing.clone()])?;
    v_words = rt::b(B::set, &[self::words_of(&[v_clause.clone()])?], &[])?;
    if rt::meets(&v_forms, &v_words)? {
        return Ok(V::Bool(true));
    }
    v_want = V::list({ let mut l49: Vec<V> = Vec::new();
    for x50 in rt::iter(&self::words_of(&[v_thing.clone()])?)? {
    let v_word = x50;
    if !!rt::contains(&rt::g(n::G_JOINING), &v_word)? { continue; }
    l49.push(v_word.clone());
    }
l49 });
    if rt::lt(&V::int(rt::len(&v_want)?), &V::Int(2))? {
        return Ok(V::Bool(false));
    }
    v_got = V::list({ let mut l51: Vec<V> = Vec::new();
    for x52 in rt::iter(&self::words_of(&[v_clause.clone()])?)? {
    let v_word = x52;
    if !!rt::contains(&rt::g(n::G_JOINING), &v_word)? { continue; }
    l51.push(v_word.clone());
    }
l51 });
    'l54: for x53 in rt::iter(&rt::b(B::range, &[rt::add(&rt::sub(&V::int(rt::len(&v_got)?), &V::int(rt::len(&v_want)?))?, &V::Int(1))?], &[])?)? {
        v_start = x53;
        v_window = rt::slice(&v_got, &v_start, &rt::add(&v_start, &V::int(rt::len(&v_want)?))?, &V::None)?;
        if { let mut r55 = true;
        'g55: for x56 in rt::iter(&rt::b(B::zip, &[v_window.clone(), v_want.clone()], &[])?)? {
        let u57 = rt::unpack(&x56, 2)?;
        let v_one = u57[0].clone();
        let v_other = u57[1].clone();
        if !(rt::eq(&v_one, &v_other) || rt::contains(&crate::memory::topics::forms(&[v_other.clone()])?, &v_one)?) { r55 = false; break 'g55; }
        }
r55 } {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__names: rt::Sig = rt::Sig { name: "_names", params: &["clause", "thing"], positional: 2, vararg: false, kwarg: false };

/// The first step of the answer that names the thing, or "" if the answer never does.
pub fn _first_with(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_thing = a[1].clone();
    let mut v_clause = V::Undef;
    let mut v__ = V::Undef;
    'l59: for x58 in rt::iter(&self::_steps(&[v_answer.clone()])?)? {
        let w60 = x58;
        let u60 = rt::unpack(&w60, 2)?;
        v_clause = u60[0].clone();
        v__ = u60[1].clone();
        if rt::truthy(&self::_names(&[v_clause.clone(), v_thing.clone()])?) {
            return Ok(v_clause.clone());
        }
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__first_with: rt::Sig = rt::Sig { name: "_first_with", params: &["answer", "thing"], positional: 2, vararg: false, kwarg: false };

/// True when the thing is said as an amount: "the same weight of soft butter", "325ml water".
pub fn _the_amount_of_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    let mut v_thing = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_wanted = V::Undef;
    let mut v_place = V::Undef;
    let mut v_word = V::Undef;
    let mut v_before = V::Undef;
    v_words = self::words_of(&[v_clause.clone()])?;
    v_wanted = rt::sub(&rt::b(B::set, &[self::words_of(&[v_thing.clone()])?], &[])?, &rt::g(n::G_JOINING))?;
    'l62: for x61 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w63 = x61;
        let u63 = rt::unpack(&w63, 2)?;
        v_place = u63[0].clone();
        v_word = u63[1].clone();
        if !rt::contains(&v_wanted, &v_word)? {
            continue 'l62;
        }
        v_before = rt::slice(&v_words, &rt::b(B::max, &[V::Int(0), rt::sub(&v_place, &V::Int(4))?], &[])?, &v_place, &V::None)?;
        if ({ let mut r64 = false;
        'g64: for x65 in rt::iter(&v_before)? {
        let v_one = x65;
        if rt::contains(&rt::g(n::G_AN_AMOUNT), &v_one)? { r64 = true; break 'g64; }
        }
r64 } || rt::truthy(&rt::b(B::re_search, &[rt::k(K + 33 /* \\d */).clone(), rt::method(rt::k(K + 3 /*   */), "join", &[v_before.clone()], &[])?], &[])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_amount_of_it: rt::Sig = rt::Sig { name: "_the_amount_of_it", params: &["clause", "thing"], positional: 2, vararg: false, kwarg: false };

/// True when the thing is one item of a measured list: "500g flour, 7g yeast, 10g salt".
///
/// The shopping list a recipe opens with reads as a step - "Mix 500g strong white flour, 7g yeast,
/// 10g salt and 325ml warm water into a soft dough" starts with the verb "mix" - so a limit that
/// landed on the yeast was answered "skip the yeast" and handed back the rest of a yeasted loaf,
/// which is not a bread anyone can make. The verb is about the list, not about the thing: three or
/// more measured items with the thing among them make it a list, and the knowledge base keeps the
/// turn.
pub fn _among_measured_things(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    let mut v_thing = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_parts = V::Undef;
    v_words = rt::lower(&rt::str(&{ let o66 = v_clause.clone(); if rt::truthy(&o66) { o66 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if (!rt::truthy(&v_thing) || !rt::truthy(&rt::method(&rt::g(n::G_MEASURED), "search", &[v_words.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    v_parts = V::list({ let mut l67: Vec<V> = Vec::new();
    for x68 in rt::iter(&rt::method(&rt::g(n::G_MEASURED_PARTS), "split", &[v_words.clone()], &[])?)? {
    let v_part = x68;
    if !rt::truthy(&rt::strip(&v_part)?) { continue; }
    l67.push(rt::strip(&v_part)?);
    }
l67 });
    if rt::lt(&V::int(rt::len(&v_parts)?), &V::Int(3))? {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r69 = false;
    'g69: for x70 in rt::iter(&v_parts)? {
    let v_part = x70;
    if rt::truthy(&self::_names(&[v_part.clone(), v_thing.clone()])?) { r69 = true; break 'g69; }
    }
r69 }));
}
static SIG__among_measured_things: rt::Sig = rt::Sig { name: "_among_measured_things", params: &["clause", "thing"], positional: 2, vararg: false, kwarg: false };

/// True for a step of an answer that only names a thing: "7g dried yeast", "350ml warm water".
///
/// A list of what a job is made of is not a set of steps: bread without the yeast is not bread
/// with one step fewer, and the answer to "i havent got any yeast" is the one that says what to
/// make instead. So a limit that lands on a thing on a list is not answered from the steps; the
/// knowledge base keeps the turn and answers the line itself.
pub fn is_a_thing_on_a_list(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    let mut v_thing = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_tidied = V::Undef;
    v_said = rt::strip(&rt::str(&{ let o71 = v_clause.clone(); if rt::truthy(&o71) { o71 } else { rt::k(K + 1 /*  */).clone() } }))?;
    v_tidied = self::_tidy(&[v_said.clone()])?;
    if (rt::truthy(&v_tidied) && !rt::truthy(&rt::method(&rt::g(n::G_MEASURED), "search", &[v_tidied.clone()], &[])?)) {
        v_said = v_tidied.clone();
    }
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&self::_among_measured_things(&[v_said.clone(), v_thing.clone()])?) || rt::truthy(&self::_the_amount_of_it(&[v_said.clone(), v_thing.clone()])?)) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((!rt::truthy(&rt::method(&rt::g(n::G_STEP), "match", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_SAID_OF_IT), "search", &[v_said.clone()], &[])?))));
}
static SIG_is_a_thing_on_a_list: rt::Sig = rt::Sig { name: "is_a_thing_on_a_list", params: &["clause", "thing"], positional: 2, vararg: false, kwarg: false };

/// True when the turn before this one was an answer to a how-to, not the bot's own chatter.
pub fn after_an_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    return Ok(crate::memory::tried::after_an_answer(&[v_memory.clone()])?);
}
static SIG_after_an_answer: rt::Sig = rt::Sig { name: "after_an_answer", params: &["memory"], positional: 1, vararg: false, kwarg: false };

pub fn _last_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_asked = V::Undef;
    v_turns = V::list({ let mut l72: Vec<V> = Vec::new();
    for x73 in rt::iter(&{ let o74 = rt::get(&v_memory, rt::k(K + 34 /* turns */))?; if rt::truthy(&o74) { o74 } else { V::list(vec![]) } })? {
    let v_turn = x73;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l72.push(v_turn.clone());
    }
l72 });
    if !rt::truthy(&v_turns) {
        return Ok(rt::k(K + 35).clone());
    }
    v_last = rt::index(&v_turns, &V::Int(-1))?;
    v_asked = if rt::gt(&V::int(rt::len(&v_turns)?), &V::Int(1))? { rt::str(&{ let o75 = rt::get(&rt::index(&v_turns, &V::Int(-2))?, rt::k(K + 36 /* user */))?; if rt::truthy(&o75) { o75 } else { rt::k(K + 1 /*  */).clone() } }) } else { rt::str(&{ let o76 = rt::get(&{ let o78 = rt::get(&v_memory, rt::k(K + 37 /* last_answer */))?; if rt::truthy(&o78) { o78 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 38 /* question */))?; if rt::truthy(&o76) { o76 } else { rt::k(K + 1 /*  */).clone() } }) };
    return Ok(V::tuple(vec![rt::str(&{ let o79 = rt::get(&v_last, rt::k(K + 39 /* bot */))?; if rt::truthy(&o79) { o79 } else { rt::k(K + 1 /*  */).clone() } }), v_asked.clone()]));
}
static SIG__last_answer: rt::Sig = rt::Sig { name: "_last_answer", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when this limit is answered from the last answer's own steps.
///
/// `answers` stands down on this and not on `reads_as_a_limit`, because not every limit is about
/// the answer just given: "how do i clean my oven" then "i dont have any eggs" is a cooking
/// question, and the answer that helps it is about what replaces an egg in a cake. Only a thing
/// the answer itself asks for, or a product missing after a how-to, belongs here.
pub fn reads_the_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_limit = V::Undef;
    let mut v_kind = V::Undef;
    let mut v__thing = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_answer = V::Undef;
    let mut v__asked = V::Undef;
    let mut v_named = V::Undef;
    if !rt::truthy(&self::after_an_answer(&[v_memory.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_limit = self::reads_as_a_limit(&[v_text.clone(), v_memory.clone()])?;
    if !rt::truthy(&v_limit) {
        return Ok(V::Bool(false));
    }
    let w80 = v_limit.clone();
    let u80 = rt::unpack(&w80, 3)?;
    v_kind = u80[0].clone();
    v__thing = u80[1].clone();
    v_bare = u80[2].clone();
    let w81 = self::_last_answer(&[v_memory.clone()])?;
    let u81 = rt::unpack(&w81, 2)?;
    v_answer = u81[0].clone();
    v__asked = u81[1].clone();
    if !rt::truthy(&v_answer) {
        return Ok(V::Bool(false));
    }
    if rt::eq_str(&v_kind, "pet") {
        return Ok(V::Bool(!rt::is_none(&self::_with_a_pet(&[v_answer.clone(), v_bare.clone()])?)));
    }
    v_named = self::_first_with(&[v_answer.clone(), v_bare.clone()])?;
    if rt::truthy(&v_named) {
        return Ok(V::Bool(!rt::truthy(&self::is_a_thing_on_a_list(&[v_named.clone(), v_bare.clone()])?)));
    }
    if rt::truthy(&self::_without_the_appliance(&[v_bare.clone(), v_answer.clone(), v_memory.clone()])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::truthy(&crate::memory::tried::asks_for_a_fix(&[v_memory.clone()])?) && (rt::truthy(&self::_about_the_job(&[v_bare.clone(), v_memory.clone()])?) || rt::truthy(&self::_a_fault_in_the_line_answered(&[v_memory.clone()])?)) && !rt::truthy(&self::a_detail_of_a_fault(&[v_memory.clone(), v_bare.clone()])?))));
}
static SIG_reads_the_answer: rt::Sig = rt::Sig { name: "reads_the_answer", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The person's line that the answer above was written for.
pub fn _the_line_answered(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turn = V::Undef;
    'l88: for x82 in rt::iter(&rt::b(B::reversed, &[V::list({ let mut l83: Vec<V> = Vec::new();
    for x84 in rt::iter(&{ let o85 = rt::get(&{ let o87 = v_memory.clone(); if rt::truthy(&o87) { o87 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 34 /* turns */))?; if rt::truthy(&o85) { o85 } else { V::list(vec![]) } })? {
    let v_turn = x84;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l83.push(v_turn.clone());
    }
l83 })], &[])?)? {
        v_turn = x82;
        if rt::truthy(&rt::get(&v_turn, rt::k(K + 39 /* bot */))?) {
            return Ok(rt::str(&{ let o89 = rt::get(&v_turn, rt::k(K + 36 /* user */))?; if rt::truthy(&o89) { o89 } else { rt::k(K + 1 /*  */).clone() } }));
        }
    }
    return Ok(rt::str(&{ let o90 = rt::get(&{ let o92 = rt::get(&{ let o94 = v_memory.clone(); if rt::truthy(&o94) { o94 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 37 /* last_answer */))?; if rt::truthy(&o92) { o92 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 38 /* question */))?; if rt::truthy(&o90) { o90 } else { rt::k(K + 1 /*  */).clone() } }));
}
static SIG__the_line_answered: rt::Sig = rt::Sig { name: "_the_line_answered", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the answer above was written for a thing that has gone wrong.
pub fn _a_fault_in_the_line_answered(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reported = V::Undef;
    v_reported = self::_the_line_answered(&[v_memory.clone()])?;
    return Ok(V::Bool((rt::truthy(&v_reported) && rt::truthy(&rt::method(&rt::g(crate::memory::tried::n::G_FAULT), "search", &[rt::lower(&v_reported)?], &[])?))));
}
static SIG__a_fault_in_the_line_answered: rt::Sig = rt::Sig { name: "_a_fault_in_the_line_answered", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the thing they lack is part of the job the answer above was for.
///
/// "my shower has no water pressure" and "i have no eggs" are not about the fruit fly answer
/// above them, and saying "You don't need water pressure for that" hung an answer about flies on
/// a fault in a shower. What a how-to may call unnecessary is a product of its own job, so the
/// thing has to be named by the line that was answered or by the answer itself.
pub fn _about_the_job(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_bare = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_named_words = V::Undef;
    let mut v_word = V::Undef;
    v_named_words = rt::b(B::set, &[], &[])?;
    'l96: for x95 in rt::iter(&self::words_of(&[self::_the_line_answered(&[v_memory.clone()])?])?)? {
        v_word = x95;
        if (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))? && !rt::contains(&rt::g(crate::memory::topics::n::G_STOPWORDS), &v_word)?) {
            let z97 = crate::memory::topics::forms(&[v_word.clone()])?;
            rt::ior(&mut v_named_words, &z97)?;
        }
    }
    if !rt::truthy(&v_named_words) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r98 = false;
    'g98: for x99 in rt::iter(&self::words_of(&[v_bare.clone()])?)? {
    let v_word = x99;
    if !(rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))? && !rt::contains(&rt::g(crate::memory::topics::n::G_STOPWORDS), &v_word)?) { continue; }
    if rt::meets(&v_named_words, &crate::memory::topics::forms(&[v_word.clone()])?)? { r98 = true; break 'g98; }
    }
r98 }));
}
static SIG__about_the_job: rt::Sig = rt::Sig { name: "_about_the_job", params: &["bare", "memory"], positional: 2, vararg: false, kwarg: false };

/// The reply a limit on the last answer deserves, or None to leave the turn alone.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_reply = V::Undef;
    v_reply = self::_limit_reply(&[v_text.clone(), v_memory.clone()])?;
    if rt::truthy(&v_reply) {
        let w101 = { let mut d100 = rt::Dict::default();
rt::dict_put(&mut d100, rt::k(K + 40 /* said */).clone(), v_reply.clone())?;
rt::dict_put(&mut d100, rt::k(K + 41 /* steps */).clone(), self::_steps_the_limit_left(&[v_text.clone(), v_memory.clone()])?)?;
V::dict(d100) };
        rt::set_index(&v_memory, rt::k(K + 42 /* limit */), w101)?;
    }
    return Ok(v_reply.clone());
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The first step the limit left, when the line right after it asks for the move.
///
/// A limit reply is read from the answer behind it, so the answer is no longer the turn on the
/// screen: the move ask would find nothing to pick from and stop at a search hedge, when the step
/// it wants is the first one the limit kept.
pub fn move_after_a_limit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_record = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_line = V::Undef;
    let mut v_steps = V::Undef;
    let mut v_step = V::Undef;
    v_record = rt::get(&v_memory, rt::k(K + 42 /* limit */))?;
    if !rt::isa(&v_record, &[B::dict]) {
        return Ok(V::None);
    }
    v_turns = V::list({ let mut l102: Vec<V> = Vec::new();
    for x103 in rt::iter(&{ let o104 = rt::get(&v_memory, rt::k(K + 34 /* turns */))?; if rt::truthy(&o104) { o104 } else { V::list(vec![]) } })? {
    let v_turn = x103;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l102.push(v_turn.clone());
    }
l102 });
    if (!rt::truthy(&v_turns) || !rt::eq(&rt::strip(&rt::str(&{ let o106 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 39 /* bot */))?; if rt::truthy(&o106) { o106 } else { rt::k(K + 1 /*  */).clone() } }))?, &rt::strip(&rt::str(&{ let o105 = rt::get(&v_record, rt::k(K + 40 /* said */))?; if rt::truthy(&o105) { o105 } else { rt::k(K + 1 /*  */).clone() } }))?)) {
        let _ = rt::method(&v_memory, "pop", &[rt::k(K + 42 /* limit */).clone(), V::None], &[])?;
        return Ok(V::None);
    }
    v_line = rt::strip(&rt::str(&{ let o107 = v_text.clone(); if rt::truthy(&o107) { o107 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if (!rt::truthy(&rt::method(&rt::g(n::G_MOVE), "search", &[v_line.clone()], &[])?) || rt::gt(&V::int(rt::len(&self::words_of(&[v_line.clone()])?)?), &V::Int(8))?) {
        return Ok(V::None);
    }
    if (rt::truthy(&crate::memory::topics::pairing(&[v_line.clone()])?) || !rt::truthy(&self::_names_no_thing(&[v_line.clone()])?)) {
        return Ok(V::None);
    }
    v_steps = V::list({ let mut l108: Vec<V> = Vec::new();
    for x109 in rt::iter(&{ let o110 = rt::get(&v_record, rt::k(K + 41 /* steps */))?; if rt::truthy(&o110) { o110 } else { V::list(vec![]) } })? {
    let v_step = x109;
    if !rt::truthy(&v_step) { continue; }
    l108.push(v_step.clone());
    }
l108 });
    if !rt::truthy(&v_steps) {
        return Ok(V::None);
    }
    v_step = rt::method(&rt::strip(&rt::index(&v_steps, &V::Int(0))?)?, "rstrip", &[rt::k(K + 43 /* .  */).clone()], &[])?;
    if !rt::truthy(&v_step) {
        return Ok(V::None);
    }
    return Ok(rt::add(&rt::add(&rt::add(rt::k(K + 44 /* I would start here:  */), &rt::lower(&rt::index(&v_step, &V::Int(0))?)?)?, &rt::slice(&v_step, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 45 /* . */))?);
}
static SIG_move_after_a_limit: rt::Sig = rt::Sig { name: "move_after_a_limit", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the line names nothing of its own: "whats the first thing to change".
pub fn _names_no_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l111: Vec<V> = Vec::new();
    for x112 in rt::iter(&self::words_of(&[v_line.clone()])?)? {
    let v_word = x112;
    if !(!rt::contains(&rt::g(crate::memory::topics::n::G_STOPWORDS), &v_word)? && !rt::contains(&rt::g(n::G_MOVE_ASKS), &v_word)? && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(1))?) { continue; }
    l111.push(v_word.clone());
    }
l111 });
    return Ok(V::Bool(!rt::truthy(&v_words)));
}
static SIG__names_no_thing: rt::Sig = rt::Sig { name: "_names_no_thing", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The steps of the last answer that the limit does not rule out.
pub fn _steps_the_limit_left(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_limit = V::Undef;
    let mut v_answer = V::Undef;
    let mut v__asked = V::Undef;
    let mut v_kind = V::Undef;
    let mut v__thing = V::Undef;
    let mut v_bare = V::Undef;
    v_limit = self::reads_as_a_limit(&[v_text.clone(), v_memory.clone()])?;
    let w113 = self::_last_answer(&[v_memory.clone()])?;
    let u113 = rt::unpack(&w113, 2)?;
    v_answer = u113[0].clone();
    v__asked = u113[1].clone();
    if (!rt::truthy(&v_limit) || !rt::truthy(&v_answer)) {
        return Ok(V::list(vec![]));
    }
    let w114 = v_limit.clone();
    let u114 = rt::unpack(&w114, 3)?;
    v_kind = u114[0].clone();
    v__thing = u114[1].clone();
    v_bare = u114[2].clone();
    if rt::eq_str(&v_kind, "pet") {
        return Ok(V::list({ let mut l115: Vec<V> = Vec::new();
        for x116 in rt::iter(&self::_steps(&[v_answer.clone()])?)? {
        let u117 = rt::unpack(&x116, 2)?;
        let v_step = u117[0].clone();
        let v__ = u117[1].clone();
        if !!rt::truthy(&rt::method(&rt::g(n::G_NOT_WITH_A_PET), "search", &[v_step.clone()], &[])?) { continue; }
        l115.push(v_step.clone());
        }
l115 }));
    }
    return Ok(V::list({ let mut l118: Vec<V> = Vec::new();
    for x119 in rt::iter(&self::_steps(&[v_answer.clone()])?)? {
    let u120 = rt::unpack(&x119, 2)?;
    let v_step = u120[0].clone();
    let v__ = u120[1].clone();
    if !!rt::truthy(&self::_names(&[v_step.clone(), v_bare.clone()])?) { continue; }
    l118.push(v_step.clone());
    }
l118 }));
}
static SIG__steps_the_limit_left: rt::Sig = rt::Sig { name: "_steps_the_limit_left", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the line says the fault again, in the words of the answer that was just given.
///
/// "my boiler is broken" then "no hot water" is the same fault twice: the person is not telling the
/// answer that it may leave the water out, they are telling it what the boiler is doing wrong. The
/// knowledge base holds the boiler card, so this reader stands down where a product would have been
/// cut out of the answer.
pub fn a_detail_of_a_fault(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_bare = a[1].clone();
    let mut v_reported = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G_A_DETAIL_OF_THE_FAULT), "match", &[rt::method(rt::k(K + 3 /*   */), "join", &[rt::split(&rt::str(&{ let o121 = v_bare.clone(); if rt::truthy(&o121) { o121 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?], &[])?) {
        return Ok(V::Bool(false));
    }
    v_reported = rt::k(K + 1 /*  */).clone();
    'l128: for x122 in rt::iter(&rt::b(B::reversed, &[V::list({ let mut l123: Vec<V> = Vec::new();
    for x124 in rt::iter(&{ let o125 = rt::get(&{ let o127 = v_memory.clone(); if rt::truthy(&o127) { o127 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 34 /* turns */))?; if rt::truthy(&o125) { o125 } else { V::list(vec![]) } })? {
    let v_t = x124;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l123.push(v_t.clone());
    }
l123 })], &[])?)? {
        v_turn = x122;
        if rt::truthy(&rt::get(&v_turn, rt::k(K + 39 /* bot */))?) {
            v_reported = rt::str(&{ let o129 = rt::get(&v_turn, rt::k(K + 36 /* user */))?; if rt::truthy(&o129) { o129 } else { rt::k(K + 1 /*  */).clone() } });
            break 'l128;
        }
    }
    if !rt::truthy(&v_reported) {
        return Ok(V::Bool(false));
    }
    v_line = rt::lower(&v_reported)?;
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_A_HEATING_FAULT), "search", &[v_line.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(crate::memory::tried::n::G_FAULT), "search", &[v_line.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_LEAKING_FAULT), "search", &[v_line.clone()], &[])?) && !rt::truthy(&crate::memory::tried::buying(&[v_memory.clone()])?))));
}
static SIG_a_detail_of_a_fault: rt::Sig = rt::Sig { name: "a_detail_of_a_fault", params: &["memory", "bare"], positional: 2, vararg: false, kwarg: false };

/// What to cook without it, when the answer in front needs the thing that has gone.
pub fn _without_the_appliance(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_answer = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_name = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_understood = V::Undef;
    let mut v_alternative = V::Undef;
    v_name = rt::lower(&rt::strip(&rt::str(&{ let o130 = v_thing.clone(); if rt::truthy(&o130) { o130 } else { rt::k(K + 1 /*  */).clone() } }))?)?;
    if !rt::contains(&rt::g(n::G_APPLIANCES), &v_name)? {
        return Ok(V::None);
    }
    let _ = rt::import_from(crate::knowledge::ID, "cooking")?;
    v_asked = rt::add(rt::k(K + 46 /* what can i cook with no  */), &v_name)?;
    v_understood = { let mut d131 = rt::Dict::default();
rt::dict_put(&mut d131, rt::k(K + 47 /* clean */).clone(), v_asked.clone())?;
rt::dict_put(&mut d131, rt::k(K + 48 /* words */).clone(), rt::split(&v_asked)?)?;
rt::dict_put(&mut d131, rt::k(K + 49 /* excludes */).clone(), V::list(vec![v_name.clone()]))?;
rt::dict_put(&mut d131, rt::k(K + 50 /* constraint */).clone(), V::Bool(true))?;
V::dict(d131) };
    if !rt::truthy(&crate::knowledge::cooking::missing(&[v_understood.clone()])?) {
        return Ok(V::None);
    }
    if !rt::truthy(&crate::knowledge::cooking::unusable(&[v_answer.clone(), v_understood.clone()])?) {
        return Ok(V::None);
    }
    v_alternative = crate::knowledge::cooking::without(&[v_understood.clone()])?;
    if !rt::truthy(&v_alternative) {
        return Ok(V::None);
    }
    v_alternative = rt::add(&rt::method(&rt::slice(&v_alternative, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_alternative, &V::Int(1), &V::None, &V::None)?)?;
    return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_NO_APPLIANCE), v_memory.clone(), v_name.clone()])?, "format", &[], &[("thing", v_name.clone()), ("answer", v_alternative.clone())])?);
}
static SIG__without_the_appliance: rt::Sig = rt::Sig { name: "_without_the_appliance", params: &["thing", "answer", "memory"], positional: 3, vararg: false, kwarg: false };

/// The reply a limit on the last answer deserves, or None to leave the turn alone.
pub fn _limit_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_limit = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_answer = V::Undef;
    let mut v__asked = V::Undef;
    let mut v_steps = V::Undef;
    let mut v_named = V::Undef;
    let mut v_alternative = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_verbatim = V::Undef;
    if !rt::truthy(&self::after_an_answer(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    v_limit = self::reads_as_a_limit(&[v_text.clone(), v_memory.clone()])?;
    if !rt::truthy(&v_limit) {
        return Ok(V::None);
    }
    let w132 = v_limit.clone();
    let u132 = rt::unpack(&w132, 3)?;
    v_kind = u132[0].clone();
    v_thing = u132[1].clone();
    v_bare = u132[2].clone();
    let w133 = self::_last_answer(&[v_memory.clone()])?;
    let u133 = rt::unpack(&w133, 2)?;
    v_answer = u133[0].clone();
    v__asked = u133[1].clone();
    if !rt::truthy(&v_answer) {
        return Ok(V::None);
    }
    if rt::eq_str(&v_kind, "pet") {
        return Ok(self::_with_a_pet(&[v_answer.clone(), v_bare.clone()])?);
    }
    if rt::truthy(&self::a_detail_of_a_fault(&[v_memory.clone(), v_bare.clone()])?) {
        return Ok(V::None);
    }
    v_steps = self::_steps(&[v_answer.clone()])?;
    if !rt::truthy(&v_steps) {
        return Ok(V::None);
    }
    v_named = self::_first_with(&[v_answer.clone(), v_bare.clone()])?;
    if !rt::truthy(&v_named) {
        v_alternative = self::_without_the_appliance(&[v_bare.clone(), v_answer.clone(), v_memory.clone()])?;
        if rt::truthy(&v_alternative) {
            return Ok(v_alternative.clone());
        }
        if (!rt::truthy(&self::_a_fault_in_the_line_answered(&[v_memory.clone()])?) || !rt::truthy(&crate::memory::tried::asks_for_a_fix(&[v_memory.clone()])?)) {
            return Ok(V::None);
        }
        return Ok(self::_say(&[rt::add(&rt::add(rt::k(K + 51 /* You don't need  */), &v_thing)?, rt::k(K + 52 /*  for that:  */))?, self::_up_to_words(&[self::_kept(&[v_answer.clone(), v_bare.clone()])?])?])?);
    }
    if rt::truthy(&self::is_a_thing_on_a_list(&[v_named.clone(), v_bare.clone()])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&self::_names(&[rt::index(&rt::index(&v_steps, &V::Int(0))?, &V::Int(0))?, v_bare.clone()])?) && rt::truthy(&self::_holds_on(&[v_answer.clone(), v_bare.clone()])?)) {
        return Ok(self::_needs_it(&[v_thing.clone(), v_answer.clone()])?);
    }
    v_kept = self::_without_a_repeated_time(&[self::_kept(&[v_answer.clone(), v_bare.clone()])?])?;
    if !rt::truthy(&v_kept) {
        return Ok(V::None);
    }
    v_verbatim = if rt::truthy(&self::_names(&[v_named.clone(), v_thing.clone()])?) { v_thing.clone() } else { self::_bare_phrase(&[v_named.clone(), v_bare.clone()])? };
    return Ok(self::_say(&[rt::add(&rt::add(rt::k(K + 53 /* Skip the  */), &v_verbatim)?, rt::k(K + 54 /* :  */))?, self::_up_to_words(&[v_kept.clone()])?])?);
}
static SIG__limit_reply: rt::Sig = rt::Sig { name: "_limit_reply", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The answer with the steps that name the thing cut out, one entry for each sentence left.
///
/// Whole sentences and not single clauses, because a clause of a repair is not a repair: cutting
/// the white wine out of "blot it, don't rub, with kitchen paper, then pour on cold water" and
/// stopping at two clauses left "blot it, don't rub", which is half of the first thing to do.
pub fn _kept(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_bare = a[1].clone();
    let mut v_out = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_clauses = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_step = V::Undef;
    v_out = V::list(vec![]);
    'l135: for x134 in rt::iter(&self::_pieces(&[v_answer.clone()])?)? {
        let w136 = x134;
        let u136 = rt::unpack(&w136, 2)?;
        v_sentence = u136[0].clone();
        v_clauses = u136[1].clone();
        v_kept = V::list(vec![]);
        'l138: for x137 in rt::iter(&v_clauses)? {
            v_clause = x137;
            'l140: for x139 in rt::iter(&rt::b(B::re_split, &[rt::g(n::G_AND_STEP), v_clause.clone()], &[])?)? {
                v_step = x139;
                v_step = rt::method(&v_step, "strip", &[rt::k(K + 32 /*  .,;: */).clone()], &[])?;
                if (rt::truthy(&v_step) && !rt::truthy(&self::_names(&[v_step.clone(), v_bare.clone()])?)) {
                    let _ = rt::method(&v_kept, "append", &[v_step.clone()], &[])?;
                }
            }
        }
        if rt::truthy(&v_kept) {
            let _ = rt::method(&v_out, "append", &[rt::method(rt::k(K + 55 /* ,  */), "join", &[v_kept.clone()], &[])?], &[])?;
        }
    }
    return Ok(v_out.clone());
}
static SIG__kept: rt::Sig = rt::Sig { name: "_kept", params: &["answer", "bare"], positional: 2, vararg: false, kwarg: false };

/// Drop a closing time estimate when the steps left already say how long something takes.
pub fn _without_a_repeated_time(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentences = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_sentence = V::Undef;
    v_out = V::list(vec![]);
    'l142: for x141 in rt::iter(&v_sentences)? {
        v_sentence = x141;
        if (rt::truthy(&v_out) && rt::truthy(&rt::method(&rt::g(n::G_TIME_TAIL), "match", &[rt::strip(&v_sentence)?], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_A_TIME), "search", &[rt::method(rt::k(K + 3 /*   */), "join", &[v_out.clone()], &[])?], &[])?)) {
            continue 'l142;
        }
        let _ = rt::method(&v_out, "append", &[v_sentence.clone()], &[])?;
    }
    return Ok(v_out.clone());
}
static SIG__without_a_repeated_time: rt::Sig = rt::Sig { name: "_without_a_repeated_time", params: &["sentences"], positional: 1, vararg: false, kwarg: false };

/// The first of them, and as many more as a reply can carry.
pub fn _up_to_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentences = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_count = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_words = V::Undef;
    let p143_0 = V::list(vec![]);
    let p143_1 = V::Int(0);
    v_out = p143_0;
    v_count = p143_1;
    'l145: for x144 in rt::iter(&v_sentences)? {
        v_sentence = x144;
        v_words = V::int(rt::len(&self::words_of(&[v_sentence.clone()])?)?);
        if (rt::truthy(&v_out) && rt::gt(&rt::add(&v_count, &v_words)?, &rt::g(n::G_WORDS_IN_A_REPLY))?) {
            break 'l145;
        }
        let _ = rt::method(&v_out, "append", &[v_sentence.clone()], &[])?;
        let z146 = v_words.clone();
        rt::iadd(&mut v_count, &z146)?;
    }
    return Ok(v_out.clone());
}
static SIG__up_to_words: rt::Sig = rt::Sig { name: "_up_to_words", params: &["sentences"], positional: 1, vararg: false, kwarg: false };

/// True when what the answer has left is done to what the missing step makes.
pub fn _holds_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_bare = a[1].clone();
    let mut v_kept = V::Undef;
    v_kept = self::_kept(&[v_answer.clone(), v_bare.clone()])?;
    return Ok(V::Bool((rt::truthy(&v_kept) && rt::truthy(&rt::method(&rt::g(n::G_HOLDS_ON), "search", &[rt::index(&v_kept, &V::Int(0))?], &[])?))));
}
static SIG__holds_on: rt::Sig = rt::Sig { name: "_holds_on", params: &["answer", "bare"], positional: 2, vararg: false, kwarg: false };

/// The reply when the step that is out is the one the rest of the answer is done to.
pub fn _needs_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_answer = a[1].clone();
    let mut v_lead = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v__clauses = V::Undef;
    v_lead = rt::add(&rt::add(rt::k(K + 56 /* You can't do the first step without the  */), &v_thing)?, rt::k(K + 57 /* , and the rest of that answer is done after it.  */))?;
    'l148: for x147 in rt::iter(&rt::b(B::reversed, &[self::_pieces(&[v_answer.clone()])?], &[])?)? {
        let w149 = x147;
        let u149 = rt::unpack(&w149, 2)?;
        v_sentence = u149[0].clone();
        v__clauses = u149[1].clone();
        if (rt::truthy(&rt::method(&rt::g(n::G_WHO_TO_CALL), "search", &[v_sentence.clone()], &[])?) && !rt::truthy(&self::_names(&[v_sentence.clone(), v_thing.clone()])?)) {
            return Ok(rt::add(&v_lead, &rt::strip(&v_sentence)?)?);
        }
    }
    return Ok(rt::method(&v_lead, "rstrip", &[], &[])?);
}
static SIG__needs_it: rt::Sig = rt::Sig { name: "_needs_it", params: &["thing", "answer"], positional: 2, vararg: false, kwarg: false };

/// "plunger" from "Start with a plunger", so the step can be named in six words.
pub fn _bare_phrase(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_named = a[0].clone();
    let mut v_bare = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    v_words = self::words_of(&[v_named.clone()])?;
    'l151: for x150 in rt::iter(&v_words)? {
        v_word = x150;
        if rt::contains(&crate::memory::topics::forms(&[v_bare.clone()])?, &v_word)? {
            return Ok(v_word.clone());
        }
    }
    return Ok(v_bare.clone());
}
static SIG__bare_phrase: rt::Sig = rt::Sig { name: "_bare_phrase", params: &["named", "bare"], positional: 2, vararg: false, kwarg: false };

/// The steps a cat or a child does not rule out, said with the reason they are missing.
pub fn _with_a_pet(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_who = a[1].clone();
    let mut v_steps = V::Undef;
    let mut v_hazard = V::Undef;
    let mut v_safe = V::Undef;
    let mut v_named = V::Undef;
    let mut v_lead = V::Undef;
    v_steps = self::_steps(&[v_answer.clone()])?;
    v_hazard = V::list({ let mut l152: Vec<V> = Vec::new();
    for x153 in rt::iter(&v_steps)? {
    let u154 = rt::unpack(&x153, 2)?;
    let v_step = u154[0].clone();
    let v__ = u154[1].clone();
    if !rt::truthy(&rt::method(&rt::g(n::G_NOT_WITH_A_PET), "search", &[v_step.clone()], &[])?) { continue; }
    l152.push(v_step.clone());
    }
l152 });
    v_safe = V::list({ let mut l155: Vec<V> = Vec::new();
    for x156 in rt::iter(&v_steps)? {
    let u157 = rt::unpack(&x156, 2)?;
    let v_step = u157[0].clone();
    let v__ = u157[1].clone();
    if !!rt::truthy(&rt::method(&rt::g(n::G_NOT_WITH_A_PET), "search", &[v_step.clone()], &[])?) { continue; }
    l155.push(v_step.clone());
    }
l155 });
    if (!rt::truthy(&v_hazard) || !rt::truthy(&v_safe)) {
        return Ok(V::None);
    }
    v_named = rt::lower(&rt::method(&rt::method(&rt::g(n::G_NOT_WITH_A_PET), "search", &[rt::index(&v_hazard, &V::Int(0))?], &[])?, "group", &[V::Int(0)], &[])?)?;
    v_lead = rt::add(&rt::add(&rt::add(&rt::method(&rt::index(&rt::g(n::G_LEADS), rt::k(K + 18 /* pet */))?, "format", &[], &[("who", v_who.clone())])?, rt::k(K + 58 /* skip the  */))?, &v_named)?, rt::k(K + 54 /* :  */))?;
    return Ok(self::_say(&[v_lead.clone(), v_safe.clone()])?);
}
static SIG__with_a_pet: rt::Sig = rt::Sig { name: "_with_a_pet", params: &["answer", "who"], positional: 2, vararg: false, kwarg: false };

/// The lead and up to two steps, said as one sentence somebody would want to read.
pub fn _say(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_lead = a[0].clone();
    let mut v_steps = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_second = V::Undef;
    v_said = self::_tidy(&[rt::index(&v_steps, &V::Int(0))?])?;
    if (rt::gt(&V::int(rt::len(&v_steps)?), &V::Int(1))? && !rt::truthy(&rt::method(&v_said, "endswith", &[rt::k(K + 59).clone()], &[])?)) {
        v_second = self::_tidy(&[rt::index(&v_steps, &V::Int(1))?])?;
        let z158 = if rt::truthy(&rt::method(&rt::slice(&v_second, &V::None, &V::Int(1), &V::None)?, "isupper", &[], &[])?) { rt::add(rt::k(K + 43 /* .  */), &v_second)? } else { rt::add(rt::k(K + 55 /* ,  */), &v_second)? };
        rt::iadd(&mut v_said, &z158)?;
    }
    v_said = rt::method(&v_said, "rstrip", &[rt::k(K + 60 /*  ,;: */).clone()], &[])?;
    if !rt::truthy(&rt::method(&v_said, "endswith", &[rt::k(K + 59).clone()], &[])?) {
        let z159 = rt::k(K + 45 /* . */).clone();
        rt::iadd(&mut v_said, &z159)?;
    }
    return Ok(if rt::truthy(&v_lead) { rt::add(&rt::add(&v_lead, &rt::lower(&rt::index(&v_said, &V::Int(0))?)?)?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)? } else { rt::add(&rt::method(&rt::index(&v_said, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)? });
}
static SIG__say: rt::Sig = rt::Sig { name: "_say", params: &["lead", "steps"], positional: 2, vararg: false, kwarg: false };

/// "undo the trap underneath (bucket first)" reads as it was said, without the joining word.
pub fn _tidy(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_step = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::b(B::re_sub, &[rt::k(K + 61 /* ^(?:and|then|so|but|also)\\s+ */).clone(), rt::k(K + 1 /*  */).clone(), rt::strip(&v_step)?], &[("flags", V::Int(2))])?;
    return Ok(rt::strip(&v_said)?);
}
static SIG__tidy: rt::Sig = rt::Sig { name: "_tidy", params: &["step"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_understanding, rt::import_from(crate::understanding::ID, "understand")?);
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_topics, rt::import_from(crate::memory::ID, "topics")?);
    rt::gset(n::G_tried, rt::import_from(crate::memory::ID, "tried")?);
    rt::gset(n::G_OUT_OF, rt::pattern(rt::k(K + 62), &V::Int(2))?);
    rt::gset(n::G_NOT_HAVE, rt::pattern(rt::k(K + 63), &V::Int(2))?);
    rt::gset(n::G_A_DETAIL_OF_THE_FAULT, rt::pattern(rt::k(K + 64 /* ^(?:(?:hot|cold|running)\\s+water)$ */), &V::Int(2))?);
    rt::gset(n::G_A_HEATING_FAULT, rt::pattern(rt::k(K + 65), &V::Int(2))?);
    rt::gset(n::G_A_LEAKING_FAULT, rt::pattern(rt::k(K + 66), &V::Int(2))?);
    rt::gset(n::G_NOT_A_THING, rt::pattern(rt::k(K + 67), &V::Int(2))?);
    rt::gset(n::G_IN_THE_HOUSE_WORDS, rt::k(K + 68).clone());
    rt::gset(n::G_IN_THE_HOUSE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 69), &rt::g_checked(n::G_IN_THE_HOUSE_WORDS, "IN_THE_HOUSE_WORDS")?)?, rt::k(K + 70 /* )\\b|(?:there'?s|theres)\\s+(?:a|an)\\s+(?P<who2> */))?, &rt::g_checked(n::G_IN_THE_HOUSE_WORDS, "IN_THE_HOUSE_WORDS")?)?, rt::k(K + 71 /* )\\s+(?:in the house|here|at home)) */))?, &V::Int(2))?);
    rt::gset(n::G_ALSO_THERE, rt::pattern(&rt::add(&rt::add(rt::k(K + 72 /* \\s*(?:,|and|plus)\\s+(?:a|an|the|my|our|two)\\s+(?P<who3> */), &rt::g_checked(n::G_IN_THE_HOUSE_WORDS, "IN_THE_HOUSE_WORDS")?)?, rt::k(K + 73 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G_NOT_WITH_A_PET, rt::pattern(rt::k(K + 74), &V::Int(2))?);
    rt::gset(n::G_ASKS, rt::pattern(rt::k(K + 75), &V::Int(2))?);
    rt::gset(n::G_ASKS_A_CHOICE, rt::pattern(rt::k(K + 76), &V::Int(2))?);
    rt::gset(n::G_CLAUSE_STARTS, rt::b(B::frozenset, &[rt::split(rt::k(K + 77))?], &[])?);
    rt::gset(n::G_STEP, rt::pattern(rt::k(K + 78), &V::Int(2))?);
    rt::gset(n::G_AND_STEP, rt::pattern(rt::k(K + 79), &V::Int(2))?);
    rt::gset(n::G_LEADS, rt::k(K + 80).clone());
    rt::gset(n::G_LONGEST, V::Int(9));
    rt::gset(n::G_words_of, rt::def(&SIG_words_of, vec![], self::words_of));
    rt::gset(n::G_A_FAULT_IN_A_NAMED_THING, rt::pattern(rt::k(K + 81), &V::Int(2))?);
    rt::gset(n::G__a_fault_in_the_thing, rt::def(&SIG__a_fault_in_the_thing, vec![], self::_a_fault_in_the_thing));
    rt::gset(n::G__shown, rt::def(&SIG__shown, vec![], self::_shown));
    rt::gset(n::G_A_REASON, rt::pattern(rt::k(K + 82), &V::Int(2))?);
    rt::gset(n::G_WHERE_IT_IS, rt::pattern(rt::k(K + 83 /* \\s+(?:in|at|on)\\s+(?:the|my|our)\\s+[a-z]+(?: [a-z]+)?$ */), &V::Int(2))?);
    rt::gset(n::G__without_a_reason, rt::def(&SIG__without_a_reason, vec![], self::_without_a_reason));
    rt::gset(n::G_A_PET_IN_THE_REASON, rt::pattern(&rt::add(&rt::add(rt::k(K + 84), &rt::g_checked(n::G_IN_THE_HOUSE_WORDS, "IN_THE_HOUSE_WORDS")?)?, rt::k(K + 73 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G__a_pet_in_the_reason, rt::def(&SIG__a_pet_in_the_reason, vec![], self::_a_pet_in_the_reason));
    rt::gset(n::G__bare, rt::def(&SIG__bare, vec![], self::_bare));
    rt::gset(n::G__the_read, rt::def(&SIG__the_read, vec![], self::_the_read));
    rt::gset(n::G_reads_as_a_limit, rt::def(&SIG_reads_as_a_limit, vec![V::Undef, V::None], self::reads_as_a_limit));
    rt::gset(n::G__MOVE_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 85))?], &[])?);
    rt::gset(n::G__LIMIT_FRAME, rt::b(B::frozenset, &[rt::split(rt::k(K + 86))?], &[])?);
    rt::gset(n::G__LEAVES_IT_OUT, rt::pattern(rt::k(K + 87), &V::Int(2))?);
    rt::gset(n::G_only_a_limit, rt::def(&SIG_only_a_limit, vec![V::Undef, V::None], self::only_a_limit));
    rt::gset(n::G__everyone_in_the_house, rt::def(&SIG__everyone_in_the_house, vec![], self::_everyone_in_the_house));
    rt::gset(n::G__pieces, rt::def(&SIG__pieces, vec![], self::_pieces));
    rt::gset(n::G__steps, rt::def(&SIG__steps, vec![], self::_steps));
    rt::gset(n::G_JOINING, rt::b(B::frozenset, &[rt::split(rt::k(K + 88 /* of the a an my your our their its some any */))?], &[])?);
    rt::gset(n::G__names, rt::def(&SIG__names, vec![], self::_names));
    rt::gset(n::G__first_with, rt::def(&SIG__first_with, vec![], self::_first_with));
    rt::gset(n::G_SAID_OF_IT, rt::pattern(rt::k(K + 89), &V::Int(2))?);
    rt::gset(n::G_MEASURED, rt::pattern(rt::k(K + 90), &V::Int(2))?);
    rt::gset(n::G_MEASURED_PARTS, rt::pattern(rt::k(K + 91 /* ,|\\band\\b */), &V::Int(2))?);
    rt::gset(n::G_AN_AMOUNT, rt::b(B::frozenset, &[rt::split(rt::k(K + 92))?], &[])?);
    rt::gset(n::G__the_amount_of_it, rt::def(&SIG__the_amount_of_it, vec![], self::_the_amount_of_it));
    rt::gset(n::G__among_measured_things, rt::def(&SIG__among_measured_things, vec![], self::_among_measured_things));
    rt::gset(n::G_is_a_thing_on_a_list, rt::def(&SIG_is_a_thing_on_a_list, vec![V::Undef, rt::k(K + 1 /*  */).clone()], self::is_a_thing_on_a_list));
    rt::gset(n::G_after_an_answer, rt::def(&SIG_after_an_answer, vec![], self::after_an_answer));
    rt::gset(n::G__last_answer, rt::def(&SIG__last_answer, vec![], self::_last_answer));
    rt::gset(n::G_reads_the_answer, rt::def(&SIG_reads_the_answer, vec![], self::reads_the_answer));
    rt::gset(n::G__the_line_answered, rt::def(&SIG__the_line_answered, vec![], self::_the_line_answered));
    rt::gset(n::G__a_fault_in_the_line_answered, rt::def(&SIG__a_fault_in_the_line_answered, vec![], self::_a_fault_in_the_line_answered));
    rt::gset(n::G__about_the_job, rt::def(&SIG__about_the_job, vec![], self::_about_the_job));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![], self::reply_for));
    rt::gset(n::G_MOVE, rt::pattern(rt::k(K + 93 /* \\b(?:first|start|begin|next|step|steps|change|try)\\b */), &V::Int(2))?);
    rt::gset(n::G_move_after_a_limit, rt::def(&SIG_move_after_a_limit, vec![], self::move_after_a_limit));
    rt::gset(n::G__names_no_thing, rt::def(&SIG__names_no_thing, vec![], self::_names_no_thing));
    rt::gset(n::G_MOVE_ASKS, rt::b(B::frozenset, &[rt::split(rt::k(K + 94))?], &[])?);
    rt::gset(n::G__steps_the_limit_left, rt::def(&SIG__steps_the_limit_left, vec![], self::_steps_the_limit_left));
    rt::gset(n::G_a_detail_of_a_fault, rt::def(&SIG_a_detail_of_a_fault, vec![], self::a_detail_of_a_fault));
    rt::gset(n::G_APPLIANCES, rt::k(K + 95).clone());
    rt::gset(n::G_NO_APPLIANCE, rt::k(K + 96).clone());
    rt::gset(n::G__without_the_appliance, rt::def(&SIG__without_the_appliance, vec![], self::_without_the_appliance));
    rt::gset(n::G__limit_reply, rt::def(&SIG__limit_reply, vec![], self::_limit_reply));
    rt::gset(n::G_HOLDS_ON, rt::pattern(rt::k(K + 97 /* \\b(?:it|them|this|that|these|those|the rest)\\b */), &V::Int(2))?);
    rt::gset(n::G_WORDS_IN_A_REPLY, V::Int(30));
    rt::gset(n::G_WHO_TO_CALL, rt::pattern(rt::k(K + 98), &V::Int(2))?);
    rt::gset(n::G__kept, rt::def(&SIG__kept, vec![], self::_kept));
    rt::gset(n::G_TIME_TAIL, rt::pattern(rt::k(K + 99), &V::Int(2))?);
    rt::gset(n::G_A_TIME, rt::pattern(rt::k(K + 100), &V::Int(2))?);
    rt::gset(n::G__without_a_repeated_time, rt::def(&SIG__without_a_repeated_time, vec![], self::_without_a_repeated_time));
    rt::gset(n::G__up_to_words, rt::def(&SIG__up_to_words, vec![], self::_up_to_words));
    rt::gset(n::G__holds_on, rt::def(&SIG__holds_on, vec![], self::_holds_on));
    rt::gset(n::G__needs_it, rt::def(&SIG__needs_it, vec![], self::_needs_it));
    rt::gset(n::G__bare_phrase, rt::def(&SIG__bare_phrase, vec![], self::_bare_phrase));
    rt::gset(n::G__with_a_pet, rt::def(&SIG__with_a_pet, vec![], self::_with_a_pet));
    rt::gset(n::G__say, rt::def(&SIG__say, vec![], self::_say));
    rt::gset(n::G__tidy, rt::def(&SIG__tidy, vec![], self::_tidy));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
