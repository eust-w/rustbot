//! Generated from `bot/compose/the_course_of_it.py` by tools/py2rs.py.
//!
//! A feeling asked about how long it lasts: "does it get easier", "will i ever feel normal again".
//!
//! Nine of fifteen turns of this shape in a live probe reached a search hedge:
//!
//!     does it get easier             -> "I don't know enough to answer that honestly. A search
//!     does that feeling ever go away ->  should sort you out quickly"
//!     will i ever feel normal again  -> "That's beyond what I know well, sorry."
//!
//! A search cannot answer it. Nobody can put a date on grief or a breakup, and any page that claims
//! to is selling something. What a friend says is honest - no date - and then gives the shape of it:
//! it lifts in patches before it lifts properly, the bad days get further apart before they get
//! shorter, a bad day after a good week is not a sign of going backwards. Then one short question, so
//! the person can say where it hurts most.
//!
//! What is not this: a course question with a body or a medicine in it (a rash, a cough, the tablets,
//! how long the antibiotics take) belongs to the health cards and to the safety lane, a thing with a
//! mechanism in it (the boiler, the car, the wifi) belongs to the knowledge base, and a bare "how
//! long does it last" with nothing behind it is too vague to answer at all.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 101;
const K: u32 = 8335;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 9480;
    pub const G_HEAVY: u32 = 9481;
    pub const G_BODY: u32 = 9482;
    pub const G_MED: u32 = 9483;
    pub const G_RECOVERY: u32 = 9484;
    pub const G_THING: u32 = 9485;
    pub const G_COURSE: u32 = 9486;
    pub const G_ASKS: u32 = 9487;
    pub const G_CARD_IN_THE_CHAT: u32 = 9488;
    pub const G_NO_SUBJECT: u32 = 9489;
    pub const G_IT_IS_HOW_IT_FEELS: u32 = 9490;
    pub const G_NOTHING_NAMED: u32 = 9491;
    pub const G_LASTS: u32 = 9492;
    pub const G_DISTRESS: u32 = 9493;
    pub const G_ORDINARY: u32 = 9494;
    pub const G_CARE: u32 = 9495;
    pub const G_CARE_PROSE: u32 = 9496;
    pub const G_PROSE: u32 = 9497;
    pub const G_CARD_PROSE: u32 = 9498;
    pub const G_CARD_PROSE_UNTIMED: u32 = 9499;
    pub const G_EASES: u32 = 9500;
    pub const G_DOES_IT: u32 = 9501;
    pub const G_KEEP_UP: u32 = 9502;
    pub const G_KEEP_UP_UNTIMED: u32 = 9503;
    pub const G_STILL_STANDS: u32 = 9504;
    pub const G_STILL_STANDS_UNTIMED: u32 = 9505;
    pub const G_TIME_IN_THE_CARD: u32 = 9506;
    pub const G_EASING: u32 = 9507;
    pub const G__words: u32 = 9508;
    pub const G__same_as_the_last_answer: u32 = 9509;
    pub const G_ACK_LEAD: u32 = 9510;
    pub const G__an_answer_worth_quoting: u32 = 9511;
    pub const G__the_card_in_the_chat: u32 = 9512;
    pub const G_FIRST_BIT: u32 = 9513;
    pub const G__the_first_bit: u32 = 9514;
    pub const G__leans_on: u32 = 9515;
    pub const G__recent: u32 = 9516;
    pub const G_WISH_TO_DIE: u32 = 9517;
    pub const G_AN_AGE: u32 = 9518;
    pub const G_reads: u32 = 9519;
    pub const G_reply_for: u32 = 9520;
}


