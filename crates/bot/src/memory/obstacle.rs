//! Generated from `bot/memory/obstacle.py` by tools/py2rs.py.
//!
//! A stated dislike of the thing the last answer leaned on.
//!
//! "i want to lose weight" gets the plan, and the next line is "i hate exercise". Nothing answers
//! it, so the composer echoes the person's own words back ("Got it - you hate exercise"), which is a
//! receipt for a sentence rather than a reply to it, and it ends the conversation: the person has
//! just said what does not fit, and the bot has said nothing about it.
//!
//! What a friend does with "i hate exercise" is leave it out and say which part of the plan still
//! holds: "Fair enough - this part doesn't need exercise: Fill up on protein and fibre first...". The
//! step is the one they were already given, so it is honest without any new knowledge, and it answers
//! the objection instead of filing it.
//!
//! The rule is narrow on purpose:
//! * the line has to be nothing but a stated dislike or a lack of a thing ("i hate exercise", "i
//!   cant stand the gym", "i dont like cooking"): `ack.only_a_dislike` is the same reading the
//!   composer uses to keep a dislike from being read as a bad day, so "i hate my boss shouting at me"
//!   and "i hate my job" stay the composer's;
//! * the answer being objected to has to be a knowledge answer with a step in it, and it has to be
//!   about the same thing the chat is still on, so a line that changes the subject ("how do i fix the
//!   tap" then "i hate exercise") is left alone;
//! * a step that itself names the thing they dislike is not handed back as the thing to do - the
//!   answer is searched for the first step that does not need it, and when every step needs it the
//!   line is left to the composer;
//! * the step is not said a third time: what has already come back once comes back in its first
//!   clause or not at all.
//!
//! The same answer is on the screen for a refusal of the move rather than a dislike of a thing:
//! "theres a mouse in my kitchen" gets the way in, the traps and the poison, and "i dont want to
//! kill it" was met with the floor ("Got it. Is there anything you'd like a hand with?") - a line
//! that would fit any message, one turn after being told how. What a friend does with that is not
//! argue for the trap: it is to say that the move is not owed at all, and hand over the part of the
//! answer that never needed it ("You don't have to kill it: Find the way in first: ... block those
//! with wire wool and filler"). No new knowledge goes into it - the part handed over is a sentence of
//! the answer already given, so it is honest by construction.
//!
//! That reading is narrower than it looks. The refused move has to be one of a short list of words a
//! knowledge answer actually prescribes (`kill`, `trap`, `poison`, `bait`, `take`), together with the
//! words the answer uses for the same move (`THE_SAME_MOVE`), and the answer has to contain one of
//! them: "i dont want to upset her" and "i dont want to make it a big thing" name nothing the answer
//! prescribes, so those lines keep the composer's reply. The step handed over has to contain none of
//! the family at all, or the reply would hand back the very thing they refused.
//!
//! A refusal names its move either as a doing ("i dont want to kill it", "i dont want to take pills")
//! or as the thing itself ("i dont want pellets", "i dont want medication"), and the lead is written
//! for the one it is: a noun put where a doing goes reads as "You don't have to pellets".

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 342;
const K: u32 = 59764;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 27216;
    pub const G_understand: u32 = 27217;
    pub const G_ack: u32 = 27218;
    pub const G_detail: u32 = 27219;
    pub const G_repeat: u32 = 27220;
    pub const G_topics: u32 = 27221;
    pub const G_DISLIKE: u32 = 27222;
    pub const G_NOT_A_THING: u32 = 27223;
    pub const G_MOST_WORDS: u32 = 27224;
    pub const G_STEP_WORDS: u32 = 27225;
    pub const G_SHORTER: u32 = 27226;
    pub const G_LEADS: u32 = 27227;
    pub const G_CANNOT_USE_ASKS: u32 = 27228;
    pub const G_REFUSAL: u32 = 27229;
    pub const G__TREATMENT: u32 = 27230;
    pub const G__MEDICINE: u32 = 27231;
    pub const G_THE_SAME_MOVE: u32 = 27232;
    pub const G_REFUSAL_LEADS: u32 = 27233;
    pub const G_LEAD_ORDERS: u32 = 27234;
    pub const G_STEP_ORDERS: u32 = 27235;
    pub const G_NOTHING_TO_DO_LEADS: u32 = 27236;
    pub const G_REFUSAL_THING_LEADS: u32 = 27237;
    pub const G_NOTHING_THING_LEADS: u32 = 27238;
    pub const G_THE_NOUN: u32 = 27239;
    pub const G_FRAME_WORDS: u32 = 27240;
    pub const G_REFUSAL_WORDS: u32 = 27241;
    pub const G_STOP: u32 = 27242;
    pub const G__flat: u32 = 27243;
    pub const G__words: u32 = 27244;
    pub const G_the_thing: u32 = 27245;
    pub const G_UNABLE_VERB: u32 = 27246;
    pub const G_CANNOT_USE: u32 = 27247;
    pub const G_NOT_A_LIMIT: u32 = 27248;
    pub const G_the_thing_they_cannot_use: u32 = 27249;
    pub const G_the_move: u32 = 27250;
    pub const G__the_family: u32 = 27251;
    pub const G__has_family: u32 = 27252;
    pub const G__carries_a_move: u32 = 27253;
    pub const G__ANY_MOVE: u32 = 27254;
    pub const G_A_DOING: u32 = 27255;
    pub const G_REFUSED_VERBS: u32 = 27256;
    pub const G_PREPOSITIONS: u32 = 27257;
    pub const G_FRAME: u32 = 27258;
    pub const G__opens_on_a_verb: u32 = 27259;
    pub const G__the_noun: u32 = 27260;
    pub const G__a_list_under_a_frame: u32 = 27261;
    pub const G__a_doing: u32 = 27262;
    pub const G__a_whole_step: u32 = 27263;
    pub const G_a_move_refused: u32 = 27264;
    pub const G_FRAME_BREAK: u32 = 27265;
    pub const G__under_its_frame: u32 = 27266;
    pub const G__the_frame: u32 = 27267;
    pub const G__steps: u32 = 27268;
    pub const G__needs_it: u32 = 27269;
    pub const G__leans_on_it: u32 = 27270;
    pub const G__before_this_turn: u32 = 27271;
    pub const G__the_reply_for: u32 = 27272;
    pub const G_answer_for: u32 = 27273;
    pub const G_answer_for_a_thing_they_cannot_use: u32 = 27274;
}


