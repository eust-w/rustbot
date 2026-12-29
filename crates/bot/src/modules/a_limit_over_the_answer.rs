//! Generated from `bot/modules/a_limit_over_the_answer.py` by tools/py2rs.py.
//!
//! A limit of theirs, said over an answer already given, changes that answer - it is not a receipt.
//!
//! People give the answer a constraint once they have heard it, in the shortest way they can:
//!
//!     the kitchen tap is dripping / we rent the flat     -> "Right, so you rent. What are you
//!                                                           trying to sort out?"
//!     i want to visit my sister / we have no car          -> "You have no car - noted."
//!     the wedding is in italy / its in a field            -> "I'm listening - say more if it helps."
//!
//! Every one of those is the bot taking the fact and handing the conversation back. Nobody is trying
//! to sort out what they just asked about: they are telling the bot what the answer has to work
//! around. A friend does the one thing the limit changes and gets on with the plan.
//!
//! So this module answers **only** the turn that states the limit, and only when there is an answer
//! above it to change: the answer's own first move is repeated with the limit already in it.
//!
//! The answer in hand is `memory["last_answer"]`, which only `bot/modules/answers.py` writes, so this
//! module can only ever fire after a card from that module: a limit said after a reply from anywhere
//! else ("whats the weather like tomorrow" / "we have no car") is left to the greeting it gets today.
//! That is a real narrowing and it is the honest one - the limit needs an answer to change.
//!
//! It also has to be about the same kind of thing as the limit. That is read from the answer's own
//! `keys`, not from its prose: "water" is in a balcony's word list and in "350ml warm water" of every
//! bread recipe, so matching the prose told a bread answer a balcony was enough for it. One of the
//! kind's words among the answer's keys is enough; a word in the prose needs a second one beside it,
//! because one shared word in a sentence is a coincidence.
//!
//! Everything else is left alone: a limit opening the conversation belongs to
//! `bot/compose/circumstance.py`, a limit that is a question ("can we do it by train") is the answers
//! lane's, and a line with anything else in it keeps its own reading.
//!
//! Two limits are deliberately not here. "money is tight" and "how long have you got" are answered by
//! cards of their own, and repeating the answer's first move in front of them is the answer given
//! again with a lead-in - the arbiter is right to give the turn to the card. The five kinds below are
//! the ones where the limit changes *whose job it is* or *where the thing goes*, which the answer in
//! hand cannot say for itself.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 417;
const K: u32 = 66148;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 32309;
    pub const G_PRIORITY: u32 = 32310;
    pub const G__LEAD: u32 = 32311;
    pub const G__TAIL: u32 = 32312;
    pub const G__ASKS: u32 = 32313;
    pub const G__clean: u32 = 32314;
    pub const G__KINDS: u32 = 32315;
    pub const G__INSTRUCTION: u32 = 32316;
    pub const G__DANGLING: u32 = 32317;
    pub const G__JOINER: u32 = 32318;
    pub const G__LEAD_INS: u32 = 32319;
    pub const G__a_limit: u32 = 32320;
    pub const G__the_answer: u32 = 32321;
    pub const G__what_the_answer_is_about: u32 = 32322;
    pub const G__the_answer_is_about: u32 = 32323;
    pub const G__MOVE_WORDS: u32 = 32324;
    pub const G__MOVE_CUT: u32 = 32325;
    pub const G__the_move: u32 = 32326;
    pub const G_TAKES_AS_IT_COMES: u32 = 32327;
    pub const G_observe: u32 = 32328;
    pub const G_respond: u32 = 32329;
}


