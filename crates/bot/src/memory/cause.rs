//! Generated from `bot/memory/cause.py` by tools/py2rs.py.
//!
//! A bare thing, offered as the reason for the state they just reported.
//!
//! People talk in shorthands with someone who was listening a moment ago. A woman says she is
//! knackered, asks the bot why it thinks so, and answers the bot's own question with two words:
//!
//! ```
//! im knackered
//!   -> Long one? Give yourself half an hour doing nothing before the next thing.
//! why
//!   -> I'd be guessing at the reason - the cause is not something I can see from here. Which part
//!      of that do you want the why for?
//! the baby
//!   -> I'm listening — say more if it helps.
//! ```
//!
//! "The baby" is the answer to the question the bot just asked. It is not a fragment nobody can
//! use: it is a reason, and one the bot has plenty to say about. Said as the full statement it is
//! ("im knackered, the baby"), the knowledge base answers it with the broken nights and the shift
//! that gets each of them a block of sleep. The whole of the failure is that the words the person
//! left out were the words that made it a sentence.
//!
//! So this reads the line against the state they reported: the phrase is joined to it, and the
//! line that comes out is answered as a line of its own.
//!
//! The rule is narrow on purpose:
//! * the line has to be a thing and nothing else - no verb, no question, at most four words - so
//!   "and the baby needs a feed at 3" stays a line of its own;
//! * it has to follow the bot's own turn, so a bare "the garden" as the opening line - or straight
//!   after the person's own words - is not read as a reason for anything;
//! * there has to be a state reported in the last three turns ("im knackered", "i feel low",
//!   "ive been stressed"), and the state has to be one of the words people use for how they are,
//!   so "im thinking of a dog" is not a state to be given a reason for;
//! * the answer has to be one the bot has not just given, so this cannot turn a shrug into the
//!   same line twice.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 301;
const K: u32 = 56173;

/// Where this module keeps its names.
pub mod n {
    pub const G_copy: u32 = 24436;
    pub const G_importlib: u32 = 24437;
    pub const G_random: u32 = 24438;
    pub const G_re: u32 = 24439;
    pub const G_pick: u32 = 24440;
    pub const G_understand: u32 = 24441;
    pub const G_topics: u32 = 24442;
    pub const G_STATE: u32 = 24443;
    pub const G_STATE_WORDS: u32 = 24444;
    pub const G_STATE_PHRASES: u32 = 24445;
    pub const G_A_QUESTION_AT_THE_END: u32 = 24446;
    pub const G_A_THING: u32 = 24447;
    pub const G_A_GUESS_IN_FRONT: u32 = 24448;
    pub const G_NOT_A_REASON: u32 = 24449;
    pub const G_NOT_A_REASON_PHRASES: u32 = 24450;
    pub const G_A_SWAP_TO_YOURS: u32 = 24451;
    pub const G_NO_IDEA: u32 = 24452;
    pub const G_A_BODY_OR_A_PERSON: u32 = 24453;
    pub const G_NOT_A_THING: u32 = 24454;
    pub const G_A_NOD: u32 = 24455;
    pub const G_NO_REASON: u32 = 24456;
    pub const G_A_VERB: u32 = 24457;
    pub const G_A_QUESTION_WORD: u32 = 24458;
    pub const G_REPEATED_ON_PURPOSE: u32 = 24459;
    pub const G_NOTHING_SAID: u32 = 24460;
    pub const G__flat: u32 = 24461;
    pub const G__turns: u32 = 24462;
    pub const G__the_state_they_reported: u32 = 24463;
    pub const G__the_bot_just_spoke: u32 = 24464;
    pub const G__already_has_it: u32 = 24465;
    pub const G_A_HESITATION: u32 = 24466;
    pub const G__only_a_nod: u32 = 24467;
    pub const G__a_thing: u32 = 24468;
    pub const G_expand: u32 = 24469;
    pub const G__the_bot_would_only_shrug: u32 = 24470;
    pub const G__asked: u32 = 24471;
    pub const G_A_REASON_TOOK: u32 = 24472;
    pub const G_A_REASON_NOBODY_HAS: u32 = 24473;
    pub const G_A_STOCK_LOW_POOLS: u32 = 24474;
    pub const G__a_stock_low_line: u32 = 24475;
    pub const G__says_the_reason: u32 = 24476;
    pub const G__names_nothing: u32 = 24477;
    pub const G__the_persons_own_reason: u32 = 24478;
    pub const G__asks_for_the_rest: u32 = 24479;
    pub const G__a_reason_for_how_they_are: u32 = 24480;
    pub const G__without_what_was_just_said: u32 = 24481;
    pub const G__a_new_answer: u32 = 24482;
    pub const G__the_feeling_without_a_reason: u32 = 24483;
    pub const G__the_reason_nobody_has: u32 = 24484;
    pub const G__the_knowledge_base_answers_it: u32 = 24485;
    pub const G__asks_about_the_bot: u32 = 24486;
    pub const G_answer_for: u32 = 24487;
}