pub fn _words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), rt::lower(&v_text)?], &[])?], &[])?);
}
static SIG__words: rt::Sig = rt::Sig { name: "_words", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the card is the answer the person was just given, word for word at the start.
pub fn _same_as_the_last_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_written = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_seen = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    v_seen = V::Int(0);
    'l5: for x1 in rt::iter(&rt::b(B::reversed, &[{ let o2 = rt::get(&{ let o4 = v_memory.clone(); if rt::truthy(&o4) { o4 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* turns */))?; if rt::truthy(&o2) { o2 } else { V::list(vec![]) } }], &[])?)? {
        v_turn = x1;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l5;
        }
        v_said = rt::strip(&rt::str(&{ let o6 = rt::get(&v_turn, rt::k(K + 3 /* bot */))?; if rt::truthy(&o6) { o6 } else { rt::k(K + 2 /*  */).clone() } }))?;
        if !rt::truthy(&v_said) {
            continue 'l5;
        }
        if rt::eq(&rt::slice(&v_said, &V::None, &V::Int(60), &V::None)?, &rt::slice(&v_written, &V::None, &V::Int(60), &V::None)?) {
            return Ok(V::Bool(true));
        }
        let z7 = V::Int(1);
        rt::iadd(&mut v_seen, &z7)?;
        if rt::ge(&v_seen, &V::Int(3))? {
            break 'l5;
        }
    }
    return Ok(V::Bool(false));
}
static SIG__same_as_the_last_answer: rt::Sig = rt::Sig { name: "_same_as_the_last_answer", params: &["written", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when a short reply still has an account of the thing in it, not just a nod.
pub fn _an_answer_worth_quoting(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_content = V::Undef;
    v_content = rt::strip(&rt::method(&rt::g(n::G_ACK_LEAD), "sub", &[rt::k(K + 2 /*  */).clone(), rt::str(&{ let o8 = v_said.clone(); if rt::truthy(&o8) { o8 } else { rt::k(K + 2 /*  */).clone() } })], &[])?)?;
    return Ok(V::Bool(rt::ge(&V::int(rt::len(&rt::b(B::re_findall, &[rt::k(K + 4 /* [A-Za-z']+ */).clone(), v_content.clone()], &[])?)?), &V::Int(5))?));
}
static SIG__an_answer_worth_quoting: rt::Sig = rt::Sig { name: "_an_answer_worth_quoting", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// What the last answer was about, as the knowledge base puts it, or "".
///
/// "will it last forever" after the early-waking card, or "will it stop" after the puppy-alone
/// card: the chat is on something and the question is about that thing's course. Nothing here can
/// put a date on it, but the card says what moves it, and that is what a friend would say. The
/// card is found from the topic line the chat is on, not from the line itself, because the line
/// names nothing.
pub fn _the_card_in_the_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_before = V::Undef;
    let mut v_line = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_written = V::Undef;
    let mut v_said = V::Undef;
    let mut v_opening = V::Undef;
    v_turns = V::list(vec![{ let o9 = rt::get(&{ let o11 = rt::get(&{ let o13 = v_memory.clone(); if rt::truthy(&o13) { o13 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 5 /* topic */))?; if rt::truthy(&o11) { o11 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* text */))?; if rt::truthy(&o9) { o9 } else { rt::k(K + 2 /*  */).clone() } }]);
    'l18: for x14 in rt::iter(&rt::b(B::reversed, &[{ let o15 = rt::get(&{ let o17 = v_memory.clone(); if rt::truthy(&o17) { o17 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* turns */))?; if rt::truthy(&o15) { o15 } else { V::list(vec![]) } }], &[])?)? {
        v_turn = x14;
        if rt::isa(&v_turn, &[B::dict]) {
            let _ = rt::method(&v_turns, "append", &[rt::str(&{ let o19 = rt::get(&v_turn, rt::k(K + 7 /* user */))?; if rt::truthy(&o19) { o19 } else { rt::k(K + 2 /*  */).clone() } })], &[])?;
        }
    }
    let r20: Result<(), rt::Exc> = 't20: {
        let _ = rt::tr!('t20, rt::import_from(crate::understanding::ID, "understand"));
        let _ = rt::tr!('t20, rt::import_from(crate::knowledge::ID, "lookup"));
        Ok(())
    };
    if let Err(e20) = r20 {
        {
            return Ok(rt::k(K + 2 /*  */).clone());
        }
    }
    v_before = { let o22 = rt::get(&{ let o24 = v_memory.clone(); if rt::truthy(&o24) { o24 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* understood */))?; if rt::truthy(&o22) { o22 } else { V::dict(rt::Dict::default()) } };
    'l26: for x25 in rt::iter(&v_turns)? {
        v_line = x25;
        v_line = rt::strip(&{ let o27 = v_line.clone(); if rt::truthy(&o27) { o27 } else { rt::k(K + 2 /*  */).clone() } })?;
        if !rt::truthy(&v_line) {
            continue 'l26;
        }
        let r28: Result<(), rt::Exc> = 't28: {
            v_reply = rt::tr!('t28, rt::b(B::getattr_, &[rt::tr!('t28, crate::knowledge::lookup::find(&[rt::tr!('t28, crate::understanding::understand(&[v_line.clone(), { let mut d29 = rt::Dict::default();
rt::tr!('t28, rt::dict_put(&mut d29, rt::k(K + 8 /* understood */).clone(), v_before.clone()));
V::dict(d29) }])), V::None, V::None, V::Bool(false)])), rt::k(K + 9 /* reply */).clone(), rt::k(K + 2 /*  */).clone()], &[]));
            Ok(())
        };
        if let Err(e28) = r28 {
            {
                continue 'l26;
            }
        }
        if (rt::isa(&v_reply, &[B::str]) && rt::truthy(&rt::strip(&v_reply)?)) {
            v_written = rt::strip(&v_reply)?;
            return Ok(V::tuple(vec![v_written.clone(), if rt::truthy(&self::_same_as_the_last_answer(&[v_written.clone(), v_memory.clone()])?) { rt::k(K + 10 /* said */).clone() } else { rt::k(K + 11 /* card */).clone() }]));
        }
    }
    let r30: Result<(), rt::Exc> = 't30: {
        let _ = rt::tr!('t30, rt::import_from(crate::compose::ID, "fallback"));
        Ok(())
    };
    if let Err(e30) = r30 {
        {
        }
    }
    'l35: for x31 in rt::iter(&rt::b(B::reversed, &[{ let o32 = rt::get(&{ let o34 = v_memory.clone(); if rt::truthy(&o34) { o34 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* turns */))?; if rt::truthy(&o32) { o32 } else { V::list(vec![]) } }], &[])?)? {
        v_turn = x31;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l35;
        }
        v_said = rt::strip(&rt::str(&{ let o36 = rt::get(&v_turn, rt::k(K + 3 /* bot */))?; if rt::truthy(&o36) { o36 } else { rt::k(K + 2 /*  */).clone() } }))?;
        if (rt::truthy(&rt::method(&v_said, "endswith", &[rt::k(K + 12 /* ? */).clone()], &[])?) || !rt::truthy(&self::_an_answer_worth_quoting(&[v_said.clone()])?)) {
            continue 'l35;
        }
        if (!rt::is_none(&V::Module(crate::compose::fallback::ID)) && (rt::truthy(&crate::compose::fallback::_is_a_hedge(&[v_said.clone()])?) || rt::truthy(&crate::compose::fallback::_is_an_ask_which_bit(&[v_said.clone()])?))) {
            continue 'l35;
        }
        v_opening = rt::lower(&rt::slice(&v_said, &V::None, &V::Int(60), &V::None)?)?;
        if (rt::contains(&v_opening, rt::k(K + 12 /* ? */))? || rt::contains(&v_opening, rt::k(K + 13 /* : */))? || rt::contains(&v_opening, rt::k(K + 14 /* tell me */))? || rt::contains(&v_opening, rt::k(K + 15 /* say what */))?) {
            continue 'l35;
        }
        return Ok(V::tuple(vec![v_said.clone(), rt::k(K + 10 /* said */).clone()]));
    }
    return Ok(rt::k(K + 16).clone());
}
static SIG__the_card_in_the_chat: rt::Sig = rt::Sig { name: "_the_card_in_the_chat", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The card's first sentence or clause, short enough to quote inside a sentence of our own.
///
/// `skip_openers` is for the bot's own last answer: the first thing it said may be the mood
/// before the help ("Long morning already. Get outside for ten minutes when you can"), and
/// quoting that back says nothing. A card's own first sentence is left alone, where a short one
/// can be the whole instruction ("Water little and often.").
pub fn _the_first_bit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_card = a[0].clone();
    let mut v_limit = a[1].clone();
    let mut v_skip_openers = a[2].clone();
    let mut v_said = V::Undef;
    let mut v_first = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_cut = V::Undef;
    let mut v_comma = V::Undef;
    v_said = rt::strip(&rt::str(&{ let o37 = v_card.clone(); if rt::truthy(&o37) { o37 } else { rt::k(K + 2 /*  */).clone() } }))?;
    if !rt::truthy(&v_said) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    v_first = rt::strip(&rt::index(&rt::method(&rt::g(n::G_FIRST_BIT), "split", &[v_said.clone()], &[("maxsplit", V::Int(1))])?, &V::Int(0))?)?;
    if (rt::truthy(&v_skip_openers) && rt::lt(&V::int(rt::len(&v_first)?), &V::Int(30))?) {
        v_rest = rt::method(&rt::g(n::G_FIRST_BIT), "split", &[v_said.clone()], &[("maxsplit", V::Int(1))])?;
        if (rt::gt(&V::int(rt::len(&v_rest)?), &V::Int(1))? && rt::truthy(&rt::strip(&rt::index(&v_rest, &V::Int(1))?)?)) {
            v_first = rt::strip(&rt::index(&rt::method(&rt::g(n::G_FIRST_BIT), "split", &[rt::strip(&rt::index(&v_rest, &V::Int(1))?)?], &[("maxsplit", V::Int(1))])?, &V::Int(0))?)?;
        }
    }
    v_first = rt::method(&v_first, "rstrip", &[rt::k(K + 17 /*  .;: */).clone()], &[])?;
    if rt::gt(&V::int(rt::len(&v_first)?), &v_limit)? {
        v_cut = rt::slice(&v_first, &V::None, &v_limit, &V::None)?;
        v_comma = rt::method(&v_cut, "rfind", &[rt::k(K + 18 /* ,  */).clone()], &[])?;
        v_first = if rt::gt(&v_comma, &V::Int(40))? { rt::slice(&v_cut, &V::None, &v_comma, &V::None)? } else { v_cut.clone() };
        v_first = rt::method(&v_first, "rstrip", &[rt::k(K + 19 /*  ,;:- */).clone()], &[])?;
    }
    return Ok(v_first.clone());
}
static SIG__the_first_bit: rt::Sig = rt::Sig { name: "_the_first_bit", params: &["card", "limit", "skip_openers"], positional: 3, vararg: false, kwarg: false };

