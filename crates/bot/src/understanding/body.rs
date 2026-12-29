//! Generated from `bot/understanding/body.py` by tools/py2rs.py.
//!
//! Which part of the body the line says is unwell, when the illness is the speaker's own.
//!
//! One reading for everybody: "i have a migraine" and "my throat is killing me" are the same kind
//! of line as "i have a cold", and the only thing that tells them apart is the part named. The
//! composer keeps a pool of lines per part (`ill` is the cold's), so this reading says which pool
//! the line is asking for instead of every module matching the words again.
//!
//! Three things are checked, and all are needed:
//!
//! * the part, from the words people use for it ("migraine", "sore throat", "fever", "throwing up",
//!   "chest infection");
//! * whose it is. "my son has a fever" is the child's illness and the child's advice, "she gets
//!   migraines" is hers, and only the speaker's own comes here. "My" counts only when the part
//!   itself follows it - "my head" is the speaker's, "my room temperature is 40" is a room's - and
//!   anything else needs the speaker in front of it ("i have a headache", "ive been throwing up");
//! * that it is the body and not the word: hay fever is not a fever, and "i feel sick about going
//!   to the dentist" is dread rather than a stomach.
//!
//! The reading is `None` on every line that names no part - a cold, the flu and "i feel ill" stay
//! with the plain illness pool, which is what those lines want.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 515;
const K: u32 = 73698;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 39352;
    pub const G_kinds: u32 = 39353;
    pub const G_lexicon: u32 = 39354;
    pub const G_COMMON_WORDS: u32 = 39355;
    pub const G__COLD_SIDE: u32 = 39356;
    pub const G__HOT_SIDE: u32 = 39357;
    pub const G__FILL: u32 = 39358;
    pub const G__JOIN: u32 = 39359;
    pub const G__FROM_TO: u32 = 39360;
    pub const G__ALTERNATING: u32 = 39361;
    pub const G_GOING_BOTH_WAYS: u32 = 39362;
    pub const G__CHUCK_UP: u32 = 39363;
    pub const G_PARTS: u32 = 39364;
    pub const G_AN_ABSCESS: u32 = 39365;
    pub const G_A_MOUTH_WORD: u32 = 39366;
    pub const G_A_SPREADING_SIGN: u32 = 39367;
    pub const G_ANOTHER_PART: u32 = 39368;
    pub const G_ALREADY_DEALT_WITH: u32 = 39369;
    pub const G_A_SAMPLE: u32 = 39370;
    pub const G__an_abscess_elsewhere: u32 = 39371;
    pub const G_ASKING: u32 = 39372;
    pub const G_A_LOOSE_STOOL: u32 = 39373;
    pub const G_A_THING_IS_TERRIBLE: u32 = 39374;
    pub const G_A_CHAIR_WORD: u32 = 39375;
    pub const G_A_GUT_ONLY: u32 = 39376;
    pub const G_A_POO_COLOUR: u32 = 39377;
    pub const G_PART_NOUNS_BY_LENGTH: u32 = 39378;
    pub const G__part_name: u32 = 39379;
    pub const G__part_pattern: u32 = 39380;
    pub const G__part_nouns: u32 = 39381;
    pub const G__noun: u32 = 39382;
    pub const G__one_letter_apart: u32 = 39383;
    pub const G__a_part_typed_with_one_letter_wrong: u32 = 39384;
    pub const G_A_WORD_OF_ITS_OWN: u32 = 39385;
    pub const G__a_word_rather_than_a_typo: u32 = 39386;
    pub const G__spell_the_parts: u32 = 39387;
    pub const G__the_gut_is_settled: u32 = 39388;
    pub const G_read: u32 = 39389;
    pub const G__the_speakers: u32 = 39390;
    pub const G__BEFORE_THE_COMPLAINT: u32 = 39391;
    pub const G__A_MAYBE: u32 = 39392;
    pub const G__A_NO: u32 = 39393;
    pub const G__only_the_fillers_between: u32 = 39394;
    pub const G__the_speaker_is_the_subject: u32 = 39395;
    pub const G__A_VERB_NEEDING_ITS_SUBJECT: u32 = 39396;
    pub const G_SPEAKER_ILL: u32 = 39397;
    pub const G_FILLER: u32 = 39398;
    pub const G_PLAIN_SKIP: u32 = 39399;
    pub const G_PLAIN_SKIP_WORDS: u32 = 39400;
    pub const G_PLAIN_PAIN: u32 = 39401;
    pub const G_WHEN_IT_HAPPENED: u32 = 39402;
    pub const G__A_HELPER_BEFORE: u32 = 39403;
    pub const G_PAIN_ADJECTIVE: u32 = 39404;
    pub const G_PAIN_BETWEEN: u32 = 39405;
    pub const G_PAIN_REACH: u32 = 39406;
    pub const G_POSSESSIVE: u32 = 39407;
    pub const G_PLAIN_UNWELL: u32 = 39408;
    pub const G_OFF_MAY_GO_ON: u32 = 39409;
    pub const G_PAIN_PHRASE: u32 = 39410;
    pub const G__an_unwell_word: u32 = 39411;
    pub const G__pain_after: u32 = 39412;
    pub const G__phrase_after: u32 = 39413;
    pub const G__said_about_itself: u32 = 39414;
    pub const G__the_part_word: u32 = 39415;
    pub const G__just_the_part_words: u32 = 39416;
    pub const G__just_the_part: u32 = 39417;
    pub const G__someone_else: u32 = 39418;
}