/// The line with the tone and the lead-in taken off, lower case, no end punctuation.
pub fn _clean(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_low = V::Undef;
    let mut v__ = V::Undef;
    let mut v_before = V::Undef;
    v_low = rt::method(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::method(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }), "replace", &[rt::k(K + 2 /* ’ */).clone(), rt::k(K + 3 /* ' */).clone()], &[])?)?], &[])?, "strip", &[rt::k(K + 4 /*  .!, */).clone()], &[])?;
    'l3: for x2 in rt::iter(&rt::b(B::range, &[V::Int(3)], &[])?)? {
        v__ = x2;
        v_before = v_low.clone();
        v_low = rt::method(&rt::g(n::G__LEAD), "sub", &[rt::k(K + 1 /*  */).clone(), v_low.clone()], &[])?;
        v_low = rt::method(&rt::g(n::G__TAIL), "sub", &[rt::k(K + 1 /*  */).clone(), v_low.clone()], &[])?;
        if rt::eq(&v_low, &v_before) {
            break 'l3;
        }
    }
    return Ok(rt::method(&rt::lower(&v_low)?, "strip", &[rt::k(K + 5 /*  .,! */).clone()], &[])?);
}
static SIG__clean: rt::Sig = rt::Sig { name: "_clean", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// `(kind, words, leads)` for a line that is only a limit, or None.
pub fn _a_limit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_shapes = V::Undef;
    let mut v_about = V::Undef;
    let mut v_leads = V::Undef;
    let mut v_shape = V::Undef;
    v_low = self::_clean(&[v_text.clone()])?;
    if (!rt::truthy(&v_low) || rt::truthy(&rt::method(&rt::g(n::G__ASKS), "search", &[v_low.clone()], &[])?)) {
        return Ok(V::None);
    }
    'l5: for x4 in rt::iter(&rt::g(n::G__KINDS))? {
        let w6 = x4;
        let u6 = rt::unpack(&w6, 4)?;
        v_kind = u6[0].clone();
        v_shapes = u6[1].clone();
        v_about = u6[2].clone();
        v_leads = u6[3].clone();
        'l8: for x7 in rt::iter(&v_shapes)? {
            v_shape = x7;
            if rt::truthy(&rt::method(&v_shape, "match", &[v_low.clone()], &[])?) {
                return Ok(V::tuple(vec![v_kind.clone(), v_about.clone(), v_leads.clone()]));
            }
        }
    }
    return Ok(V::None);
}
static SIG__a_limit: rt::Sig = rt::Sig { name: "_a_limit", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The answer in hand, while the chat is still about it.
///
/// It is `memory["last_answer"]`, which only `bot/modules/answers.py` writes, so this module can
/// only ever fire after a card from that module: a limit said after a reply from anywhere else
/// ("whats the weather like tomorrow" / "we have no car") is left to the greeting it gets today.
/// That is a real narrowing, and the record's own `keys` are what say whether the answer is about
/// the same kind of thing as the limit.
pub fn _the_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_record = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_record = rt::get(&v_memory, rt::k(K + 6 /* last_answer */))?;
    if (!rt::isa(&v_record, &[B::dict]) || !rt::isa(&rt::get(&v_record, rt::k(K + 7 /* reply */))?, &[B::str])) {
        return Ok(V::None);
    }
    v_turns = rt::get(&v_memory, rt::k(K + 8 /* turns */))?;
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(V::None);
    }
    v_turn = rt::get(&v_record, rt::k(K + 9 /* turn */))?;
    if (!rt::isa(&v_turn, &[B::int]) || rt::lt(&v_turn, &V::Int(0))? || rt::gt(&rt::sub(&rt::sub(&V::int(rt::len(&v_turns)?), &V::Int(1))?, &v_turn)?, &V::Int(2))?) {
        return Ok(V::None);
    }
    return Ok(v_record.clone());
}
static SIG__the_answer: rt::Sig = rt::Sig { name: "_the_answer", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The words the answer is about, from the record's own keys.
///
/// Not the prose: "water" is in a balcony's word list and in "350ml warm water" of every bread
/// recipe, so a bread answer was being told a balcony is enough for it. The keys are the subject
/// the card answered.
pub fn _what_the_answer_is_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_record = a[0].clone();
    let mut v_keys = V::Undef;
    v_keys = if rt::isa(&v_record, &[B::dict]) { rt::get(&v_record, rt::k(K + 10 /* keys */))? } else { V::None };
    if rt::isa(&v_keys, &[B::str]) {
        v_keys = rt::split(&v_keys)?;
    }
    if !rt::isa(&v_keys, &[B::list, B::tuple, B::set, B::frozenset]) {
        return Ok(rt::b(B::set, &[], &[])?);
    }
    return Ok(V::set({ let mut t9 = rt::Set::default();
    for x10 in rt::iter(&v_keys)? {
    let v_key = x10;
    let y9 = rt::lower(&rt::str(&v_key))?;
    rt::set_put(&mut t9, y9)?;
    }
t9 }));
}
static SIG__what_the_answer_is_about: rt::Sig = rt::Sig { name: "_what_the_answer_is_about", params: &["record"], positional: 1, vararg: false, kwarg: false };

