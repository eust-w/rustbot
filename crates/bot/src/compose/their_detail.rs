//! Generated from `bot/compose/their_detail.py` by tools/py2rs.py.
//!
//! A detail the person adds to the subject is answered by the question it implies.
//!
//! A conversation goes: the bot answers, and the person adds a thing about it rather than asking
//! again.
//!
//!     **User:** im doing the food for a party
//!     **Bot:** ...
//!     **User:** theres eight of us at home
//!     **Bot:** Got it - there's eight of you at home.
//!
//!     **User:** im sorting a trip for the summer
//!     **User:** were off to rome in september
//!     **Bot:** Got it - you are off to rome in september.
//!
//! There is no question in the line, so nothing looks anything up, and the store says the line back.
//! The knowledge base does answer the question the detail implies, and it answers it well:
//!
//!     "how much food for eight people"                       -> about 300 g each, 2.4 kg for eight
//!     "what should i know before a trip to rome in september" -> the Colosseum with a timed ticket
//!     "what can i cook for a vegetarian"                      -> chickpea curry, in 25 minutes
//!     "what do i need to know before buying an electric blanket" -> 20 minutes before bed
//!
//! So this reads the kind of detail, writes the question that kind implies out of the person's own
//! words, and puts it to the knowledge base. Nothing is invented: every word of the reply comes from
//! a card that the implied question reached. If the knowledge base has nothing for the implied
//! question the module returns None and the line keeps whatever the composer had.
//!
//! It runs where nothing better does: it replaces a receipt only, in greeting, which is what said
//! these lines back. A card, an entry or a light remark keeps its own turn.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 107;
const K: u32 = 8593;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 9695;
    pub const G_fallback: u32 = 9696;
    pub const G_ASKS: u32 = 9697;
    pub const G_DIET_WORD: u32 = 9698;
    pub const G_COUNT: u32 = 9699;
    pub const G_NUMBER: u32 = 9700;
    pub const G_GOING: u32 = 9701;
    pub const G_MONTH: u32 = 9702;
    pub const G_CONSIDERING: u32 = 9703;
    pub const G_FOOD_WORDS: u32 = 9704;
    pub const G__about_food: u32 = 9705;
    pub const G__asked: u32 = 9706;
    pub const G__the_read: u32 = 9707;
    pub const G__a_real_answer: u32 = 9708;
    pub const G__said_already: u32 = 9709;
    pub const G_reply_for: u32 = 9710;
}


/// Whether the turn above was about food, which is what a headcount is a detail of.
pub fn _about_food(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_last = V::Undef;
    let mut v_turn = V::Undef;
    v_said = V::list(vec![]);
    v_last = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 0 /* last_answer */))? } else { V::None };
    if (rt::isa(&v_last, &[B::dict]) && rt::truthy(&rt::get(&v_last, rt::k(K + 1 /* reply */))?)) {
        let _ = rt::method(&v_said, "append", &[rt::str(&rt::index(&v_last, rt::k(K + 1 /* reply */))?)], &[])?;
    }
    'l5: for x1 in rt::iter(&rt::b(B::reversed, &[{ let o2 = rt::get(&{ let o4 = v_memory.clone(); if rt::truthy(&o4) { o4 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* turns */))?; if rt::truthy(&o2) { o2 } else { V::list(vec![]) } }], &[])?)? {
        v_turn = x1;
        if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::get(&v_turn, rt::k(K + 3 /* bot */))?)) {
            let _ = rt::method(&v_said, "append", &[rt::str(&rt::index(&v_turn, rt::k(K + 3 /* bot */))?)], &[])?;
            break 'l5;
        }
    }
    return Ok(V::Bool({ let mut r6 = false;
    'g6: for x7 in rt::iter(&v_said)? {
    let v_one = x7;
    if rt::truthy(&rt::method(&rt::g(n::G_FOOD_WORDS), "search", &[rt::lower(&v_one)?], &[])?) { r6 = true; break 'g6; }
    }
r6 }));
}
static SIG__about_food: rt::Sig = rt::Sig { name: "_about_food", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The question this detail implies, written out of the line's own words, or None.
pub fn _asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_kind = a[0].clone();
    let mut v_detail = a[1].clone();
    let mut v_line = a[2].clone();
    let mut v_month = V::Undef;
    if rt::eq_str(&v_kind, "dietword") {
        return Ok(rt::rem(rt::k(K + 5 /* what can i cook for a %s */), &v_detail)?);
    }
    if rt::eq_str(&v_kind, "count") {
        if rt::eq_str(&v_detail, "one more") {
            return Ok(rt::k(K + 8 /* how much food for one more person */).clone());
        }
        return Ok(rt::rem(rt::k(K + 9 /* how much food for %s people */), &v_detail)?);
    }
    if rt::eq_str(&v_kind, "going") {
        v_month = rt::method(&rt::g(n::G_MONTH), "search", &[v_line.clone()], &[])?;
        if rt::truthy(&v_month) {
            return Ok(rt::rem(rt::k(K + 11 /* what should i know before a trip to %s in %s */), &V::tuple(vec![v_detail.clone(), rt::lower(&rt::method(&v_month, "group", &[V::Int(1)], &[])?)?]))?);
        }
        return Ok(rt::rem(rt::k(K + 12 /* what should i know before a trip to %s */), &v_detail)?);
    }
    if rt::eq_str(&v_kind, "considering") {
        return Ok(rt::rem(rt::k(K + 14 /* what do i need to know before buying %s */), &v_detail)?);
    }
    return Ok(V::None);
}
static SIG__asked: rt::Sig = rt::Sig { name: "_asked", params: &["kind", "detail", "line"], positional: 3, vararg: false, kwarg: false };