/// True when the line's abscess is not one the tooth pool should answer.
///
/// Three ways to say so. It is at another part of the body ("an abscess on my leg", "an abscess
/// on my back"); it is already dealt with ("i had an abscess drained at the hospital", "my
/// abscess burst"); or it is a mouth abscess, which is a spreading infection with its own
/// urgent answer ("a gum abscess", "a tooth abscess"), not pain to book an appointment for.
/// A line that says none of those - `i think i have an abscess` - is the tooth pool's.
pub fn _an_abscess_elsewhere(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    if !rt::truthy(&rt::method(&rt::g(n::G_AN_ABSCESS), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_A_MOUTH_WORD), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_SPREADING_SIGN), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ANOTHER_PART), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ALREADY_DEALT_WITH), "search", &[v_text.clone()], &[])?))));
}
static SIG__an_abscess_elsewhere: rt::Sig = rt::Sig { name: "_an_abscess_elsewhere", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the word is the part with one letter added, left out, or put in another's place.
pub fn _one_letter_apart(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_typed = a[0].clone();
    let mut v_spelled = a[1].clone();
    let mut v_short = V::Undef;
    let mut v_long_ = V::Undef;
    if rt::gt(&rt::b(B::abs, &[rt::sub(&V::int(rt::len(&v_typed)?), &V::int(rt::len(&v_spelled)?))?], &[])?, &V::Int(1))? {
        return Ok(V::Bool(false));
    }
    if rt::eq(&V::int(rt::len(&v_typed)?), &V::int(rt::len(&v_spelled)?)) {
        return Ok(V::Bool(rt::eq(&rt::b(B::sum, &[rt::generator({ let mut l1: Vec<V> = Vec::new();
        for x2 in rt::iter(&rt::b(B::zip, &[v_typed.clone(), v_spelled.clone()], &[])?)? {
        let u3 = rt::unpack(&x2, 2)?;
        let v_typed_at = u3[0].clone();
        let v_spelled_at = u3[1].clone();
        if !!rt::eq(&v_typed_at, &v_spelled_at) { continue; }
        l1.push(V::Int(1));
        }
l1 })], &[])?, &V::Int(1))));
    }
    let w4 = rt::b(B::sorted, &[V::tuple(vec![v_typed.clone(), v_spelled.clone()])], &[("key", V::Builtin(B::len))])?;
    let u4 = rt::unpack(&w4, 2)?;
    v_short = u4[0].clone();
    v_long_ = u4[1].clone();
    return Ok(V::Bool({ let mut r5 = false;
    'g5: for x6 in rt::iter(&rt::b(B::range, &[V::int(rt::len(&v_long_)?)], &[])?)? {
    let v_at = x6;
    if rt::eq(&rt::add(&rt::slice(&v_long_, &V::None, &v_at, &V::None)?, &rt::slice(&v_long_, &rt::add(&v_at, &V::Int(1))?, &V::None, &V::None)?)?, &v_short) { r5 = true; break 'g5; }
    }
r5 }));
}
static SIG__one_letter_apart: rt::Sig = rt::Sig { name: "_one_letter_apart", params: &["typed", "spelled"], positional: 2, vararg: false, kwarg: false };

/// The one part noun this word is a letter away from, or None when it is none or more than one.
pub fn _a_part_typed_with_one_letter_wrong(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_fits = V::Undef;
    let mut v_length = V::Undef;
    let mut v_noun = V::Undef;
    v_fits = rt::b(B::set, &[], &[])?;
    'l8: for x7 in rt::iter(&V::tuple(vec![rt::sub(&V::int(rt::len(&v_word)?), &V::Int(1))?, V::int(rt::len(&v_word)?), rt::add(&V::int(rt::len(&v_word)?), &V::Int(1))?]))? {
        v_length = x7;
        'l10: for x9 in rt::iter(&rt::method(&rt::g(n::G_PART_NOUNS_BY_LENGTH), "get", &[v_length.clone(), rt::k(K + 0).clone()], &[])?)? {
            v_noun = x9;
            if (rt::eq(&rt::index(&v_noun, &V::Int(0))?, &rt::index(&v_word, &V::Int(0))?) && rt::truthy(&self::_one_letter_apart(&[v_word.clone(), v_noun.clone()])?)) {
                let _ = rt::method(&v_fits, "add", &[v_noun.clone()], &[])?;
                if rt::gt(&V::int(rt::len(&v_fits)?), &V::Int(1))? {
                    return Ok(V::None);
                }
            }
        }
    }
    return Ok(if rt::truthy(&v_fits) { rt::method(&v_fits, "pop", &[], &[])? } else { V::None });
}
static SIG__a_part_typed_with_one_letter_wrong: rt::Sig = rt::Sig { name: "_a_part_typed_with_one_letter_wrong", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// True when the word is a word already, so it is never read as a part typed wrong.
///
/// The conditions list is imported here rather than at the top because `topics` imports this
/// module for its gut words, and the reading is only ever asked for a word the lexicon has
/// never seen, which is rare enough for the import to be free.
pub fn _a_word_rather_than_a_typo(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    if (rt::contains(&rt::g(n::G_COMMON_WORDS), &v_word)? || rt::contains(&rt::g(n::G_A_WORD_OF_ITS_OWN), &v_word)?) {
        return Ok(V::Bool(true));
    }
    let _ = rt::import_from(crate::understanding::topics::ID, "CONDITIONS")?;
    return Ok(V::Bool(rt::contains(&rt::g(crate::understanding::topics::n::G_CONDITIONS), &v_word)?));
}
static SIG__a_word_rather_than_a_typo: rt::Sig = rt::Sig { name: "_a_word_rather_than_a_typo", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The line with a part name typed one letter wrong spelled the way the tables have it.
pub fn _spell_the_parts(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_repaired = V::Undef;
    let mut v_word = V::Undef;
    let mut v_part = V::Undef;
    v_repaired = v_text.clone();
    'l12: for x11 in rt::iter(&rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 1 /* [a-z]+ */).clone(), rt::lower(&v_text)?], &[])?], &[])?)? {
        v_word = x11;
        if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(4))? || rt::truthy(&self::_a_word_rather_than_a_typo(&[v_word.clone()])?)) {
            continue 'l12;
        }
        v_part = self::_a_part_typed_with_one_letter_wrong(&[v_word.clone()])?;
        if rt::truthy(&v_part) {
            v_repaired = rt::b(B::re_sub, &[rt::rem(rt::k(K + 2 /* \\b%s\\b */), &v_word)?, v_part.clone(), v_repaired.clone()], &[])?;
        }
    }
    return Ok(v_repaired.clone());
}
static SIG__spell_the_parts: rt::Sig = rt::Sig { name: "_spell_the_parts", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True unless the only word for the gut here is "stool" and nothing else settles it.
///
/// "my stool is loose" is a chair with a loose leg as easily as a body line, and both words in
/// it are the chair's too, so the loose rule reads the line only when something in it can be
/// nothing but the gut ("loose stools for 3 days", "soft stools and stomach ache", "runny
/// stools"). A line with only the shareable words is the furniture, which is what the person
/// owning a stool in their kitchen means by it.
pub fn _the_gut_is_settled(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 3 /* [a-z']+ */).clone(), rt::lower(&v_text)?], &[])?], &[])?;
    if !rt::meets(&v_words, &rt::const_set(rt::k(K + 4), false))? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::meets(&v_words, &rt::b(B::set, &[rt::method(&rt::g(n::G_A_GUT_ONLY), "findall", &[rt::lower(&v_text)?], &[])?], &[])?)?));
}
static SIG__the_gut_is_settled: rt::Sig = rt::Sig { name: "_the_gut_is_settled", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The part of the body the speaker says is unwell, or None.
///
/// `text` is the line, lowercased and with the typed short forms spelled out.
pub fn read(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_sample = V::Undef;
    let mut v_name = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_nouns = V::Undef;
    let mut v_match = V::Undef;
    if (!rt::isa(&v_text, &[B::str]) || !rt::truthy(&rt::strip(&v_text)?)) {
        return Ok(V::None);
    }
    v_text = self::_spell_the_parts(&[rt::method(&v_text, "replace", &[rt::k(K + 5 /* | */).clone(), rt::k(K + 6 /*   */).clone()], &[])?])?;
    if (rt::truthy(&rt::method(&rt::g(n::G_A_LOOSE_STOOL), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_SAMPLE), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_POO_COLOUR), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_CHAIR_WORD), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_THING_IS_TERRIBLE), "search", &[v_text.clone()], &[])?) && !rt::truthy(&self::_someone_else(&[v_text.clone()])?) && rt::truthy(&self::_the_gut_is_settled(&[v_text.clone()])?)) {
        return Ok(rt::k(K + 7 /* stomach */).clone());
    }
    v_sample = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_SAMPLE), "search", &[v_text.clone()], &[])?));
    'l14: for x13 in rt::iter(&rt::g(n::G_PARTS))? {
        let w15 = x13;
        let u15 = rt::unpack(&w15, 3)?;
        v_name = u15[0].clone();
        v_pattern = u15[1].clone();
        v_nouns = u15[2].clone();
        if (rt::eq_str(&v_name, "teeth") && rt::truthy(&self::_an_abscess_elsewhere(&[v_text.clone()])?)) {
            continue 'l14;
        }
        if (rt::eq_str(&v_name, "stomach") && rt::truthy(&v_sample)) {
            continue 'l14;
        }
        'l17: for x16 in rt::iter(&rt::b(B::re_finditer, &[v_pattern.clone(), v_text.clone(), V::Int(2)], &[])?)? {
            v_match = x16;
            if rt::truthy(&self::_the_speakers(&[v_text.clone(), rt::method(&v_match, "end", &[], &[])?, v_nouns.clone(), rt::method(&v_match, "start", &[], &[])?])?) {
                return Ok(v_name.clone());
            }
            if (rt::truthy(&rt::method(&rt::g(n::G_ASKING), "search", &[v_text.clone()], &[])?) && !rt::truthy(&self::_someone_else(&[v_text.clone()])?)) {
                return Ok(v_name.clone());
            }
            if (rt::truthy(&self::_just_the_part(&[v_text.clone(), v_match.clone()])?) && !rt::truthy(&self::_someone_else(&[v_text.clone()])?)) {
                return Ok(v_name.clone());
            }
        }
    }
    return Ok(self::_said_about_itself(&[v_text.clone()])?);
}
static SIG_read: rt::Sig = rt::Sig { name: "read", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the words in front of the part make the illness the speaker's own.
///
/// "my head is pounding" and "i have a fever" are the speaker's. "my son has a fever" is the
/// child's, "she gets migraines" is hers, and "my room temperature is 40" is a room's: a "my"
/// only makes the part the speaker's when the part itself comes next.
///
/// `began` is where the match starts, when the caller knows it: the words between the speaker
/// and the complaint are then read too, for the complaints the person says with the verb as
/// the whole predicate ("i threw up twice", "i vomited", "i cant stop being sick").
pub fn _the_speakers(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_at = a[1].clone();
    let mut v_nouns = a[2].clone();
    let mut v_began = a[3].clone();
    let mut v_words = V::Undef;
    let mut v_owner = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_start = V::Undef;
    let mut v_tail = V::Undef;
    v_words = rt::b(B::re_findall, &[rt::k(K + 3 /* [a-z']+ */).clone(), rt::slice(&v_text, &V::None, &v_at, &V::None)?], &[])?;
    v_owner = V::None;
    'l19: for x18 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w20 = x18;
        let u20 = rt::unpack(&w20, 2)?;
        v_index = u20[0].clone();
        v_word = u20[1].clone();
        if (rt::contains(&rt::g(crate::understanding::kinds::n::G_OTHER_PEOPLE), &v_word)? || rt::eq_str(&v_word, "my")) {
            v_owner = V::tuple(vec![v_word.clone(), v_index.clone()]);
        }
    }
    if !rt::is_none(&v_owner) {
        let w21 = v_owner.clone();
        let u21 = rt::unpack(&w21, 2)?;
        v_word = u21[0].clone();
        v_index = u21[1].clone();
        if !rt::eq_str(&v_word, "my") {
            return Ok(V::Bool(false));
        }
        return Ok(V::Bool((rt::truthy(&rt::slice(&v_words, &rt::add(&v_index, &V::Int(1))?, &rt::add(&v_index, &V::Int(2))?, &V::None)?) && rt::contains(&v_nouns, &rt::index(&v_words, &rt::add(&v_index, &V::Int(1))?)?)?)));
    }
    v_start = rt::b(B::max, &[V::Int(0), rt::sub(&V::int(rt::len(&v_words)?), &V::Int(6))?], &[])?;
    'l22: loop {
        if !(rt::gt(&v_start, &V::Int(0))? && rt::contains(&rt::g(n::G__A_VERB_NEEDING_ITS_SUBJECT), &rt::index(&v_words, &v_start)?)?) { break 'l22; }
        let z23 = V::Int(1);
        rt::isub(&mut v_start, &z23)?;
    }
    v_tail = rt::method(rt::k(K + 6 /*   */), "join", &[rt::slice(&v_words, &v_start, &V::None, &V::None)?], &[])?;
    v_tail = rt::b(B::re_sub, &[rt::k(K + 10 /* \\bi'?m\\b */).clone(), rt::k(K + 11 /* i am */).clone(), v_tail.clone()], &[])?;
    v_tail = rt::b(B::re_sub, &[rt::k(K + 12 /* \\bi'?ve\\b */).clone(), rt::k(K + 13 /* i have */).clone(), v_tail.clone()], &[])?;
    v_tail = rt::b(B::re_sub, &[rt::k(K + 14 /* \\bwe'?re\\b */).clone(), rt::k(K + 15 /* we are */).clone(), v_tail.clone()], &[])?;
    v_tail = rt::b(B::re_sub, &[rt::k(K + 16 /* \\bwe'?ve\\b */).clone(), rt::k(K + 17 /* we have */).clone(), v_tail.clone()], &[])?;
    if (rt::truthy(&rt::method(&rt::g(n::G_SPEAKER_ILL), "search", &[v_tail.clone()], &[])?) || rt::truthy(&crate::understanding::kinds::_speaker_before(&[v_text.clone(), v_at.clone()])?)) {
        return Ok(V::Bool(true));
    }
    if rt::is_none(&v_began) {
        return Ok(V::Bool(false));
    }
    return Ok(self::_the_speaker_is_the_subject(&[v_words.clone(), V::int(rt::len(&rt::b(B::re_findall, &[rt::k(K + 3 /* [a-z']+ */).clone(), rt::slice(&v_text, &V::None, &v_began, &V::None)?], &[])?)?)])?);
}
static SIG__the_speakers: rt::Sig = rt::Sig { name: "_the_speakers", params: &["text", "at", "nouns", "began"], positional: 4, vararg: false, kwarg: false };