/// True when the answer is about the same kind of thing as the limit.
///
/// One of the kind's words in the answer's own keys is enough, because the keys are the subject
/// the card answered. The prose needs two: "water" is in every bread recipe and in a balcony's
/// word list, so one shared word in a sentence is a coincidence, while two of them ("sow",
/// "pot", "sun") make the answer the one the limit is about.
pub fn _the_answer_is_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_record = a[0].clone();
    let mut v_about = a[1].clone();
    let mut v_low = V::Undef;
    if !rt::truthy(&v_about) {
        return Ok(V::Bool(true));
    }
    if { let mut r11 = false;
    'g11: for x12 in rt::iter(&v_about)? {
    let v_word = x12;
    if rt::contains(&self::_what_the_answer_is_about(&[v_record.clone()])?, &v_word)? { r11 = true; break 'g11; }
    }
r11 } {
        return Ok(V::Bool(true));
    }
    v_low = rt::lower(&rt::index(&v_record, rt::k(K + 7 /* reply */))?)?;
    return Ok(V::Bool(rt::ge(&V::int(rt::len(&V::set({ let mut t13 = rt::Set::default();
    for x14 in rt::iter(&v_about)? {
    let v_word = x14;
    if !rt::contains(&v_low, &v_word)? { continue; }
    let y13 = v_word.clone();
    rt::set_put(&mut t13, y13)?;
    }
t13 }))?), &V::Int(2))?));
}
static SIG__the_answer_is_about: rt::Sig = rt::Sig { name: "_the_answer_is_about", params: &["record", "about"], positional: 2, vararg: false, kwarg: false };

/// The answer's first instruction, said back as a whole sentence, or "".
///
/// A clause is not a sentence: "turn the water off at the isolating valve under the sink, take the
/// handle off" stops before the part that finishes the job ("... and take it to a plumbing
/// merchant to match it"), and a person reads an instruction that breaks off. So the move runs on
/// to the end of the sentence it starts in. Only a sentence too long to say back is cut, and then
/// at a whole clause with the full stop put back on.
pub fn _the_move(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_first = V::Undef;
    let mut v_head = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_found = V::Undef;
    let mut v_index = V::Undef;
    let mut v_part = V::Undef;
    let mut v_whole = V::Undef;
    let mut v_out = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_cut = V::Undef;
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::method(&v_answer, "replace", &[rt::k(K + 11 /* — */).clone(), rt::k(K + 12 /* -  */).clone()], &[])?)?], &[])?;
    v_text = rt::method(&rt::g(n::G__LEAD_INS), "sub", &[rt::k(K + 1 /*  */).clone(), v_text.clone()], &[])?;
    v_first = rt::method(&rt::index(&rt::b(B::re_split, &[rt::k(K + 13 /* (?<=[.!?])\\s */).clone(), v_text.clone()], &[])?, &V::Int(0))?, "strip", &[rt::k(K + 14 /*  .;:,- */).clone()], &[])?;
    if !rt::truthy(&v_first) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if rt::contains(&v_first, rt::k(K + 15 /* : */))? {
        let w15 = rt::method(&v_first, "split", &[rt::k(K + 15 /* : */).clone(), V::Int(1)], &[])?;
        let u15 = rt::unpack(&w15, 2)?;
        v_head = u15[0].clone();
        v_tail = u15[1].clone();
        if rt::ge(&V::int(rt::len(&rt::split(&v_tail)?)?), &V::Int(4))? {
            v_first = rt::strip(&v_tail)?;
        }
    }
    v_parts = V::list({ let mut l16: Vec<V> = Vec::new();
    for x17 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 16 /* [,;]\\s */).clone(), v_first.clone()], &[])?)? {
    let v_part = x17;
    if !rt::truthy(&rt::strip(&v_part)?) { continue; }
    l16.push(rt::strip(&v_part)?);
    }