/// The kind of detail this line adds, and the words it names, or (None, None).
pub fn _the_read(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_number = V::Undef;
    let mut v_thing = V::Undef;
    if (!rt::truthy(&v_clean) || rt::contains(&v_clean, rt::k(K + 15 /* ? */))? || rt::truthy(&rt::method(&rt::g(n::G_ASKS), "search", &[rt::index(&rt::method(&v_clean, "split", &[rt::k(K + 16 /* , */).clone()], &[])?, &V::Int(0))?], &[])?)) {
        return Ok(rt::k(K + 17).clone());
    }
    if rt::gt(&V::int(rt::len(&rt::split(&v_clean)?)?), &V::Int(16))? {
        return Ok(rt::k(K + 17).clone());
    }
    v_match = rt::method(&rt::g(n::G_DIET_WORD), "search", &[v_clean.clone()], &[])?;
    if rt::truthy(&v_match) {
        return Ok(V::tuple(vec![rt::k(K + 4 /* dietword */).clone(), rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 18 /* diet */).clone()], &[])?)?]));
    }
    v_match = rt::method(&rt::g(n::G_COUNT), "search", &[v_clean.clone()], &[])?;
    if rt::truthy(&v_match) {
        v_number = rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 19 /* n */).clone()], &[])?)?;
        if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 20 /* \\b(?:more|extra|another)\\b */).clone(), v_clean.clone()], &[])?) {
            return Ok(rt::k(K + 21).clone());
        }
        return Ok(V::tuple(vec![rt::k(K + 6 /* count */).clone(), rt::method(&rt::g(n::G_NUMBER), "get", &[v_number.clone(), v_number.clone()], &[])?]));
    }
    v_match = rt::method(&rt::g(n::G_GOING), "search", &[v_clean.clone()], &[])?;
    if rt::truthy(&v_match) {
        return Ok(V::tuple(vec![rt::k(K + 10 /* going */).clone(), rt::strip(&rt::method(&v_match, "group", &[rt::k(K + 22 /* place */).clone()], &[])?)?]));
    }
    v_match = rt::method(&rt::g(n::G_CONSIDERING), "search", &[v_clean.clone()], &[])?;
    if rt::truthy(&v_match) {
        v_thing = rt::b(B::re_sub, &[rt::k(K + 23 /* ^(?:(?:buying|getting|ordering)\\s+)?(?:a|an|the)\\s+ */).clone(), rt::k(K + 24 /*  */).clone(), rt::strip(&rt::method(&v_match, "group", &[rt::k(K + 25 /* thing */).clone()], &[])?)?], &[])?;
        return Ok(V::tuple(vec![rt::k(K + 13 /* considering */).clone(), v_thing.clone()]));
    }
    return Ok(rt::k(K + 17).clone());
}
static SIG__the_read: rt::Sig = rt::Sig { name: "_the_read", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when the knowledge base answered rather than hedging or filing the line.
pub fn _a_real_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(rt::k(K + 26 /*   */), "join", &[rt::split(&rt::str(&{ let o8 = v_reply.clone(); if rt::truthy(&o8) { o8 } else { rt::k(K + 24 /*  */).clone() } }))?], &[])?;
    if rt::lt(&V::int(rt::len(&v_said)?), &V::Int(40))? {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!(rt::truthy(&crate::compose::fallback::_is_a_hedge(&[v_said.clone()])?) || rt::truthy(&crate::compose::fallback::_in_a_pool(&[v_said.clone(), V::tuple(vec![rt::g(crate::compose::fallback::n::G_NEUTRAL)])])?))));
}
static SIG__a_real_answer: rt::Sig = rt::Sig { name: "_a_real_answer", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// Every line the bot has said in this conversation, in its flat form.
pub fn _said_already(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    let mut v_turn = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&{ let o10 = v_memory.clone(); if rt::truthy(&o10) { o10 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* turns */))? } else { V::None };
    v_said = V::list(vec![]);
    'l13: for x11 in rt::iter(&{ let o12 = v_turns.clone(); if rt::truthy(&o12) { o12 } else { V::list(vec![]) } })? {
        v_turn = x11;
        if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::get(&v_turn, rt::k(K + 3 /* bot */))?)) {
            let _ = rt::method(&v_said, "append", &[rt::method(rt::k(K + 26 /*   */), "join", &[rt::split(&rt::str(&rt::get(&v_turn, rt::k(K + 3 /* bot */))?))?], &[])?], &[])?;
        }
    }
    return Ok(v_said.clone());
}
static SIG__said_already: rt::Sig = rt::Sig { name: "_said_already", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The knowledge base's answer to the question this detail implies, or None.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_detail = V::Undef;
    let mut v_question = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    v_clean = rt::method(rt::k(K + 26 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o14 = v_text.clone(); if rt::truthy(&o14) { o14 } else { rt::k(K + 24 /*  */).clone() } }))?)?], &[])?;
    let w15 = self::_the_read(&[v_clean.clone()])?;
    let u15 = rt::unpack(&w15, 2)?;
    v_kind = u15[0].clone();
    v_detail = u15[1].clone();
    if !rt::truthy(&v_kind) {
        return Ok(V::None);
    }
    if (rt::eq_str(&v_kind, "count") && !rt::truthy(&self::_about_food(&[v_memory.clone()])?)) {
        return Ok(V::None);
    }
    v_question = self::_asked(&[v_kind.clone(), v_detail.clone(), v_clean.clone()])?;
    if !rt::truthy(&v_question) {
        return Ok(V::None);
    }
    let _ = rt::import_from(crate::modules::ID, "answers")?;
    let r16: Result<(), rt::Exc> = 't16: {
        v_reply = rt::tr!('t16, rt::call(&rt::g(crate::modules::answers::n::G_respond), &[v_question.clone(), V::dict(rt::Dict::default())], &[]));
        Ok(())
    };
    if let Err(e16) = r16 {
        {
            return Ok(V::None);
        }
    }
    if !rt::truthy(&self::_a_real_answer(&[v_reply.clone()])?) {
        return Ok(V::None);
    }
    if rt::contains(rt::k(K + 27), &v_kind)? {
        v_words = V::list({ let mut l18: Vec<V> = Vec::new();
        for x19 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 28 /* [a-z']{4,} */).clone(), v_detail.clone()], &[])?)? {
        let v_word = x19;
        l18.push(v_word.clone());
        }