/// True when nothing but a helper, a negation or an adverb stands between speaker and part.
pub fn _only_the_fillers_between(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_between = a[0].clone();
    if (rt::truthy(&v_between) && rt::contains(&rt::g(n::G__A_MAYBE), &rt::index(&v_between, &V::Int(0))?)?) {
        if !(rt::gt(&V::int(rt::len(&v_between)?), &V::Int(1))? && rt::contains(&rt::g(n::G__A_NO), &rt::index(&v_between, &V::Int(1))?)?) {
            return Ok(V::Bool(false));
        }
        v_between = rt::slice(&v_between, &V::Int(1), &V::None, &V::None)?;
    }
    return Ok(V::Bool({ let mut r24 = true;
    'g24: for x25 in rt::iter(&v_between)? {
    let v_word = x25;
    if !rt::contains(&rt::g(n::G__BEFORE_THE_COMPLAINT), &v_word)? { r24 = false; break 'g24; }
    }
r24 }));
}
static SIG__only_the_fillers_between: rt::Sig = rt::Sig { name: "_only_the_fillers_between", params: &["between"], positional: 1, vararg: false, kwarg: false };

/// True when a first-person subject is the one the complaint is about.
///
/// "i threw up twice last night" and "i vomited" carry no helper the illness window knows, so
/// the subject was not found and the line was read as naming nobody: a person who had been
/// sick all night got the sleep pool. The first person in front of the complaint, with nothing
/// but a negation, a helper or an adverb between, is the person it happened to.
pub fn _the_speaker_is_the_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_began = a[1].clone();
    let mut v_index = V::Undef;
    'l27: for x26 in rt::iter(&rt::b(B::range, &[rt::sub(&V::int(rt::len(&v_words)?), &V::Int(1))?, V::Int(-1), V::Int(-1)], &[])?)? {
        v_index = x26;
        if !rt::contains(rt::k(K + 18), &rt::index(&v_words, &v_index)?)? {
            continue 'l27;
        }
        if rt::truthy(&self::_only_the_fillers_between(&[rt::slice(&v_words, &rt::add(&v_index, &V::Int(1))?, &v_began, &V::None)?])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_speaker_is_the_subject: rt::Sig = rt::Sig { name: "_the_speaker_is_the_subject", params: &["words", "began"], positional: 2, vararg: false, kwarg: false };

/// True when this word says the part before it is unwell, not that it is a preposition.
pub fn _an_unwell_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_at = a[1].clone();
    let mut v_word = V::Undef;
    v_word = rt::index(&v_words, &v_at)?;
    if rt::contains(&rt::g(n::G_PLAIN_PAIN), &v_word)? {
        return Ok(V::Bool(true));
    }
    if !rt::contains(&rt::g(n::G_PLAIN_UNWELL), &v_word)? {
        return Ok(V::Bool(false));
    }
    if !rt::eq_str(&v_word, "off") {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::ge(&rt::add(&v_at, &V::Int(1))?, &V::int(rt::len(&v_words)?))? || rt::contains(&rt::g(n::G_OFF_MAY_GO_ON), &rt::index(&v_words, &rt::add(&v_at, &V::Int(1))?)?)?)));
}
static SIG__an_unwell_word: rt::Sig = rt::Sig { name: "_an_unwell_word", params: &["words", "at"], positional: 2, vararg: false, kwarg: false };

