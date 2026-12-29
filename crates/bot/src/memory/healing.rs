//! Generated from `bot/memory/healing.py` by tools/py2rs.py.
//!
//! A healing ask answered from the card the person was just given.
//!
//! "my back hurts" gets a paragraph about what helps, and the next line is
//! "how long will it take to heal". The paragraph is what the bot knows about that back, and the
//! span in its first sentence - "settles in two to six weeks" - is the answer to the ask. On its own
//! the ask names nothing, so the readers that follow it look for an entry keyed on the words of the
//! line, and the entries that answer "how long to heal" are keyed on bones and on sprains:
//!
//!     my knee hurts / how long does it take to get better -> "Two days."
//!     my shoulder hurts / how long does it take to heal   -> "About six weeks for most bones ..."
//!     i cut my finger / how long will it take to heal     -> "About six weeks for most bones ..."
//!
//! "Two days" is the icing in the knee card ("for the first two days") read back as the healing time,
//! and the bones card answers a cut finger because "heal" is its word. So a recovery ask is answered
//! from the answer already on the screen: the span that answer states, or, where it states none, the
//! plain fact that what the bot has is the care rather than the timeline. A figure picked up from
//! another card is wrong, and being wrong about how long a body takes is worse than saying so.
//!
//! Only two things make a line this kind of ask: it asks how long, and it names recovering, healing,
//! getting better, clearing up or going away. Only a care card in front of it makes the turn this
//! module's: "im learning to drive" / "how long will it take to get better" is answered by the
//! driving entry, and a card that states no care is not a body being looked after.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 322;
const K: u32 = 58529;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 26255;
    pub const G_ASKS: u32 = 26256;
    pub const G_NAMES_ITS_OWN: u32 = 26257;
    pub const G_CARE: u32 = 26258;
    pub const G__SPAN: u32 = 26259;
    pub const G__TIMELINE: u32 = 26260;
    pub const G__BARE_SPAN: u32 = 26261;
    pub const G__ONLY_A_SPAN: u32 = 26262;
    pub const G_NO_TIMELINE: u32 = 26263;
    pub const G_NO_TIME_THEN_STEP: u32 = 26264;
    pub const G_HEDGE: u32 = 26265;
    pub const G_SENTENCE: u32 = 26266;
    pub const G_WORD: u32 = 26267;
    pub const G_asks: u32 = 26268;
    pub const G_the_timeline: u32 = 26269;
    pub const G__the_same_length: u32 = 26270;
    pub const G__ASK_WORDS: u32 = 26271;
    pub const G__stem: u32 = 26272;
    pub const G__carries: u32 = 26273;
    pub const G__said_before: u32 = 26274;
    pub const G_derived: u32 = 26275;
    pub const G__no_timeline: u32 = 26276;
    pub const G__a_hedge: u32 = 26277;
    pub const G__the_card: u32 = 26278;
    pub const G_vetted: u32 = 26279;
    pub const G__REPEAT_LEAD: u32 = 26280;
    pub const G__the_same_as_the_card: u32 = 26281;
    pub const G__the_healing_line: u32 = 26282;
}