pub fn _flat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?);
}
static SIG__flat: rt::Sig = rt::Sig { name: "_flat", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::b(B::re_findall, &[rt::k(K + 2 /* [a-z']+ */).clone(), rt::lower(&self::_flat(&[v_text.clone()])?)?], &[])?);
}
static SIG__words: rt::Sig = rt::Sig { name: "_words", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The thing the person has just said they cannot stand, or None.
///
/// None means the line is not a stated dislike on its own: a question, a longer sentence about
/// someone's behaviour, or a dislike of "it", which is about what was already said.
pub fn the_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_found = V::Undef;
    let mut v_thing = V::Undef;
    v_said = self::_flat(&[v_text.clone()])?;
    if (!rt::truthy(&v_said) || rt::contains(&v_said, rt::k(K + 3 /* ? */))? || rt::gt(&V::int(rt::len(&rt::split(&v_said)?)?), &rt::g(n::G_MOST_WORDS))?) {
        return Ok(V::None);
    }
    if !rt::truthy(&crate::memory::ack::only_a_dislike(&[v_said.clone(), V::None])?) {
        return Ok(V::None);
    }
    'l3: for x2 in rt::iter(&rt::g(n::G_DISLIKE))? {
        v_pattern = x2;
        v_found = rt::method(&v_pattern, "match", &[v_said.clone()], &[])?;
        if !rt::truthy(&v_found) {
            continue 'l3;
        }
        v_thing = rt::method(&rt::method(&v_found, "group", &[rt::k(K + 4 /* thing */).clone()], &[])?, "strip", &[rt::k(K + 5 /*  .!,;: */).clone()], &[])?;
        if (!rt::truthy(&v_thing) || rt::contains(&rt::g(n::G_NOT_A_THING), &rt::lower(&v_thing)?)?) {
            return Ok(V::None);
        }
        return Ok(v_thing.clone());
    }
    return Ok(V::None);
}
static SIG_the_thing: rt::Sig = rt::Sig { name: "the_thing", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The thing the person has just said they cannot do or have not got, or None.
///
/// "i cant do gyms" after the plan for losing a stone is the same shape as "i hate exercise": one
/// part of the plan is out - except that nothing in it can be handed back without the thing, so
/// the answer has to ask what is left. The line has to be short and to name the thing itself, so
/// "i cant do it" and "i cant believe it" are not this.
pub fn the_thing_they_cannot_use(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_found = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_core = V::Undef;
    v_said = self::_flat(&[v_text.clone()])?;
    if (!rt::truthy(&v_said) || rt::contains(&v_said, rt::k(K + 3 /* ? */))? || rt::gt(&V::int(rt::len(&rt::split(&v_said)?)?), &rt::g(n::G_MOST_WORDS))?) {
        return Ok(V::None);
    }
    'l5: for x4 in rt::iter(&rt::g(n::G_CANNOT_USE))? {
        v_pattern = x4;
        v_found = rt::method(&v_pattern, "match", &[v_said.clone()], &[])?;
        if !rt::truthy(&v_found) {
            continue 'l5;
        }
        v_thing = rt::method(&rt::method(&v_found, "group", &[rt::k(K + 4 /* thing */).clone()], &[])?, "strip", &[rt::k(K + 5 /*  .!,;: */).clone()], &[])?;
        v_core = rt::join(rt::k(K + 0 /*   */), { let mut l6: Vec<V> = Vec::new();
        for x7 in rt::iter(&self::_words(&[v_thing.clone()])?)? {
        let v_word = x7;
        if !!rt::contains(&rt::g(n::G_STOP), &v_word)? { continue; }
        l6.push(v_word.clone());
        }
l6 })?;
        if (!rt::truthy(&v_thing) || !rt::truthy(&v_core) || rt::contains(&rt::g(n::G_NOT_A_THING), &v_core)? || rt::contains(&rt::g(n::G_NOT_A_LIMIT), &v_core)?) {
            return Ok(V::None);
        }
        if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 6 /* \\b(?:because|since|as|though|although|but|unless|if|when)\\b */).clone(), rt::lower(&v_thing)?], &[])?) {
            return Ok(V::None);
        }
        return Ok(v_thing.clone());
    }
    return Ok(V::None);
}
static SIG_the_thing_they_cannot_use: rt::Sig = rt::Sig { name: "the_thing_they_cannot_use", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The move the person has just refused, in their own words, or None.
///
/// None means the line is not a refusal of a move on its own: a question, a longer sentence, or a
/// "i dont want to" about something other than a thing to do ("i dont want a row").
pub fn the_move(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_found = V::Undef;
    let mut v_move = V::Undef;
    let mut v_family = V::Undef;
    v_said = self::_flat(&[v_text.clone()])?;
    if (!rt::truthy(&v_said) || rt::contains(&v_said, rt::k(K + 3 /* ? */))? || rt::gt(&V::int(rt::len(&rt::split(&v_said)?)?), &rt::g(n::G_MOST_WORDS))?) {
        return Ok(V::None);
    }
    'l9: for x8 in rt::iter(&rt::g(n::G_REFUSAL))? {
        v_pattern = x8;
        v_found = rt::method(&v_pattern, "match", &[v_said.clone()], &[])?;
        if !rt::truthy(&v_found) {
            continue 'l9;
        }
        v_move = rt::method(&rt::method(&v_found, "group", &[rt::k(K + 7 /* move */).clone()], &[])?, "strip", &[rt::k(K + 5 /*  .!,;: */).clone()], &[])?;
        v_move = rt::b(B::re_sub, &[rt::k(K + 8 /* ^(?:be\\s+|have\\s+to\\s+|keep\\s+) */).clone(), rt::k(K + 1 /*  */).clone(), v_move.clone()], &[])?;
        v_move = rt::b(B::re_sub, &[rt::k(K + 9).clone(), rt::k(K + 1 /*  */).clone(), v_move.clone()], &[("flags", V::Int(2))])?;
        if !rt::truthy(&v_move) {
            return Ok(V::None);
        }
        v_family = self::_the_family(&[v_move.clone()])?;
        if !rt::truthy(&v_family) {
            return Ok(V::None);
        }
        return Ok(v_move.clone());
    }
    return Ok(V::None);
}
static SIG_the_move: rt::Sig = rt::Sig { name: "the_move", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The words the answer uses for the move the person has refused, or ().
///
/// The key is the first word of the move that a knowledge answer prescribes, read by its stem so
/// "chemicals" and "pellets" are the words they are: "i dont want to use chemicals" is a refusal
/// of the chemicals, not of using.
pub fn _the_family(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_move = a[0].clone();
    let mut v_word = V::Undef;
    let mut v_key = V::Undef;
    let mut v_family = V::Undef;
    'l11: for x10 in rt::iter(&self::_words(&[v_move.clone()])?)? {
        v_word = x10;
        if rt::contains(&rt::g(n::G_STOP), &v_word)? {
            continue 'l11;
        }
        'l13: for x12 in rt::iter(&rt::method(&rt::g(n::G_THE_SAME_MOVE), "items", &[], &[])?)? {
            let w14 = x12;
            let u14 = rt::unpack(&w14, 2)?;
            v_key = u14[0].clone();
            v_family = u14[1].clone();
            if rt::truthy(&rt::method(&v_word, "startswith", &[v_key.clone()], &[])?) {
                return Ok(rt::b(B::tuple, &[v_family.clone()], &[])?);
            }
        }
    }
    return Ok(rt::k(K + 10).clone());
}
static SIG__the_family: rt::Sig = rt::Sig { name: "_the_family", params: &["move"], positional: 1, vararg: false, kwarg: false };