/// True when the part is what the word of pain is about: "belly hurts", "throat is sore".
pub fn _pain_after(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_index = a[1].clone();
    let mut v_step = V::Undef;
    let mut v_at = V::Undef;
    'l29: for x28 in rt::iter(&rt::b(B::range, &[V::Int(1), rt::add(&rt::g(n::G_PAIN_REACH), &V::Int(1))?], &[])?)? {
        v_step = x28;
        v_at = rt::add(&v_index, &v_step)?;
        if rt::ge(&v_at, &V::int(rt::len(&v_words)?))? {
            return Ok(V::Bool(false));
        }
        if rt::truthy(&self::_an_unwell_word(&[v_words.clone(), v_at.clone()])?) {
            if (rt::eq_str(&rt::index(&v_words, &v_at)?, "off") && !(rt::gt(&v_index, &V::Int(0))? && rt::contains(&rt::g(n::G_POSSESSIVE), &rt::index(&v_words, &rt::sub(&v_index, &V::Int(1))?)?)?)) {
                break 'l29;
            }
            return Ok(V::Bool(true));
        }
        if !rt::contains(&rt::g(n::G_PAIN_BETWEEN), &rt::index(&v_words, &v_at)?)? {
            break 'l29;
        }
    }
    return Ok(self::_phrase_after(&[v_words.clone(), v_index.clone()])?);
}
static SIG__pain_after: rt::Sig = rt::Sig { name: "_pain_after", params: &["words", "index"], positional: 2, vararg: false, kwarg: false };

