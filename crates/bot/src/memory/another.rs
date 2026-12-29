//! Generated from `bot/memory/another.py` by tools/py2rs.py.
//!
//! They ask for another option, and the answer they were given had more than one thing in it.
//!
//! "my tomato plants have blight" / "what else can i do about it" is not a new question: it is
//! about the answer just given, and it means "something other than that, please". Main answers it
//! with the same opening line again ("From just now: Give them sun...") or with a search hedge, and
//! both say the bot has nothing else - when the answer at the top of the screen usually has a second
//! half in it that was read past.
//!
//! So this module reads that turn: a line that asks for another option and names nothing of its own,
//! the answer the bot gave a turn ago, and the part of that answer the person has not been handed
//! back yet. It replies with that part, said as what it is, rather than the whole paragraph again.
//!
//! The rules, narrow on purpose:
//! * the line has to name nothing ("what else can i cook with mince" is a question of its own and
//!   never comes here);
//! * the answer it leans on has to be a real answer - a hedge, a stock line, a question or an
//!   emergency reply has nothing to hand over;
//! * only the sentences after the one the bot leads with are offered, because the opening line is
//!   what the person has already been given twice when a repeat is under way;
//! * a sentence the bot has said in the last few turns is not offered again, so a second "anything
//!   else?" moves on to the next one and then the module passes the turn back.
//!
//! The subject is never invented: every word of the reply comes from the answer the person already
//! has.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 293;
const K: u32 = 55874;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 24212;
    pub const G_pick: u32 = 24213;
    pub const G_a_whole_cut: u32 = 24214;
    pub const G_topics: u32 = 24215;
    pub const G_named: u32 = 24216;
    pub const G_repeat: u32 = 24217;
    pub const G_OPTION_WORDS: u32 = 24218;
    pub const G_CONTINUATION_WORDS: u32 = 24219;
    pub const G_SWAP_WORDS: u32 = 24220;
    pub const G_ASK: u32 = 24221;
    pub const G_THE_MISSING_PART: u32 = 24222;
    pub const G_A_MISSING_PART: u32 = 24223;
    pub const G_SOFT_FILLER: u32 = 24224;
    pub const G_OTHER_OPTION: u32 = 24225;
    pub const G_AN_OPTION: u32 = 24226;
    pub const G_CARRY_ON: u32 = 24227;
    pub const G_LEAD_IN: u32 = 24228;
    pub const G_ANSWER_MODULES: u32 = 24229;
    pub const G_HEDGE: u32 = 24230;
    pub const G_STOCK: u32 = 24231;
    pub const G_SENTENCE: u32 = 24232;
    pub const G_QUOTE_MARKS: u32 = 24233;
    pub const G_FRAME: u32 = 24234;
    pub const G_LEADS: u32 = 24235;
    pub const G_DO_THIS: u32 = 24236;
    pub const G_A_COMMENT: u32 = 24237;
    pub const G_OFFERS_ANOTHER: u32 = 24238;
    pub const G_LENGTH_IDIOM: u32 = 24239;
    pub const G_ABOUT_ANOTHER: u32 = 24240;
    pub const G_A_PERSON: u32 = 24241;
    pub const G_THEM: u32 = 24242;
    pub const G_FILING: u32 = 24243;
    pub const G_RULED_OUT: u32 = 24244;
    pub const G_NOT_A_THING: u32 = 24245;
    pub const G_A_CONDITION: u32 = 24246;
    pub const G_LOOK_BACK: u32 = 24247;
    pub const G_MOST: u32 = 24248;
    pub const G_LEAST: u32 = 24249;
    pub const G_names_nothing: u32 = 24250;
    pub const G_ruled_out_words: u32 = 24251;
    pub const G__names_one: u32 = 24252;
    pub const G__the_turn_to_lean_on: u32 = 24253;
    pub const G_split_sentences: u32 = 24254;
    pub const G__sentences: u32 = 24255;
    pub const G__said_before: u32 = 24256;
    pub const G__cut: u32 = 24257;
    pub const G_A_PROFESSIONAL: u32 = 24258;
    pub const G_FRAME_WORDS: u32 = 24259;
    pub const G_URGENT_LINE: u32 = 24260;
    pub const G__a_caveat_about_getting_help: u32 = 24261;
    pub const G_is_a_step: u32 = 24262;
    pub const G__the_rest: u32 = 24263;
    pub const G_other_option: u32 = 24264;
}