pub fn _flat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?, "replace", &[rt::k(K + 2 /* ’ */).clone(), rt::k(K + 3 /* ' */).clone()], &[])?)?], &[])?);
}
static SIG__flat: rt::Sig = rt::Sig { name: "_flat", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _turns(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    return Ok(V::list({ let mut l2: Vec<V> = Vec::new();
    for x3 in rt::iter(&{ let o4 = rt::get(&v_memory, rt::k(K + 4 /* turns */))?; if rt::truthy(&o4) { o4 } else { V::list(vec![]) } })? {
    let v_t = x3;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l2.push(v_t.clone());
    }
l2 }));
}
static SIG__turns: rt::Sig = rt::Sig { name: "_turns", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The state line, said as it was said, from the last few turns (newest first).
pub fn _the_state_they_reported(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_back = a[1].clone();
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_found = V::Undef;
    'l6: for x5 in rt::iter(&rt::b(B::reversed, &[rt::slice(&self::_turns(&[v_memory.clone()])?, &rt::neg(&v_back)?, &V::None, &V::None)?], &[])?)? {
        v_turn = x5;
        v_line = self::_flat(&[rt::get(&v_turn, rt::k(K + 5 /* user */))?])?;
        if !rt::truthy(&v_line) {
            continue 'l6;
        }
        'l8: for x7 in rt::iter(&rt::g(n::G_STATE_PHRASES))? {
            v_phrase = x7;
            if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 6 /* \\b */), &rt::b(B::re_escape, &[v_phrase.clone()], &[])?)?, rt::k(K + 6 /* \\b */))?, v_line.clone()], &[])?) {
                return Ok(V::tuple(vec![v_line.clone(), v_phrase.clone()]));
            }
        }
        v_found = rt::method(&rt::g(n::G_STATE), "search", &[v_line.clone()], &[])?;
        if (rt::truthy(&v_found) && rt::contains(&rt::g(n::G_STATE_WORDS), &rt::strip(&rt::method(&v_found, "group", &[V::Int(1)], &[])?)?)?) {
            return Ok(V::tuple(vec![v_line.clone(), rt::strip(&rt::method(&v_found, "group", &[V::Int(1)], &[])?)?]));
        }
    }
    return Ok(rt::k(K + 7).clone());
}
static SIG__the_state_they_reported: rt::Sig = rt::Sig { name: "_the_state_they_reported", params: &["memory", "back"], positional: 2, vararg: false, kwarg: false };

/// The bot's line on the turn before, or "" when it said nothing.
pub fn _the_bot_just_spoke(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    'l10: for x9 in rt::iter(&rt::b(B::reversed, &[rt::slice(&self::_turns(&[v_memory.clone()])?, &V::Int(-2), &V::None, &V::None)?], &[])?)? {
        v_turn = x9;
        v_said = rt::strip(&rt::str(&{ let o11 = rt::get(&v_turn, rt::k(K + 8 /* bot */))?; if rt::truthy(&o11) { o11 } else { rt::k(K + 1 /*  */).clone() } }))?;
        if rt::truthy(&v_said) {
            return Ok(v_said.clone());
        }
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__the_bot_just_spoke: rt::Sig = rt::Sig { name: "_the_bot_just_spoke", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The bot's own line already names the thing: "The baby - so that is the part behind it."
///
/// It has been understood, and a question of its own was asked about it, so the reason is not
/// something the bot is missing. Answering the state line again over the top of that question
/// talks past the person instead of with them.
pub fn _already_has_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_thing = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_words = V::Undef;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    v_line = rt::add(&rt::add(rt::k(K + 0 /*   */), &self::_flat(&[v_said.clone()])?)?, rt::k(K + 0 /*   */))?;
    v_words = V::list({ let mut l12: Vec<V> = Vec::new();
    for x13 in rt::iter(&rt::split(&self::_flat(&[v_thing.clone()])?)?)? {
    let v_w = x13;
    if !!rt::contains(rt::k(K + 9), &v_w)? { continue; }
    l12.push(v_w.clone());
    }
l12 });
    return Ok(V::Bool((rt::truthy(&v_words) && { let mut r16 = true;
    'g16: for x17 in rt::iter(&v_words)? {
    let v_w = x17;
    if !rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 6 /* \\b */), &rt::b(B::re_escape, &[v_w.clone()], &[])?)?, rt::k(K + 6 /* \\b */))?, v_line.clone()], &[])?) { r16 = false; break 'g16; }
    }
r16 })));
}
static SIG__already_has_it: rt::Sig = rt::Sig { name: "_already_has_it", params: &["said", "thing"], positional: 2, vararg: false, kwarg: false };