/// True when one of the phrases that says a part is unwell comes right after it.
pub fn _phrase_after(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_index = a[1].clone();
    let mut v_phrase = V::Undef;
    let mut v_at = V::Undef;
    let mut v_word = V::Undef;
    'l31: for x30 in rt::iter(&rt::g(n::G_PAIN_PHRASE))? {
        v_phrase = x30;
        v_at = rt::add(&v_index, &V::Int(1))?;
        let mut else33 = true;
        'l33: for x32 in rt::iter(&v_phrase)? {
            v_word = x32;
            if (rt::lt(&v_at, &V::int(rt::len(&v_words)?))? && rt::contains(&rt::g(n::G_PAIN_BETWEEN), &rt::index(&v_words, &v_at)?)?) {
                let z34 = V::Int(1);
                rt::iadd(&mut v_at, &z34)?;
            }
            if (rt::ge(&v_at, &V::int(rt::len(&v_words)?))? || !rt::eq(&rt::index(&v_words, &v_at)?, &v_word)) {
                else33 = false;
                break 'l33;
            }
            let z35 = V::Int(1);
            rt::iadd(&mut v_at, &z35)?;
        }
        if else33 {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__phrase_after: rt::Sig = rt::Sig { name: "_phrase_after", params: &["words", "index"], positional: 2, vararg: false, kwarg: false };

/// The part from a row's own noun and a word of pain beside it, or None.
///
/// Whose it is, is the same question the patterns ask: the speaker's own part is read, and a
/// part that belongs to somebody else ("my son has a bad tummy", "my husband has a sore
/// throat") is theirs. A pain word in front of the part says the part itself is unwell, so
/// the rest of that line can say anything; a part that the pain follows has to be the
/// speaker's own ("my belly hurts"), or the whole line the complaint ("belly ache").
pub fn _said_about_itself(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_words = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_name = V::Undef;
    let mut v__pattern = V::Undef;
    let mut v_nouns = V::Undef;
    let mut v_in_front = V::Undef;
    v_found = rt::b(B::list, &[rt::b(B::re_finditer, &[rt::k(K + 3 /* [a-z']+ */).clone(), v_text.clone()], &[])?], &[])?;
    v_words = V::list({ let mut l36: Vec<V> = Vec::new();
    for x37 in rt::iter(&v_found)? {
    let v_match = x37;
    l36.push(rt::method(&v_match, "group", &[], &[])?);
    }
l36 });
    'l39: for x38 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w40 = x38;
        let u40 = rt::unpack(&w40, 2)?;
        v_index = u40[0].clone();
        v_word = u40[1].clone();
        'l42: for x41 in rt::iter(&rt::g(n::G_PARTS))? {
            let w43 = x41;
            let u43 = rt::unpack(&w43, 3)?;
            v_name = u43[0].clone();
            v__pattern = u43[1].clone();
            v_nouns = u43[2].clone();
            if (rt::contains(&rt::g(n::G_PLAIN_SKIP), &v_name)? || rt::contains(&rt::g(n::G_PLAIN_SKIP_WORDS), &v_word)? || !rt::truthy(&self::_the_part_word(&[v_word.clone(), v_nouns.clone()])?)) {
                continue 'l42;
            }
            v_in_front = V::Bool((rt::gt(&v_index, &V::Int(0))? && rt::contains(&rt::g(n::G_PAIN_ADJECTIVE), &rt::index(&v_words, &rt::sub(&v_index, &V::Int(1))?)?)?));
            if !(rt::truthy(&v_in_front) || rt::truthy(&self::_pain_after(&[v_words.clone(), v_index.clone()])?)) {
                continue 'l42;
            }
            if rt::truthy(&self::_the_speakers(&[v_text.clone(), rt::method(&rt::index(&v_found, &v_index)?, "end", &[], &[])?, v_nouns.clone(), rt::method(&rt::index(&v_found, &v_index)?, "start", &[], &[])?])?) {
                return Ok(v_name.clone());
            }
            if (rt::gt(&v_index, &V::Int(0))? && rt::contains(rt::k(K + 20), &rt::index(&v_words, &rt::sub(&v_index, &V::Int(1))?)?)?) {
                return Ok(v_name.clone());
            }
            if (rt::eq(&v_index, &V::Int(0)) && rt::truthy(&self::_pain_after(&[v_words.clone(), v_index.clone()])?)) {
                return Ok(v_name.clone());
            }
            if rt::truthy(&self::_someone_else(&[v_text.clone()])?) {
                continue 'l42;
            }
            if (rt::truthy(&v_in_front) || rt::truthy(&self::_just_the_part_words(&[v_words.clone(), v_index.clone()])?)) {
                return Ok(v_name.clone());
            }
        }
    }
    return Ok(V::None);
}
static SIG__said_about_itself: rt::Sig = rt::Sig { name: "_said_about_itself", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The row's noun this word is, or None. A missing apostrophe and a plural both count:
/// "bellys bad", "tummys rough", "my guts are in knots".
pub fn _the_part_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_nouns = a[1].clone();
    let mut v_bare = V::Undef;
    if rt::contains(&v_nouns, &v_word)? {
        return Ok(v_word.clone());
    }
    v_bare = v_word.clone();
    if rt::truthy(&rt::method(&v_bare, "endswith", &[rt::k(K + 21 /* 's */).clone()], &[])?) {
        v_bare = rt::slice(&v_bare, &V::None, &V::Int(-2), &V::None)?;
    } else {
        if rt::truthy(&rt::method(&v_bare, "endswith", &[rt::k(K + 22 /* s */).clone()], &[])?) {
            v_bare = rt::slice(&v_bare, &V::None, &V::Int(-1), &V::None)?;
        }
    }
    return Ok(if rt::contains(&v_nouns, &v_bare)? { v_bare.clone() } else { V::None });
}
static SIG__the_part_word: rt::Sig = rt::Sig { name: "_the_part_word", params: &["word", "nouns"], positional: 2, vararg: false, kwarg: false };