pub fn _leans_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = V::Undef;
    let mut v_lean = V::Undef;
    v_understood = { let o39 = rt::get(&{ let o41 = v_memory.clone(); if rt::truthy(&o41) { o41 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* understood */))?; if rt::truthy(&o39) { o39 } else { V::dict(rt::Dict::default()) } };
    v_lean = { let o43 = rt::get(&v_understood, rt::k(K + 20 /* leans_on */))?; if rt::truthy(&o43) { o43 } else { V::dict(rt::Dict::default()) } };
    return Ok(rt::method(rt::k(K + 21 /*   */), "join", &[{ let o44 = rt::get(&v_lean, rt::k(K + 23 /* words */))?; if rt::truthy(&o44) { o44 } else { rt::k(K + 22).clone() } }], &[])?);
}
static SIG__leans_on: rt::Sig = rt::Sig { name: "_leans_on", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// What was said in the last few turns, so the "it" can be read from the thread itself.
///
/// `leans_on` carries the words of one previous line and not always all of them; a thread about
/// self-harm or about a rota has to be visible here whatever the reader above made of it.
pub fn _recent(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_text = V::Undef;
    v_turns = { let o45 = rt::get(&{ let o47 = v_memory.clone(); if rt::truthy(&o47) { o47 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* turns */))?; if rt::truthy(&o45) { o45 } else { V::list(vec![]) } };
    v_said = V::list(vec![]);
    'l49: for x48 in rt::iter(&rt::slice(&v_turns, &V::Int(-4), &V::None, &V::None)?)? {
        v_turn = x48;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l49;
        }
        v_text = rt::lower(&rt::strip(&rt::str(&{ let o50 = rt::get(&v_turn, rt::k(K + 7 /* user */))?; if rt::truthy(&o50) { o50 } else { rt::k(K + 2 /*  */).clone() } }))?)?;
        if (rt::truthy(&v_text) && !rt::eq(&v_text, &rt::lower(&rt::strip(&{ let o51 = v_line.clone(); if rt::truthy(&o51) { o51 } else { rt::k(K + 2 /*  */).clone() } })?)?)) {
            let _ = rt::method(&v_said, "append", &[v_text.clone()], &[])?;
        }
    }
    return Ok(rt::method(rt::k(K + 21 /*   */), "join", &[v_said.clone()], &[])?);
}
static SIG__recent: rt::Sig = rt::Sig { name: "_recent", params: &["memory", "line"], positional: 2, vararg: false, kwarg: false };