/// True when the line is nothing but a nod: the store's own ack reading, or every word of it
/// a nod word ("good stuff", "thats grand", "brill thanks", "loverly"). It names no thing.
pub fn _only_a_nod(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    if rt::truthy(&crate::memory::topics::is_ack(&[v_text.clone()])?) {
        return Ok(V::Bool(true));
    }
    v_words = V::list({ let mut l18: Vec<V> = Vec::new();
    for x19 in rt::iter(&rt::split(&rt::lower(&self::_flat(&[v_text.clone()])?)?)?)? {
    let v_word = x19;
    l18.push(rt::method(&v_word, "strip", &[rt::k(K + 10 /* .,!?' */).clone()], &[])?);
    }
l18 });
    return Ok(V::Bool((rt::truthy(&v_words) && { let mut r22 = true;
    'g22: for x23 in rt::iter(&v_words)? {
    let v_word = x23;
    if !rt::truthy(&v_word) { continue; }
    if !rt::contains(&rt::g(n::G_A_NOD), &v_word)? { r22 = false; break 'g22; }
    }
r22 })));
}
static SIG__only_a_nod: rt::Sig = rt::Sig { name: "_only_a_nod", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The thing itself, said the way they said it, or None when the line is more than a thing.
pub fn _a_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_body = V::Undef;
    let mut v_words = V::Undef;
    v_low = rt::method(&self::_flat(&[v_text.clone()])?, "strip", &[rt::k(K + 11 /*  .!, */).clone()], &[])?;
    if (!rt::truthy(&v_low) || rt::truthy(&rt::method(&v_low, "endswith", &[rt::k(K + 12 /* ? */).clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_HESITATION), "match", &[v_low.clone()], &[])?) {
        v_low = rt::method(&rt::method(&rt::g(n::G_A_HESITATION), "sub", &[rt::k(K + 1 /*  */).clone(), v_low.clone()], &[])?, "strip", &[rt::k(K + 13 /*  .,:;- */).clone()], &[])?;
        if !rt::truthy(&v_low) {
            return Ok(V::None);
        }
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_QUESTION_WORD), "match", &[v_low.clone()], &[])?) {
        return Ok(V::None);
    }
    v_body = { let o24 = rt::strip(&rt::method(&rt::g(n::G_A_GUESS_IN_FRONT), "sub", &[rt::k(K + 1 /*  */).clone(), v_low.clone()], &[])?)?; if rt::truthy(&o24) { o24 } else { v_low.clone() } };
    v_body = { let o25 = rt::strip(&rt::method(&rt::g(n::G_A_GUESS_IN_FRONT), "sub", &[rt::k(K + 1 /*  */).clone(), v_body.clone()], &[])?)?; if rt::truthy(&o25) { o25 } else { v_body.clone() } };
    v_words = rt::split(&v_body)?;
    if (rt::gt(&V::int(rt::len(&v_words)?), &V::Int(4))? || rt::lt(&V::int(rt::len(&v_words)?), &V::Int(1))?) {
        return Ok(V::None);
    }
    if (rt::contains(&rt::g(n::G_NOT_A_THING), &v_body)? || rt::contains(&rt::g(n::G_NOT_A_THING), &rt::method(rt::k(K + 0 /*   */), "join", &[v_words.clone()], &[])?)?) {
        return Ok(V::None);
    }
    if (rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? && rt::truthy(&rt::method(&rt::g(n::G_A_VERB), "search", &[v_body.clone()], &[])?)) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_A_THING), "match", &[v_body.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_only_a_nod(&[v_body.clone()])?) {
        return Ok(V::None);
    }
    v_low = v_body.clone();
    v_words = rt::split(&v_low)?;
    if !rt::truthy(&V::list({ let mut l26: Vec<V> = Vec::new();
    for x27 in rt::iter(&v_words)? {
    let v_w = x27;
    if !!rt::contains(rt::k(K + 14), &v_w)? { continue; }
    l26.push(v_w.clone());
    }
l26 })) {
        return Ok(V::None);
    }
    return Ok(v_low.clone());
}
static SIG__a_thing: rt::Sig = rt::Sig { name: "_a_thing", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The full statement this bare thing is the reason for, or None.
///
/// None whenever the line is not a thing said as a reason: a line of its own, a line with no
/// state behind it to be a reason for, or a line after a bot turn that asked nothing.
pub fn expand(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_thing = V::Undef;
    let mut v_spoke = V::Undef;
    let mut v_said = V::Undef;
    let mut v_word = V::Undef;
    let mut v_state = V::Undef;
    v_thing = self::_a_thing(&[v_text.clone()])?;
    if !rt::truthy(&v_thing) {
        return Ok(V::None);
    }
    v_spoke = self::_the_bot_just_spoke(&[v_memory.clone()])?;
    if !rt::truthy(&v_spoke) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_already_has_it(&[v_spoke.clone(), v_thing.clone()])?) {
        return Ok(V::None);
    }
    let w28 = self::_the_state_they_reported(&[v_memory.clone(), V::Int(4)])?;
    let u28 = rt::unpack(&w28, 2)?;
    v_said = u28[0].clone();
    v_word = u28[1].clone();
    if (!rt::truthy(&v_said) || !rt::truthy(&v_word)) {
        return Ok(V::None);
    }
    v_state = if rt::le(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(8))? { v_said.clone() } else { rt::add(rt::k(K + 15 /* im  */), &v_word)? };
    return Ok(rt::add(&rt::add(&v_state, rt::k(K + 16 /* ,  */))?, &v_thing)?);
}
static SIG_expand: rt::Sig = rt::Sig { name: "expand", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the bot's own reply to these words on their own is a line that says nothing.
///
/// The composer already answers some of these: straight after "im knackered", "the baby" comes
/// back as "The baby - so that is the part behind it. What has been hardest about it?", which is
/// a real reply and not something to be talked over. But two turns later, after the bot's own
/// "which part do you want the why for?", nothing picks it up and the person gets "I'm
/// listening - say more if it helps". Only the second is a reply to fix, so the composer is
/// asked what it would say and only its shrugs count as a gap.
pub fn _the_bot_would_only_shrug(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_probe = V::Undef;
    let mut v_state = V::Undef;
    let mut v_said = V::Undef;
    let r29: Result<(), rt::Exc> = 't29: {
        let _ = rt::tr!('t29, rt::import_from(crate::compose::ID, "fallback"));
        Ok(())
    };
    if let Err(e29) = r29 {
        {
            return Ok(V::Bool(false));
        }
    }
    v_probe = rt::b(B::copy_deepcopy, &[v_memory.clone()], &[])?;
    v_state = rt::b(B::random_getstate, &[], &[])?;
    let f30: Result<Option<V>, rt::Exc> = 't30: {
        let r31: Result<(), rt::Exc> = 't31: {
            v_said = { let o32 = rt::tr!('t31, crate::compose::fallback_chain::reply_for(&[v_line.clone(), v_probe.clone(), V::Bool(false)])); if rt::truthy(&o32) { o32 } else { rt::k(K + 1 /*  */).clone() } };
            Ok(())
        };
        if let Err(e31) = r31 {
            {
                break 't30 Ok(Some(V::Bool(false)));
            }
        }
        Ok(None)
    };
    let _ = rt::b(B::random_setstate, &[v_state.clone()], &[])?;
    match f30 {
    Ok(None) => {}
    Ok(Some(v)) => {
    return Ok(v);
    }
    Err(e) => {
    return Err(e);
    }
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_NOTHING_SAID), "search", &[v_said.clone()], &[])?)));
}
static SIG__the_bot_would_only_shrug: rt::Sig = rt::Sig { name: "_the_bot_would_only_shrug", params: &["line", "memory"], positional: 2, vararg: false, kwarg: false };