/// True when the line asks for another option or the rest of the answer, naming nothing itself.
pub fn names_nothing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_asks_for_more = V::Undef;
    let mut v_words = V::Undef;
    let mut v_left = V::Undef;
    v_said = rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } });
    v_asks_for_more = { let o3 = V::Bool((rt::truthy(&rt::method(&rt::g(n::G_CARRY_ON), "match", &[rt::strip(&v_said)?], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_CARRY_ON), "match", &[rt::method(&rt::g(n::G_LEAD_IN), "sub", &[rt::k(K + 0 /*  */).clone(), rt::strip(&v_said)?], &[])?], &[])?))); if rt::truthy(&o3) { o3 } else { { let o2 = V::Bool((rt::truthy(&rt::method(&rt::g(n::G_OTHER_OPTION), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_AN_OPTION), "search", &[v_said.clone()], &[])?))); if rt::truthy(&o2) { o2 } else { V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_MISSING_PART), "search", &[v_said.clone()], &[])?)) } } } };
    if !rt::truthy(&v_asks_for_more) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(crate::memory::repeat::n::G_ABOUT_THE_BOT), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_CONDITION), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_words = crate::memory::topics::words(&[v_said.clone()])?;
    v_left = V::list({ let mut l4: Vec<V> = Vec::new();
    for x5 in rt::iter(&v_words)? {
    let v_w = x5;
    if !(!rt::contains(&rt::g(n::G_ASK), &v_w)? && !rt::contains(&rt::g(crate::memory::topics::n::G_STOPWORDS), &v_w)? && !rt::truthy(&rt::method(&v_w, "isdigit", &[], &[])?)) { continue; }
    l4.push(v_w.clone());
    }
l4 });
    return Ok(V::Bool((rt::truthy(&v_words) && !rt::truthy(&v_left))));
}
static SIG_names_nothing: rt::Sig = rt::Sig { name: "names_nothing", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The things a line says the person does not want, as stems, so "gyms" meets "gym".
pub fn ruled_out_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    if !rt::truthy(&rt::method(&rt::g(n::G_RULED_OUT), "search", &[{ let o6 = v_text.clone(); if rt::truthy(&o6) { o6 } else { rt::k(K + 0 /*  */).clone() } }], &[])?) {
        return Ok(rt::b(B::set, &[], &[])?);
    }
    return Ok(V::set({ let mut t7 = rt::Set::default();
    for x8 in rt::iter(&crate::memory::topics::words(&[v_text.clone()])?)? {
    let v_word = x8;
    if !(rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))? && !rt::contains(&rt::g(n::G_NOT_A_THING), &v_word)? && !rt::truthy(&rt::method(&v_word, "isdigit", &[], &[])?)) { continue; }
    let y7 = rt::method(&v_word, "rstrip", &[rt::k(K + 1 /* s */).clone()], &[])?;
    rt::set_put(&mut t7, y7)?;
    }
t7 }));
}
static SIG_ruled_out_words: rt::Sig = rt::Sig { name: "ruled_out_words", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when a sentence of the old answer offers something the person has just ruled out.
pub fn _names_one(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    let mut v_ruled_out = a[1].clone();
    if !rt::truthy(&v_ruled_out) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::meets(&v_ruled_out, &V::set({ let mut t9 = rt::Set::default();
    for x10 in rt::iter(&crate::memory::topics::words(&[v_part.clone()])?)? {
    let v_word = x10;
    let y9 = rt::method(&v_word, "rstrip", &[rt::k(K + 1 /* s */).clone()], &[])?;
    rt::set_put(&mut t9, y9)?;
    }
t9 }))?));
}
static SIG__names_one: rt::Sig = rt::Sig { name: "_names_one", params: &["part", "ruled_out"], positional: 2, vararg: false, kwarg: false };