l18 });
        v_said = rt::lower(&rt::str(&v_reply))?;
        if (rt::truthy(&v_words) && !{ let mut r20 = false;
        'g20: for x21 in rt::iter(&v_words)? {
        let v_word = x21;
        if rt::contains(&v_said, &v_word)? { r20 = true; break 'g20; }
        }
r20 }) {
            return Ok(V::None);
        }
    }
    if rt::contains(&self::_said_already(&[v_memory.clone()])?, &rt::method(rt::k(K + 26 /*   */), "join", &[rt::split(&rt::str(&v_reply))?], &[])?)? {
        return Ok(V::None);
    }
    return Ok(v_reply.clone());
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_fallback, rt::import_from(crate::compose::ID, "fallback")?);
    rt::gset(n::G_ASKS, rt::pattern(rt::k(K + 29), &V::Int(2))?);
    rt::gset(n::G_DIET_WORD, rt::pattern(rt::k(K + 30), &V::Int(2))?);
    rt::gset(n::G_COUNT, rt::pattern(rt::k(K + 31), &V::Int(2))?);
    rt::gset(n::G_NUMBER, rt::k(K + 32).clone());
    rt::gset(n::G_GOING, rt::pattern(rt::k(K + 33), &V::Int(2))?);
    rt::gset(n::G_MONTH, rt::pattern(rt::k(K + 34), &V::Int(2))?);
    rt::gset(n::G_CONSIDERING, rt::pattern(rt::k(K + 35), &V::Int(2))?);
    rt::gset(n::G_FOOD_WORDS, rt::pattern(rt::k(K + 36), &V::Int(2))?);
    rt::gset(n::G__about_food, rt::def(&SIG__about_food, vec![], self::_about_food));
    rt::gset(n::G__asked, rt::def(&SIG__asked, vec![], self::_asked));
    rt::gset(n::G__the_read, rt::def(&SIG__the_read, vec![], self::_the_read));
    rt::gset(n::G__a_real_answer, rt::def(&SIG__a_real_answer, vec![], self::_a_real_answer));
    rt::gset(n::G__said_already, rt::def(&SIG__said_already, vec![], self::_said_already));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![], self::reply_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