/// What the bot would say to this line, from the knowledge base first, then the chat.
///
/// A reason is often a feeling rather than a fact ("im stressed, money"), and the feelings are
/// answered by the chat's own readers; a reason with something to know in it ("im tired, my
/// back", "im knackered, the baby") is answered from the knowledge base. The first one with
/// something to say wins. `names` narrows it to one reader: a feeling with no reason in it is
/// a mood, and the knowledge base's answer to the words "nothing happened" is the insomnia
/// entry, which is not about a mood at all.
pub fn _asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_names = a[2].clone();
    let mut v_reading_memory = V::Undef;
    let mut v_name = V::Undef;
    let mut v_module = V::Undef;
    let mut v_said = V::Undef;
    v_reading_memory = rt::b(B::copy_deepcopy, &[v_memory.clone()], &[])?;
    let w33 = crate::understanding::understand(&[v_line.clone(), v_reading_memory.clone()])?;
    rt::set_index(&v_reading_memory, rt::k(K + 17 /* understood */), w33)?;
    'l35: for x34 in rt::iter(&v_names)? {
        v_name = x34;
        let r36: Result<(), rt::Exc> = 't36: {
            v_module = rt::tr!('t36, rt::import_module(&rt::tr!('t36, rt::add(rt::k(K + 18 /* ..modules. */), &v_name)), "bot.memory"));
            v_said = rt::tr!('t36, rt::method(&v_module, "respond", &[v_line.clone(), v_reading_memory.clone()], &[]));
            Ok(())
        };
        if let Err(e36) = r36 {
            {
                continue 'l35;
            }
        }
        if (rt::isa(&v_said, &[B::str]) && rt::truthy(&rt::strip(&v_said)?) && !rt::truthy(&rt::method(&rt::g(n::G_NOTHING_SAID), "search", &[v_said.clone()], &[])?)) {
            return Ok(rt::strip(&v_said)?);
        }
    }
    return Ok(V::None);
}
static SIG__asked: rt::Sig = rt::Sig { name: "_asked", params: &["line", "memory", "names"], positional: 3, vararg: false, kwarg: false };

/// True when the reply is one of the general lines a low mood is answered with.
pub fn _a_stock_low_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_name = V::Undef;
    let mut v_pool_line = V::Undef;
    let r37: Result<(), rt::Exc> = 't37: {
        let _ = rt::tr!('t37, rt::import_from(crate::modules::ID, "chat"));
        Ok(())
    };
    if let Err(e37) = r37 {
        {
            return Ok(V::Bool(false));
        }
    }
    v_line = self::_flat(&[v_said.clone()])?;
    'l39: for x38 in rt::iter(&rt::g(n::G_A_STOCK_LOW_POOLS))? {
        v_name = x38;
        'l42: for x40 in rt::iter(&{ let o41 = rt::get(&rt::g(crate::modules::chat::n::G_REPLIES), &v_name)?; if rt::truthy(&o41) { o41 } else { rt::k(K + 19).clone() } })? {
            v_pool_line = x40;
            if (rt::isa(&v_pool_line, &[B::str]) && rt::eq(&self::_flat(&[v_pool_line.clone()])?, &v_line)) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_stock_low_line: rt::Sig = rt::Sig { name: "_a_stock_low_line", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// True when the reply names the reason at all, so it is a reply to it and not to the mood.
pub fn _says_the_reason(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_thing = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_line = V::Undef;
    let mut v_word = V::Undef;
    let mut v_stem = V::Undef;
    v_words = V::list({ let mut l43: Vec<V> = Vec::new();
    for x44 in rt::iter(&rt::split(&self::_flat(&[v_thing.clone()])?)?)? {
    let v_w = x44;
    if !!rt::contains(rt::k(K + 20), &v_w)? { continue; }
    l43.push(v_w.clone());
    }
l43 });
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(true));
    }
    v_line = rt::add(&rt::add(rt::k(K + 0 /*   */), &self::_flat(&[v_said.clone()])?)?, rt::k(K + 0 /*   */))?;
    'l46: for x45 in rt::iter(&v_words)? {
        v_word = x45;
        v_stem = if rt::gt(&V::int(rt::len(&v_word)?), &V::Int(5))? { rt::slice(&v_word, &V::None, &V::Int(5), &V::None)? } else { v_word.clone() };
        if rt::truthy(&rt::b(B::re_search, &[rt::add(rt::k(K + 6 /* \\b */), &rt::b(B::re_escape, &[v_stem.clone()], &[])?)?, v_line.clone()], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__says_the_reason: rt::Sig = rt::Sig { name: "_says_the_reason", params: &["said", "thing"], positional: 2, vararg: false, kwarg: false };

/// True when the reason is a word for every reason at once ("everything", "life", "it all").
pub fn _names_nothing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reason = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_said = V::Undef;
    v_line = rt::add(&rt::add(rt::k(K + 0 /*   */), &self::_flat(&[v_reason.clone()])?)?, rt::k(K + 0 /*   */))?;
    if { let mut r47 = false;
    'g47: for x48 in rt::iter(&rt::g(n::G_NOT_A_REASON_PHRASES))? {
    let v_phrase = x48;
    if rt::contains(&v_line, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_phrase)?, rt::k(K + 0 /*   */))?)? { r47 = true; break 'g47; }
    }
r47 } {
        return Ok(V::Bool(true));
    }
    v_said = V::list({ let mut l49: Vec<V> = Vec::new();
    for x50 in rt::iter(&rt::split(&self::_flat(&[v_reason.clone()])?)?)? {
    let v_word = x50;
    if !!rt::contains(rt::k(K + 21), &v_word)? { continue; }
    l49.push(v_word.clone());
    }
l49 });
    return Ok(V::Bool((rt::truthy(&v_said) && { let mut r53 = true;
    'g53: for x54 in rt::iter(&v_said)? {
    let v_word = x54;
    if !rt::contains(&rt::g(n::G_NOT_A_REASON), &v_word)? { r53 = false; break 'g53; }
    }
r53 })));
}
static SIG__names_nothing: rt::Sig = rt::Sig { name: "_names_nothing", params: &["reason"], positional: 1, vararg: false, kwarg: false };