/// Whether the line asks how long something takes to mend.
pub fn asks(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    v_line = rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } });
    if (!rt::truthy(&rt::strip(&v_line)?) || !rt::truthy(&rt::method(&rt::g(n::G_ASKS), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG_asks: rt::Sig = rt::Sig { name: "asks", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The sentence of an answer that states how long a thing takes to mend, or "".
///
/// The sentence is cut at the end of the length itself, because what follows it in a card is the
/// next thing to do rather than the answer: "Most back pain is muscular and settles in two to six
/// weeks, and staying active is what helps most: keep walking ..." answers the ask up to "weeks".
pub fn the_timeline(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_match = V::Undef;
    let mut v_end = V::Undef;
    let mut v_clause = V::Undef;
    v_text = rt::str(&{ let o2 = v_answer.clone(); if rt::truthy(&o2) { o2 } else { rt::k(K + 0 /*  */).clone() } });
    if !rt::truthy(&rt::strip(&v_text)?) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    'l4: for x3 in rt::iter(&rt::method(&rt::g(n::G_SENTENCE), "split", &[v_text.clone()], &[])?)? {
        v_sentence = x3;
        v_match = rt::method(&rt::g(n::G__TIMELINE), "search", &[v_sentence.clone()], &[])?;
        if !rt::truthy(&v_match) {
            continue 'l4;
        }
        v_end = rt::method(&v_match, "end", &[rt::k(K + 1 /* span */).clone()], &[])?;
        v_clause = rt::method(&rt::slice(&v_sentence, &V::None, &v_end, &V::None)?, "rstrip", &[rt::k(K + 2 /*  ,;:- */).clone()], &[])?;
        if !rt::truthy(&v_clause) {
            continue 'l4;
        }
        return Ok(rt::add(&rt::add(&rt::method(&rt::slice(&v_clause, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_clause, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 3 /* . */))?);
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG_the_timeline: rt::Sig = rt::Sig { name: "the_timeline", params: &["answer"], positional: 1, vararg: false, kwarg: false };

/// Whether a reply that is only a length says the length the timeline says.
pub fn _the_same_length(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_timeline = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(&rt::g(n::G__ONLY_A_SPAN), "match", &[rt::str(&{ let o5 = v_reply.clone(); if rt::truthy(&o5) { o5 } else { rt::k(K + 0 /*  */).clone() } })], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&v_timeline) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::contains(&rt::lower(&v_timeline)?, &rt::lower(&rt::method(&rt::method(&v_said, "group", &[V::Int(0)], &[])?, "strip", &[rt::k(K + 4 /*  .! */).clone()], &[])?)?)?));
}
static SIG__the_same_length: rt::Sig = rt::Sig { name: "_the_same_length", params: &["reply", "timeline"], positional: 2, vararg: false, kwarg: false };

/// A word with its ending taken off, so "sprained" and "sprain" count as the same thing.
///
/// Only the endings that change nothing about the subject: a bone is not "boned", and "knees"
/// and "knee" are the same knee.
pub fn _stem(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_ending = V::Undef;
    'l7: for x6 in rt::iter(rt::k(K + 5))? {
        v_ending = x6;
        if (rt::truthy(&rt::method(&v_word, "endswith", &[v_ending.clone()], &[])?) && rt::ge(&rt::sub(&V::int(rt::len(&v_word)?), &V::int(rt::len(&v_ending)?))?, &V::Int(4))?) {
            return Ok(rt::slice(&v_word, &V::None, &rt::neg(&V::int(rt::len(&v_ending)?))?, &V::None)?);
        }
    }
    return Ok(v_word.clone());
}
static SIG__stem: rt::Sig = rt::Sig { name: "_stem", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The words of a line that say what it is about, without the words of the ask.
pub fn _carries(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::set({ let mut t8 = rt::Set::default();
    for x9 in rt::iter(&rt::method(&rt::g(n::G_WORD), "findall", &[rt::lower(&rt::str(&{ let o10 = v_text.clone(); if rt::truthy(&o10) { o10 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)? {
    let v_word = x9;
    if !(rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))? && !rt::contains(&rt::g(n::G__ASK_WORDS), &v_word)?) { continue; }
    let y8 = self::_stem(&[v_word.clone()])?;
    rt::set_put(&mut t8, y8)?;
    }
t8 }));
}
static SIG__carries: rt::Sig = rt::Sig { name: "_carries", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The user's own lines before this turn, newest first.
pub fn _said_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_keep = a[1].clone();
    let mut v_lines = V::Undef;
    let mut v_turn = V::Undef;
    v_lines = V::list(vec![]);
    'l15: for x11 in rt::iter(&rt::b(B::reversed, &[rt::b(B::list, &[{ let o12 = rt::get(&{ let o14 = v_memory.clone(); if rt::truthy(&o14) { o14 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* turns */))?; if rt::truthy(&o12) { o12 } else { rt::k(K + 6).clone() } }], &[])?], &[])?)? {
        v_turn = x11;
        if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::get(&v_turn, rt::k(K + 8 /* user */))?)) {
            let _ = rt::method(&v_lines, "append", &[rt::str(&rt::get(&v_turn, rt::k(K + 8 /* user */))?)], &[])?;
            if rt::ge(&V::int(rt::len(&v_lines)?), &v_keep)? {
                break 'l15;
            }
        }
    }
    return Ok(v_lines.clone());
}
static SIG__said_before: rt::Sig = rt::Sig { name: "_said_before", params: &["memory", "keep"], positional: 2, vararg: false, kwarg: false };

/// Whether the reply on the screen was read off the answer above it rather than out of an entry.
///
/// The card behind a healing line is the answer a later doubt is about - "my knee hurts" / "how
/// long does it take to get better" / "and what should i do" asks its "what should i do" of the
/// knee card, and the healing line has no steps in it to give. The mark is the turn the line was
/// spoken on, so it cannot outlive that turn: `len(turns)` grows and the equality fails.
pub fn derived(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_at = V::Undef;
    let mut v_turns = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_at = rt::get(&v_memory, rt::k(K + 9 /* healing_at */))?;
    v_turns = rt::get(&v_memory, rt::k(K + 7 /* turns */))?;
    if (!rt::isa(&v_at, &[B::int]) || !rt::isa(&v_turns, &[B::list])) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::eq(&v_at, &rt::sub(&V::int(rt::len(&v_turns)?), &V::Int(1))?)));
}
static SIG_derived: rt::Sig = rt::Sig { name: "derived", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The honest line, a different one each time the same ask comes back.
pub fn _no_timeline(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_step = a[1].clone();
    let mut v_turns = V::Undef;
    v_turns = V::int(rt::len(&rt::b(B::list, &[{ let o16 = rt::get(&{ let o18 = v_memory.clone(); if rt::truthy(&o18) { o18 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* turns */))?; if rt::truthy(&o16) { o16 } else { rt::k(K + 6).clone() } }], &[])?)?);
    v_step = rt::strip(&rt::str(&{ let o19 = v_step.clone(); if rt::truthy(&o19) { o19 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if rt::truthy(&v_step) {
        v_step = rt::add(&rt::method(&rt::slice(&v_step, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_step, &V::Int(1), &V::None, &V::None)?)?;
        return Ok(rt::method(&rt::index(&rt::g(n::G_NO_TIME_THEN_STEP), &rt::rem(&v_turns, &V::int(rt::len(&rt::g(n::G_NO_TIME_THEN_STEP))?))?)?, "format", &[], &[("step", v_step.clone())])?);
    }
    return Ok(rt::index(&rt::g(n::G_NO_TIMELINE), &rt::rem(&v_turns, &V::int(rt::len(&rt::g(n::G_NO_TIMELINE))?))?)?);
}
static SIG__no_timeline: rt::Sig = rt::Sig { name: "_no_timeline", params: &["memory", "step"], positional: 2, vararg: false, kwarg: false };

/// Whether the reply already says the bot has no figure for the ask.
pub fn _a_hedge(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_HEDGE), "search", &[rt::str(&{ let o20 = v_reply.clone(); if rt::truthy(&o20) { o20 } else { rt::k(K + 0 /*  */).clone() } })], &[])?)));
}
static SIG__a_hedge: rt::Sig = rt::Sig { name: "_a_hedge", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// The answer on the screen: the bot's last line, or the card behind a healing line.
///
/// A healing line is read off the card above it, so a second ask in a row is about that card and
/// not about the line: reading the line gave a step that was the line's own disclaimer, and the
/// ask was answered with "How long it takes is the part I would be guessing at. Past that I can't
/// put a time on it, sorry."
pub fn _the_card(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = V::Undef;
    v_said = V::list({ let mut l21: Vec<V> = Vec::new();
    for x22 in rt::iter(&{ let o23 = rt::get(&{ let o25 = v_memory.clone(); if rt::truthy(&o25) { o25 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* turns */))?; if rt::truthy(&o23) { o23 } else { rt::k(K + 6).clone() } })? {
    let v_turn = x22;
    if !(rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::get(&v_turn, rt::k(K + 10 /* bot */))?)) { continue; }
    l21.push(rt::str(&rt::get(&v_turn, rt::k(K + 10 /* bot */))?));
    }
l21 });
    if (rt::truthy(&self::derived(&[v_memory.clone()])?) && rt::gt(&V::int(rt::len(&v_said)?), &V::Int(1))?) {
        return Ok(rt::index(&v_said, &V::Int(-2))?);
    }
    return Ok(if rt::truthy(&v_said) { rt::index(&v_said, &V::Int(-1))? } else { rt::k(K + 0 /*  */).clone() });
}
static SIG__the_card: rt::Sig = rt::Sig { name: "_the_card", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The reply to a healing ask, or the reply it had.
///
/// A healing ask is answered from the card the person was just given: the timeline it states,
/// or the plain statement that it states none. Two replies are left alone. One is a paragraph of
/// the same body - the card that answers "how long" for a twisted ankle is the sprain one, and it
/// names the ankle - and the other is the length the card states, said short ("Two to three
/// weeks." after a cough, whose card says "settle in two to three weeks").
pub fn vetted(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_reply = a[2].clone();
    let mut v_step_of = a[3].clone();
    let mut v_card = V::Undef;
    let mut v_timeline = V::Undef;
    let mut v_said = V::Undef;
    let mut v_step = V::Undef;
    let mut v_vetted_reply = V::Undef;
    let mut v_turns = V::Undef;
    if !rt::truthy(&self::asks(&[v_text.clone()])?) {
        return Ok(v_reply.clone());
    }
    v_card = self::_the_card(&[v_memory.clone()])?;
    if (!rt::truthy(&rt::strip(&v_card)?) || !rt::truthy(&rt::method(&rt::g(n::G_CARE), "search", &[v_card.clone()], &[])?)) {
        return Ok(v_reply.clone());
    }
    v_timeline = self::the_timeline(&[v_card.clone()])?;
    v_said = rt::str(&{ let o26 = v_reply.clone(); if rt::truthy(&o26) { o26 } else { rt::k(K + 0 /*  */).clone() } });
    if (!rt::truthy(&rt::strip(&v_said)?) && !rt::truthy(&v_timeline)) {
        return Ok(v_reply.clone());
    }
    v_step = rt::k(K + 0 /*  */).clone();
    if rt::truthy(&rt::b(B::callable, &[v_step_of.clone()], &[])?) {
        let r27: Result<(), rt::Exc> = 't27: {
            v_step = rt::tr!('t27, rt::strip(&rt::str(&{ let o28 = rt::tr!('t27, rt::call(&v_step_of.clone(), &[v_card.clone()], &[])); if rt::truthy(&o28) { o28 } else { rt::k(K + 0 /*  */).clone() } })));
            Ok(())
        };
        if let Err(e27) = r27 {
            {
                v_step = rt::k(K + 0 /*  */).clone();
            }
        }
    }
    v_vetted_reply = self::_the_healing_line(&[v_said.clone(), v_timeline.clone(), v_card.clone(), v_memory.clone(), v_step.clone()])?;
    if (!rt::eq(&v_vetted_reply, &v_said) && rt::isa(&v_memory, &[B::dict])) {
        v_turns = rt::get(&v_memory, rt::k(K + 7 /* turns */))?;
        let w29 = if rt::isa(&v_turns, &[B::list]) { V::int(rt::len(&v_turns)?) } else { V::Int(0) };
        rt::set_index(&v_memory, rt::k(K + 9 /* healing_at */), w29)?;
    }
    return Ok(v_vetted_reply.clone());
}
static SIG_vetted: rt::Sig = rt::Sig { name: "vetted", params: &["text", "memory", "reply", "step_of"], positional: 4, vararg: false, kwarg: false };

/// Whether the reply is the card the person already has, said again.
///
/// A length ask about a card that states no timeline has nothing to hand back: the shoulder
/// paragraph's times are how often to do the exercise ("a few times a day"), so the paragraph
/// read back for "how long will it last" is the card again, and the frame in front of it
/// ("Same as before:") says as much. What is owed is the honest line.
pub fn _the_same_as_the_card(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_card = a[1].clone();
    let mut v_body = V::Undef;
    v_said = rt::lower(&rt::strip(&rt::str(&{ let o30 = v_said.clone(); if rt::truthy(&o30) { o30 } else { rt::k(K + 0 /*  */).clone() } }))?)?;
    v_card = rt::lower(&rt::strip(&rt::str(&{ let o31 = v_card.clone(); if rt::truthy(&o31) { o31 } else { rt::k(K + 0 /*  */).clone() } }))?)?;
    if (rt::lt(&V::int(rt::len(&v_said)?), &V::Int(20))? || rt::lt(&V::int(rt::len(&v_card)?), &V::Int(40))?) {
        return Ok(V::Bool(false));
    }
    v_body = rt::method(&rt::g(n::G__REPEAT_LEAD), "sub", &[rt::k(K + 0 /*  */).clone(), v_said.clone()], &[])?;
    return Ok(V::Bool((rt::contains(&v_card, &v_body)? || rt::contains(&v_body, &v_card)?)));
}
static SIG__the_same_as_the_card: rt::Sig = rt::Sig { name: "_the_same_as_the_card", params: &["said", "card"], positional: 2, vararg: false, kwarg: false };

pub fn _the_healing_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_timeline = a[1].clone();
    let mut v_card = a[2].clone();
    let mut v_memory = a[3].clone();
    let mut v_step = a[4].clone();
    let mut v_before = V::Undef;
    let mut v_subject = V::Undef;
    if !rt::truthy(&rt::strip(&v_said)?) {
        return Ok({ let o32 = v_timeline.clone(); if rt::truthy(&o32) { o32 } else { self::_no_timeline(&[v_memory.clone(), v_step.clone()])? } });
    }
    if rt::truthy(&self::_the_same_as_the_card(&[v_said.clone(), v_card.clone()])?) {
        return Ok({ let o33 = v_timeline.clone(); if rt::truthy(&o33) { o33 } else { self::_no_timeline(&[v_memory.clone(), v_step.clone()])? } });
    }
    if rt::truthy(&self::_a_hedge(&[v_said.clone()])?) {
        return Ok({ let o34 = v_timeline.clone(); if rt::truthy(&o34) { o34 } else { v_said.clone() } });
    }
    if rt::truthy(&rt::method(&rt::g(n::G__ONLY_A_SPAN), "match", &[v_said.clone()], &[])?) {
        return Ok(if rt::truthy(&self::_the_same_length(&[v_said.clone(), v_timeline.clone()])?) { v_said.clone() } else { { let o35 = v_timeline.clone(); if rt::truthy(&o35) { o35 } else { self::_no_timeline(&[v_memory.clone(), v_step.clone()])? } } });
    }
    if rt::gt(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(10))? {
        v_before = self::_said_before(&[v_memory.clone(), V::Int(2)])?;
        v_subject = if rt::truthy(&v_before) { self::_carries(&[rt::method(rt::k(K + 11 /*   */), "join", &[v_before.clone()], &[])?])? } else { rt::b(B::set, &[], &[])? };
        if rt::meets(&v_subject, &self::_carries(&[v_said.clone()])?)? {
            return Ok(v_said.clone());
        }
        if (rt::truthy(&v_timeline) && rt::meets(&self::_carries(&[v_timeline.clone()])?, &self::_carries(&[v_said.clone()])?)?) {
            return Ok(v_said.clone());
        }
        return Ok({ let o36 = v_timeline.clone(); if rt::truthy(&o36) { o36 } else { self::_no_timeline(&[v_memory.clone(), v_step.clone()])? } });
    }
    return Ok(v_said.clone());
}
static SIG__the_healing_line: rt::Sig = rt::Sig { name: "_the_healing_line", params: &["said", "timeline", "card", "memory", "step"], positional: 5, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_ASKS, rt::pattern(rt::k(K + 12), &V::Int(2))?);
    rt::gset(n::G_NAMES_ITS_OWN, rt::pattern(rt::k(K + 13 /* \\bhow long (?:does|do|will|would|should|is|are|can|could)\\b */), &V::Int(2))?);
    rt::gset(n::G_CARE, rt::pattern(rt::k(K + 14), &V::Int(2))?);
    rt::gset(n::G__SPAN, rt::k(K + 15).clone());
    rt::gset(n::G__TIMELINE, rt::pattern(&rt::add(&rt::add(rt::k(K + 16), &rt::g_checked(n::G__SPAN, "_SPAN")?)?, rt::k(K + 17 /* ) */))?, &V::Int(2))?);
    rt::gset(n::G__BARE_SPAN, rt::pattern(&rt::add(&rt::add(rt::k(K + 18 /* ^\\s*(?:about|around|roughly|usually)?\\s*(?P<span> */), &rt::g_checked(n::G__SPAN, "_SPAN")?)?, rt::k(K + 19 /* )\\s*[.!]?\\s*$ */))?, &V::Int(2))?);
    rt::gset(n::G__ONLY_A_SPAN, rt::pattern(&rt::add(&rt::add(rt::k(K + 20 /* ^\\s*(?:about|around|roughly|usually)?\\s* */), &rt::g_checked(n::G__SPAN, "_SPAN")?)?, rt::k(K + 21 /* \\s*[.!]?\\s*$ */))?, &V::Int(2))?);
    rt::gset(n::G_NO_TIMELINE, rt::k(K + 22).clone());
    rt::gset(n::G_NO_TIME_THEN_STEP, rt::k(K + 23).clone());
    rt::gset(n::G_HEDGE, rt::pattern(rt::k(K + 24), &V::Int(2))?);
    rt::gset(n::G_SENTENCE, rt::pattern(rt::k(K + 25 /* (?<=[.!?])\\s+ */), &V::Int(0))?);
    rt::gset(n::G_WORD, rt::pattern(rt::k(K + 26 /* [a-z']+ */), &V::Int(0))?);
    rt::gset(n::G_asks, rt::def(&SIG_asks, vec![], self::asks));
    rt::gset(n::G_the_timeline, rt::def(&SIG_the_timeline, vec![], self::the_timeline));
    rt::gset(n::G__the_same_length, rt::def(&SIG__the_same_length, vec![], self::_the_same_length));
    rt::gset(n::G__ASK_WORDS, rt::b(B::frozenset, &[rt::k(K + 27).clone()], &[])?);
    rt::gset(n::G__stem, rt::def(&SIG__stem, vec![], self::_stem));
    rt::gset(n::G__carries, rt::def(&SIG__carries, vec![], self::_carries));
    rt::gset(n::G__said_before, rt::def(&SIG__said_before, vec![V::Undef, V::Int(2)], self::_said_before));
    rt::gset(n::G_derived, rt::def(&SIG_derived, vec![], self::derived));
    rt::gset(n::G__no_timeline, rt::def(&SIG__no_timeline, vec![V::Undef, rt::k(K + 0 /*  */).clone()], self::_no_timeline));
    rt::gset(n::G__a_hedge, rt::def(&SIG__a_hedge, vec![], self::_a_hedge));
    rt::gset(n::G__the_card, rt::def(&SIG__the_card, vec![], self::_the_card));
    rt::gset(n::G_vetted, rt::def(&SIG_vetted, vec![V::Undef, V::Undef, V::Undef, V::None], self::vetted));
    rt::gset(n::G__REPEAT_LEAD, rt::pattern(rt::k(K + 28 /* ^(?:same as before|as i said|same again)\\s*[:,]?\\s* */), &V::Int(2))?);
    rt::gset(n::G__the_same_as_the_card, rt::def(&SIG__the_same_as_the_card, vec![], self::_the_same_as_the_card));
    rt::gset(n::G__the_healing_line, rt::def(&SIG__the_healing_line, vec![V::Undef, V::Undef, V::Undef, V::Undef, rt::k(K + 0 /*  */).clone()], self::_the_healing_line));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