/// The last answer to lean on, and what the person ruled out between it and the ask.
pub fn _the_turn_to_lean_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_turns = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_ruled_out = V::Undef;
    let mut v_back = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    v_memory = { let o12 = v_memory.clone(); if rt::truthy(&o12) { o12 } else { V::dict(rt::Dict::default()) } };
    v_ruled_out = rt::b(B::set, &[], &[])?;
    'l14: for x13 in rt::iter(&rt::b(B::range, &[V::Int(1), rt::add(&rt::g(n::G_LOOK_BACK), &V::Int(1))?], &[])?)? {
        v_back = x13;
        if rt::lt(&V::int(rt::len(&v_turns)?), &v_back)? {
            break 'l14;
        }
        v_turn = rt::index(&v_turns, &rt::neg(&v_back)?)?;
        v_said = rt::strip(&rt::str(&{ let o15 = rt::get(&v_turn, rt::k(K + 2 /* bot */))?; if rt::truthy(&o15) { o15 } else { rt::k(K + 0 /*  */).clone() } }))?;
        if (rt::truthy(&v_said) && !rt::truthy(&rt::method(&rt::g(n::G_FILING), "match", &[v_said.clone()], &[])?) && !rt::truthy(&crate::memory::repeat::a_hand_back(&[v_said.clone(), v_memory.clone()])?)) {
            let z16 = self::ruled_out_words(&[rt::str(&{ let o17 = rt::get(&v_turn, rt::k(K + 3 /* user */))?; if rt::truthy(&o17) { o17 } else { rt::k(K + 0 /*  */).clone() } })])?;
            rt::ior(&mut v_ruled_out, &z16)?;
            return Ok(V::tuple(vec![v_turn.clone(), v_ruled_out.clone(), rt::sub(&V::int(rt::len(&v_turns)?), &v_back)?]));
        }
        let z18 = self::ruled_out_words(&[rt::str(&{ let o19 = rt::get(&v_turn, rt::k(K + 3 /* user */))?; if rt::truthy(&o19) { o19 } else { rt::k(K + 0 /*  */).clone() } })])?;
        rt::ior(&mut v_ruled_out, &z18)?;
    }
    return Ok(V::tuple(vec![V::None, v_ruled_out.clone(), V::None]));
}
static SIG__the_turn_to_lean_on: rt::Sig = rt::Sig { name: "_the_turn_to_lean_on", params: &["turns", "memory"], positional: 2, vararg: false, kwarg: false };