/// Whether any of these words is one the answer uses for the move (or a form of one).
pub fn _has_family(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_family = a[1].clone();
    let mut v_word = V::Undef;
    let mut v_stem = V::Undef;
    'l16: for x15 in rt::iter(&v_words)? {
        v_word = x15;
        'l18: for x17 in rt::iter(&v_family)? {
            v_stem = x17;
            if rt::truthy(&rt::method(&v_word, "startswith", &[v_stem.clone()], &[])?) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__has_family: rt::Sig = rt::Sig { name: "_has_family", params: &["words", "family"], positional: 2, vararg: false, kwarg: false };

/// Whether this sentence names the move, by a word of the family or by a name of two words.
pub fn _carries_a_move(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_family = a[1].clone();
    let mut v_said = V::Undef;
    if rt::truthy(&self::_has_family(&[self::_words(&[v_sentence.clone()])?, v_family.clone()])?) {
        return Ok(V::Bool(true));
    }
    v_said = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::b(B::re_sub, &[rt::k(K + 11 /* [^a-z0-9]+ */).clone(), rt::k(K + 0 /*   */).clone(), rt::lower(&self::_flat(&[v_sentence.clone()])?)?], &[])?)?, rt::k(K + 0 /*   */))?;
    return Ok(V::Bool({ let mut r19 = false;
    'g19: for x20 in rt::iter(&v_family)? {
    let v_stem = x20;
    if !rt::contains(&v_stem, rt::k(K + 0 /*   */))? { continue; }
    if rt::contains(&v_said, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_stem)?, rt::k(K + 0 /*   */))?)? { r19 = true; break 'g19; }
    }
r19 }));
}
static SIG__carries_a_move: rt::Sig = rt::Sig { name: "_carries_a_move", params: &["sentence", "family"], positional: 2, vararg: false, kwarg: false };

/// True when the refusal names the doing ("kill it", "spray anything"), not the thing.
///
/// One word is a thing: "i dont want pellets" and "i dont want poison" both name the substance. A
/// second word that is a preposition leaves the first one a thing too ("poison in the house"),
/// while an object after it makes it the doing ("poison it", "spray chemicals about"). Without the
/// second half of this, "i dont want to spray anything" - a deck row - was read as a noun and the
/// lead became "You don't have to start with the spray anything".
pub fn _opens_on_a_verb(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_move = a[0].clone();
    let mut v_words = V::Undef;
    v_words = self::_words(&[v_move.clone()])?;
    if (rt::lt(&V::int(rt::len(&v_words)?), &V::Int(2))? || !rt::contains(&rt::g(n::G_REFUSED_VERBS), &rt::index(&v_words, &V::Int(0))?)?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::contains(&rt::g(n::G_PREPOSITIONS), &rt::index(&v_words, &V::Int(1))?)?));
}
static SIG__opens_on_a_verb: rt::Sig = rt::Sig { name: "_opens_on_a_verb", params: &["move"], positional: 1, vararg: false, kwarg: false };

/// The move as a bare noun: "the pellets" and "pellets at all" are both "pellets".
pub fn _the_noun(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_move = a[0].clone();
    return Ok(rt::method(&rt::method(&rt::g(n::G_THE_NOUN), "sub", &[rt::k(K + 1 /*  */).clone(), self::_flat(&[v_move.clone()])?], &[])?, "strip", &[rt::k(K + 5 /*  .!,;: */).clone()], &[])?);
}
static SIG__the_noun: rt::Sig = rt::Sig { name: "_the_noun", params: &["move"], positional: 1, vararg: false, kwarg: false };