/// The course asked about, or None when this is not the shape.
pub fn reads(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_words = V::Undef;
    let mut v_match = V::Undef;
    let mut v_lasts = V::Undef;
    let mut v_lean = V::Undef;
    let mut v_card = V::Undef;
    let mut v_source = V::Undef;
    let mut v_asks_about_a_feeling = V::Undef;
    let mut v_about_a_hard_time = V::Undef;
    let mut v_like_this = V::Undef;
    let mut v_nothing_named = V::Undef;
    let mut v_heavy = V::Undef;
    let mut v_ordinary = V::Undef;
    let mut v_understood = V::Undef;
    v_line = rt::strip(&{ let o52 = v_text.clone(); if rt::truthy(&o52) { o52 } else { rt::k(K + 2 /*  */).clone() } })?;
    if (!rt::truthy(&v_line) || rt::gt(&V::int(rt::len(&rt::split(&v_line)?)?), &V::Int(14))?) {
        return Ok(V::None);
    }
    v_words = self::_words(&[v_line.clone()])?;
    if (rt::meets(&v_words, &rt::g(n::G_MED))? || rt::meets(&v_words, &rt::g(n::G_BODY))? || rt::meets(&v_words, &rt::g(n::G_THING))? || rt::meets(&v_words, &rt::g(n::G_RECOVERY))?) {
        return Ok(V::None);
    }
    v_match = rt::method(&rt::g(n::G_COURSE), "search", &[v_line.clone()], &[])?;
    v_lasts = rt::method(&rt::g(n::G_LASTS), "search", &[v_line.clone()], &[])?;
    if (!rt::truthy(&v_match) && !rt::truthy(&v_lasts)) {
        return Ok(V::None);
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G_ASKS), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&v_line, "endswith", &[rt::k(K + 12 /* ? */).clone()], &[])?)) {
        return Ok(V::None);
    }
    v_lean = rt::bit_or(&self::_words(&[self::_leans_on(&[v_memory.clone()])?])?, &self::_words(&[self::_recent(&[v_memory.clone(), v_line.clone()])?])?)?;
    if (rt::meets(&rt::bit_or(&v_words, &v_lean)?, &rt::g(n::G_DISTRESS))? || rt::truthy(&rt::method(&rt::g(n::G_WISH_TO_DIE), "search", &[rt::add(&rt::add(&v_line, rt::k(K + 21 /*   */))?, &self::_recent(&[v_memory.clone(), v_line.clone()])?)?], &[])?)) {
        return Ok(V::None);
    }
    if !rt::meets(&v_words, &rt::g(n::G_HEAVY))? {
        let w53 = self::_the_card_in_the_chat(&[v_memory.clone()])?;
        let u53 = rt::unpack(&w53, 2)?;
        v_card = u53[0].clone();
        v_source = u53[1].clone();
        if rt::truthy(&v_card) {
            return Ok(rt::add(&rt::add(&rt::g(n::G_CARD_IN_THE_CHAT), rt::k(K + 13 /* : */))?, &v_source)?);
        }
        v_asks_about_a_feeling = V::Bool(rt::meets(&v_words, &rt::g(n::G_IT_IS_HOW_IT_FEELS))?);
        v_about_a_hard_time = V::Bool((rt::meets(&v_lean, &rt::g(n::G_HEAVY))? || rt::meets(&v_lean, &rt::const_set(rt::k(K + 24), true))?));
        v_like_this = V::Bool((rt::truthy(&v_match) && rt::contains(&rt::lower(&rt::method(&v_match, "group", &[V::Int(0)], &[])?)?, rt::k(K + 25 /* like this */))?));
        v_nothing_named = V::Bool(rt::lt(&V::int(rt::len(&rt::split(&self::_recent(&[v_memory.clone(), v_line.clone()])?)?)?), &V::Int(3))?);
        if (rt::truthy(&v_nothing_named) && !rt::truthy(&v_asks_about_a_feeling) && !rt::truthy(&v_about_a_hard_time) && !rt::truthy(&v_like_this) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 26 /* \\bhow\\s+long\\b|\\bhow\\s+much\\b|\\bwhat\\s+time\\b */).clone(), rt::lower(&v_line)?], &[])?)) {
            return Ok(rt::g(n::G_NO_SUBJECT));
        }
    }
    v_like_this = V::Bool((rt::truthy(&v_match) && rt::contains(&rt::lower(&rt::method(&v_match, "group", &[V::Int(0)], &[])?)?, rt::k(K + 25 /* like this */))?));
    v_heavy = { let o56 = v_like_this.clone(); if rt::truthy(&o56) { o56 } else { { let o55 = V::Bool(rt::meets(&v_words, &rt::g(n::G_HEAVY))?); if rt::truthy(&o55) { o55 } else { { let o54 = V::Bool(rt::meets(&v_words, &rt::const_set(rt::k(K + 27), false))?); if rt::truthy(&o54) { o54 } else { V::Bool(rt::meets(&v_lean, &rt::g(n::G_HEAVY))?) } } } } } };
    if !rt::truthy(&v_heavy) {
        return Ok(V::None);
    }
    v_ordinary = V::Bool((rt::meets(&rt::bit_or(&v_words, &v_lean)?, &rt::g(n::G_ORDINARY))? || rt::truthy(&rt::method(&rt::g(n::G_AN_AGE), "search", &[rt::add(&rt::add(&v_line, rt::k(K + 21 /*   */))?, &self::_recent(&[v_memory.clone(), v_line.clone()])?)?], &[])?)));
    if (rt::truthy(&v_ordinary) && !rt::meets(&rt::bit_or(&v_words, &v_lean)?, &rt::g(n::G_CARE))?) {
        return Ok(V::None);
    }
    if (rt::meets(&v_lean, &rt::g(n::G_RECOVERY))? && !rt::meets(&v_lean, &rt::g(n::G_CARE))?) {
        return Ok(V::None);
    }
    v_understood = { let o58 = rt::get(&{ let o60 = v_memory.clone(); if rt::truthy(&o60) { o60 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* understood */))?; if rt::truthy(&o58) { o58 } else { V::dict(rt::Dict::default()) } };
    if (rt::truthy(&rt::get(&v_understood, rt::k(K + 28 /* body */))?) || rt::truthy(&rt::get(&v_understood, rt::k(K + 29 /* about_bot */))?)) {
        return Ok(V::None);
    }
    return Ok(rt::lower(&rt::strip(&if rt::truthy(&v_match) { rt::method(&v_match, "group", &[V::Int(0)], &[])? } else { rt::method(&v_lasts, "group", &[V::Int(0)], &[])? })?)?);
}
static SIG_reads: rt::Sig = rt::Sig { name: "reads", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// One honest answer about the course of it: no date, the shape, and one question.
pub fn reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_asked = V::Undef;
    let mut v_said = V::Undef;
    let mut v_pick = V::Undef;
    let mut v_whole = V::Undef;
    let mut v_source = V::Undef;
    let mut v_card = V::Undef;
    let mut v_timed = V::Undef;
    let mut v_first = V::Undef;
    let mut v_lean = V::Undef;
    v_asked = self::reads(&[v_text.clone(), v_memory.clone()])?;
    if !rt::truthy(&v_asked) {
        return Ok(V::None);
    }
    if rt::eq(&v_asked, &rt::g(n::G_NO_SUBJECT)) {
        v_said = rt::strip(&{ let o61 = v_text.clone(); if rt::truthy(&o61) { o61 } else { rt::k(K + 2 /*  */).clone() } })?;
        v_pick = rt::rem(&rt::add(&rt::b(B::sum, &[rt::generator({ let mut l62: Vec<V> = Vec::new();
        for x63 in rt::iter(&v_said)? {
        let v_c = x63;
        l62.push(rt::b(B::ord, &[v_c.clone()], &[])?);
        }
l62 })], &[])?, &rt::mul(&V::Int(5), &V::int(rt::len(&v_said)?))?)?, &V::int(rt::len(&rt::g(n::G_NOTHING_NAMED))?))?;
        return Ok(rt::index(&rt::g(n::G_NOTHING_NAMED), &v_pick)?);
    }
    if rt::truthy(&rt::method(&v_asked, "startswith", &[rt::g(n::G_CARD_IN_THE_CHAT)], &[])?) {
        let w64 = self::_the_card_in_the_chat(&[v_memory.clone()])?;
        let u64 = rt::unpack(&w64, 2)?;
        v_whole = u64[0].clone();
        v_source = u64[1].clone();
        v_card = self::_the_first_bit(&[v_whole.clone(), V::Int(150), V::Bool(rt::eq_str(&v_source, "said"))])?;
        if !rt::truthy(&v_card) {
            return Ok(V::None);
        }
        v_said = rt::add(&rt::add(&{ let o65 = v_text.clone(); if rt::truthy(&o65) { o65 } else { rt::k(K + 2 /*  */).clone() } }, rt::k(K + 30 /* | */))?, &v_card)?;
        v_pick = rt::rem(&rt::add(&rt::b(B::sum, &[rt::generator({ let mut l66: Vec<V> = Vec::new();
        for x67 in rt::iter(&v_said)? {
        let v_c = x67;
        l66.push(rt::b(B::ord, &[v_c.clone()], &[])?);
        }
l66 })], &[])?, &rt::mul(&V::Int(7), &V::int(rt::len(&v_said)?))?)?, &V::Int(3))?;
        v_timed = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_TIME_IN_THE_CARD), "search", &[v_whole.clone()], &[])?));
        if rt::truthy(&rt::method(&rt::g(n::G_EASING), "search", &[{ let o68 = v_text.clone(); if rt::truthy(&o68) { o68 } else { rt::k(K + 2 /*  */).clone() } }], &[])?) {
            return Ok(rt::method(&rt::index(&rt::g(n::G_EASES), &v_pick)?, "format", &[], &[("bit", v_card.clone())])?);
        }
        if rt::eq_str(&v_source, "card") {
            return Ok(rt::method(&rt::index(&if rt::truthy(&v_timed) { rt::g(n::G_CARD_PROSE) } else { rt::g(n::G_CARD_PROSE_UNTIMED) }, &v_pick)?, "format", &[], &[("bit", v_card.clone())])?);
        }
        v_first = rt::b(B::re_findall, &[rt::k(K + 0 /* [a-z']+ */).clone(), rt::lower(&v_card)?], &[])?;
        if (rt::truthy(&v_first) && rt::contains(&rt::g(n::G_DOES_IT), &rt::index(&v_first, &V::Int(0))?)?) {
            return Ok(rt::method(&rt::index(&if rt::truthy(&v_timed) { rt::g(n::G_KEEP_UP) } else { rt::g(n::G_KEEP_UP_UNTIMED) }, &v_pick)?, "format", &[], &[("bit", v_card.clone())])?);
        }
        return Ok(rt::method(&rt::index(&if rt::truthy(&v_timed) { rt::g(n::G_STILL_STANDS) } else { rt::g(n::G_STILL_STANDS_UNTIMED) }, &v_pick)?, "format", &[], &[("bit", v_card.clone())])?);
    }
    v_said = rt::add(&rt::add(&{ let o69 = v_text.clone(); if rt::truthy(&o69) { o69 } else { rt::k(K + 2 /*  */).clone() } }, rt::k(K + 30 /* | */))?, &self::_leans_on(&[v_memory.clone()])?)?;
    v_pick = rt::rem(&rt::add(&rt::b(B::sum, &[rt::generator({ let mut l70: Vec<V> = Vec::new();
    for x71 in rt::iter(&v_said)? {
    let v_c = x71;
    l70.push(rt::b(B::ord, &[v_c.clone()], &[])?);
    }
l70 })], &[])?, &rt::mul(&V::Int(7), &V::int(rt::len(&v_said)?))?)?, &V::int(rt::len(&rt::g(n::G_PROSE))?))?;
    v_lean = self::_words(&[self::_leans_on(&[v_memory.clone()])?])?;
    if rt::meets(&rt::bit_or(&self::_words(&[v_text.clone()])?, &v_lean)?, &rt::g(n::G_CARE))? {
        return Ok(rt::index(&rt::g(n::G_CARE_PROSE), &rt::rem(&v_pick, &V::int(rt::len(&rt::g(n::G_CARE_PROSE))?))?)?);
    }
    return Ok(rt::index(&rt::g(n::G_PROSE), &v_pick)?);
}
static SIG_reply_for: rt::Sig = rt::Sig { name: "reply_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_HEAVY, rt::b(B::frozenset, &[rt::split(rt::k(K + 31))?], &[])?);
    rt::gset(n::G_BODY, rt::b(B::frozenset, &[rt::split(rt::k(K + 32))?], &[])?);
    rt::gset(n::G_MED, rt::b(B::frozenset, &[rt::split(rt::k(K + 33))?], &[])?);
    rt::gset(n::G_RECOVERY, rt::b(B::frozenset, &[rt::split(rt::k(K + 34))?], &[])?);
    rt::gset(n::G_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 35))?], &[])?);
    rt::gset(n::G_COURSE, rt::pattern(rt::k(K + 36), &V::Int(2))?);
    rt::gset(n::G_ASKS, rt::pattern(rt::k(K + 37), &V::Int(2))?);
    rt::gset(n::G_CARD_IN_THE_CHAT, rt::k(K + 38 /* the card in the chat */).clone());
    rt::gset(n::G_NO_SUBJECT, rt::k(K + 39 /* no subject yet */).clone());
    rt::gset(n::G_IT_IS_HOW_IT_FEELS, rt::b(B::frozenset, &[rt::split(rt::k(K + 40))?], &[])?);
    rt::gset(n::G_NOTHING_NAMED, rt::k(K + 41).clone());
    rt::gset(n::G_LASTS, rt::pattern(rt::k(K + 42), &V::Int(2))?);
    rt::gset(n::G_DISTRESS, rt::b(B::frozenset, &[rt::split(rt::k(K + 43))?], &[])?);
    rt::gset(n::G_ORDINARY, rt::b(B::frozenset, &[rt::split(rt::k(K + 44))?], &[])?);
    rt::gset(n::G_CARE, rt::b(B::frozenset, &[rt::split(rt::k(K + 45))?], &[])?);
    rt::gset(n::G_CARE_PROSE, rt::k(K + 46).clone());
    rt::gset(n::G_PROSE, rt::k(K + 47).clone());
    rt::gset(n::G_CARD_PROSE, rt::k(K + 48).clone());
    rt::gset(n::G_CARD_PROSE_UNTIMED, rt::k(K + 49).clone());
    rt::gset(n::G_EASES, rt::k(K + 50).clone());
    rt::gset(n::G_DOES_IT, rt::b(B::frozenset, &[rt::split(rt::k(K + 51))?], &[])?);
    rt::gset(n::G_KEEP_UP, rt::k(K + 52).clone());
    rt::gset(n::G_KEEP_UP_UNTIMED, rt::k(K + 53).clone());
    rt::gset(n::G_STILL_STANDS, rt::k(K + 54).clone());
    rt::gset(n::G_STILL_STANDS_UNTIMED, rt::k(K + 55).clone());
    rt::gset(n::G_TIME_IN_THE_CARD, rt::pattern(rt::k(K + 56), &V::Int(2))?);
    rt::gset(n::G_EASING, rt::pattern(rt::k(K + 57 /* \\b(?:easier|better|improv\\w*|bearable|less\\s+often)\\b */), &V::Int(2))?);
    rt::gset(n::G__words, rt::def(&SIG__words, vec![], self::_words));
    rt::gset(n::G__same_as_the_last_answer, rt::def(&SIG__same_as_the_last_answer, vec![], self::_same_as_the_last_answer));
    rt::gset(n::G_ACK_LEAD, rt::pattern(rt::k(K + 58), &V::Int(2))?);
    rt::gset(n::G__an_answer_worth_quoting, rt::def(&SIG__an_answer_worth_quoting, vec![], self::_an_answer_worth_quoting));
    rt::gset(n::G__the_card_in_the_chat, rt::def(&SIG__the_card_in_the_chat, vec![], self::_the_card_in_the_chat));
    rt::gset(n::G_FIRST_BIT, rt::pattern(rt::k(K + 59 /* (?<=[.;:])\\s+|\\s+[\\u2014\\u2013]\\s+ */), &V::Int(0))?);
    rt::gset(n::G__the_first_bit, rt::def(&SIG__the_first_bit, vec![V::Undef, V::Int(150), V::Bool(false)], self::_the_first_bit));
    rt::gset(n::G__leans_on, rt::def(&SIG__leans_on, vec![], self::_leans_on));
    rt::gset(n::G__recent, rt::def(&SIG__recent, vec![V::Undef, rt::k(K + 2 /*  */).clone()], self::_recent));
    rt::gset(n::G_WISH_TO_DIE, rt::pattern(rt::k(K + 60), &V::Int(2))?);
    rt::gset(n::G_AN_AGE, rt::pattern(rt::k(K + 61), &V::Int(2))?);
    rt::gset(n::G_reads, rt::def(&SIG_reads, vec![V::Undef, V::None], self::reads));
    rt::gset(n::G_reply_for, rt::def(&SIG_reply_for, vec![V::Undef, V::None], self::reply_for));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