l16 });
    if (rt::truthy(&v_parts) && !rt::truthy(&rt::method(&rt::g(n::G__INSTRUCTION), "match", &[rt::method(&rt::g(n::G__JOINER), "sub", &[rt::k(K + 1 /*  */).clone(), rt::index(&v_parts, &V::Int(0))?], &[])?], &[])?)) {
        v_found = V::Bool(false);
        'l19: for x18 in rt::iter(&rt::b(B::enumerate, &[rt::slice(&v_parts, &V::Int(1), &V::None, &V::None)?, V::Int(1)], &[])?)? {
            let w20 = x18;
            let u20 = rt::unpack(&w20, 2)?;
            v_index = u20[0].clone();
            v_part = u20[1].clone();
            if rt::truthy(&rt::method(&rt::g(n::G__INSTRUCTION), "match", &[rt::method(&rt::g(n::G__JOINER), "sub", &[rt::k(K + 1 /*  */).clone(), v_part.clone()], &[])?], &[])?) {
                v_parts = rt::slice(&v_parts, &v_index, &V::None, &V::None)?;
                v_found = V::Bool(true);
                break 'l19;
            }
        }
        if !rt::truthy(&v_found) {
            return Ok(rt::k(K + 1 /*  */).clone());
        }
    }
    v_parts = V::list({ let mut l21: Vec<V> = Vec::new();
    for x22 in rt::iter(&v_parts)? {
    let v_part = x22;
    l21.push(rt::method(&rt::g(n::G__JOINER), "sub", &[rt::k(K + 1 /*  */).clone(), v_part.clone()], &[])?);
    }
l21 });
    v_whole = V::list({ let mut l23: Vec<V> = Vec::new();
    for x24 in rt::iter(&v_parts)? {
    let v_part = x24;
    l23.push(v_part.clone());
    }
l23 });
    v_out = V::list(vec![]);
    'l26: for x25 in rt::iter(&v_whole)? {
        v_part = x25;
        if (rt::truthy(&v_out) && rt::gt(&V::int(rt::len(&rt::split(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::add(&v_out, &V::list(vec![v_part.clone()]))?], &[])?)?)?), &rt::g(n::G__MOVE_WORDS))?) {
            break 'l26;
        }
        let _ = rt::method(&v_out, "append", &[v_part.clone()], &[])?;
    }
    if (rt::gt(&V::int(rt::len(&v_out)?), &V::Int(1))? && rt::gt(&V::int(rt::len(&rt::split(&rt::method(rt::k(K + 0 /*   */), "join", &[v_out.clone()], &[])?)?)?), &rt::g(n::G__MOVE_CUT))?) {
        v_kept = V::list(vec![]);
        'l28: for x27 in rt::iter(&v_out)? {
            v_part = x27;
            if (rt::truthy(&v_kept) && rt::gt(&V::int(rt::len(&rt::split(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::add(&v_kept, &V::list(vec![v_part.clone()]))?], &[])?)?)?), &rt::g(n::G__MOVE_CUT))?) {
                break 'l28;
            }
            let _ = rt::method(&v_kept, "append", &[v_part.clone()], &[])?;
        }
        v_out = { let o29 = v_kept.clone(); if rt::truthy(&o29) { o29 } else { rt::slice(&v_out, &V::None, &V::Int(1), &V::None)? } };
    }
    v_cut = if rt::truthy(&v_out) { rt::method(rt::k(K + 17 /* ,  */), "join", &[v_out.clone()], &[])? } else { v_first.clone() };
    v_cut = rt::method(&v_cut, "strip", &[rt::k(K + 18 /*  ,;:-. */).clone()], &[])?;
    'l30: loop {
        if !(rt::truthy(&v_cut) && rt::contains(&rt::g(n::G__DANGLING), &rt::method(&rt::lower(&rt::index(&rt::split(&v_cut)?, &V::Int(-1))?)?, "strip", &[rt::k(K + 19 /*  ,.;:- */).clone()], &[])?)?) { break 'l30; }
        v_cut = rt::method(rt::k(K + 0 /*   */), "join", &[rt::slice(&rt::split(&v_cut)?, &V::None, &V::Int(-1), &V::None)?], &[])?;
    }
    v_cut = rt::method(&v_cut, "strip", &[rt::k(K + 18 /*  ,;:-. */).clone()], &[])?;
    if rt::gt(&rt::method(&v_cut, "count", &[rt::k(K + 21 /* ( */).clone()], &[])?, &rt::method(&v_cut, "count", &[rt::k(K + 20 /* ) */).clone()], &[])?)? {
        v_cut = rt::method(&rt::slice(&v_cut, &V::None, &rt::method(&v_cut, "index", &[rt::k(K + 21 /* ( */).clone()], &[])?, &V::None)?, "strip", &[rt::k(K + 22 /*  .;:-,  */).clone()], &[])?;
    }
    if !rt::truthy(&v_cut) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(rt::add(&rt::add(&rt::method(&rt::index(&v_cut, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_cut, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 23 /* . */))?);
}
static SIG__the_move: rt::Sig = rt::Sig { name: "_the_move", params: &["answer"], positional: 1, vararg: false, kwarg: false };

/// This line is the limit itself, and there is an answer above it for the limit to change.
///
/// Declared rather than won on PRIORITY: the answers lane holds a card for a limit said on its
/// own (a limit said with no answer above it is a card in `bot/compose/circumstance.py`), and that
/// card answers a line nobody asked as a question. The limit is not a new topic - it is a change
/// to the answer already given.
pub fn TAKES_AS_IT_COMES(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    if !rt::isa(&v_text, &[B::str]) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((!rt::is_none(&self::_a_limit(&[v_text.clone()])?) && rt::truthy(&self::_the_answer(&[v_memory.clone()])?))));
}
static SIG_TAKES_AS_IT_COMES: rt::Sig = rt::Sig { name: "TAKES_AS_IT_COMES", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Nothing to keep: the limit is answered against the answer above it, every time.
pub fn observe(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    return Ok(V::None);
}
static SIG_observe: rt::Sig = rt::Sig { name: "observe", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The answer in hand with the limit worked into it, or None.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_read = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_about = V::Undef;
    let mut v_leads = V::Undef;
    let mut v_record = V::Undef;
    let mut v_answer = V::Undef;
    let mut v_low = V::Undef;
    let mut v_move = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_pick_from = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_reply = V::Undef;
    if !rt::isa(&v_text, &[B::str]) {
        return Ok(V::None);
    }
    v_read = self::_a_limit(&[v_text.clone()])?;
    if rt::is_none(&v_read) {
        return Ok(V::None);
    }
    let w31 = v_read.clone();
    let u31 = rt::unpack(&w31, 3)?;
    v_kind = u31[0].clone();
    v_about = u31[1].clone();
    v_leads = u31[2].clone();
    v_record = self::_the_answer(&[v_memory.clone()])?;
    if rt::is_none(&v_record) {
        return Ok(V::None);
    }
    v_answer = rt::index(&v_record, rt::k(K + 7 /* reply */))?;
    v_low = rt::lower(&v_answer)?;
    if !rt::truthy(&self::_the_answer_is_about(&[v_record.clone(), v_about.clone()])?) {
        return Ok(V::None);
    }
    v_move = self::_the_move(&[v_answer.clone()])?;
    if !rt::truthy(&v_move) {
        return Ok(V::None);
    }
    if (rt::eq_str(&v_kind, "rent") && rt::contains(&v_low, rt::k(K + 25 /* landlord */))?) {
        return Ok(V::None);
    }
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 8 /* turns */))? } else { V::None };
    v_pick_from = if rt::isa(&v_turns, &[B::list]) { V::int(rt::len(&v_turns)?) } else { V::Int(0) };
    v_lead = rt::index(&v_leads, &rt::rem(&v_pick_from, &V::int(rt::len(&v_leads)?))?)?;
    v_reply = rt::method(&v_lead, "format", &[], &[("move", v_move.clone()), ("move_lower", rt::add(&rt::lower(&rt::slice(&v_move, &V::None, &V::Int(1), &V::None)?)?, &rt::slice(&v_move, &V::Int(1), &V::None, &V::None)?)?)])?;
    return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&v_reply)?], &[])?);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_PRIORITY, V::Int(500));
    rt::gset(n::G__LEAD, rt::pattern(rt::k(K + 26), &V::Int(2))?);
    rt::gset(n::G__TAIL, rt::pattern(rt::k(K + 27), &V::Int(2))?);
    rt::gset(n::G__ASKS, rt::pattern(rt::k(K + 28), &V::Int(2))?);
    rt::gset(n::G__clean, rt::def(&SIG__clean, vec![], self::_clean));
    rt::gset(n::G__KINDS, V::tuple(vec![V::tuple(vec![rt::k(K + 24 /* rent */).clone(), V::tuple(vec![rt::pattern(rt::k(K + 29), &V::Int(0))?, rt::pattern(rt::k(K + 30), &V::Int(0))?, rt::pattern(rt::k(K + 31), &V::Int(0))?, rt::pattern(rt::k(K + 32 /* ^(?:we|i)\\s+(?:are|re)?\\s*(?:just\\s+)?tenants?$ */), &V::Int(0))?, rt::pattern(rt::k(K + 33), &V::Int(0))?]), rt::k(K + 34).clone(), rt::k(K + 35).clone()]), V::tuple(vec![rt::k(K + 36 /* no_car */).clone(), V::tuple(vec![rt::pattern(rt::k(K + 37 /* ^(?:we|i)\\s*(?:have|ve)\\s+(?:got\\s+)?no\\s+car$ */), &V::Int(0))?, rt::pattern(rt::k(K + 38 /* ^(?:there\\s+is\\s+)?no\\s+car(?:\\s+here)?$ */), &V::Int(0))?, rt::pattern(rt::k(K + 39 /* ^(?:we|i)\\s*(?:dont|do\\s+not|can\\s*not|can't|cant)\\s*drive$ */), &V::Int(0))?, rt::pattern(rt::k(K + 40 /* ^(?:we|i)\\s*(?:dont|do\\s+not)\\s+have\\s+(?:a\\s+)?car$ */), &V::Int(0))?, rt::pattern(rt::k(K + 41 /* ^(?:its|it\\s+is)\\s+(?:a\\s+)?no\\s+car\\s+(?:household|family)$ */), &V::Int(0))?]), rt::k(K + 42).clone(), rt::k(K + 43).clone()]), V::tuple(vec![rt::k(K + 44 /* only_a_balcony */).clone(), V::tuple(vec![rt::pattern(rt::k(K + 45), &V::Int(0))?, rt::pattern(rt::k(K + 46), &V::Int(0))?]), rt::k(K + 47).clone(), rt::k(K + 48).clone()]), V::tuple(vec![rt::k(K + 49 /* no_garden */).clone(), V::tuple(vec![rt::pattern(rt::k(K + 50), &V::Int(0))?, rt::pattern(rt::k(K + 51 /* ^(?:no|without\\s+a)\\s+(?:garden|outside\\s+space|allotment)$ */), &V::Int(0))?]), rt::k(K + 47).clone(), rt::k(K + 52).clone()]), V::tuple(vec![rt::k(K + 53 /* a_nervous_animal */).clone(), V::tuple(vec![rt::pattern(rt::k(K + 54), &V::Int(0))?, rt::pattern(rt::k(K + 55), &V::Int(0))?, rt::pattern(rt::k(K + 56 /* ^(?:hes|shes|its)\\s+(?:a\\s+)?rescue$ */), &V::Int(0))?]), rt::k(K + 57).clone(), rt::k(K + 58).clone()])]));
    rt::gset(n::G__INSTRUCTION, rt::pattern(rt::k(K + 59), &V::Int(2))?);
    rt::gset(n::G__DANGLING, rt::b(B::frozenset, &[rt::k(K + 60).clone()], &[])?);
    rt::gset(n::G__JOINER, rt::pattern(rt::k(K + 61 /* ^(?:so|and|then|but|just|really|also|first|afterwards?)\\s+ */), &V::Int(2))?);
    rt::gset(n::G__LEAD_INS, rt::pattern(rt::k(K + 62), &V::Int(2))?);
    rt::gset(n::G__a_limit, rt::def(&SIG__a_limit, vec![], self::_a_limit));
    rt::gset(n::G__the_answer, rt::def(&SIG__the_answer, vec![], self::_the_answer));
    rt::gset(n::G__what_the_answer_is_about, rt::def(&SIG__what_the_answer_is_about, vec![], self::_what_the_answer_is_about));
    rt::gset(n::G__the_answer_is_about, rt::def(&SIG__the_answer_is_about, vec![], self::_the_answer_is_about));
    rt::gset(n::G__MOVE_WORDS, V::Int(45));
    rt::gset(n::G__MOVE_CUT, V::Int(34));
    rt::gset(n::G__the_move, rt::def(&SIG__the_move, vec![], self::_the_move));
    rt::gset(n::G_TAKES_AS_IT_COMES, rt::def(&SIG_TAKES_AS_IT_COMES, vec![], self::TAKES_AS_IT_COMES));
    rt::gset(n::G_observe, rt::def(&SIG_observe, vec![], self::observe));
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