/// The reason said in the bot's mouth: theirs, so "my sleep" and "her job" are "your".
pub fn _the_persons_own_reason(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reason = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_replacement = V::Undef;
    v_said = self::_flat(&[v_reason.clone()])?;
    'l56: for x55 in rt::iter(&rt::g(n::G_A_SWAP_TO_YOURS))? {
        let w57 = x55;
        let u57 = rt::unpack(&w57, 2)?;
        v_pattern = u57[0].clone();
        v_replacement = u57[1].clone();
        v_said = rt::method(&v_pattern, "sub", &[v_replacement.clone(), v_said.clone()], &[])?;
    }
    return Ok(v_said.clone());
}
static SIG__the_persons_own_reason: rt::Sig = rt::Sig { name: "_the_persons_own_reason", params: &["reason"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks for another option or the rest of the answer, naming nothing.
pub fn _asks_for_the_rest(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let r58: Result<(), rt::Exc> = 't58: {
        let _ = rt::tr!('t58, rt::import_from(crate::memory::ID, "another"));
        return Ok(rt::tr!('t58, crate::memory::another::names_nothing(&[v_text.clone()])));
        Ok(())
    };
    if let Err(e58) = r58 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__asks_for_the_rest: rt::Sig = rt::Sig { name: "_asks_for_the_rest", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// A warm line about the reason they named, from the reason itself, or None.
pub fn _a_reason_for_how_they_are(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_body = V::Undef;
    let mut v_reason = V::Undef;
    let mut v_said = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    v_words = V::list({ let mut l59: Vec<V> = Vec::new();
    for x60 in rt::iter(&rt::split(&self::_flat(&[v_thing.clone()])?)?)? {
    let v_w = x60;
    if !!rt::contains(rt::k(K + 20), &v_w)? { continue; }
    l59.push(v_w.clone());
    }
l59 });
    if (!rt::truthy(&v_words) || rt::gt(&V::int(rt::len(&v_words)?), &V::Int(3))?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_names_nothing(&[v_thing.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_asks_for_the_rest(&[v_thing.clone()])?) {
        return Ok(V::None);
    }
    v_body = crate::compose::pick(&[rt::g(n::G_A_REASON_TOOK), v_memory.clone(), v_thing.clone()])?;
    v_reason = self::_the_persons_own_reason(&[v_thing.clone()])?;
    v_said = rt::method(&v_body, "replace", &[rt::k(K + 22 /* {reason} */).clone(), if rt::truthy(&rt::method(&v_body, "startswith", &[rt::k(K + 22 /* {reason} */).clone()], &[])?) { rt::add(&rt::method(&rt::index(&v_reason, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_reason, &V::Int(1), &V::None, &V::None)?)? } else { v_reason.clone() }], &[])?;
    v_said = rt::add(&rt::method(&rt::index(&v_said, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?;
    v_kept = rt::get(&v_memory, rt::k(K + 23 /* repeated */))?;
    if (rt::isa(&v_kept, &[B::list]) && rt::contains(&v_kept, &v_said)?) {
        return Ok(V::None);
    }
    'l62: for x61 in rt::iter(&rt::b(B::reversed, &[rt::slice(&self::_turns(&[v_memory.clone()])?, &V::Int(-2), &V::None, &V::None)?], &[])?)? {
        v_turn = x61;
        v_line = rt::strip(&rt::str(&{ let o63 = rt::get(&v_turn, rt::k(K + 8 /* bot */))?; if rt::truthy(&o63) { o63 } else { rt::k(K + 1 /*  */).clone() } }))?;
        if rt::truthy(&v_line) {
            if rt::eq(&self::_flat(&[v_line.clone()])?, &self::_flat(&[v_said.clone()])?) {
                return Ok(V::None);
            }
            break 'l62;
        }
    }
    return Ok(v_said.clone());
}
static SIG__a_reason_for_how_they_are: rt::Sig = rt::Sig { name: "_a_reason_for_how_they_are", params: &["thing", "memory"], positional: 2, vararg: false, kwarg: false };

/// The sentences of an answer the person has not just read, in order.
pub fn _without_what_was_just_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_last = a[1].clone();
    let mut v_seen = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_sentence = V::Undef;
    v_seen = self::_flat(&[v_last.clone()])?;
    v_kept = V::list(vec![]);
    'l65: for x64 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 24 /* (?<=[.!?])\\s+ */).clone(), rt::strip(&v_said)?], &[])?)? {
        v_sentence = x64;
        if (rt::truthy(&v_sentence) && !rt::contains(&v_seen, &self::_flat(&[v_sentence.clone()])?)?) {
            let _ = rt::method(&v_kept, "append", &[rt::strip(&v_sentence)?], &[])?;
        }
    }
    return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[v_kept.clone()], &[])?);
}
static SIG__without_what_was_just_said: rt::Sig = rt::Sig { name: "_without_what_was_just_said", params: &["said", "last"], positional: 2, vararg: false, kwarg: false };

/// The same line, unless the bot has just said it or is framing it as a repeat.
pub fn _a_new_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_last = V::Undef;
    let mut v_turn = V::Undef;
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    v_last = rt::k(K + 1 /*  */).clone();
    'l67: for x66 in rt::iter(&rt::b(B::reversed, &[rt::slice(&self::_turns(&[v_memory.clone()])?, &V::Int(-3), &V::None, &V::None)?], &[])?)? {
        v_turn = x66;
        v_last = rt::strip(&rt::str(&{ let o68 = rt::get(&v_turn, rt::k(K + 8 /* bot */))?; if rt::truthy(&o68) { o68 } else { rt::k(K + 1 /*  */).clone() } }))?;
        if rt::truthy(&v_last) {
            break 'l67;
        }
    }
    if (rt::truthy(&v_last) && rt::eq(&self::_flat(&[v_said.clone()])?, &self::_flat(&[v_last.clone()])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&v_last) {
        v_said = self::_without_what_was_just_said(&[v_said.clone(), v_last.clone()])?;
        if !rt::truthy(&v_said) {
            return Ok(V::None);
        }
    }
    if rt::contains(&{ let o69 = rt::get(&v_memory, rt::k(K + 23 /* repeated */))?; if rt::truthy(&o69) { o69 } else { V::list(vec![]) } }, &v_said)? {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_REPEATED_ON_PURPOSE), "match", &[v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    return Ok(v_said.clone());
}
static SIG__a_new_answer: rt::Sig = rt::Sig { name: "_a_new_answer", params: &["said", "memory"], positional: 2, vararg: false, kwarg: false };

/// The state they reported, answered again with the missing reason said out loud.
///
/// "im feeling really down today" / "i dont know why" is not a fragment nobody can use: the
/// second line is the answer to the question a friend would ask, and the bot already knows the
/// state it belongs to. Joined to that state it is a line the ordinary readers can answer -
/// the feeling pool for a mood, and the knowledge base for tiredness - instead of the stock
/// line the floor gives a line that names nothing.
pub fn _the_feeling_without_a_reason(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_word = V::Undef;
    let mut v_state = V::Undef;
    let mut v_answer = V::Undef;
    let w70 = self::_the_state_they_reported(&[v_memory.clone(), V::Int(4)])?;
    let u70 = rt::unpack(&w70, 2)?;
    v_said = u70[0].clone();
    v_word = u70[1].clone();
    if (!rt::truthy(&v_said) || !rt::truthy(&v_word)) {
        return Ok(V::None);
    }
    v_state = if rt::le(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(8))? { v_said.clone() } else { rt::add(rt::k(K + 15 /* im  */), &v_word)? };
    v_answer = self::_a_new_answer(&[self::_asked(&[rt::add(&v_state, rt::k(K + 25 /* , and i don't know why */))?, v_memory.clone(), rt::k(K + 26).clone()])?, v_memory.clone()])?;
    if rt::truthy(&v_answer) {
        return Ok(v_answer.clone());
    }
    return Ok(self::_the_reason_nobody_has(&[v_memory.clone()])?);
}
static SIG__the_feeling_without_a_reason: rt::Sig = rt::Sig { name: "_the_feeling_without_a_reason", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// A line about there being no reason, not the one just said.
pub fn _the_reason_nobody_has(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_last = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_here = V::Undef;
    v_said = crate::compose::pick(&[rt::g(n::G_A_REASON_NOBODY_HAS), v_memory.clone(), rt::k(K + 27 /* no reason */).clone()])?;
    v_kept = rt::get(&v_memory, rt::k(K + 23 /* repeated */))?;
    if (rt::isa(&v_kept, &[B::list]) && rt::contains(&v_kept, &v_said)?) {
        return Ok(V::None);
    }
    v_last = rt::k(K + 1 /*  */).clone();
    'l72: for x71 in rt::iter(&rt::b(B::reversed, &[rt::slice(&self::_turns(&[v_memory.clone()])?, &V::Int(-3), &V::None, &V::None)?], &[])?)? {
        v_turn = x71;
        v_last = rt::strip(&rt::str(&{ let o73 = rt::get(&v_turn, rt::k(K + 8 /* bot */))?; if rt::truthy(&o73) { o73 } else { rt::k(K + 1 /*  */).clone() } }))?;
        if rt::truthy(&v_last) {
            break 'l72;
        }
    }
    if (rt::truthy(&v_last) && rt::eq(&self::_flat(&[v_said.clone()])?, &self::_flat(&[v_last.clone()])?)) {
        v_pool = rt::b(B::list, &[rt::g(n::G_A_REASON_NOBODY_HAS)], &[])?;
        v_here = if rt::contains(&v_pool, &v_said)? { rt::method(&v_pool, "index", &[v_said.clone()], &[])? } else { V::Int(0) };
        v_said = rt::index(&v_pool, &rt::rem(&rt::add(&v_here, &V::Int(1))?, &V::int(rt::len(&v_pool)?))?)?;
    }
    return Ok(v_said.clone());
}
static SIG__the_reason_nobody_has: rt::Sig = rt::Sig { name: "_the_reason_nobody_has", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the knowledge base has an answer to the bare thing on its own.
///
/// The join is for words nothing answers ("the baby", "work", "money"). A thing with an entry
/// of its own is a line of its own, and the entry is the answer the person should get.
pub fn _the_knowledge_base_answers_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_module = V::Undef;
    let mut v_reading_memory = V::Undef;
    let mut v_said = V::Undef;
    let r74: Result<(), rt::Exc> = 't74: {
        v_module = rt::tr!('t74, rt::import_module(rt::k(K + 28 /* ..modules.answers */), "bot.memory"));
        v_reading_memory = rt::tr!('t74, rt::b(B::copy_deepcopy, &[v_memory.clone()], &[]));
        let w75 = rt::tr!('t74, crate::understanding::understand(&[v_thing.clone(), v_reading_memory.clone()]));
        rt::tr!('t74, rt::set_index(&v_reading_memory, rt::k(K + 17 /* understood */), w75));
        v_said = rt::tr!('t74, rt::method(&v_module, "respond", &[v_thing.clone(), v_reading_memory.clone()], &[]));
        Ok(())
    };
    if let Err(e74) = r74 {
        {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool((rt::isa(&v_said, &[B::str]) && rt::truthy(&rt::strip(&v_said)?))));
}
static SIG__the_knowledge_base_answers_it: rt::Sig = rt::Sig { name: "_the_knowledge_base_answers_it", params: &["thing", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the line is the question about the bot's last line, and the store can answer it.
///
/// Both halves matter. The reading says the line is about the bot's last line rather than a
/// reason for how they feel; the question only stands this reader down when the meant reader
/// has something to say back, because a question it cannot answer is still a line somebody
/// typed, and standing down for it left "im knackered" / "wdym" with the search hedge where
/// main answered the tiredness card.
pub fn _asks_about_the_bot(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_reading = V::Undef;
    let r76: Result<(), rt::Exc> = 't76: {
        v_reading = rt::tr!('t76, crate::understanding::understand(&[v_text.clone(), v_memory.clone()]));
        Ok(())
    };
    if let Err(e76) = r76 {
        {
            return Ok(V::Bool(false));
        }
    }
    if !rt::isa(&v_reading, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    if !(rt::eq_str(&rt::get(&v_reading, rt::k(K + 30 /* topic */))?, "about-the-bot") && rt::eq_str(&rt::get(&v_reading, rt::k(K + 32 /* kind */))?, "question") && !rt::truthy(&rt::get(&v_reading, rt::k(K + 33 /* entities */))?)) {
        return Ok(V::Bool(false));
    }
    let r77: Result<(), rt::Exc> = 't77: {
        let _ = rt::tr!('t77, rt::import_from(crate::memory::ID, "meant"));
        return Ok(V::Bool(rt::truthy(&rt::tr!('t77, crate::memory::meant::answer_for(&[v_text.clone(), v_memory.clone()])))));
        Ok(())
    };
    if let Err(e77) = r77 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__asks_about_the_bot: rt::Sig = rt::Sig { name: "_asks_about_the_bot", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The reply to the reason they named, or None when there is nothing to answer it with.
pub fn answer_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_reading = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_said = V::Undef;
    let mut v_plain = V::Undef;
    let mut v_warmer = V::Undef;
    if rt::truthy(&self::_asks_about_the_bot(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_NO_REASON), "match", &[self::_flat(&[v_text.clone()])?], &[])?) {
        return Ok(self::_the_feeling_without_a_reason(&[v_memory.clone()])?);
    }
    v_reading = self::expand(&[v_text.clone(), v_memory.clone()])?;
    if !rt::truthy(&v_reading) {
        return Ok(V::None);
    }
    v_thing = self::_a_thing(&[v_text.clone()])?;
    if (rt::truthy(&v_thing) && rt::truthy(&self::_the_knowledge_base_answers_it(&[v_thing.clone(), v_memory.clone()])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&v_thing) && !rt::truthy(&self::_the_bot_would_only_shrug(&[v_thing.clone(), v_memory.clone()])?)) {
        return Ok(V::None);
    }
    v_said = self::_asked(&[v_reading.clone(), v_memory.clone(), rt::default(n::G__asked, 2)])?;
    v_plain = V::Bool((rt::truthy(&v_thing) && !rt::truthy(&rt::method(&rt::g(n::G_NO_IDEA), "search", &[{ let o79 = v_thing.clone(); if rt::truthy(&o79) { o79 } else { rt::k(K + 1 /*  */).clone() } }], &[])?)));
    if !rt::truthy(&v_said) {
        return Ok(if rt::truthy(&v_plain) { self::_a_reason_for_how_they_are(&[v_thing.clone(), v_memory.clone()])? } else { V::None });
    }
    if (rt::truthy(&v_plain) && !rt::truthy(&rt::method(&rt::g(n::G_A_BODY_OR_A_PERSON), "search", &[v_thing.clone()], &[])?) && rt::truthy(&self::_a_stock_low_line(&[v_said.clone()])?) && !rt::truthy(&self::_says_the_reason(&[v_said.clone(), v_thing.clone()])?)) {
        v_warmer = self::_a_reason_for_how_they_are(&[v_thing.clone(), v_memory.clone()])?;
        if rt::truthy(&v_warmer) {
            return Ok(v_warmer.clone());
        }
    }
    return Ok(self::_a_new_answer(&[v_said.clone(), v_memory.clone()])?);
}
static SIG_answer_for: rt::Sig = rt::Sig { name: "answer_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_understand, rt::import_from(crate::understanding::ID, "understand")?);
    rt::gset(n::G_topics, rt::import_from(crate::memory::ID, "topics")?);
    rt::gset(n::G_STATE, rt::pattern(rt::k(K + 34), &V::Int(2))?);
    rt::gset(n::G_STATE_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 35))?], &[])?);
    rt::gset(n::G_STATE_PHRASES, rt::k(K + 36).clone());
    rt::gset(n::G_A_QUESTION_AT_THE_END, rt::pattern(rt::k(K + 37 /* \\?\\s*[\\\"'”’)]?\\s*$ */), &V::Int(0))?);
    rt::gset(n::G_A_THING, rt::pattern(rt::k(K + 38), &V::Int(2))?);
    rt::gset(n::G_A_GUESS_IN_FRONT, rt::pattern(rt::k(K + 39), &V::Int(2))?);
    rt::gset(n::G_NOT_A_REASON, rt::b(B::frozenset, &[rt::split(rt::k(K + 40))?], &[])?);
    rt::gset(n::G_NOT_A_REASON_PHRASES, rt::k(K + 41).clone());
    rt::gset(n::G_A_SWAP_TO_YOURS, V::tuple(vec![V::tuple(vec![rt::pattern(rt::k(K + 42 /* \\bmy\\b */), &V::Int(2))?, rt::k(K + 43 /* your */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 44 /* \\bour\\b */), &V::Int(2))?, rt::k(K + 43 /* your */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 45 /* \\bhis\\b|\\bher\\b|\\btheir\\b */), &V::Int(2))?, rt::k(K + 43 /* your */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 46 /* \\bme\\b */), &V::Int(2))?, rt::k(K + 47 /* you */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 48 /* \\bi\\b */), &V::Int(2))?, rt::k(K + 47 /* you */).clone()])]));
    rt::gset(n::G_NO_IDEA, rt::pattern(rt::k(K + 49), &V::Int(2))?);
    rt::gset(n::G_A_BODY_OR_A_PERSON, rt::pattern(rt::k(K + 50), &V::Int(2))?);
    rt::gset(n::G_NOT_A_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 51))?], &[])?);
    rt::gset(n::G_A_NOD, rt::bit_or(&rt::bit_or(&rt::g_checked(crate::memory::topics::n::G_ACKS, "ACKS")?, &rt::g_checked(crate::memory::topics::n::G_STOPWORDS, "STOPWORDS")?)?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 52))?], &[])?)?);
    rt::gset(n::G_NO_REASON, rt::pattern(rt::k(K + 53), &V::Int(2))?);
    rt::gset(n::G_A_VERB, rt::pattern(rt::k(K + 54), &V::Int(2))?);
    rt::gset(n::G_A_QUESTION_WORD, rt::pattern(rt::k(K + 55), &V::Int(2))?);
    rt::gset(n::G_REPEATED_ON_PURPOSE, rt::pattern(rt::k(K + 56), &V::Int(2))?);
    rt::gset(n::G_NOTHING_SAID, rt::pattern(rt::k(K + 57), &V::Int(2))?);
    rt::gset(n::G__flat, rt::def(&SIG__flat, vec![], self::_flat));
    rt::gset(n::G__turns, rt::def(&SIG__turns, vec![], self::_turns));
    rt::gset(n::G__the_state_they_reported, rt::def(&SIG__the_state_they_reported, vec![V::Undef, V::Int(4)], self::_the_state_they_reported));
    rt::gset(n::G__the_bot_just_spoke, rt::def(&SIG__the_bot_just_spoke, vec![], self::_the_bot_just_spoke));
    rt::gset(n::G__already_has_it, rt::def(&SIG__already_has_it, vec![], self::_already_has_it));
    rt::gset(n::G_A_HESITATION, rt::pattern(rt::k(K + 58), &V::Int(2))?);
    rt::gset(n::G__only_a_nod, rt::def(&SIG__only_a_nod, vec![], self::_only_a_nod));
    rt::gset(n::G__a_thing, rt::def(&SIG__a_thing, vec![], self::_a_thing));
    rt::gset(n::G_expand, rt::def(&SIG_expand, vec![], self::expand));
    rt::gset(n::G__the_bot_would_only_shrug, rt::def(&SIG__the_bot_would_only_shrug, vec![], self::_the_bot_would_only_shrug));
    rt::gset(n::G__asked, rt::def(&SIG__asked, vec![V::Undef, V::Undef, rt::k(K + 26).clone()], self::_asked));
    rt::gset(n::G_A_REASON_TOOK, rt::k(K + 59).clone());
    rt::gset(n::G_A_REASON_NOBODY_HAS, rt::k(K + 60).clone());
    rt::gset(n::G_A_STOCK_LOW_POOLS, rt::k(K + 61).clone());
    rt::gset(n::G__a_stock_low_line, rt::def(&SIG__a_stock_low_line, vec![], self::_a_stock_low_line));
    rt::gset(n::G__says_the_reason, rt::def(&SIG__says_the_reason, vec![], self::_says_the_reason));
    rt::gset(n::G__names_nothing, rt::def(&SIG__names_nothing, vec![], self::_names_nothing));
    rt::gset(n::G__the_persons_own_reason, rt::def(&SIG__the_persons_own_reason, vec![], self::_the_persons_own_reason));
    rt::gset(n::G__asks_for_the_rest, rt::def(&SIG__asks_for_the_rest, vec![], self::_asks_for_the_rest));
    rt::gset(n::G__a_reason_for_how_they_are, rt::def(&SIG__a_reason_for_how_they_are, vec![], self::_a_reason_for_how_they_are));
    rt::gset(n::G__without_what_was_just_said, rt::def(&SIG__without_what_was_just_said, vec![], self::_without_what_was_just_said));
    rt::gset(n::G__a_new_answer, rt::def(&SIG__a_new_answer, vec![], self::_a_new_answer));
    rt::gset(n::G__the_feeling_without_a_reason, rt::def(&SIG__the_feeling_without_a_reason, vec![], self::_the_feeling_without_a_reason));
    rt::gset(n::G__the_reason_nobody_has, rt::def(&SIG__the_reason_nobody_has, vec![], self::_the_reason_nobody_has));
    rt::gset(n::G__the_knowledge_base_answers_it, rt::def(&SIG__the_knowledge_base_answers_it, vec![], self::_the_knowledge_base_answers_it));
    rt::gset(n::G__asks_about_the_bot, rt::def(&SIG__asks_about_the_bot, vec![], self::_asks_about_the_bot));
    rt::gset(n::G_answer_for, rt::def(&SIG_answer_for, vec![], self::answer_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