/// True when the part and words of pain are all the line says ("sore tooth", "bad belly").
pub fn _just_the_part_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_index = a[1].clone();
    let mut v_rest = V::Undef;
    let mut v_allowed = V::Undef;
    v_rest = rt::add(&rt::slice(&v_words, &V::None, &v_index, &V::None)?, &rt::slice(&v_words, &rt::add(&v_index, &V::Int(1))?, &V::None, &V::None)?)?;
    v_allowed = rt::bit_or(&rt::bit_or(&rt::bit_or(&rt::g(n::G_FILLER), &rt::g(n::G_PLAIN_PAIN))?, &rt::g(n::G_PLAIN_UNWELL))?, &rt::g(n::G_PAIN_BETWEEN))?;
    return Ok(V::Bool({ let mut r44 = true;
    'g44: for x45 in rt::iter(&v_rest)? {
    let v_word = x45;
    if !rt::contains(&v_allowed, &v_word)? { r44 = false; break 'g44; }
    }
r44 }));
}
static SIG__just_the_part_words: rt::Sig = rt::Sig { name: "_just_the_part_words", params: &["words", "index"], positional: 2, vararg: false, kwarg: false };

/// True when the part and when it happened are all the line says: "headache all week".
///
/// A complaint with the front cut off is still the speaker's own when the rest of the line
/// only says when it happened ("throwing up all night", "sore throat since tuesday", "sick
/// twice today"): the time says when, not whose, and nobody describes somebody else's night
/// that way without naming them.
pub fn _just_the_part(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = a[1].clone();
    let mut v_rest = V::Undef;
    let mut v_words = V::Undef;
    v_rest = rt::strip(&rt::add(&rt::add(&rt::slice(&v_text, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?, rt::k(K + 6 /*   */))?, &rt::slice(&v_text, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?)?)?;
    v_words = rt::b(B::re_findall, &[rt::k(K + 3 /* [a-z']+ */).clone(), v_rest.clone()], &[])?;
    return Ok(V::Bool({ let mut r46 = true;
    'g46: for x47 in rt::iter(&v_words)? {
    let v_word = x47;
    if !(rt::contains(&rt::g(n::G_FILLER), &v_word)? || rt::contains(&rt::g(n::G_WHEN_IT_HAPPENED), &v_word)? || rt::contains(&rt::g(n::G__A_HELPER_BEFORE), &v_word)? || rt::truthy(&rt::method(&v_word, "isdigit", &[], &[])?)) { r46 = false; break 'g46; }
    }
r46 }));
}
static SIG__just_the_part: rt::Sig = rt::Sig { name: "_just_the_part", params: &["text", "match"], positional: 2, vararg: false, kwarg: false };

/// True when a person other than the speaker is named anywhere in the line.
pub fn _someone_else(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_word = V::Undef;
    'l49: for x48 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 3 /* [a-z']+ */).clone(), v_text.clone()], &[])?)? {
        v_word = x48;
        if (rt::contains(&rt::g(crate::understanding::kinds::n::G_OTHER_PEOPLE), &v_word)? || rt::contains(&rt::g(crate::understanding::kinds::n::G_OTHER_PEOPLE), &rt::method(&v_word, "rstrip", &[rt::k(K + 22 /* s */).clone()], &[])?)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__someone_else: rt::Sig = rt::Sig { name: "_someone_else", params: &["text"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_kinds, rt::import_from(crate::understanding::ID, "kinds")?);
    rt::gset(n::G_lexicon, rt::import_from(crate::understanding::ID, "lexicon")?);
    rt::gset(n::G_COMMON_WORDS, rt::import_from(crate::understanding::normalize::ID, "LEXICON")?);
    rt::gset(n::G__COLD_SIDE, rt::k(K + 23 /* \\b(?:freezing|cold|chilly|shivering|shivery)\\b */).clone());
    rt::gset(n::G__HOT_SIDE, rt::k(K + 24 /* \\b(?:sweating|sweaty|boiling|hot|burning(?: up)?)\\b */).clone());
    rt::gset(n::G__FILL, rt::k(K + 25).clone());
    rt::gset(n::G__JOIN, rt::add(&rt::add(&rt::add(&rt::g_checked(n::G__FILL, "_FILL")?, rt::k(K + 26 /* (?:and\\s+then|then|and|or|but) */))?, &rt::g_checked(n::G__FILL, "_FILL")?)?, rt::k(K + 27 /* \\s* */))?);
    rt::gset(n::G__FROM_TO, rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 28 /* (?: */), &rt::g_checked(n::G__COLD_SIDE, "_COLD_SIDE")?)?, rt::k(K + 29 /* \\s+to\\s+ */))?, &rt::g_checked(n::G__HOT_SIDE, "_HOT_SIDE")?)?, rt::k(K + 5 /* | */))?, &rt::g_checked(n::G__HOT_SIDE, "_HOT_SIDE")?)?, rt::k(K + 29 /* \\s+to\\s+ */))?, &rt::g_checked(n::G__COLD_SIDE, "_COLD_SIDE")?)?, rt::k(K + 30 /* ) */))?);
    rt::gset(n::G__ALTERNATING, rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 28 /* (?: */), &rt::g_checked(n::G__COLD_SIDE, "_COLD_SIDE")?)?, &rt::g_checked(n::G__JOIN, "_JOIN")?)?, &rt::g_checked(n::G__HOT_SIDE, "_HOT_SIDE")?)?, rt::k(K + 5 /* | */))?, &rt::g_checked(n::G__HOT_SIDE, "_HOT_SIDE")?)?, &rt::g_checked(n::G__JOIN, "_JOIN")?)?, &rt::g_checked(n::G__COLD_SIDE, "_COLD_SIDE")?)?, rt::k(K + 5 /* | */))?, &rt::g_checked(n::G__FROM_TO, "_FROM_TO")?)?, rt::k(K + 30 /* ) */))?);
    rt::gset(n::G_GOING_BOTH_WAYS, rt::pattern(&rt::g_checked(n::G__ALTERNATING, "_ALTERNATING")?, &V::Int(2))?);
    rt::gset(n::G__CHUCK_UP, rt::k(K + 31).clone());
    rt::gset(n::G_PARTS, V::tuple(vec![V::tuple(vec![rt::k(K + 32 /* head */).clone(), rt::k(K + 33).clone(), rt::b(B::frozenset, &[rt::split(rt::k(K + 34 /* head headache headaches migraine migraines */))?], &[])?]), V::tuple(vec![rt::k(K + 35 /* throat */).clone(), rt::k(K + 36).clone(), rt::b(B::frozenset, &[rt::split(rt::k(K + 35 /* throat */))?], &[])?]), V::tuple(vec![rt::k(K + 37 /* temperature */).clone(), rt::add(rt::k(K + 38), &rt::g_checked(n::G__ALTERNATING, "_ALTERNATING")?)?, rt::b(B::frozenset, &[rt::split(rt::k(K + 39 /* temperature fever */))?], &[])?]), V::tuple(vec![rt::k(K + 7 /* stomach */).clone(), rt::add(&rt::add(rt::k(K + 40), &rt::g_checked(n::G__CHUCK_UP, "_CHUCK_UP")?)?, rt::k(K + 41))?, rt::b(B::frozenset, &[rt::split(rt::k(K + 42 /* stomach tummy belly gut */))?], &[])?]), V::tuple(vec![rt::k(K + 43 /* chest */).clone(), rt::k(K + 44 /* \\bchest infection\\b|\\bchesty\\b|\\bwheez\\w* */).clone(), rt::b(B::frozenset, &[rt::split(rt::k(K + 43 /* chest */))?], &[])?]), V::tuple(vec![rt::k(K + 8 /* teeth */).clone(), rt::k(K + 45).clone(), rt::b(B::frozenset, &[rt::split(rt::k(K + 46 /* tooth teeth gum gums mouth jaw */))?], &[])?]), V::tuple(vec![rt::k(K + 47 /* ear */).clone(), rt::k(K + 48).clone(), rt::b(B::frozenset, &[rt::split(rt::k(K + 49 /* ear ears */))?], &[])?])]));
    rt::gset(n::G_AN_ABSCESS, rt::pattern(rt::k(K + 50 /* \\babscess\\w*\\b */), &V::Int(2))?);
    rt::gset(n::G_A_MOUTH_WORD, rt::pattern(rt::k(K + 51), &V::Int(2))?);
    rt::gset(n::G_A_SPREADING_SIGN, rt::pattern(rt::k(K + 52), &V::Int(2))?);
    rt::gset(n::G_ANOTHER_PART, rt::pattern(rt::k(K + 53), &V::Int(2))?);
    rt::gset(n::G_ALREADY_DEALT_WITH, rt::pattern(rt::k(K + 54 /* \\b(?:drained|lanced|removed|burst|popped|gone)\\b */), &V::Int(2))?);
    rt::gset(n::G_A_SAMPLE, rt::pattern(rt::k(K + 55), &V::Int(2))?);
    rt::gset(n::G__an_abscess_elsewhere, rt::def(&SIG__an_abscess_elsewhere, vec![], self::_an_abscess_elsewhere));
    rt::gset(n::G_ASKING, rt::pattern(rt::k(K + 56), &V::Int(0))?);
    rt::gset(n::G_A_LOOSE_STOOL, rt::pattern(rt::k(K + 57), &V::Int(2))?);
    rt::gset(n::G_A_THING_IS_TERRIBLE, rt::pattern(rt::k(K + 58), &V::Int(2))?);
    rt::gset(n::G_A_CHAIR_WORD, rt::pattern(rt::k(K + 59), &V::Int(2))?);
    rt::gset(n::G_A_GUT_ONLY, rt::pattern(rt::k(K + 60), &V::Int(2))?);
    rt::gset(n::G_A_POO_COLOUR, rt::pattern(rt::k(K + 61), &V::Int(2))?);
    rt::gset(n::G_PART_NOUNS_BY_LENGTH, V::dict(rt::Dict::default()));
    'l52: for x51 in rt::iter(&rt::g_checked(n::G_PARTS, "PARTS")?)? {
        let w53 = x51;
        let u53 = rt::unpack(&w53, 3)?;
        rt::gset(n::G__part_name, u53[0].clone());
        rt::gset(n::G__part_pattern, u53[1].clone());
        rt::gset(n::G__part_nouns, u53[2].clone());
        'l55: for x54 in rt::iter(&rt::g_checked(n::G__part_nouns, "_part_nouns")?)? {
            rt::gset(n::G__noun, x54);
            let _ = rt::method(&rt::method(&rt::g_checked(n::G_PART_NOUNS_BY_LENGTH, "PART_NOUNS_BY_LENGTH")?, "setdefault", &[V::int(rt::len(&rt::g_checked(n::G__noun, "_noun")?)?), rt::b(B::set, &[], &[])?], &[])?, "add", &[rt::g_checked(n::G__noun, "_noun")?], &[])?;
        }
    }
    rt::gset(n::G__one_letter_apart, rt::def(&SIG__one_letter_apart, vec![], self::_one_letter_apart));
    rt::gset(n::G__a_part_typed_with_one_letter_wrong, rt::def(&SIG__a_part_typed_with_one_letter_wrong, vec![], self::_a_part_typed_with_one_letter_wrong));
    rt::gset(n::G_A_WORD_OF_ITS_OWN, rt::b(B::frozenset, &[rt::split(rt::k(K + 62))?], &[])?);
    rt::gset(n::G__a_word_rather_than_a_typo, rt::def(&SIG__a_word_rather_than_a_typo, vec![], self::_a_word_rather_than_a_typo));
    rt::gset(n::G__spell_the_parts, rt::def(&SIG__spell_the_parts, vec![], self::_spell_the_parts));
    rt::gset(n::G__the_gut_is_settled, rt::def(&SIG__the_gut_is_settled, vec![], self::_the_gut_is_settled));
    rt::gset(n::G_read, rt::def(&SIG_read, vec![], self::read));
    rt::gset(n::G__the_speakers, rt::def(&SIG__the_speakers, vec![V::Undef, V::Undef, V::Undef, V::None], self::_the_speakers));
    rt::gset(n::G__BEFORE_THE_COMPLAINT, rt::b(B::frozenset, &[rt::split(rt::k(K + 63))?], &[])?);
    rt::gset(n::G__A_MAYBE, rt::b(B::frozenset, &[rt::split(rt::k(K + 64 /* could might may would should must can */))?], &[])?);
    rt::gset(n::G__A_NO, rt::b(B::frozenset, &[rt::split(rt::k(K + 65 /* not never cant cannot couldnt couldn't didnt didn't */))?], &[])?);
    rt::gset(n::G__only_the_fillers_between, rt::def(&SIG__only_the_fillers_between, vec![], self::_only_the_fillers_between));
    rt::gset(n::G__the_speaker_is_the_subject, rt::def(&SIG__the_speaker_is_the_subject, vec![], self::_the_speaker_is_the_subject));
    rt::gset(n::G__A_VERB_NEEDING_ITS_SUBJECT, rt::k(K + 66).clone());
    rt::gset(n::G_SPEAKER_ILL, rt::pattern(rt::k(K + 67), &V::Int(0))?);
    rt::gset(n::G_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 68))?], &[])?);
    rt::gset(n::G_PLAIN_SKIP, rt::b(B::frozenset, &[rt::k(K + 69).clone()], &[])?);
    rt::gset(n::G_PLAIN_SKIP_WORDS, rt::b(B::frozenset, &[rt::k(K + 70).clone()], &[])?);
    rt::gset(n::G_PLAIN_PAIN, rt::bit_or(&rt::b(B::frozenset, &[rt::g_checked(crate::understanding::lexicon::n::G_PAIN_WORDS, "PAIN_WORDS")?], &[])?, &rt::b(B::frozenset, &[rt::k(K + 71).clone()], &[])?)?);
    rt::gset(n::G_WHEN_IT_HAPPENED, rt::b(B::frozenset, &[rt::split(rt::k(K + 72))?], &[])?);
    rt::gset(n::G__A_HELPER_BEFORE, rt::b(B::frozenset, &[rt::split(rt::k(K + 73 /* be been being am is are was were keep keeps kept still just */))?], &[])?);
    rt::gset(n::G_PAIN_ADJECTIVE, rt::b(B::frozenset, &[rt::split(rt::k(K + 74))?], &[])?);
    rt::gset(n::G_PAIN_BETWEEN, rt::b(B::frozenset, &[rt::split(rt::k(K + 75))?], &[])?);
    rt::gset(n::G_PAIN_REACH, V::Int(3));
    rt::gset(n::G_POSSESSIVE, rt::b(B::frozenset, &[rt::split(rt::k(K + 76 /* my his her their our your */))?], &[])?);
    rt::gset(n::G_PLAIN_UNWELL, rt::b(B::frozenset, &[rt::split(rt::k(K + 77))?], &[])?);
    rt::gset(n::G_OFF_MAY_GO_ON, rt::b(B::frozenset, &[rt::split(rt::k(K + 78))?], &[])?);
    rt::gset(n::G_PAIN_PHRASE, rt::k(K + 79).clone());
    rt::gset(n::G__an_unwell_word, rt::def(&SIG__an_unwell_word, vec![], self::_an_unwell_word));
    rt::gset(n::G__pain_after, rt::def(&SIG__pain_after, vec![], self::_pain_after));
    rt::gset(n::G__phrase_after, rt::def(&SIG__phrase_after, vec![], self::_phrase_after));
    rt::gset(n::G__said_about_itself, rt::def(&SIG__said_about_itself, vec![], self::_said_about_itself));
    rt::gset(n::G__the_part_word, rt::def(&SIG__the_part_word, vec![], self::_the_part_word));
    rt::gset(n::G__just_the_part_words, rt::def(&SIG__just_the_part_words, vec![], self::_just_the_part_words));
    rt::gset(n::G__just_the_part, rt::def(&SIG__just_the_part, vec![], self::_just_the_part));
    rt::gset(n::G__someone_else, rt::def(&SIG__someone_else, vec![], self::_someone_else));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