/// The sentences of a line, with a full stop inside a quotation not counted as an end.
///
/// An answer that hands the person a letter to send quotes it, and the letter has full stops in
/// it: cutting there leaves the rest of the answer beginning inside the quote, so the person is
/// handed `Thanks, [name]." Follow it up in writing if nothing happens in 48 hours.` The quoted
/// passage is one sentence of the answer for this purpose; the full stop that ends it still ends
/// the sentence, at the closing quote.
pub fn split_sentences(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_parts = V::Undef;
    let mut v_start = V::Undef;
    let mut v_opened = V::Undef;
    let mut v_ended = V::Undef;
    let mut v_at = V::Undef;
    let mut v_char = V::Undef;
    let mut v_after = V::Undef;
    v_said = rt::strip(&rt::str(&{ let o20 = v_said.clone(); if rt::truthy(&o20) { o20 } else { rt::k(K + 0 /*  */).clone() } }))?;
    let p21_0 = V::list(vec![]);
    let p21_1 = V::Int(0);
    let p21_2 = V::Bool(false);
    let p21_3 = V::Bool(false);
    v_parts = p21_0;
    v_start = p21_1;
    v_opened = p21_2;
    v_ended = p21_3;
    'l23: for x22 in rt::iter(&rt::b(B::enumerate, &[v_said.clone()], &[])?)? {
        let w24 = x22;
        let u24 = rt::unpack(&w24, 2)?;
        v_at = u24[0].clone();
        v_char = u24[1].clone();
        if rt::contains(&rt::g(n::G_QUOTE_MARKS), &v_char)? {
            if rt::truthy(&v_opened) {
                v_opened = V::Bool(false);
                if (rt::truthy(&v_ended) && rt::lt(&rt::add(&v_at, &V::Int(1))?, &V::int(rt::len(&v_said)?))? && rt::truthy(&rt::method(&rt::index(&v_said, &rt::add(&v_at, &V::Int(1))?)?, "isspace", &[], &[])?)) {
                    let _ = rt::method(&v_parts, "append", &[rt::slice(&v_said, &v_start, &rt::add(&v_at, &V::Int(1))?, &V::None)?], &[])?;
                    v_start = rt::add(&v_at, &V::Int(1))?;
                }
                v_ended = V::Bool(false);
            } else {
                v_opened = V::Bool(true);
            }
        } else {
            if rt::contains(rt::k(K + 4 /* .!? */), &v_char)? {
                if rt::truthy(&v_opened) {
                    v_ended = V::Bool(true);
                    continue 'l23;
                }
                v_after = rt::add(&v_at, &V::Int(1))?;
                'l25: loop {
                    if !(rt::lt(&v_after, &V::int(rt::len(&v_said)?))? && rt::contains(&rt::g(n::G_QUOTE_MARKS), &rt::index(&v_said, &v_after)?)?) { break 'l25; }
                    let z26 = V::Int(1);
                    rt::iadd(&mut v_after, &z26)?;
                }
                if (rt::ge(&v_after, &V::int(rt::len(&v_said)?))? || rt::truthy(&rt::method(&rt::index(&v_said, &v_after)?, "isspace", &[], &[])?)) {
                    let _ = rt::method(&v_parts, "append", &[rt::slice(&v_said, &v_start, &v_after, &V::None)?], &[])?;
                    v_start = v_after.clone();
                }
            }
        }
    }
    let _ = rt::method(&v_parts, "append", &[rt::slice(&v_said, &v_start, &V::None, &V::None)?], &[])?;
    return Ok(V::list({ let mut l27: Vec<V> = Vec::new();
    for x28 in rt::iter(&v_parts)? {
    let v_part = x28;
    if !rt::truthy(&rt::strip(&v_part)?) { continue; }
    l27.push(rt::strip(&v_part)?);
    }
l27 }));
}
static SIG_split_sentences: rt::Sig = rt::Sig { name: "split_sentences", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The answer as sentences, with the lead-in frame the bot puts on a repeat taken off.
pub fn _sentences(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    v_said = rt::strip(&rt::str(&{ let o29 = v_said.clone(); if rt::truthy(&o29) { o29 } else { rt::k(K + 0 /*  */).clone() } }))?;
    v_said = rt::method(&rt::g(n::G_FRAME), "sub", &[rt::k(K + 0 /*  */).clone(), v_said.clone()], &[])?;
    return Ok(self::split_sentences(&[v_said.clone()])?);
}
static SIG__sentences: rt::Sig = rt::Sig { name: "_sentences", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// True when the bot has already said this sentence in a turn before the answer at hand.
///
/// The answer being handed back is the last turn, and every sentence of it is in that turn, so it
/// is left out here: what is looked for is the same sentence said *again* later on.
pub fn _said_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_before = a[2].clone();
    let mut v_wanted = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    v_wanted = rt::lower(&rt::slice(&rt::strip(&v_said)?, &V::None, &V::Int(50), &V::None)?)?;
    if !rt::truthy(&v_wanted) {
        return Ok(V::Bool(false));
    }
    v_turns = V::list({ let mut l30: Vec<V> = Vec::new();
    for x31 in rt::iter(&{ let o32 = rt::get(&v_memory, rt::k(K + 5 /* turns */))?; if rt::truthy(&o32) { o32 } else { V::list(vec![]) } })? {
    let v_t = x31;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l30.push(v_t.clone());
    }
l30 });
    if rt::is_none(&v_before) {
        v_before = rt::sub(&V::int(rt::len(&v_turns)?), &V::Int(1))?;
    }
    'l34: for x33 in rt::iter(&rt::slice(&v_turns, &rt::b(B::max, &[V::Int(0), rt::add(&rt::sub(&v_before, &rt::g(n::G_LOOK_BACK))?, &V::Int(1))?], &[])?, &v_before, &V::None)?)? {
        v_turn = x33;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l34;
        }
        if rt::contains(&rt::lower(&rt::str(&{ let o35 = rt::get(&v_turn, rt::k(K + 2 /* bot */))?; if rt::truthy(&o35) { o35 } else { rt::k(K + 0 /*  */).clone() } }))?, &v_wanted)? {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__said_before: rt::Sig = rt::Sig { name: "_said_before", params: &["memory", "said", "before"], positional: 3, vararg: false, kwarg: false };

/// A sentence short enough to say, cut at a comma or semicolon when it is not.
///
/// The cut is the shared one (`compose.whole.a_whole_cut`): a sentence cut at the last comma can
/// be cut between a step and the condition it is for, and the hand-back then ends on "If it keeps
/// happening." - the half of the sentence that says nothing. Where the condition would be left
/// hanging, the helper keeps the doing or steps back in front of the condition instead.
pub fn _cut(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    v_said = rt::strip(&v_said)?;
    if rt::le(&V::int(rt::len(&v_said)?), &rt::g(n::G_MOST))? {
        return Ok(v_said.clone());
    }
    return Ok(rt::add(&rt::method(&crate::compose::whole::a_whole_cut(&[v_said.clone(), rt::g(n::G_MOST)])?, "rstrip", &[rt::k(K + 6 /*  ,;:. */).clone()], &[])?, rt::k(K + 7 /* . */))?);
}
static SIG__cut: rt::Sig = rt::Sig { name: "_cut", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// True when the sentence is when to get help rather than something to try.
///
/// The test is what is left when the referral is taken out. "Drink plenty of water, take
/// paracetamol for the sting, and see a GP or pharmacist" still tells them to do two things and
/// is handed over as one; a sentence whose only doing is the referral tells them nothing they can
/// start on, so it is the warning at the end of the answer however it is worded.
pub fn _a_caveat_about_getting_help(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    let mut v_left = V::Undef;
    if rt::truthy(&rt::method(&rt::g(crate::memory::topics::n::G_RED_FLAG), "match", &[v_part.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G_A_PROFESSIONAL), "search", &[v_part.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_URGENT_LINE), "search", &[v_part.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    v_left = rt::method(&rt::g(n::G_A_PROFESSIONAL), "sub", &[rt::k(K + 8 /*   */).clone(), rt::method(&rt::g(n::G_URGENT_LINE), "sub", &[rt::k(K + 8 /*   */).clone(), v_part.clone()], &[])?], &[])?;
    v_left = rt::method(&rt::g(n::G_FRAME_WORDS), "sub", &[rt::k(K + 8 /*   */).clone(), v_left.clone()], &[])?;
    return Ok(V::Bool(!rt::truthy(&self::is_a_step(&[v_left.clone()])?)));
}
static SIG__a_caveat_about_getting_help: rt::Sig = rt::Sig { name: "_a_caveat_about_getting_help", params: &["part"], positional: 1, vararg: false, kwarg: false };

/// True when the sentence tells the person to do something, not just how long it takes.
pub fn is_a_step(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_DO_THIS), "search", &[rt::method(&rt::g(n::G_LENGTH_IDIOM), "sub", &[rt::k(K + 8 /*   */).clone(), v_part.clone()], &[])?], &[])?)));
}
static SIG_is_a_step: rt::Sig = rt::Sig { name: "is_a_step", params: &["part"], positional: 1, vararg: false, kwarg: false };

/// The part of the answer the person has not been handed back yet, or "" when there is none.
pub fn _the_rest(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_ruled_out = a[2].clone();
    let mut v_at = a[3].clone();
    let mut v_parts = V::Undef;
    let mut v_given = V::Undef;
    let mut v_part = V::Undef;
    let mut v__is_the_rest = V::Undef;
    let mut v_here = V::Undef;
    let mut v_after = V::Undef;
    v_parts = self::_sentences(&[v_said.clone()])?;
    if rt::lt(&V::int(rt::len(&v_parts)?), &V::Int(2))? {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_given = V::None;
    'l37: for x36 in rt::iter(&rt::b(B::enumerate, &[v_parts.clone()], &[])?)? {
        let w38 = x36;
        let u38 = rt::unpack(&w38, 2)?;
        v_at = u38[0].clone();
        v_part = u38[1].clone();
        if (rt::truthy(&self::is_a_step(&[v_part.clone()])?) && !rt::truthy(&self::_a_caveat_about_getting_help(&[v_part.clone()])?)) {
            v_given = v_at.clone();
            break 'l37;
        }
    }
    if rt::is_none(&v_given) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v__is_the_rest = { static SIG: rt::Sig = rt::Sig { name: "_is_the_rest", params: &["part", "before"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; let v_memory = v_memory.clone(); let v_ruled_out = v_ruled_out.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    let mut v_before = a[1].clone();
    let mut v_offers = V::Undef;
    v_offers = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_OFFERS_ANOTHER), "match", &[v_part.clone()], &[])?));
    return Ok(V::Bool(!(rt::lt(&V::int(rt::len(&v_part)?), &rt::g(n::G_LEAST))? || rt::truthy(&self::_a_caveat_about_getting_help(&[v_part.clone()])?) || (!rt::truthy(&self::is_a_step(&[v_part.clone()])?) && !rt::truthy(&v_offers)) || rt::truthy(&rt::method(&rt::g(n::G_A_COMMENT), "match", &[v_part.clone()], &[])?) || (rt::truthy(&rt::method(&rt::g(n::G_ABOUT_ANOTHER), "match", &[v_part.clone()], &[])?) && !rt::truthy(&v_offers)) || rt::truthy(&self::_names_one(&[v_part.clone(), v_ruled_out.clone()])?) || rt::truthy(&self::_said_before(&[v_memory.clone(), v_part.clone(), v_before.clone()])?))));
}) };
    'l40: for x39 in rt::iter(&rt::b(B::range, &[rt::add(&v_given, &V::Int(1))?, V::int(rt::len(&v_parts)?)], &[])?)? {
        v_here = x39;
        v_part = rt::index(&v_parts, &v_here)?;
        if !rt::truthy(&rt::call(&v__is_the_rest.clone(), &[v_part.clone(), v_at.clone()], &[])?) {
            continue 'l40;
        }
        if rt::contains(&rt::g(n::G_QUOTE_MARKS), &rt::index(&v_part, &V::Int(-1))?)? {
            'l42: for x41 in rt::iter(&rt::b(B::range, &[rt::add(&v_here, &V::Int(1))?, V::int(rt::len(&v_parts)?)], &[])?)? {
                v_after = x41;
                if rt::truthy(&rt::call(&v__is_the_rest.clone(), &[rt::index(&v_parts, &v_after)?, v_at.clone()], &[])?) {
                    v_part = rt::add(&rt::add(&v_part, rt::k(K + 8 /*   */))?, &rt::index(&v_parts, &v_after)?)?;
                    break 'l42;
                }
            }
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_OFFERS_ANOTHER), "match", &[v_part.clone()], &[])?) && rt::le(&V::int(rt::len(&v_part)?), &rt::g(n::G_MOST))?) {
            return Ok(rt::add(&rt::method(&rt::slice(&v_part, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_part, &V::Int(1), &V::None, &V::None)?)?);
        }
        return Ok(self::_cut(&[v_part.clone()])?);
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__the_rest: rt::Sig = rt::Sig { name: "_the_rest", params: &["said", "memory", "ruled_out", "at"], positional: 4, vararg: false, kwarg: false };

/// The second half of the answer they just asked for more of, or None when it is not that.
pub fn other_option(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_ruled_out = V::Undef;
    let mut v_at = V::Undef;
    let mut v_said = V::Undef;
    let mut v_module = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_asked_about = V::Undef;
    if !rt::truthy(&self::names_nothing(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&crate::memory::named::asks_a_part_of_the_trip(&[v_text.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    v_turns = V::list({ let mut l43: Vec<V> = Vec::new();
    for x44 in rt::iter(&{ let o45 = rt::get(&v_memory, rt::k(K + 5 /* turns */))?; if rt::truthy(&o45) { o45 } else { V::list(vec![]) } })? {
    let v_t = x44;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l43.push(v_t.clone());
    }
l43 });
    if !rt::truthy(&v_turns) {
        return Ok(V::None);
    }
    let w46 = self::_the_turn_to_lean_on(&[v_turns.clone(), v_memory.clone()])?;
    let u46 = rt::unpack(&w46, 3)?;
    v_turn = u46[0].clone();
    v_ruled_out = u46[1].clone();
    v_at = u46[2].clone();
    if rt::is_none(&v_turn) {
        return Ok(V::None);
    }
    v_said = rt::strip(&rt::str(&{ let o47 = rt::get(&v_turn, rt::k(K + 2 /* bot */))?; if rt::truthy(&o47) { o47 } else { rt::k(K + 0 /*  */).clone() } }))?;
    v_module = rt::str(&{ let o48 = rt::get(&v_turn, rt::k(K + 9 /* module */))?; if rt::truthy(&o48) { o48 } else { rt::k(K + 0 /*  */).clone() } });
    if (!rt::contains(&rt::g(n::G_ANSWER_MODULES), &v_module)? && !rt::truthy(&v_said)) {
        return Ok(V::None);
    }
    if (!rt::truthy(&v_said) || rt::truthy(&rt::method(&rt::method(&v_said, "rstrip", &[], &[])?, "endswith", &[rt::k(K + 10 /* ? */).clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_HEDGE), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_STOCK), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_rest = self::_the_rest(&[v_said.clone(), v_memory.clone(), v_ruled_out.clone(), v_at.clone()])?;
    if !rt::truthy(&v_rest) {
        return Ok(V::None);
    }
    v_asked_about = rt::str(&{ let o49 = rt::get(&v_turn, rt::k(K + 3 /* user */))?; if rt::truthy(&o49) { o49 } else { rt::k(K + 0 /*  */).clone() } });
    if (rt::truthy(&rt::method(&rt::g(n::G_A_PERSON), "search", &[v_asked_about.clone()], &[])?) && !rt::meets(&rt::g(n::G_THEM), &rt::b(B::set, &[crate::memory::topics::words(&[v_rest.clone()])?], &[])?)?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_OFFERS_ANOTHER), "match", &[v_rest.clone()], &[])?) {
        return Ok(v_rest.clone());
    }
    return Ok(rt::method(&crate::compose::pick(&[rt::g(n::G_LEADS), v_memory.clone(), v_text.clone()])?, "format", &[], &[("rest", v_rest.clone())])?);
}
static SIG_other_option: rt::Sig = rt::Sig { name: "other_option", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_a_whole_cut, rt::import_from(crate::compose::whole::ID, "a_whole_cut")?);
    rt::gset(n::G_topics, rt::import_from(crate::memory::ID, "topics")?);
    rt::gset(n::G_named, rt::import_from(crate::memory::ID, "named")?);
    rt::gset(n::G_repeat, rt::import_from(crate::memory::ID, "repeat")?);
    rt::gset(n::G_OPTION_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 11))?], &[])?);
    rt::gset(n::G_CONTINUATION_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 12))?], &[])?);
    rt::gset(n::G_SWAP_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 13))?], &[])?);
    rt::gset(n::G_ASK, rt::bit_or(&rt::bit_or(&rt::bit_or(&rt::bit_or(&rt::g_checked(crate::memory::repeat::n::G_ASK, "ASK")?, &rt::g_checked(crate::memory::repeat::n::G_FILLER, "FILLER")?)?, &rt::g_checked(n::G_OPTION_WORDS, "OPTION_WORDS")?)?, &rt::g_checked(n::G_CONTINUATION_WORDS, "CONTINUATION_WORDS")?)?, &rt::g_checked(n::G_SWAP_WORDS, "SWAP_WORDS")?)?);
    rt::gset(n::G_THE_MISSING_PART, rt::b(B::frozenset, &[rt::split(rt::k(K + 14))?], &[])?);
    rt::gset(n::G_A_MISSING_PART, rt::pattern(rt::k(K + 15), &V::Int(2))?);
    rt::gset(n::G_SOFT_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 16))?], &[])?);
    rt::gset(n::G_ASK, rt::bit_or(&rt::bit_or(&rt::g_checked(n::G_ASK, "ASK")?, &rt::g_checked(n::G_THE_MISSING_PART, "THE_MISSING_PART")?)?, &rt::g_checked(n::G_SOFT_FILLER, "SOFT_FILLER")?)?);
    rt::gset(n::G_OTHER_OPTION, rt::pattern(rt::k(K + 17), &V::Int(2))?);
    rt::gset(n::G_AN_OPTION, rt::pattern(rt::k(K + 18), &V::Int(2))?);
    rt::gset(n::G_CARRY_ON, rt::pattern(rt::k(K + 19), &V::Int(2))?);
    rt::gset(n::G_LEAD_IN, rt::pattern(rt::k(K + 20), &V::Int(2))?);
    rt::gset(n::G_ANSWER_MODULES, rt::k(K + 21).clone());
    rt::gset(n::G_HEDGE, rt::g_checked(crate::memory::repeat::n::G_HEDGE, "HEDGE")?);
    rt::gset(n::G_STOCK, rt::pattern(rt::k(K + 22), &V::Int(2))?);
    rt::gset(n::G_SENTENCE, rt::pattern(rt::k(K + 23 /* (?<=[.!?])\\s+ */), &V::Int(0))?);
    rt::gset(n::G_QUOTE_MARKS, rt::k(K + 24 /* \"“” */).clone());
    rt::gset(n::G_FRAME, rt::pattern(rt::k(K + 25), &V::Int(2))?);
    rt::gset(n::G_LEADS, rt::k(K + 26).clone());
    rt::gset(n::G_DO_THIS, rt::pattern(rt::k(K + 27), &V::Int(2))?);
    rt::gset(n::G_A_COMMENT, rt::pattern(rt::k(K + 28), &V::Int(2))?);
    rt::gset(n::G_OFFERS_ANOTHER, rt::pattern(rt::k(K + 29), &V::Int(2))?);
    rt::gset(n::G_LENGTH_IDIOM, rt::pattern(rt::k(K + 30 /* \\b(?:from\\s+)?start\\s+to\\s+finish\\b */), &V::Int(2))?);
    rt::gset(n::G_ABOUT_ANOTHER, rt::pattern(rt::k(K + 31), &V::Int(2))?);
    rt::gset(n::G_A_PERSON, rt::pattern(rt::k(K + 32), &V::Int(2))?);
    rt::gset(n::G_THEM, rt::b(B::frozenset, &[rt::split(rt::k(K + 33))?], &[])?);
    rt::gset(n::G_FILING, rt::pattern(rt::k(K + 34), &V::Int(2))?);
    rt::gset(n::G_RULED_OUT, rt::pattern(rt::k(K + 35), &V::Int(2))?);
    rt::gset(n::G_NOT_A_THING, rt::bit_or(&rt::bit_or(&rt::bit_or(&rt::g_checked(crate::memory::topics::n::G_STOPWORDS, "STOPWORDS")?, &rt::g_checked(crate::memory::repeat::n::G_ASK, "ASK")?)?, &rt::g_checked(crate::memory::repeat::n::G_FILLER, "FILLER")?)?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 36))?], &[])?)?);
    rt::gset(n::G_A_CONDITION, rt::pattern(rt::k(K + 37), &V::Int(2))?);
    rt::gset(n::G_LOOK_BACK, V::Int(3));
    rt::gset(n::G_MOST, V::Int(220));
    rt::gset(n::G_LEAST, V::Int(25));
    rt::gset(n::G_names_nothing, rt::def(&SIG_names_nothing, vec![], self::names_nothing));
    rt::gset(n::G_ruled_out_words, rt::def(&SIG_ruled_out_words, vec![], self::ruled_out_words));
    rt::gset(n::G__names_one, rt::def(&SIG__names_one, vec![], self::_names_one));
    rt::gset(n::G__the_turn_to_lean_on, rt::def(&SIG__the_turn_to_lean_on, vec![V::Undef, V::None], self::_the_turn_to_lean_on));
    rt::gset(n::G_split_sentences, rt::def(&SIG_split_sentences, vec![], self::split_sentences));
    rt::gset(n::G__sentences, rt::def(&SIG__sentences, vec![], self::_sentences));
    rt::gset(n::G__said_before, rt::def(&SIG__said_before, vec![V::Undef, V::Undef, V::None], self::_said_before));
    rt::gset(n::G__cut, rt::def(&SIG__cut, vec![], self::_cut));
    rt::gset(n::G_A_PROFESSIONAL, rt::pattern(rt::k(K + 38), &V::Int(2))?);
    rt::gset(n::G_FRAME_WORDS, rt::pattern(rt::k(K + 39), &V::Int(2))?);
    rt::gset(n::G_URGENT_LINE, rt::pattern(rt::k(K + 40 /* \\b(?:ring|call|phone)\\s+(?:111|999|911|112|nhs 24)\\b */), &V::Int(2))?);
    rt::gset(n::G__a_caveat_about_getting_help, rt::def(&SIG__a_caveat_about_getting_help, vec![], self::_a_caveat_about_getting_help));
    rt::gset(n::G_is_a_step, rt::def(&SIG_is_a_step, vec![], self::is_a_step));
    rt::gset(n::G__the_rest, rt::def(&SIG__the_rest, vec![V::Undef, V::Undef, rt::k(K + 41).clone(), V::None], self::_the_rest));
    rt::gset(n::G_other_option, rt::def(&SIG_other_option, vec![], self::other_option));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