/// True when the sentence is a framed list of dos: "The things that work: ..., ..., and ...".
pub fn _a_list_under_a_frame(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_one = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_tail = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o21 = v_one.clone(); if rt::truthy(&o21) { o21 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    if (rt::contains(&v_said, rt::k(K + 3 /* ? */))? || !rt::truthy(&rt::method(&rt::g(n::G_FRAME), "match", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    v_tail = rt::index(&rt::method(&v_said, "split", &[rt::k(K + 12 /* : */).clone(), V::Int(1)], &[])?, &V::Int(1))?;
    return Ok(V::Bool(rt::ge(&rt::method(&v_tail, "count", &[rt::k(K + 13 /* , */).clone()], &[])?, &V::Int(2))?));
}
static SIG__a_list_under_a_frame: rt::Sig = rt::Sig { name: "_a_list_under_a_frame", params: &["one"], positional: 1, vararg: false, kwarg: false };

/// True when the sentence tells the person to do something, rather than saying what a thing is.
///
/// `detail._a_step` answers the same question for a sentence it can read as one move, but it
/// stands aside on a long one and on a list: "Empty the wardrobe, wash or dry-clean everything
/// woollen, then vacuum the drawer ..." is 46 words and is one instruction, and it is exactly the
/// sentence a person who will not use chemicals needs. The first word is the reliable part - a
/// reason opens on its subject ("Waking in the night is normal", "Brown tips are usually dry
/// air"), and a move opens on its verb.
pub fn _a_doing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_one = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_first = V::Undef;
    if rt::truthy(&crate::memory::detail::_a_step(&[v_one.clone(), V::Bool(false)])?) {
        return Ok(V::Bool(true));
    }
    v_words = rt::split(&rt::str(&{ let o22 = v_one.clone(); if rt::truthy(&o22) { o22 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(false));
    }
    v_first = rt::lower(&rt::method(&rt::index(&v_words, &V::Int(0))?, "strip", &[rt::k(K + 14 /* ,;:.-—–'\" */).clone()], &[])?)?;
    if rt::contains(&rt::g(n::G_A_DOING), &v_first)? {
        return Ok(V::Bool(true));
    }
    return Ok(self::_a_list_under_a_frame(&[v_one.clone()])?);
}
static SIG__a_doing: rt::Sig = rt::Sig { name: "_a_doing", params: &["one"], positional: 1, vararg: false, kwarg: false };

/// The sentence as one move, capped at `REFUSAL_WORDS` words at a clause boundary.
///
/// The punctuation is kept as the answer wrote it: "Find the way in first: mice follow pipes and
/// cables" is a frame and its content, and joined with a comma it reads as two instructions in a
/// row.
pub fn _a_whole_step(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_cut = V::Undef;
    let mut v_piece = V::Undef;
    let mut v_trial = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o23 = v_sentence.clone(); if rt::truthy(&o23) { o23 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if rt::le(&V::int(rt::len(&rt::split(&v_said)?)?), &rt::g(n::G_REFUSAL_WORDS))? {
        return Ok(if rt::truthy(&rt::method(&v_said, "endswith", &[rt::k(K + 15 /* . */).clone()], &[])?) { v_said.clone() } else { rt::add(&v_said, rt::k(K + 15 /* . */))? });
    }
    v_cut = rt::k(K + 1 /*  */).clone();
    'l25: for x24 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 16 /* (?<=[,;:])\\s+ */).clone(), v_said.clone()], &[])?)? {
        v_piece = x24;
        v_trial = rt::strip(&rt::add(&rt::add(&v_cut, rt::k(K + 0 /*   */))?, &v_piece)?)?;
        if (rt::truthy(&v_cut) && rt::gt(&V::int(rt::len(&rt::split(&v_trial)?)?), &rt::g(n::G_REFUSAL_WORDS))?) {
            break 'l25;
        }
        v_cut = v_trial.clone();
    }
    if rt::gt(&V::int(rt::len(&rt::split(&v_cut)?)?), &rt::g(n::G_REFUSAL_WORDS))? {
        v_cut = rt::method(rt::k(K + 0 /*   */), "join", &[rt::slice(&rt::split(&v_cut)?, &V::None, &rt::g(n::G_REFUSAL_WORDS), &V::None)?], &[])?;
    }
    v_cut = rt::method(&v_cut, "strip", &[rt::k(K + 17 /*  ,;:- */).clone()], &[])?;
    return Ok(if rt::truthy(&v_cut) { rt::add(&v_cut, rt::k(K + 15 /* . */))? } else { rt::k(K + 1 /*  */).clone() });
}
static SIG__a_whole_step: rt::Sig = rt::Sig { name: "_a_whole_step", params: &["sentence"], positional: 1, vararg: false, kwarg: false };

/// The reply for a refusal of the move the last answer gave, or None.
///
/// Only called once the composer's reply for the turn is a receipt or the floor, so a line the
/// composer has an answer for keeps it (bot/modules/greeting.py).
pub fn a_move_refused(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_move = V::Undef;
    let mut v_family = V::Undef;
    let mut v_about = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_only_the_move = V::Undef;
    let mut v_back = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_said = V::Undef;
    let mut v_there = V::Undef;
    let mut v_gives_it = V::Undef;
    let mut v_step = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_one = V::Undef;
    let mut v_piece = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_said_move = V::Undef;
    let mut v_reply = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_move = self::the_move(&[v_text.clone()])?;
    if !rt::truthy(&v_move) {
        return Ok(V::None);
    }
    v_family = self::_the_family(&[v_move.clone()])?;
    if !rt::truthy(&v_family) {
        return Ok(V::None);
    }
    v_about = rt::get(&{ let o27 = crate::understanding::understand(&[self::_flat(&[v_text.clone()])?, V::dict(rt::Dict::default())])?; if rt::truthy(&o27) { o27 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 18 /* topic_own */))?;
    v_mine = rt::b(B::set, &[self::_words(&[v_move.clone()])?], &[])?;
    v_only_the_move = V::Bool(!rt::truthy(&V::list({ let mut l29: Vec<V> = Vec::new();
    for x30 in rt::iter(&self::_words(&[v_text.clone()])?)? {
    let v_w = x30;
    if !(!rt::contains(&v_mine, &v_w)? && !rt::contains(&rt::g(n::G_FRAME_WORDS), &v_w)?) { continue; }
    l29.push(v_w.clone());
    }
l29 })));
    'l32: for x31 in rt::iter(&crate::memory::repeat::_recent_answers(&[self::_before_this_turn(&[v_memory.clone(), v_text.clone()])?])?)? {
        let w33 = x31;
        let u33 = rt::unpack(&w33, 3)?;
        v_back = u33[0].clone();
        v_asked = u33[1].clone();
        v_said = u33[2].clone();
        if rt::gt(&v_back, &V::Int(2))? {
            continue 'l32;
        }
        if (rt::gt(&v_back, &V::Int(1))? && !rt::truthy(&crate::memory::repeat::_about_the_same_thing(&[v_asked.clone(), v_said.clone(), v_memory.clone()])?)) {
            continue 'l32;
        }
        v_there = rt::get(&{ let o35 = crate::understanding::understand(&[self::_flat(&[v_asked.clone()])?, V::dict(rt::Dict::default())])?; if rt::truthy(&o35) { o35 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 18 /* topic_own */))?;
        if (rt::truthy(&v_about) && rt::truthy(&v_there) && !rt::eq(&v_about, &v_there) && !rt::truthy(&v_only_the_move)) {
            continue 'l32;
        }
        v_gives_it = self::_carries_a_move(&[v_said.clone(), v_family.clone()])?;
        v_step = rt::k(K + 1 /*  */).clone();
        v_sentence = rt::k(K + 1 /*  */).clone();
        'l38: for x37 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 19 /* (?<=[.!?])\\s+ */).clone(), self::_flat(&[v_said.clone()])?], &[])?)? {
            v_one = x37;
            if rt::truthy(&self::_carries_a_move(&[v_one.clone(), v_family.clone()])?) {
                continue 'l38;
            }
            if (!rt::truthy(&v_gives_it) && rt::truthy(&self::_carries_a_move(&[v_one.clone(), rt::g(n::G__ANY_MOVE)])?)) {
                continue 'l38;
            }
            v_piece = self::_a_whole_step(&[v_one.clone()])?;
            if !rt::truthy(&v_piece) {
                continue 'l38;
            }
            if !rt::truthy(&self::_a_doing(&[v_one.clone()])?) {
                continue 'l38;
            }
            let p39_0 = v_piece.clone();
            let p39_1 = v_one.clone();
            v_step = p39_0;
            v_sentence = p39_1;
            break 'l38;
        }
        if !rt::truthy(&v_step) {
            continue 'l32;
        }
        if rt::truthy(&crate::memory::repeat::_already_repeated(&[v_step.clone(), v_memory.clone()])?) {
            v_step = crate::memory::detail::_first_clause(&[v_step.clone()])?;
            if (!rt::truthy(&v_step) || rt::truthy(&crate::memory::repeat::_already_repeated(&[v_step.clone(), v_memory.clone()])?)) {
                return Ok(V::None);
            }
        }
        v_pool = if rt::truthy(&v_gives_it) { rt::g(n::G_REFUSAL_LEADS) } else { rt::g(n::G_NOTHING_TO_DO_LEADS) };
        v_said_move = v_move.clone();
        if !rt::truthy(&self::_opens_on_a_verb(&[v_move.clone()])?) {
            v_pool = if rt::truthy(&v_gives_it) { rt::g(n::G_REFUSAL_THING_LEADS) } else { rt::g(n::G_NOTHING_THING_LEADS) };
            v_said_move = { let o40 = self::_the_noun(&[v_move.clone()])?; if rt::truthy(&o40) { o40 } else { v_move.clone() } };
        }
        if rt::truthy(&rt::method(&rt::g(n::G_STEP_ORDERS), "match", &[v_step.clone()], &[])?) {
            v_pool = { let o41 = V::tuple({ let mut l42: Vec<V> = Vec::new();
            for x43 in rt::iter(&v_pool)? {
            let v_lead = x43;
            if !!rt::truthy(&rt::method(&rt::g(n::G_LEAD_ORDERS), "search", &[v_lead.clone()], &[])?) { continue; }
            l42.push(v_lead.clone());
            }
l42 }); if rt::truthy(&o41) { o41 } else { v_pool.clone() } };
        }
        v_reply = rt::method(&crate::compose::pick(&[v_pool.clone(), v_memory.clone(), v_text.clone()])?, "format", &[], &[("move", v_said_move.clone()), ("thing", v_said_move.clone()), ("step", v_step.clone())])?;
        if rt::truthy(&v_sentence) {
            let _ = crate::memory::repeat::_handed_back(&[v_memory.clone(), v_sentence.clone()])?;
        }
        return Ok(crate::memory::repeat::_handed_back(&[v_memory.clone(), v_reply.clone()])?);
    }
    return Ok(V::None);
}
static SIG_a_move_refused: rt::Sig = rt::Sig { name: "a_move_refused", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The move inside a framed sentence, taken from the clause after its colon or dash.
///
/// `detail._a_step` stands aside on a sentence that opens on a frame ("Change a few things you
/// can keep doing rather than going on a diet: fill half the plate with vegetables, put protein in
/// every meal ..."): it is long, and the part before the colon is not the move. The move is the
/// clause after it, and without this the weight answer had no steps at all, so
/// `i want to lose weight` / `i hate exercise` was answered "Got it - you hate exercise." - the
/// receipt this whole module exists to replace. The tail has to be a move in its own right
/// (`_a_doing`), so a frame followed by a fact is left alone: "Find the way in first: mice follow
/// pipes and cables" is not a doing under a frame, it is the why of one.
pub fn _under_its_frame(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_one = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_head = V::Undef;
    let mut v_tail = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o44 = v_one.clone(); if rt::truthy(&o44) { o44 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    v_parts = rt::method(&rt::g(n::G_FRAME_BREAK), "split", &[v_said.clone(), V::Int(1)], &[])?;
    if !rt::eq(&V::int(rt::len(&v_parts)?), &V::Int(2)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    let p45_0 = rt::strip(&rt::index(&v_parts, &V::Int(0))?)?;
    let p45_1 = rt::strip(&rt::index(&v_parts, &V::Int(1))?)?;
    v_head = p45_0;
    v_tail = p45_1;
    if (!rt::truthy(&v_head) || !rt::truthy(&v_tail) || rt::gt(&V::int(rt::len(&rt::split(&v_head)?)?), &rt::g(n::G_REFUSAL_WORDS))?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if !rt::truthy(&self::_a_doing(&[v_tail.clone()])?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(self::_a_whole_step(&[v_tail.clone()])?);
}
static SIG__under_its_frame: rt::Sig = rt::Sig { name: "_under_its_frame", params: &["one"], positional: 1, vararg: false, kwarg: false };

/// The lead-in of a framed sentence ("Change a few things you can keep doing..."), or "".
pub fn _the_frame(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_one = a[0].clone();
    let mut v_parts = V::Undef;
    v_parts = rt::method(&rt::g(n::G_FRAME_BREAK), "split", &[rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::str(&{ let o46 = v_one.clone(); if rt::truthy(&o46) { o46 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?, V::Int(1)], &[])?;
    return Ok(if rt::eq(&V::int(rt::len(&v_parts)?), &V::Int(2)) { rt::strip(&rt::index(&v_parts, &V::Int(0))?)? } else { rt::k(K + 1 /*  */).clone() });
}
static SIG__the_frame: rt::Sig = rt::Sig { name: "_the_frame", params: &["one"], positional: 1, vararg: false, kwarg: false };

/// Every instruction in the answer, in order, as (the sentence, the step, under a frame).
///
/// The third item is True when the step was cut from under the sentence's colon rather than read
/// off the sentence itself. The sentence is then still mostly unsaid - the frame is the lead-in
/// and the rest of its list has not been handed over - so `answer_for` does not count the whole
/// of it said, which is what kept `what else` from reaching the next clause of the list.
pub fn _steps(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_step = V::Undef;
    let mut v_under = V::Undef;
    v_out = V::list(vec![]);
    'l48: for x47 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 19 /* (?<=[.!?])\\s+ */).clone(), self::_flat(&[v_said.clone()])?], &[])?)? {
        v_sentence = x47;
        v_step = crate::memory::detail::_a_step(&[v_sentence.clone(), V::Bool(true)])?;
        if rt::truthy(&v_step) {
            let _ = rt::method(&v_out, "append", &[V::tuple(vec![v_sentence.clone(), v_step.clone(), V::Bool(false)])], &[])?;
            continue 'l48;
        }
        v_under = self::_under_its_frame(&[v_sentence.clone()])?;
        if rt::truthy(&v_under) {
            let _ = rt::method(&v_out, "append", &[V::tuple(vec![v_sentence.clone(), v_under.clone(), V::Bool(true)])], &[])?;
        }
    }
    return Ok(v_out.clone());
}
static SIG__steps: rt::Sig = rt::Sig { name: "_steps", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// Whether this step leans on the thing the person has just ruled out.
pub fn _needs_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_step = a[0].clone();
    let mut v_thing = a[1].clone();
    let mut v_wanted = V::Undef;
    v_wanted = rt::sub(&rt::b(B::set, &[self::_words(&[v_thing.clone()])?], &[])?, &rt::g(n::G_STOP))?;
    return Ok(V::Bool(rt::meets(&v_wanted, &rt::b(B::set, &[self::_words(&[v_step.clone()])?], &[])?)?));
}
static SIG__needs_it: rt::Sig = rt::Sig { name: "_needs_it", params: &["step", "thing"], positional: 2, vararg: false, kwarg: false };

/// Whether the answer being objected to names the thing at all.
///
/// The dislike has to be of something the last answer actually leaned on, or every grumble in a
/// chat is answered as a part of the plan: `i want to lose weight` / `i hate waiting`, `i hate
/// mondays` and `i hate people` all came back as "this works without waiting/mondays/people",
/// which is a nonsense reply to a person who was only letting off steam. A thing the answer never
/// mentions is not what they are objecting to, so that line is left to the composer.
pub fn _leans_on_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_thing = a[1].clone();
    let mut v_asked = a[2].clone();
    let mut v_wanted = V::Undef;
    let mut v_there = V::Undef;
    let mut v_mine = V::Undef;
    v_wanted = rt::sub(&rt::b(B::set, &[self::_words(&[v_thing.clone()])?], &[])?, &rt::g(n::G_STOP))?;
    if !rt::truthy(&v_wanted) {
        return Ok(V::Bool(false));
    }
    if rt::meets(&v_wanted, &rt::b(B::set, &[self::_words(&[v_said.clone()])?], &[])?)? {
        return Ok(V::Bool(true));
    }
    v_there = rt::get(&{ let o50 = crate::understanding::understand(&[self::_flat(&[v_thing.clone()])?, V::dict(rt::Dict::default())])?; if rt::truthy(&o50) { o50 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 18 /* topic_own */))?;
    v_mine = rt::get(&{ let o53 = crate::understanding::understand(&[self::_flat(&[{ let o54 = v_asked.clone(); if rt::truthy(&o54) { o54 } else { rt::k(K + 1 /*  */).clone() } }])?, V::dict(rt::Dict::default())])?; if rt::truthy(&o53) { o53 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 18 /* topic_own */))?;
    return Ok(V::Bool((rt::truthy(&v_there) && rt::truthy(&v_mine) && rt::eq(&v_there, &v_mine))));
}
static SIG__leans_on_it: rt::Sig = rt::Sig { name: "_leans_on_it", params: &["said", "thing", "asked"], positional: 3, vararg: false, kwarg: false };

/// The memory as it stood before the line being answered, when this turn is already recorded.
///
/// A module that runs after another has answered can see its own turn in the history, which
/// counts the answer it is objecting to as two turns back rather than one - and two turns back
/// has to be about the same thing the chat is still on, which by then it is not ("i want to lose
/// weight" / "i cant stand the gym" was refused for that reason). The turn being answered is the
/// one to drop, so the distance is counted in answers.
pub fn _before_this_turn(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_mine = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok({ let o57 = v_memory.clone(); if rt::truthy(&o57) { o57 } else { V::dict(rt::Dict::default()) } });
    }
    v_turns = V::list({ let mut l58: Vec<V> = Vec::new();
    for x59 in rt::iter(&{ let o60 = rt::get(&v_memory, rt::k(K + 20 /* turns */))?; if rt::truthy(&o60) { o60 } else { V::list(vec![]) } })? {
    let v_turn = x59;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l58.push(v_turn.clone());
    }
l58 });
    v_mine = self::_flat(&[v_text.clone()])?;
    'l61: loop {
        if !(rt::truthy(&v_turns) && rt::eq(&self::_flat(&[rt::str(&{ let o62 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 21 /* user */))?; if rt::truthy(&o62) { o62 } else { rt::k(K + 1 /*  */).clone() } })])?, &v_mine)) { break 'l61; }
        let _ = rt::method(&v_turns, "pop", &[], &[])?;
    }
    if rt::eq(&V::int(rt::len(&v_turns)?), &V::int(rt::len(&{ let o63 = rt::get(&v_memory, rt::k(K + 20 /* turns */))?; if rt::truthy(&o63) { o63 } else { V::list(vec![]) } })?)) {
        return Ok(v_memory.clone());
    }
    return Ok(rt::b(B::dict, &[v_memory.clone()], &[("turns", v_turns.clone())])?);
}
static SIG__before_this_turn: rt::Sig = rt::Sig { name: "_before_this_turn", params: &["memory", "text"], positional: 2, vararg: false, kwarg: false };

/// The reply for a thing the line rules out of the answer above it, or None.
pub fn _the_reply_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_thing = a[2].clone();
    let mut v_limited = a[3].clone();
    let mut v_about = V::Undef;
    let mut v_back = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_said = V::Undef;
    let mut v_there = V::Undef;
    let mut v_step = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_framed = V::Undef;
    let mut v_piece = V::Undef;
    let mut v_under = V::Undef;
    let mut v_ask = V::Undef;
    let mut v_reply = V::Undef;
    v_about = rt::get(&{ let o65 = crate::understanding::understand(&[self::_flat(&[v_text.clone()])?, V::dict(rt::Dict::default())])?; if rt::truthy(&o65) { o65 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 18 /* topic_own */))?;
    'l68: for x67 in rt::iter(&crate::memory::repeat::_recent_answers(&[self::_before_this_turn(&[v_memory.clone(), v_text.clone()])?])?)? {
        let w69 = x67;
        let u69 = rt::unpack(&w69, 3)?;
        v_back = u69[0].clone();
        v_asked = u69[1].clone();
        v_said = u69[2].clone();
        if rt::gt(&v_back, &V::Int(2))? {
            continue 'l68;
        }
        if (rt::gt(&v_back, &V::Int(1))? && !rt::truthy(&crate::memory::repeat::_about_the_same_thing(&[v_asked.clone(), v_said.clone(), v_memory.clone()])?)) {
            continue 'l68;
        }
        if !rt::truthy(&v_limited) {
            v_there = rt::get(&{ let o71 = crate::understanding::understand(&[self::_flat(&[v_asked.clone()])?, V::dict(rt::Dict::default())])?; if rt::truthy(&o71) { o71 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 18 /* topic_own */))?;
            if (rt::truthy(&v_about) && rt::truthy(&v_there) && !rt::eq(&v_about, &v_there)) {
                continue 'l68;
            }
            if !rt::truthy(&self::_leans_on_it(&[v_said.clone(), v_thing.clone(), v_asked.clone()])?) {
                continue 'l68;
            }
        }
        v_step = V::None;
        v_sentence = rt::k(K + 1 /*  */).clone();
        v_framed = V::Bool(false);
        'l74: for x73 in rt::iter(&self::_steps(&[v_said.clone()])?)? {
            let w75 = x73;
            let u75 = rt::unpack(&w75, 3)?;
            v_sentence = u75[0].clone();
            v_piece = u75[1].clone();
            v_under = u75[2].clone();
            if !rt::truthy(&self::_needs_it(&[v_piece.clone(), v_thing.clone()])?) {
                v_step = v_piece.clone();
                v_framed = v_under.clone();
                break 'l74;
            }
        }
        if !rt::truthy(&v_step) {
            if rt::truthy(&v_limited) {
                v_ask = rt::method(&crate::compose::pick(&[rt::g(n::G_CANNOT_USE_ASKS), v_memory.clone(), v_text.clone()])?, "format", &[], &[("thing", v_thing.clone()), ("bare", rt::method(&rt::g(n::G_THE_NOUN), "sub", &[rt::k(K + 1 /*  */).clone(), v_thing.clone()], &[])?)])?;
                return Ok(crate::memory::repeat::_handed_back(&[v_memory.clone(), v_ask.clone()])?);
            }
            continue 'l68;
        }
        if rt::truthy(&crate::memory::repeat::_already_repeated(&[v_step.clone(), v_memory.clone()])?) {
            v_step = crate::memory::detail::_first_clause(&[v_step.clone()])?;
            if (!rt::truthy(&v_step) || rt::truthy(&crate::memory::repeat::_already_repeated(&[v_step.clone(), v_memory.clone()])?)) {
                return Ok(V::None);
            }
        }
        if rt::gt(&V::int(rt::len(&rt::split(&v_step)?)?), &rt::g(n::G_STEP_WORDS))? {
            v_step = crate::memory::detail::_first_clause(&[v_step.clone()])?;
        }
        v_reply = rt::method(&crate::compose::pick(&[rt::g(n::G_LEADS), v_memory.clone(), v_text.clone()])?, "format", &[], &[("thing", v_thing.clone()), ("step", v_step.clone())])?;
        if rt::truthy(&v_framed) {
            let _ = crate::memory::repeat::_handed_back(&[v_memory.clone(), v_step.clone()])?;
        } else {
            if rt::truthy(&v_sentence) {
                let _ = crate::memory::repeat::_handed_back(&[v_memory.clone(), v_sentence.clone()])?;
            }
        }
        return Ok(crate::memory::repeat::_handed_back(&[v_memory.clone(), v_reply.clone()])?);
    }
    return Ok(V::None);
}
static SIG__the_reply_for: rt::Sig = rt::Sig { name: "_the_reply_for", params: &["text", "memory", "thing", "limited"], positional: 4, vararg: false, kwarg: false };

/// The reply for a stated dislike of something the last answer leaned on, or None.
pub fn answer_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_thing = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_thing = self::the_thing(&[v_text.clone()])?;
    if !rt::truthy(&v_thing) {
        return Ok(V::None);
    }
    return Ok(self::_the_reply_for(&[v_text.clone(), v_memory.clone(), v_thing.clone(), V::Bool(false)])?);
}
static SIG_answer_for: rt::Sig = rt::Sig { name: "answer_for", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The reply for a thing the person cannot use, or None.
///
/// Asked only where the composer has answered with nothing - the nod that fits any message
/// ("Thanks for telling me - I'm here if you want to dig into any of that") - because an answer
/// that adapts to a thing they have not got ("Skip the cheese: a frittata: whisk 6 eggs...")
/// already does better than any question this module could ask about it.
pub fn answer_for_a_thing_they_cannot_use(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_thing = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    v_thing = self::the_thing_they_cannot_use(&[v_text.clone()])?;
    if !rt::truthy(&v_thing) {
        return Ok(V::None);
    }
    return Ok(self::_the_reply_for(&[v_text.clone(), v_memory.clone(), v_thing.clone(), V::Bool(true)])?);
}
static SIG_answer_for_a_thing_they_cannot_use: rt::Sig = rt::Sig { name: "answer_for_a_thing_they_cannot_use", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_understand, rt::import_from(crate::understanding::ID, "understand")?);
    rt::gset(n::G_ack, rt::import_from(crate::memory::ID, "ack")?);
    rt::gset(n::G_detail, rt::import_from(crate::memory::ID, "detail")?);
    rt::gset(n::G_repeat, rt::import_from(crate::memory::ID, "repeat")?);
    rt::gset(n::G_topics, rt::import_from(crate::memory::ID, "topics")?);
    rt::gset(n::G_DISLIKE, V::tuple(vec![rt::pattern(rt::k(K + 22), &V::Int(2))?, rt::pattern(rt::k(K + 23), &V::Int(2))?, rt::pattern(rt::k(K + 24), &V::Int(2))?, rt::pattern(rt::k(K + 25), &V::Int(2))?]));
    rt::gset(n::G_NOT_A_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 26))?], &[])?);
    rt::gset(n::G_MOST_WORDS, V::Int(12));
    rt::gset(n::G_STEP_WORDS, V::Int(16));
    rt::gset(n::G_SHORTER, V::Int(10));
    rt::gset(n::G_LEADS, rt::k(K + 27).clone());
    rt::gset(n::G_CANNOT_USE_ASKS, rt::k(K + 28).clone());
    rt::gset(n::G_REFUSAL, V::tuple(vec![rt::pattern(rt::k(K + 29), &V::Int(2))?, rt::pattern(rt::k(K + 30), &V::Int(2))?, rt::pattern(rt::k(K + 31), &V::Int(2))?]));
    rt::gset(n::G__TREATMENT, rt::k(K + 32).clone());
    rt::gset(n::G__MEDICINE, rt::k(K + 33).clone());
    rt::gset(n::G_THE_SAME_MOVE, { let mut d76 = rt::Dict::default();
rt::dict_put(&mut d76, rt::k(K + 34 /* kill */).clone(), rt::k(K + 35).clone())?;
rt::dict_put(&mut d76, rt::k(K + 36 /* trap */).clone(), rt::k(K + 37).clone())?;
rt::dict_put(&mut d76, rt::k(K + 38 /* poison */).clone(), rt::add(rt::k(K + 39), &rt::g_checked(n::G__TREATMENT, "_TREATMENT")?)?)?;
rt::dict_put(&mut d76, rt::k(K + 40 /* bait */).clone(), rt::k(K + 41).clone())?;
rt::dict_put(&mut d76, rt::k(K + 42 /* chemical */).clone(), rt::add(rt::k(K + 43), &rt::g_checked(n::G__TREATMENT, "_TREATMENT")?)?)?;
rt::dict_put(&mut d76, rt::k(K + 44 /* spray */).clone(), rt::add(rt::k(K + 45), &rt::g_checked(n::G__TREATMENT, "_TREATMENT")?)?)?;
rt::dict_put(&mut d76, rt::k(K + 46 /* fogger */).clone(), rt::add(rt::k(K + 47), &rt::g_checked(n::G__TREATMENT, "_TREATMENT")?)?)?;
rt::dict_put(&mut d76, rt::k(K + 48 /* pellet */).clone(), rt::k(K + 49).clone())?;
rt::dict_put(&mut d76, rt::k(K + 50 /* pill */).clone(), rt::g_checked(n::G__MEDICINE, "_MEDICINE")?)?;
rt::dict_put(&mut d76, rt::k(K + 51 /* tablet */).clone(), rt::g_checked(n::G__MEDICINE, "_MEDICINE")?)?;
rt::dict_put(&mut d76, rt::k(K + 52 /* medicine */).clone(), rt::g_checked(n::G__MEDICINE, "_MEDICINE")?)?;
rt::dict_put(&mut d76, rt::k(K + 53 /* medication */).clone(), rt::g_checked(n::G__MEDICINE, "_MEDICINE")?)?;
rt::dict_put(&mut d76, rt::k(K + 54 /* drug */).clone(), rt::g_checked(n::G__MEDICINE, "_MEDICINE")?)?;
rt::dict_put(&mut d76, rt::k(K + 55 /* take */).clone(), rt::g_checked(n::G__MEDICINE, "_MEDICINE")?)?;
rt::dict_put(&mut d76, rt::k(K + 56 /* swallow */).clone(), rt::g_checked(n::G__MEDICINE, "_MEDICINE")?)?;
V::dict(d76) });
    rt::gset(n::G_REFUSAL_LEADS, rt::k(K + 57).clone());
    rt::gset(n::G_LEAD_ORDERS, rt::pattern(rt::k(K + 58 /* \\bthis first\\b */), &V::Int(2))?);
    rt::gset(n::G_STEP_ORDERS, rt::pattern(rt::k(K + 59 /* ^(?:first|firstly|find|start|begin|sort)\\b */), &V::Int(2))?);
    rt::gset(n::G_NOTHING_TO_DO_LEADS, rt::k(K + 60).clone());
    rt::gset(n::G_REFUSAL_THING_LEADS, rt::k(K + 61).clone());
    rt::gset(n::G_NOTHING_THING_LEADS, rt::k(K + 62).clone());
    rt::gset(n::G_THE_NOUN, rt::pattern(rt::k(K + 63), &V::Int(2))?);
    rt::gset(n::G_FRAME_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 64))?], &[])?);
    rt::gset(n::G_REFUSAL_WORDS, V::Int(60));
    rt::gset(n::G_STOP, rt::b(B::frozenset, &[rt::split(rt::k(K + 65))?], &[])?);
    rt::gset(n::G__flat, rt::def(&SIG__flat, vec![], self::_flat));
    rt::gset(n::G__words, rt::def(&SIG__words, vec![], self::_words));
    rt::gset(n::G_the_thing, rt::def(&SIG_the_thing, vec![], self::the_thing));
    rt::gset(n::G_UNABLE_VERB, rt::k(K + 66).clone());
    rt::gset(n::G_CANNOT_USE, V::tuple(vec![rt::pattern(&rt::add(&rt::add(rt::k(K + 67), &rt::g_checked(n::G_UNABLE_VERB, "UNABLE_VERB")?)?, rt::k(K + 68 /* )\\s+(?P<thing>.+)$ */))?, &V::Int(2))?, rt::pattern(rt::k(K + 69), &V::Int(2))?]));
    rt::gset(n::G_NOT_A_LIMIT, rt::b(B::frozenset, &[rt::split(rt::k(K + 70))?], &[])?);
    rt::gset(n::G_the_thing_they_cannot_use, rt::def(&SIG_the_thing_they_cannot_use, vec![], self::the_thing_they_cannot_use));
    rt::gset(n::G_the_move, rt::def(&SIG_the_move, vec![], self::the_move));
    rt::gset(n::G__the_family, rt::def(&SIG__the_family, vec![], self::_the_family));
    rt::gset(n::G__has_family, rt::def(&SIG__has_family, vec![], self::_has_family));
    rt::gset(n::G__carries_a_move, rt::def(&SIG__carries_a_move, vec![], self::_carries_a_move));
    rt::gset(n::G__ANY_MOVE, rt::b(B::tuple, &[rt::b(B::sorted, &[V::set({ let mut t77 = rt::Set::default();
    for x78 in rt::iter(&rt::method(&rt::g_checked(n::G_THE_SAME_MOVE, "THE_SAME_MOVE")?, "values", &[], &[])?)? {
    let v_family = x78;
    for x79 in rt::iter(&v_family)? {
    let v_stem = x79;
    let y77 = v_stem.clone();
    rt::set_put(&mut t77, y77)?;
    }
    }
t77 })], &[])?], &[])?);
    rt::gset(n::G_A_DOING, rt::bit_or(&rt::g_checked(crate::memory::topics::n::G_IMPERATIVE, "IMPERATIVE")?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 71))?], &[])?)?);
    rt::gset(n::G_REFUSED_VERBS, rt::bit_or(&rt::g_checked(n::G_A_DOING, "A_DOING")?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 72))?], &[])?)?);
    rt::gset(n::G_PREPOSITIONS, rt::b(B::frozenset, &[rt::split(rt::k(K + 73))?], &[])?);
    rt::gset(n::G_FRAME, rt::pattern(rt::k(K + 74), &V::Int(2))?);
    rt::gset(n::G__opens_on_a_verb, rt::def(&SIG__opens_on_a_verb, vec![], self::_opens_on_a_verb));
    rt::gset(n::G__the_noun, rt::def(&SIG__the_noun, vec![], self::_the_noun));
    rt::gset(n::G__a_list_under_a_frame, rt::def(&SIG__a_list_under_a_frame, vec![], self::_a_list_under_a_frame));
    rt::gset(n::G__a_doing, rt::def(&SIG__a_doing, vec![], self::_a_doing));
    rt::gset(n::G__a_whole_step, rt::def(&SIG__a_whole_step, vec![], self::_a_whole_step));
    rt::gset(n::G_a_move_refused, rt::def(&SIG_a_move_refused, vec![], self::a_move_refused));
    rt::gset(n::G_FRAME_BREAK, rt::pattern(rt::k(K + 75 /* \\s*(?::|\\u2014|\\u2013|--|;)\\s* */), &V::Int(0))?);
    rt::gset(n::G__under_its_frame, rt::def(&SIG__under_its_frame, vec![], self::_under_its_frame));
    rt::gset(n::G__the_frame, rt::def(&SIG__the_frame, vec![], self::_the_frame));
    rt::gset(n::G__steps, rt::def(&SIG__steps, vec![], self::_steps));
    rt::gset(n::G__needs_it, rt::def(&SIG__needs_it, vec![], self::_needs_it));
    rt::gset(n::G__leans_on_it, rt::def(&SIG__leans_on_it, vec![V::Undef, V::Undef, V::None], self::_leans_on_it));
    rt::gset(n::G__before_this_turn, rt::def(&SIG__before_this_turn, vec![], self::_before_this_turn));
    rt::gset(n::G__the_reply_for, rt::def(&SIG__the_reply_for, vec![], self::_the_reply_for));
    rt::gset(n::G_answer_for, rt::def(&SIG_answer_for, vec![], self::answer_for));
    rt::gset(n::G_answer_for_a_thing_they_cannot_use, rt::def(&SIG_answer_for_a_thing_they_cannot_use, vec![], self::answer_for_a_thing_they_cannot_use));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
