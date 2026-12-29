//! Generated from `bot/compose/badnews.py` by tools/py2rs.py.
//!
//! Lines that are news of the hard kind: an illness, an emergency, money trouble, a loss.
//!
//! They share no word, so they are patterns rather than a word list: "our cat was put down" and
//! "my mum has cancer" and "we are behind on the rent" are one kind of line to a friend, and that
//! kind is never answered with "Noted!" or by repeating it back. Two callers need the same list,
//! which is why it lives here on its own:
//!
//! * bot/compose/fallback.py settles the mood on it, so the stock reply is a gentle one;
//! * bot/memory/ack.py refuses to echo it, because "your cat was put down yesterday — noted"
//!   would be awful.
//!
//! Every pattern is matched against the cleaned, lowercased line (understanding's memory
//! ["understood"]["clean"]), so it must not depend on capitals or punctuation.
//!
//! A death is left to bot/compose/loss.py, which reads it properly and answers it before any of
//! this is asked; a loss that loss.py does not read ("a miscarriage", "terminally ill") is here so
//! that it is still never noted.
//!
//! The hard part is that the same word is news in one line and ordinary in another: "my dad is in
//! hospital" is news, "i work at the hospital" is a job, "my son took all my pills" is an
//! emergency, and a paramedic talking about shifts is neither. So the words that only mean
//! something about a person or an animal are written that way: the person or the animal has to be
//! there in the line.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 13;
const K: u32 = 396;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 345;
    pub const G__dream: u32 = 346;
    pub const G_LEXICON: u32 = 347;
    pub const G_without_the_figure_of_speech: u32 = 348;
    pub const G_LIVING: u32 = 349;
    pub const G_CONDITION_OWNER: u32 = 350;
    pub const G__HOW_IT_IS_SAID: u32 = 351;
    pub const G__DEATH_WORDS: u32 = 352;
    pub const G__NEARLY: u32 = 353;
    pub const G__AFTER_IT: u32 = 354;
    pub const G_DEATH_SAID: u32 = 355;
    pub const G_OTHERS: u32 = 356;
    pub const G__CARRIES: u32 = 357;
    pub const G__PLACE: u32 = 358;
    pub const G__PERSON: u32 = 359;
    pub const G__WORD: u32 = 360;
    pub const G_NEARLY: u32 = 361;
    pub const G_LOST_CHANCE: u32 = 362;
    pub const G_LOST_PATTERN: u32 = 363;
    pub const G_LEFT_ME: u32 = 364;
    pub const G_LEFT_ME_RE: u32 = 365;
    pub const G_PARTNER_LEFT: u32 = 366;
    pub const G_PARTNER_LEFT_RE: u32 = 367;
    pub const G_PARTNER_LEAVING: u32 = 368;
    pub const G_PARTNER_LEAVING_RE: u32 = 369;
    pub const G_REPORTED_LEAVING: u32 = 370;
    pub const G_REPORTED_LEAVING_RE: u32 = 371;
    pub const G_LEFT_GONE: u32 = 372;
    pub const G_STILL_COMING: u32 = 373;
    pub const G_STILL_HERE: u32 = 374;
    pub const G_MARRIAGE_ENDED: u32 = 375;
    pub const G_MARRIAGE_ENDED_RE: u32 = 376;
    pub const G_NOT_THEIRS: u32 = 377;
    pub const G_PARTNER: u32 = 378;
    pub const G__LEAVE_THE_NOUN: u32 = 379;
    pub const G__without_the_noun_leave: u32 = 380;
    pub const G__a_leaving_at_all: u32 = 381;
    pub const G_reads_as_a_leaving_already_gone: u32 = 382;
    pub const G_reads_as_a_reported_leaving: u32 = 383;
    pub const G_reads_as_the_leaving: u32 = 384;
    pub const G_LEFT_PLAN: u32 = 385;
    pub const G_OWN_PLAN: u32 = 386;
    pub const G_SACKED_FIRED: u32 = 387;
    pub const G_ADOPTION_WORDS: u32 = 388;
    pub const G_BAD_NEWS_ITSELF: u32 = 389;
    pub const G_AWARD_LOST: u32 = 390;
    pub const G_NEWS_WITH_A_NAME: u32 = 391;
    pub const G_BAD_NEWS: u32 = 392;
    pub const G_reads_as_an_award_lost: u32 = 393;
    pub const G_reads_as_a_sacking: u32 = 394;
    pub const G_reads_as_news_with_a_name: u32 = 395;
    pub const G_reads_as_heavy_news: u32 = 396;
    pub const G_CLOSED_DOOR_LINES: u32 = 397;
    pub const G_CLOSED_DOOR_WORK: u32 = 398;
    pub const G_CLOSED_DOOR: u32 = 399;
    pub const G_CLOSED_DOOR_WORK_OWN: u32 = 400;
    pub const G_CLOSED_DOOR_ELSEWHERE: u32 = 401;
    pub const G_CLOSED_DOOR_ELSE_OWN: u32 = 402;
    pub const G_reads_as_a_closed_door: u32 = 403;
    pub const G_JOKED: u32 = 404;
    pub const G_VOWELS: u32 = 405;
    pub const G_NOT_A_TYPO: u32 = 406;
    pub const G__nearly: u32 = 407;
    pub const G_LUMP_NOT_A_LUMP: u32 = 408;
    pub const G_BODY: u32 = 409;
    pub const G_HURTS: u32 = 410;
    pub const G_ILL_PART: u32 = 411;
    pub const G_SICK: u32 = 412;
    pub const G_IWE: u32 = 413;
    pub const G_HURT: u32 = 414;
    pub const G_SYMPTOM: u32 = 415;
    pub const G_BARE_ACHE: u32 = 416;
    pub const G_BARE_ILL: u32 = 417;
    pub const G_BARE_BODY: u32 = 418;
    pub const G_BARE_HURTS: u32 = 419;
    pub const G_BARE_FILLER: u32 = 420;
    pub const G_BARE_WORD_ONLY: u32 = 421;
    pub const G_reads_as_a_bare_ailment: u32 = 422;
    pub const G_AGE_CHILD: u32 = 423;
    pub const G_KIN: u32 = 424;
    pub const G_PETS: u32 = 425;
    pub const G_CARED_SIGN: u32 = 426;
    pub const G_CARED_SICK: u32 = 427;
    pub const G_PET_NAMED_CONDITION: u32 = 428;
    pub const G__someone_elses_symptoms: u32 = 429;
    pub const G_AGE_NUMBER: u32 = 430;
    pub const G_CHILD_BY_AGE: u32 = 431;
    pub const G_CARER_SYMPTOM: u32 = 432;
    pub const G_CARER_BODY: u32 = 433;
    pub const G_PET_SYMPTOM: u32 = 434;
    pub const G_PET_LOW: u32 = 435;
    pub const G_PET_LOW_SYMPTOM: u32 = 436;
    pub const G_PET_CONDITION: u32 = 437;
    pub const G_TROUBLE_OVER: u32 = 438;
    pub const G_reads_for_a_carer: u32 = 439;
    pub const G_reads_as_a_carer_body: u32 = 440;
    pub const G_reads_for_a_pet: u32 = 441;
    pub const G_reads_as_a_pet_low: u32 = 442;
    pub const G_reads_as_a_pet_condition: u32 = 443;
    pub const G_reads_like_a_symptom: u32 = 444;
    pub const G__one_edit: u32 = 445;
    pub const G_SUICIDE: u32 = 446;
    pub const G_SUDDEN_LOSS: u32 = 447;
    pub const G_PREGNANCY_BLEEDING: u32 = 448;
    pub const G_reads_as_sudden_loss: u32 = 449;
    pub const G_reads_as_someones_death: u32 = 450;
    pub const G__NAMES_ITS_SUBJECT: u32 = 451;
    pub const G__subject_before: u32 = 452;
    pub const G_reads_as_pregnancy_bleeding: u32 = 453;
    pub const G_reads_as_the_speakers_own_plan: u32 = 454;
    pub const G__the_result_came_back_well: u32 = 455;
    pub const G_reads_as_bad_news: u32 = 456;
    pub const G_sys: u32 = 457;
    pub const G_line: u32 = 458;
    pub const G_low: u32 = 459;
}


/// The line with "his leave" and "annual leave" taken out: time off is not a leaving.
pub fn _without_the_noun_leave(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    return Ok(rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::method(&rt::g(n::G__LEAVE_THE_NOUN), "sub", &[rt::k(K + 0 /*   */).clone(), v_said.clone()], &[])?)?], &[])?);
}
static SIG__without_the_noun_leave: rt::Sig = rt::Sig { name: "_without_the_noun_leave", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The leaving in any of its wordings: left me, is leaving, or the marriage ending said plain.
pub fn _a_leaving_at_all(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    v_said = self::_without_the_noun_leave(&[v_said.clone()])?;
    if !(rt::truthy(&rt::method(&rt::g(n::G_LEFT_ME_RE), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_PARTNER_LEAVING_RE), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_PARTNER_LEFT_RE), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_MARRIAGE_ENDED_RE), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_REPORTED_LEAVING_RE), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_NOT_THEIRS), "search", &[v_said.clone()], &[])?))));
    }
    return Ok(V::Bool(!(rt::truthy(&rt::method(&rt::g(n::G_NOT_THEIRS), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_PARTNER), "search", &[v_said.clone()], &[])?))));
}
static SIG__a_leaving_at_all: rt::Sig = rt::Sig { name: "_a_leaving_at_all", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// Whether the leaving has happened, so the pool's question about the house does not fit.
pub fn reads_as_a_leaving_already_gone(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1 = v_clean.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&self::_a_leaving_at_all(&[v_said.clone()])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::g(n::G_STILL_HERE), v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&rt::b(B::re_search, &[rt::g(n::G_LEFT_GONE), v_said.clone()], &[])?) && !rt::truthy(&rt::b(B::re_search, &[rt::g(n::G_STILL_COMING), v_said.clone()], &[])?))));
}
static SIG_reads_as_a_leaving_already_gone: rt::Sig = rt::Sig { name: "reads_as_a_leaving_already_gone", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// Whether the leaving is reported in the third person rather than said of the partner.
///
/// "she said shes leaving" is the same news as "my wife is leaving" and it takes the same pool,
/// so the reading does not tell them apart. What does is what has an entry behind it: a partner
/// leaving named in the first person reaches the leaving counsel, and the ask that follows -
/// "what do i do" - is answered by that counsel. A reported leaving has no entry behind it, so
/// after it the ask is better answered by whoever reads the ask. Kept apart here so that
/// `compose.step_when_low` can stand down for it without losing the carve-out the partner
/// leaving needs.
pub fn reads_as_a_reported_leaving(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_said = V::Undef;
    v_said = self::_without_the_noun_leave(&[rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o2 = v_clean.clone(); if rt::truthy(&o2) { o2 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?])?;
    if (!rt::truthy(&rt::method(&rt::g(n::G_REPORTED_LEAVING_RE), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NOT_THEIRS), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!(rt::truthy(&rt::method(&rt::g(n::G_LEFT_ME_RE), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_PARTNER_LEAVING_RE), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_MARRIAGE_ENDED_RE), "search", &[v_said.clone()], &[])?))));
}
static SIG_reads_as_a_reported_leaving: rt::Sig = rt::Sig { name: "reads_as_a_reported_leaving", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// Whether the line is the person being left by the one they live with.
///
/// The same news before it happens as after it: "my wife wants to leave me" is not a plan the
/// person is deciding on, it is the leaving landing on them, and the answer it wants is the one
/// for being left. It is the same answer when the partner's leaving is said without the "me" -
/// "my wife is leaving and i dont know what to do" was answered "Thanks for telling me - I'm
/// here if you want to dig into any of that", which says nothing about the leaving at all.
pub fn reads_as_the_leaving(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o3 = v_clean.clone(); if rt::truthy(&o3) { o3 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    return Ok(self::_a_leaving_at_all(&[v_said.clone()])?);
}
static SIG_reads_as_the_leaving: rt::Sig = rt::Sig { name: "reads_as_the_leaving", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// Whether the line is a benefit, a pension or a wage stopped, refused or cut.
///
/// The one shape of named news that a service can settle, so the caller that has a pointer to that
/// service asks this before it chooses the gentle line.
pub fn reads_as_an_award_lost(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    return Ok(V::Bool({ let mut r4 = false;
    'g4: for x5 in rt::iter(&rt::g(n::G_AWARD_LOST))? {
    let v_pattern = x5;
    if rt::truthy(&rt::method(&v_pattern, "search", &[v_clean.clone()], &[])?) { r4 = true; break 'g4; }
    }
r4 }));
}
static SIG_reads_as_an_award_lost: rt::Sig = rt::Sig { name: "reads_as_an_award_lost", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// Whether the line is somebody losing their job, and nothing else.
///
/// One caller: the stand-down in `compose.step_when_low`. Every other kind of news has an entry
/// or a card behind it, so the ask that follows it is better answered there - "bailiffs turned
/// up" then "what do i do" reaches what to do about the bailiffs. A sacking has no such entry,
/// and the ask then landed on "There is nothing in this to look up. Tell me what has to happen
/// next", a shrug at somebody who has just lost their job. The step pool was the answer to that
/// ask before the news reading existed, and it is a better one than the shrug.
pub fn reads_as_a_sacking(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::g(n::G_SACKED_FIRED), v_clean.clone()], &[])?)));
}
static SIG_reads_as_a_sacking: rt::Sig = rt::Sig { name: "reads_as_a_sacking", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// Whether the line is the news that has a name in it, rather than the medical list.
///
/// One caller: the gentle pool for a dad with parkinsons or a roof that has to go drops the line
/// that calls it frustrating (`fallback.NAMED_NEGATIVE`), because the smallest of the four words is
/// the wrong register for a person. Everything else that asks "is this news" asks
/// `reads_as_bad_news`, which reads both lists.
pub fn reads_as_news_with_a_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    return Ok(V::Bool({ let mut r6 = false;
    'g6: for x7 in rt::iter(&rt::g(n::G_NEWS_WITH_A_NAME))? {
    let v_pattern = x7;
    if rt::truthy(&rt::method(&v_pattern, "search", &[v_clean.clone()], &[])?) { r6 = true; break 'g6; }
    }
r6 }));
}
static SIG_reads_as_news_with_a_name: rt::Sig = rt::Sig { name: "reads_as_news_with_a_name", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// Whether a line is news that a bare ask after it would be asking about.
///
/// The medical list only, on purpose: the news in `NEWS_WITH_A_NAME` - a refused payment, a court
/// letter, a house on the market - is news a person can still ask a plain question after, and the
/// reader that stands the ask pool down (`_news_above`) asks this rather than `reads_as_bad_news`.
pub fn reads_as_heavy_news(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    return Ok(V::Bool({ let mut r8 = false;
    'g8: for x9 in rt::iter(&rt::g(n::G_BAD_NEWS_ITSELF))? {
    let v_pattern = x9;
    if rt::truthy(&rt::method(&v_pattern, "search", &[v_clean.clone()], &[])?) { r8 = true; break 'g8; }
    }
r8 }));
}
static SIG_reads_as_heavy_news: rt::Sig = rt::Sig { name: "reads_as_heavy_news", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// Whether a cleaned, lowercased line is the person being turned away from work.
pub fn reads_as_a_closed_door(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_pattern = V::Undef;
    let mut v_else_owns_it = V::Undef;
    if !(rt::truthy(&rt::method(&rt::g(n::G_CLOSED_DOOR_WORK), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_CLOSED_DOOR_WORK_OWN), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    'l11: for x10 in rt::iter(&rt::b(B::zip, &[rt::g(n::G_CLOSED_DOOR), rt::g(n::G_CLOSED_DOOR_ELSE_OWN)], &[])?)? {
        let w12 = x10;
        let u12 = rt::unpack(&w12, 2)?;
        v_pattern = u12[0].clone();
        v_else_owns_it = u12[1].clone();
        if !rt::truthy(&rt::method(&v_pattern, "search", &[v_clean.clone()], &[])?) {
            continue 'l11;
        }
        if (rt::truthy(&v_else_owns_it) && rt::truthy(&rt::method(&rt::g(n::G_CLOSED_DOOR_ELSEWHERE), "search", &[v_clean.clone()], &[])?)) {
            continue 'l11;
        }
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG_reads_as_a_closed_door: rt::Sig = rt::Sig { name: "reads_as_a_closed_door", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// Whether `word` is an emergency word with one letter typed wrong.
pub fn _nearly(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_target = V::Undef;
    if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(6))? || rt::contains(&rt::g(n::G_NOT_A_TYPO), &v_word)?) {
        return Ok(V::Bool(false));
    }
    'l14: for x13 in rt::iter(&rt::g(n::G_NEARLY))? {
        v_target = x13;
        if (rt::eq(&v_word, &v_target) || rt::gt(&rt::b(B::abs, &[rt::sub(&V::int(rt::len(&v_word)?), &V::int(rt::len(&v_target)?))?], &[])?, &V::Int(1))?) {
            continue 'l14;
        }
        if rt::contains(&rt::g(n::G_LEXICON), &v_word)? {
            continue 'l14;
        }
        if rt::truthy(&self::_one_edit(&[v_word.clone(), v_target.clone()])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__nearly: rt::Sig = rt::Sig { name: "_nearly", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// Whether the whole line is just the name of something that hurts.
///
/// "toothache", "sore throat", "bad back", "stomach ache", "stiff neck", "migraine", and the
/// same with a filler or two around it ("ugh toothache", "really sore throat"). The line has to
/// name an ache or an illness by itself, or a body part together with the word that says it
/// hurts: "my back" alone is not a complaint, and "sore throat remedies" is a question about a
/// remedy, which its words this reading does not allow.
pub fn reads_as_a_bare_ailment(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_named = V::Undef;
    let mut v_word = V::Undef;
    if (!rt::isa(&v_clean, &[B::str]) || !rt::truthy(&rt::strip(&v_clean)?) || rt::contains(&v_clean, rt::k(K + 2 /* ? */))?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_BARE_WORD_ONLY), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_words = rt::b(B::re_findall, &[rt::k(K + 3 /* [a-z']+ */).clone(), rt::lower(&v_clean)?], &[])?;
    if (!rt::truthy(&v_words) || rt::gt(&V::int(rt::len(&v_words)?), &V::Int(5))?) {
        return Ok(V::Bool(false));
    }
    v_named = V::Bool((rt::truthy(&rt::method(&rt::g(n::G_BARE_ACHE), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_BARE_ILL), "search", &[v_clean.clone()], &[])?)));
    if (!rt::truthy(&v_named) && !(rt::truthy(&rt::method(&rt::g(n::G_BARE_BODY), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_BARE_HURTS), "search", &[v_clean.clone()], &[])?))) {
        return Ok(V::Bool(false));
    }
    'l16: for x15 in rt::iter(&v_words)? {
        v_word = x15;
        if rt::contains(&rt::g(n::G_BARE_FILLER), &v_word)? {
            continue 'l16;
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_BARE_ACHE), "fullmatch", &[v_word.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_BARE_ILL), "fullmatch", &[v_word.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_BARE_BODY), "fullmatch", &[v_word.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_BARE_HURTS), "fullmatch", &[v_word.clone()], &[])?)) {
            continue 'l16;
        }
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG_reads_as_a_bare_ailment: rt::Sig = rt::Sig { name: "reads_as_a_bare_ailment", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The shapes a line about somebody else being unwell takes, for the names in `who`.
///
/// A person and an animal are described the same way ("my son has a cough", "my dog has a
/// cough"), so the shapes are written once and the names passed in. What differs is who gets the
/// reply, which is the caller's business; an animal can also have a named condition that a
/// person's line would not be read for, so the named/possessive shape is only added when `named`
/// is given. Without that fence "my son's eczema has cleared up" was read as the illness going
/// on, and the pet shape asked about a rash for diabetes.
pub fn _someone_elses_symptoms(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_who = a[0].clone();
    let mut v_sick = a[1].clone();
    let mut v_owner = a[2].clone();
    let mut v_named = a[3].clone();
    let mut v_generic = a[4].clone();
    let mut v_body_only = a[5].clone();
    let mut v_part = a[6].clone();
    let mut v_shapes = V::Undef;
    v_shapes = V::list(vec![]);
    if (rt::truthy(&v_generic) && !rt::truthy(&v_body_only)) {
        let _ = rt::method(&v_shapes, "extend", &[V::list(vec![rt::b(B::re_compile, &[{ let mut s17 = String::new(); s17.push_str("\\b(?:"); rt::push_str(&mut s17, &v_owner); s17.push_str(")\\s+(?:poor\\s+|little\\s+|eldest\\s+|youngest\\s+|old\\s+)?"); rt::push_str(&mut s17, &v_who); s17.push_str("(?:'s|s)?\\s+(?:has|have|had|got|has got|keeps getting|keeps|kept|keep|came down with|come down with|is|was|been|looks|seems)\\b[^.!?]{0,30}?\\b(?:"); rt::push_str(&mut s17, &v_sick); s17.push_str(")\\b"); V::from(s17) }, V::Int(2)], &[])?, rt::b(B::re_compile, &[{ let mut s18 = String::new(); s18.push_str("\\b(?:"); rt::push_str(&mut s18, &v_owner); s18.push_str(")\\s+"); rt::push_str(&mut s18, &v_who); s18.push_str("\\s+(?:"); rt::push_str(&mut s18, &v_sick); s18.push_str(")\\b"); V::from(s18) }, V::Int(2)], &[])?])], &[])?;
    }
    if rt::truthy(&v_generic) {
        let _ = rt::method(&v_shapes, "extend", &[V::list(vec![rt::b(B::re_compile, &[rt::add(&rt::add(&{ let mut s19 = String::new(); s19.push_str("\\b(?:my|our)\\s+"); rt::push_str(&mut s19, &v_who); s19.push_str("(?:'s|s)\\s+"); rt::push_str(&mut s19, &rt::g(n::G_BODY)); s19.push_str("\\b[^.!?]{0,18}?\\b(?:"); V::from(s19) }, &rt::g(n::G_HURT))?, rt::k(K + 4 /* |infected|playing up)\\b */))?, V::Int(2)], &[])?, rt::b(B::re_compile, &[{ let mut s20 = String::new(); s20.push_str("\\b(?:"); rt::push_str(&mut s20, &v_owner); s20.push_str(")\\s+"); rt::push_str(&mut s20, &v_who); s20.push_str("(?:'s|s)?\\s+(?:has|have|had|got)(?:\\s+got)?\\s+(?:a|an)?\\s*(?:bad|sore|dodgy|gammy|weak|dicky|knackered|broken|cracked|twisted|swollen|stiff|aching)\\s+"); rt::push_str(&mut s20, &{ let o21 = v_part.clone(); if rt::truthy(&o21) { o21 } else { rt::g(n::G_BODY) } }); s20.push_str("\\b"); V::from(s20) }, V::Int(2)], &[])?])], &[])?;
    }
    if rt::truthy(&v_named) {
        let _ = rt::method(&v_shapes, "append", &[rt::b(B::re_compile, &[{ let mut s22 = String::new(); s22.push_str("\\b(?:"); rt::push_str(&mut s22, &v_owner); s22.push_str(")\\s+(?:poor\\s+|little\\s+|eldest\\s+|youngest\\s+|old\\s+)?"); rt::push_str(&mut s22, &v_who); s22.push_str("(?:'s|s)?\\b[^.!?]{0,24}?\\b(?:"); rt::push_str(&mut s22, &v_named); s22.push_str(")\\b"); V::from(s22) }, V::Int(2)], &[])?], &[])?;
    }
    return Ok(rt::b(B::tuple, &[v_shapes.clone()], &[])?);
}
static SIG__someone_elses_symptoms: rt::Sig = rt::Sig { name: "_someone_elses_symptoms", params: &["who", "sick", "owner", "named", "generic", "body_only", "part"], positional: 7, vararg: false, kwarg: false };

/// Whether a cleaned, lowercased line is about someone the person looks after being ill.
pub fn reads_for_a_carer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    if rt::truthy(&rt::method(&rt::g(n::G_TROUBLE_OVER), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if { let mut r23 = false;
    'g23: for x24 in rt::iter(&rt::g(n::G_CARER_SYMPTOM))? {
    let v_pattern = x24;
    if rt::truthy(&rt::method(&v_pattern, "search", &[v_clean.clone()], &[])?) { r23 = true; break 'g23; }
    }
r23 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG_reads_for_a_carer: rt::Sig = rt::Sig { name: "reads_for_a_carer", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether a cleaned, lowercased line is somebody else's body, rather than their illness.
pub fn reads_as_a_carer_body(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_memory = a[1].clone();
    if rt::truthy(&rt::method(&rt::g(n::G_TROUBLE_OVER), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if { let mut r25 = false;
    'g25: for x26 in rt::iter(&rt::g(n::G_CARER_BODY))? {
    let v_pattern = x26;
    if rt::truthy(&rt::method(&v_pattern, "search", &[v_clean.clone()], &[])?) { r25 = true; break 'g25; }
    }
r25 } {
        return Ok(V::Bool(true));
    }
    if !rt::is_none(&v_memory) {
        let _ = rt::import_from(crate::memory::ID, "whose_body")?;
        return Ok(crate::memory::whose_body::somebody_elses_body(&[v_clean.clone(), v_memory.clone()])?);
    }
    return Ok(V::Bool(false));
}
static SIG_reads_as_a_carer_body: rt::Sig = rt::Sig { name: "reads_as_a_carer_body", params: &["clean", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether a cleaned, lowercased line is about an animal of theirs being ill or hurt.
pub fn reads_for_a_pet(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    if rt::truthy(&rt::method(&rt::g(n::G_TROUBLE_OVER), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if { let mut r27 = false;
    'g27: for x28 in rt::iter(&rt::g(n::G_PET_LOW_SYMPTOM))? {
    let v_pattern = x28;
    if rt::truthy(&rt::method(&v_pattern, "search", &[v_clean.clone()], &[])?) { r27 = true; break 'g27; }
    }
r27 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r29 = false;
    'g29: for x30 in rt::iter(&rt::g(n::G_PET_SYMPTOM))? {
    let v_pattern = x30;
    if rt::truthy(&rt::method(&v_pattern, "search", &[v_clean.clone()], &[])?) { r29 = true; break 'g29; }
    }
r29 }));
}
static SIG_reads_for_a_pet: rt::Sig = rt::Sig { name: "reads_for_a_pet", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// Whether a cleaned, lowercased line is about an animal of theirs that seems low.
pub fn reads_as_a_pet_low(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    if rt::truthy(&rt::method(&rt::g(n::G_TROUBLE_OVER), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r31 = false;
    'g31: for x32 in rt::iter(&rt::g(n::G_PET_LOW_SYMPTOM))? {
    let v_pattern = x32;
    if rt::truthy(&rt::method(&v_pattern, "search", &[v_clean.clone()], &[])?) { r31 = true; break 'g31; }
    }
r31 }));
}
static SIG_reads_as_a_pet_low: rt::Sig = rt::Sig { name: "reads_as_a_pet_low", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// Whether a pet line names a condition rather than a symptom.
pub fn reads_as_a_pet_condition(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    if rt::truthy(&rt::method(&rt::g(n::G_TROUBLE_OVER), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r33 = false;
    'g33: for x34 in rt::iter(&rt::g(n::G_PET_CONDITION))? {
    let v_pattern = x34;
    if rt::truthy(&rt::method(&v_pattern, "search", &[v_clean.clone()], &[])?) { r33 = true; break 'g33; }
    }
r33 }));
}
static SIG_reads_as_a_pet_condition: rt::Sig = rt::Sig { name: "reads_as_a_pet_condition", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// Whether a cleaned, lowercased line is the person's own body complaining.
pub fn reads_like_a_symptom(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    v_clean = crate::understanding::normalize::without_the_figure_of_speech(&[v_clean.clone()])?;
    if { let mut r35 = false;
    'g35: for x36 in rt::iter(&rt::g(n::G_SYMPTOM))? {
    let v_pattern = x36;
    if rt::truthy(&rt::method(&v_pattern, "search", &[v_clean.clone()], &[])?) { r35 = true; break 'g35; }
    }
r35 } {
        return Ok(V::Bool(true));
    }
    return Ok(self::reads_as_a_bare_ailment(&[v_clean.clone()])?);
}
static SIG_reads_like_a_symptom: rt::Sig = rt::Sig { name: "reads_like_a_symptom", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// Whether `left` is `right` with one letter typed wrong, the way a hurried typist does it.
///
/// A letter dropped ("sezure"), a letter added ("chocking") or a vowel written for the vowel
/// it sounded like ("hospitel") is a typo, and the same letter typed as a different consonant
/// is not worth that trust: "cooking" is one letter from "choking" and "cancel" is one from
/// "cancer", and reading those two as emergencies answers a curry and a gym subscription with
/// sympathy. Every everyday word that a consonant apart would give is dropped by that rule,
/// and the emergency words whose everyday neighbour is a vowel apart ("strike", "stroke") is
/// named in NOT_A_TYPO above.
pub fn _one_edit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_left = a[0].clone();
    let mut v_right = a[1].clone();
    let mut v_different = V::Undef;
    let mut v_short = V::Undef;
    let mut v_long = V::Undef;
    let mut v_index = V::Undef;
    if rt::eq(&v_left, &v_right) {
        return Ok(V::Bool(false));
    }
    if rt::eq(&V::int(rt::len(&v_left)?), &V::int(rt::len(&v_right)?)) {
        v_different = V::list({ let mut l37: Vec<V> = Vec::new();
        for x38 in rt::iter(&rt::b(B::zip, &[v_left.clone(), v_right.clone()], &[])?)? {
        let u39 = rt::unpack(&x38, 2)?;
        let v_a = u39[0].clone();
        let v_b = u39[1].clone();
        if !!rt::eq(&v_a, &v_b) { continue; }
        l37.push(V::tuple(vec![v_a.clone(), v_b.clone()]));
        }
l37 });
        return Ok(V::Bool((rt::eq(&V::int(rt::len(&v_different)?), &V::Int(1)) && rt::contains(&rt::g(n::G_VOWELS), &rt::index(&rt::index(&v_different, &V::Int(0))?, &V::Int(0))?)? && rt::contains(&rt::g(n::G_VOWELS), &rt::index(&rt::index(&v_different, &V::Int(0))?, &V::Int(1))?)?)));
    }
    let w40 = if rt::lt(&V::int(rt::len(&v_left)?), &V::int(rt::len(&v_right)?))? { V::tuple(vec![v_left.clone(), v_right.clone()]) } else { V::tuple(vec![v_right.clone(), v_left.clone()]) };
    let u40 = rt::unpack(&w40, 2)?;
    v_short = u40[0].clone();
    v_long = u40[1].clone();
    'l42: for x41 in rt::iter(&rt::b(B::range, &[V::int(rt::len(&v_long)?)], &[])?)? {
        v_index = x41;
        if rt::eq(&rt::add(&rt::slice(&v_long, &V::None, &v_index, &V::None)?, &rt::slice(&v_long, &rt::add(&v_index, &V::Int(1))?, &V::None, &V::None)?)?, &v_short) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__one_edit: rt::Sig = rt::Sig { name: "_one_edit", params: &["left", "right"], positional: 2, vararg: false, kwarg: false };

/// Whether a line is a pregnancy that has ended or someone who took their own life.
pub fn reads_as_sudden_loss(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o43 = v_clean.clone(); if rt::truthy(&o43) { o43 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if (!rt::is_none(&rt::g(n::G__dream)) && rt::truthy(&rt::method(&rt::g(n::G__dream), "a_dream_is_not_happening", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__dream), "a_death_came_first", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok({ let o45 = V::Bool({ let mut r46 = false;
    'g46: for x47 in rt::iter(&rt::g(n::G_SUDDEN_LOSS))? {
    let v_pattern = x47;
    if rt::truthy(&rt::method(&v_pattern, "search", &[v_text.clone()], &[])?) { r46 = true; break 'g46; }
    }
r46 }); if rt::truthy(&o45) { o45 } else { { let o44 = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_SUICIDE), "search", &[v_text.clone()], &[])?)); if rt::truthy(&o44) { o44 } else { self::reads_as_someones_death(&[v_text.clone()])? } } } });
}
static SIG_reads_as_sudden_loss: rt::Sig = rt::Sig { name: "reads_as_sudden_loss", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// Whether the line reports that a person or an animal has died.
///
/// A death is not an achievement and not a fault to be talked through: "a boy in my class
/// killed himself" was congratulated ("a boy" is how a birth is announced) and "someone in my
/// class died" was asked what it was doing. Both readers ask this one first.
pub fn reads_as_someones_death(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_found = V::Undef;
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o48 = v_clean.clone(); if rt::truthy(&o48) { o48 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if rt::contains(rt::k(K + 5), &v_text)? {
        return Ok(V::Bool(true));
    }
    'l50: for x49 in rt::iter(&rt::method(&rt::g(n::G_DEATH_SAID), "finditer", &[v_text.clone()], &[])?)? {
        v_found = x49;
        if rt::truthy(&rt::method(&rt::g(n::G__NEARLY), "search", &[rt::slice(&v_text, &V::None, &rt::method(&v_found, "end", &[], &[])?, &V::None)?], &[])?) {
            continue 'l50;
        }
        if rt::truthy(&rt::method(&rt::g(n::G__AFTER_IT), "match", &[rt::slice(&v_text, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?], &[])?) {
            continue 'l50;
        }
        if rt::truthy(&self::_subject_before(&[v_text.clone(), rt::method(&v_found, "start", &[], &[])?, rt::method(&v_found, "group", &[V::Int(0)], &[])?])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG_reads_as_someones_death: rt::Sig = rt::Sig { name: "reads_as_someones_death", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// Whether the word the death belongs to is a person or an animal.
///
/// The nearest word before the death decides, stepping over the words that carry a clause to a
/// verb and over a place or a group. So "my phone died" is the phone, "he said his phone died" is
/// still the phone, "my mate said the wifi is dead" is the wifi, and "someone in my class died"
/// is someone.
///
/// A line with no person in it at all is not a death, however the word is used: "dead broke",
/// "dead cert", "dead in the water", "dead end job", "dead as a doornail" and "my leg went dead"
/// are ordinary lines, and a list of the words that can follow "dead" never ends. Two shapes
/// need no person in front: a reflexive death ("killed himself", "took her own life") and the
/// way a death is reported before anyone is named ("found dead in his flat").
pub fn _subject_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_start = a[1].clone();
    let mut v_said = a[2].clone();
    let mut v_clause = V::Undef;
    let mut v_mark = V::Undef;
    let mut v_cut = V::Undef;
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    if (rt::truthy(&v_said) && rt::truthy(&rt::method(&rt::g(n::G__NAMES_ITS_SUBJECT), "match", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    v_clause = rt::slice(&v_text, &V::None, &v_start, &V::None)?;
    'l52: for x51 in rt::iter(rt::k(K + 6))? {
        v_mark = x51;
        v_cut = rt::method(&v_clause, "rfind", &[v_mark.clone()], &[])?;
        if !rt::eq(&v_cut, &V::Int(-1)) {
            v_clause = rt::slice(&v_clause, &rt::add(&v_cut, &V::Int(1))?, &V::None, &V::None)?;
        }
    }
    v_words = rt::method(&rt::g(n::G__WORD), "findall", &[v_clause.clone()], &[])?;
    'l54: for x53 in rt::iter(&rt::b(B::reversed, &[v_words.clone()], &[])?)? {
        v_word = x53;
        if (rt::contains(&rt::g(n::G__CARRIES), &v_word)? || rt::contains(&rt::g(n::G__PLACE), &v_word)?) {
            continue 'l54;
        }
        return Ok(V::Bool(rt::contains(&rt::g(n::G__PERSON), &v_word)?));
    }
    return Ok(V::Bool(false));
}
static SIG__subject_before: rt::Sig = rt::Sig { name: "_subject_before", params: &["text", "start", "said"], positional: 3, vararg: false, kwarg: false };

/// Whether a line is bleeding or spotting in pregnancy: a midwife today, not a chat.
pub fn reads_as_pregnancy_bleeding(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    return Ok(V::Bool({ let mut r55 = false;
    'g55: for x56 in rt::iter(&rt::g(n::G_PREGNANCY_BLEEDING))? {
    let v_pattern = x56;
    if rt::truthy(&rt::method(&v_pattern, "search", &[v_clean.clone()], &[])?) { r55 = true; break 'g55; }
    }
r55 }));
}
static SIG_reads_as_pregnancy_bleeding: rt::Sig = rt::Sig { name: "reads_as_pregnancy_bleeding", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// Whether the line is a plan the speaker is making, rather than news that happened to them.
pub fn reads_as_the_speakers_own_plan(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    return Ok(V::Bool({ let mut r57 = false;
    'g57: for x58 in rt::iter(&rt::g(n::G_OWN_PLAN))? {
    let v_pattern = x58;
    if rt::truthy(&rt::method(&v_pattern, "search", &[v_clean.clone()], &[])?) { r57 = true; break 'g57; }
    }
r57 }));
}
static SIG_reads_as_the_speakers_own_plan: rt::Sig = rt::Sig { name: "reads_as_the_speakers_own_plan", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// Whether the line is a clear result, which is news of the other kind (`goodnews`).
///
/// The illness word is what makes a clear result look like bad news: "my mums cancer is in
/// remission" was read on the word "cancer" and met with "Sorry to hear that. What would help
/// most right now?", and "the biopsy was benign" with "I'm sorry - that's frustrating". The
/// reading lives in `bot/compose/goodnews.py` with the rest of the good news; the import is here
/// rather than at the top because goodnews imports this module (`reads_as_someones_death`).
pub fn _the_result_came_back_well(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let _ = rt::import_from(crate::compose::goodnews::ID, "reads_as_a_clear_result")?;
    return Ok(crate::compose::goodnews::reads_as_a_clear_result(&[v_clean.clone()])?);
}
static SIG__the_result_came_back_well: rt::Sig = rt::Sig { name: "_the_result_came_back_well", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// Whether a cleaned, lowercased line is news a friend would answer gently.
pub fn reads_as_bad_news(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_words = V::Undef;
    if rt::truthy(&self::_the_result_came_back_well(&[v_clean.clone()])?) {
        return Ok(V::Bool(false));
    }
    if { let mut r59 = false;
    'g59: for x60 in rt::iter(&rt::g(n::G_BAD_NEWS))? {
    let v_pattern = x60;
    if rt::truthy(&rt::method(&v_pattern, "search", &[rt::method(&rt::g(n::G_JOKED), "sub", &[rt::k(K + 0 /*   */).clone(), v_clean.clone()], &[])?], &[])?) { r59 = true; break 'g59; }
    }
r59 } {
        return Ok(V::Bool(true));
    }
    v_words = rt::b(B::re_findall, &[rt::k(K + 3 /* [a-z']+ */).clone(), v_clean.clone()], &[])?;
    return Ok(V::Bool({ let mut r61 = false;
    'g61: for x62 in rt::iter(&v_words)? {
    let v_word = x62;
    if rt::truthy(&self::_nearly(&[v_word.clone()])?) { r61 = true; break 'g61; }
    }
r61 }));
}
static SIG_reads_as_bad_news: rt::Sig = rt::Sig { name: "reads_as_bad_news", params: &["clean"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    let r63: Result<(), rt::Exc> = 't63: {
        rt::gset(n::G__dream, rt::tr!('t63, rt::import_from(crate::memory::ID, "dream")));
        Ok(())
    };
    if let Err(e63) = r63 {
        {
            rt::gset(n::G__dream, V::None);
        }
    }
    rt::gset(n::G_LEXICON, rt::import_from(crate::understanding::normalize::ID, "LEXICON")?);
    rt::gset(n::G_without_the_figure_of_speech, rt::import_from(crate::understanding::normalize::ID, "without_the_figure_of_speech")?);
    rt::gset(n::G_LIVING, rt::k(K + 7).clone());
    rt::gset(n::G_CONDITION_OWNER, rt::add(&rt::slice(&rt::g_checked(n::G_LIVING, "LIVING")?, &V::None, &V::Int(-1), &V::None)?, rt::k(K + 8))?);
    rt::gset(n::G__HOW_IT_IS_SAID, rt::k(K + 9).clone());
    rt::gset(n::G__DEATH_WORDS, rt::add(&rt::g_checked(n::G__HOW_IT_IS_SAID, "_HOW_IT_IS_SAID")?, rt::k(K + 10))?);
    rt::gset(n::G__NEARLY, rt::pattern(rt::k(K + 11), &V::Int(2))?);
    rt::gset(n::G__AFTER_IT, rt::pattern(rt::k(K + 12), &V::Int(2))?);
    rt::gset(n::G_DEATH_SAID, rt::pattern(&{ let mut s64 = String::new(); s64.push_str("\\b(?:"); rt::push_str(&mut s64, &rt::g_checked(n::G__DEATH_WORDS, "_DEATH_WORDS")?); s64.push_str(")\\b"); V::from(s64) }, &V::Int(0))?);
    rt::gset(n::G_OTHERS, rt::k(K + 13).clone());
    rt::gset(n::G__CARRIES, rt::b(B::frozenset, &[rt::split(rt::k(K + 14))?], &[])?);
    rt::gset(n::G__PLACE, rt::b(B::frozenset, &[rt::split(rt::k(K + 15))?], &[])?);
    rt::gset(n::G__PERSON, rt::bit_or(&rt::b(B::frozenset, &[rt::method(&rt::method(&rt::method(&rt::g_checked(n::G_LIVING, "LIVING")?, "lstrip", &[rt::k(K + 16 /* (?: */).clone()], &[])?, "rstrip", &[rt::k(K + 17 /* ) */).clone()], &[])?, "split", &[rt::k(K + 18 /* | */).clone()], &[])?], &[])?, &rt::b(B::frozenset, &[rt::method(&rt::method(&rt::method(&rt::g_checked(n::G_OTHERS, "OTHERS")?, "lstrip", &[rt::k(K + 16 /* (?: */).clone()], &[])?, "rstrip", &[rt::k(K + 17 /* ) */).clone()], &[])?, "split", &[rt::k(K + 18 /* | */).clone()], &[])?], &[])?)?);
    rt::gset(n::G__WORD, rt::pattern(rt::k(K + 3 /* [a-z']+ */), &V::Int(0))?);
    rt::gset(n::G_NEARLY, rt::b(B::frozenset, &[rt::k(K + 19).clone()], &[])?);
    rt::gset(n::G_LOST_CHANCE, rt::k(K + 20).clone());
    rt::gset(n::G_LOST_PATTERN, rt::add(&rt::add(rt::k(K + 21), &rt::g_checked(n::G_LOST_CHANCE, "LOST_CHANCE")?)?, rt::k(K + 22 /* )\\b */))?);
    rt::gset(n::G_LEFT_ME, rt::k(K + 23).clone());
    rt::gset(n::G_LEFT_ME_RE, rt::pattern(&rt::g_checked(n::G_LEFT_ME, "LEFT_ME")?, &V::Int(2))?);
    rt::gset(n::G_PARTNER_LEFT, rt::k(K + 24).clone());
    rt::gset(n::G_PARTNER_LEFT_RE, rt::pattern(&rt::g_checked(n::G_PARTNER_LEFT, "PARTNER_LEFT")?, &V::Int(2))?);
    rt::gset(n::G_PARTNER_LEAVING, rt::k(K + 25).clone());
    rt::gset(n::G_PARTNER_LEAVING_RE, rt::pattern(&rt::g_checked(n::G_PARTNER_LEAVING, "PARTNER_LEAVING")?, &V::Int(2))?);
    rt::gset(n::G_REPORTED_LEAVING, rt::k(K + 26).clone());
    rt::gset(n::G_REPORTED_LEAVING_RE, rt::pattern(&rt::g_checked(n::G_REPORTED_LEAVING, "REPORTED_LEAVING")?, &V::Int(2))?);
    rt::gset(n::G_LEFT_GONE, rt::k(K + 27).clone());
    rt::gset(n::G_STILL_COMING, rt::k(K + 28).clone());
    rt::gset(n::G_STILL_HERE, rt::k(K + 29).clone());
    rt::gset(n::G_MARRIAGE_ENDED, rt::k(K + 30).clone());
    rt::gset(n::G_MARRIAGE_ENDED_RE, rt::pattern(&rt::g_checked(n::G_MARRIAGE_ENDED, "MARRIAGE_ENDED")?, &V::Int(2))?);
    rt::gset(n::G_NOT_THEIRS, rt::pattern(rt::k(K + 31), &V::Int(0))?);
    rt::gset(n::G_PARTNER, rt::pattern(rt::k(K + 32), &V::Int(0))?);
    rt::gset(n::G__LEAVE_THE_NOUN, rt::pattern(rt::k(K + 33), &V::Int(0))?);
    rt::gset(n::G__without_the_noun_leave, rt::def(&SIG__without_the_noun_leave, vec![], self::_without_the_noun_leave));
    rt::gset(n::G__a_leaving_at_all, rt::def(&SIG__a_leaving_at_all, vec![], self::_a_leaving_at_all));
    rt::gset(n::G_reads_as_a_leaving_already_gone, rt::def(&SIG_reads_as_a_leaving_already_gone, vec![], self::reads_as_a_leaving_already_gone));
    rt::gset(n::G_reads_as_a_reported_leaving, rt::def(&SIG_reads_as_a_reported_leaving, vec![], self::reads_as_a_reported_leaving));
    rt::gset(n::G_reads_as_the_leaving, rt::def(&SIG_reads_as_the_leaving, vec![], self::reads_as_the_leaving));
    rt::gset(n::G_LEFT_PLAN, rt::k(K + 34).clone());
    rt::gset(n::G_OWN_PLAN, V::tuple({ let mut l65: Vec<V> = Vec::new();
    for x66 in rt::iter(rt::k(K + 35))? {
    let v_pattern = x66;
    l65.push(rt::pattern(&v_pattern, &V::Int(0))?);
    }
l65 }));
    rt::gset(n::G_SACKED_FIRED, rt::k(K + 36).clone());
    rt::gset(n::G_ADOPTION_WORDS, rt::k(K + 37 /* \\b(?:adopt\\w*|adoption)\\b */).clone());
    rt::gset(n::G_BAD_NEWS_ITSELF, V::tuple({ let mut l67: Vec<V> = Vec::new();
    for x68 in rt::iter(&V::tuple({ let mut i69: Vec<V> = Vec::new();
i69.push(rt::k(K + 38 /* \\b(?:diagnos\\w+|cancer|chemo\\w*|tumou?r|biopsy)\\b */).clone());
i69.push(rt::k(K + 39).clone());
i69.push(rt::k(K + 40).clone());
i69.push(rt::k(K + 41 /* \\b(?:strokes?|heart attacks?|seizures?|chest pains?)\\b */).clone());
i69.push(rt::k(K + 42).clone());
i69.push({ let mut s70 = String::new(); s70.push_str("\\b"); rt::push_str(&mut s70, &rt::g_checked(n::G_LIVING, "LIVING")?); s70.push_str("\\b[^.!?]{0,16}\\bcut (?:her|his|their|its)self\\b"); V::from(s70) });
i69.push({ let mut s71 = String::new(); s71.push_str("\\b"); rt::push_str(&mut s71, &rt::g_checked(n::G_LIVING, "LIVING")?); s71.push_str("\\b[^.!?]{0,16}\\b(?:has|had|got) (?:a |an )?(?:\\w+ )?(?:cut|wound|gash|burn)\\b"); V::from(s71) });
i69.push({ let mut s72 = String::new(); s72.push_str("\\b"); rt::push_str(&mut s72, &rt::g_checked(n::G_LIVING, "LIVING")?); s72.push_str("\\b[^.!?]{0,16}\\b(?:cut|burnt|burned|bleeding|bled)\\b[^.!?]{0,12}\\b(?:her|his|their)\\b"); V::from(s72) });
i69.push({ let mut s73 = String::new(); s73.push_str("\\b"); rt::push_str(&mut s73, &rt::g_checked(n::G_LIVING, "LIVING")?); s73.push_str("\\b[^.!?]{0,24}\\b(?:collaps(?:e|ed|ing)|fainted|passed out|blacked out|not breathing|can'?t breathe|choking|bleeding badly)\\b"); V::from(s73) });
i69.push(rt::k(K + 43).clone());
i69.push(rt::k(K + 44).clone());
i69.push(rt::k(K + 45).clone());
i69.push(rt::k(K + 46 /* \\b(?:on fire|smoke in|gas leak|smell(?:s)? (?:of )?gas)\\b */).clone());
i69.push(rt::k(K + 47).clone());
i69.push(rt::k(K + 48).clone());
i69.push(rt::g_checked(n::G_SACKED_FIRED, "SACKED_FIRED")?);
i69.push(rt::g_checked(n::G_LEFT_ME, "LEFT_ME")?);
i69.push(rt::g_checked(n::G_LEFT_PLAN, "LEFT_PLAN")?);
i69.push(rt::k(K + 49).clone());
i69.push(rt::k(K + 50).clone());
i69.push(rt::g_checked(n::G_LOST_PATTERN, "LOST_PATTERN")?);
i69.push(rt::k(K + 51 /* \\bmiscarriage(?:s)?\\b(?! of justice)|\\bmiscarried\\b */).clone());
i69.push(rt::k(K + 52 /* \\bstill ?born\\b|\\bstill ?birth\\b */).clone());
i69.push(rt::k(K + 53).clone());
i69.push({ let mut s74 = String::new(); s74.push_str("\\b"); rt::push_str(&mut s74, &rt::g_checked(n::G_LIVING, "LIVING")?); s74.push_str("\\b[^.!?]{0,24}\\bkilled (?:him|her|them)sel(?:f|ves)\\b(?!\\s+(?:laughing|giggling))"); V::from(s74) });
i69.push(rt::k(K + 54).clone());
i69.push(rt::k(K + 55 /* \\bpregnan\\w+\\b[^.!?]{0,24}\\b(?:spotting|bleeding|cramping)\\b */).clone());
i69.push(rt::k(K + 56 /* \\b(?:spotting|bleeding)\\b[^.!?]{0,24}\\bpregnan\\w+\\b */).clone()); i69 }))? {
    let v_pattern = x68;
    l67.push(rt::pattern(&v_pattern, &V::Int(0))?);
    }
l67 }));
    rt::gset(n::G_AWARD_LOST, V::tuple({ let mut l75: Vec<V> = Vec::new();
    for x76 in rt::iter(rt::k(K + 57))? {
    let v_pattern = x76;
    l75.push(rt::pattern(&v_pattern, &V::Int(0))?);
    }
l75 }));
    rt::gset(n::G_NEWS_WITH_A_NAME, V::tuple({ let mut l77: Vec<V> = Vec::new();
    for x78 in rt::iter(&V::tuple({ let mut i79: Vec<V> = Vec::new();
i79.push({ let mut s80 = String::new(); s80.push_str("\\b"); rt::push_str(&mut s80, &rt::g_checked(n::G_CONDITION_OWNER, "CONDITION_OWNER")?); s80.push_str("\\b[^.!?]{0,20}\\b(?:has|have|had|got|is|was|were|been|being)\\b[^.!?]{0,24}\\b(?:dementia|alzheim\\w*|altzheim\\w*|parkinson\\w*|motor neurone|huntington\\w*|multiple sclerosis|muscular dystrophy|leuka?emia|lymphoma|myeloma|mesothelioma|pancreatitis|copd|emphysema|cirrhosis|kidney failure|heart failure|brain (?:damage|injury)|cerebral palsy|terminal)\\b"); V::from(s80) });
i79.push({ let mut s81 = String::new(); s81.push_str("\\b"); rt::push_str(&mut s81, &rt::g_checked(n::G_CONDITION_OWNER, "CONDITION_OWNER")?); s81.push_str("\\b[^.!?]{0,24}\\b(?:is|are|was|were|has been|have been|had been|got|getting|become|becoming|been)\\b[^.!?]{0,16}\\b(?:ill|poorly|unwell|not well|off (?:it|colour|their food)|in a bad way|taken ill|gone downhill|deteriorat\\w+)\\b"); V::from(s81) });
i79.push({ let mut s82 = String::new(); s82.push_str("\\b"); rt::push_str(&mut s82, &rt::g_checked(n::G_CONDITION_OWNER, "CONDITION_OWNER")?); s82.push_str("\\b[^.!?]{0,24}\\bd(?:iagnos\\w+|x\\b)"); V::from(s82) });
i79.push(rt::k(K + 58).clone());
i79.push(rt::k(K + 59).clone());
i79.extend(rt::collect(&rt::g_checked(n::G_AWARD_LOST, "AWARD_LOST")?)?);
i79.push(rt::k(K + 60).clone());
i79.push({ let mut s83 = String::new(); s83.push_str("(?!.*"); rt::push_str(&mut s83, &rt::g_checked(n::G_ADOPTION_WORDS, "ADOPTION_WORDS")?); s83.push_str(")\\b(?:got|gotten|had|received|been sent|sent me|sending me|came through|arrived)\\b[^.!?]{0,28}\\b(?:court (?:date|letter|order|summons|hearing)|summons|notice to quit|eviction notice|possession (?:claim|order)|letter before (?:claim|action))\\b"); V::from(s83) });
i79.push(rt::k(K + 61 /* \\bbailiffs?\\b */).clone());
i79.push({ let mut s84 = String::new(); s84.push_str("(?!.*"); rt::push_str(&mut s84, &rt::g_checked(n::G_ADOPTION_WORDS, "ADOPTION_WORDS")?); s84.push_str(")\\b(?:going|have to go|has to go|got to go|due|off)\\s+(?:in |to |before )?court\\b"); V::from(s84) });
i79.push(rt::k(K + 62).clone());
i79.push(rt::k(K + 63).clone());
i79.push(rt::k(K + 64).clone());
i79.push(rt::k(K + 65).clone());
i79.push(rt::k(K + 66).clone());
i79.push(rt::k(K + 67).clone());
i79.push(rt::k(K + 68).clone());
i79.push(rt::k(K + 69).clone());
i79.push({ let mut s85 = String::new(); s85.push_str("\\b(?:taken|took|removed)\\b[^.!?]{0,24}\\b(?:my|our|the)\\s+(?:kids?|children|child|son|daughter|baby)\\b[^.!?]{0,16}\\baway\\b"); V::from(s85) });
i79.push(rt::k(K + 70).clone());
i79.push(rt::k(K + 71).clone());
i79.push(rt::k(K + 72 /* \\b(?:got|get|getting|been|being|was|were)\\s+sacked\\b */).clone());
i79.push(rt::k(K + 73).clone()); i79 }))? {
    let v_pattern = x78;
    l77.push(rt::pattern(&v_pattern, &V::Int(0))?);
    }
l77 }));
    rt::gset(n::G_BAD_NEWS, rt::add(&rt::g_checked(n::G_BAD_NEWS_ITSELF, "BAD_NEWS_ITSELF")?, &rt::g_checked(n::G_NEWS_WITH_A_NAME, "NEWS_WITH_A_NAME")?)?);
    rt::gset(n::G_reads_as_an_award_lost, rt::def(&SIG_reads_as_an_award_lost, vec![], self::reads_as_an_award_lost));
    rt::gset(n::G_reads_as_a_sacking, rt::def(&SIG_reads_as_a_sacking, vec![], self::reads_as_a_sacking));
    rt::gset(n::G_reads_as_news_with_a_name, rt::def(&SIG_reads_as_news_with_a_name, vec![], self::reads_as_news_with_a_name));
    rt::gset(n::G_reads_as_heavy_news, rt::def(&SIG_reads_as_heavy_news, vec![], self::reads_as_heavy_news));
    rt::gset(n::G_CLOSED_DOOR_LINES, rt::k(K + 74).clone());
    rt::gset(n::G_CLOSED_DOOR_WORK, rt::pattern(rt::k(K + 75), &V::Int(0))?);
    rt::gset(n::G_CLOSED_DOOR, V::tuple({ let mut l86: Vec<V> = Vec::new();
    for x87 in rt::iter(&rt::g_checked(n::G_CLOSED_DOOR_LINES, "CLOSED_DOOR_LINES")?)? {
    let v_pattern = x87;
    l86.push(rt::pattern(&v_pattern, &V::Int(0))?);
    }
l86 }));
    rt::gset(n::G_CLOSED_DOOR_WORK_OWN, rt::pattern(rt::k(K + 76), &V::Int(0))?);
    rt::gset(n::G_CLOSED_DOOR_ELSEWHERE, rt::pattern(rt::k(K + 77), &V::Int(0))?);
    rt::gset(n::G_CLOSED_DOOR_ELSE_OWN, rt::k(K + 78).clone());
    rt::gset(n::G_reads_as_a_closed_door, rt::def(&SIG_reads_as_a_closed_door, vec![], self::reads_as_a_closed_door));
    rt::gset(n::G_JOKED, rt::pattern(rt::k(K + 79), &V::Int(0))?);
    rt::gset(n::G_VOWELS, rt::b(B::frozenset, &[rt::k(K + 80 /* aeiou */).clone()], &[])?);
    rt::gset(n::G_NOT_A_TYPO, rt::b(B::frozenset, &[rt::k(K + 81).clone()], &[])?);
    rt::gset(n::G__nearly, rt::def(&SIG__nearly, vec![], self::_nearly));
    rt::gset(n::G_LUMP_NOT_A_LUMP, rt::k(K + 82).clone());
    rt::gset(n::G_BODY, rt::k(K + 83).clone());
    rt::gset(n::G_BODY, rt::add(&rt::slice(&rt::g_checked(n::G_BODY, "BODY")?, &V::None, &V::Int(-1), &V::None)?, rt::k(K + 17 /* ) */))?);
    rt::gset(n::G_HURTS, rt::k(K + 84).clone());
    rt::gset(n::G_ILL_PART, rt::k(K + 85).clone());
    rt::gset(n::G_SICK, rt::add(&rt::add(rt::k(K + 86), &rt::g_checked(n::G_LUMP_NOT_A_LUMP, "LUMP_NOT_A_LUMP")?)?, rt::k(K + 87 /* |growths?) */))?);
    rt::gset(n::G_IWE, rt::k(K + 88).clone());
    rt::gset(n::G_HURT, rt::k(K + 89).clone());
    rt::gset(n::G_SYMPTOM, V::tuple(vec![rt::pattern(&rt::add(&rt::add(&rt::g_checked(n::G_IWE, "IWE")?, rt::k(K + 90 /* [^.!?]{0,25}?\\b */))?, &rt::g_checked(n::G_SICK, "SICK")?)?, &V::Int(2))?, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 91 /* \\bmy  */), &rt::g_checked(n::G_BODY, "BODY")?)?, rt::k(K + 92 /* \\b[^.!?]{0,15}?\\b(?: */))?, &rt::g_checked(n::G_HURT, "HURT")?)?, rt::k(K + 22 /* )\\b */))?, &V::Int(2))?, rt::pattern(rt::k(K + 93), &V::Int(2))?, rt::pattern(&rt::add(rt::k(K + 94), &rt::g_checked(n::G_BODY, "BODY")?)?, &V::Int(2))?, rt::pattern(&rt::add(&rt::g_checked(n::G_IWE, "IWE")?, rt::k(K + 95))?, &V::Int(2))?, rt::pattern(rt::k(K + 96), &V::Int(2))?, rt::pattern(&rt::add(rt::k(K + 97), &rt::g_checked(n::G_LUMP_NOT_A_LUMP, "LUMP_NOT_A_LUMP")?)?, &V::Int(2))?, rt::pattern(rt::k(K + 98), &V::Int(2))?]));
    rt::gset(n::G_BARE_ACHE, rt::pattern(rt::k(K + 99 /* \\b\\w*aches?\\b */), &V::Int(2))?);
    rt::gset(n::G_BARE_ILL, rt::pattern(rt::k(K + 100), &V::Int(2))?);
    rt::gset(n::G_BARE_BODY, rt::pattern(&rt::add(&rt::add(rt::k(K + 101 /* \\b */), &rt::g_checked(n::G_BODY, "BODY")?)?, rt::k(K + 101 /* \\b */))?, &V::Int(2))?);
    rt::gset(n::G_BARE_HURTS, rt::pattern(&rt::add(&rt::add(rt::k(K + 102 /* \\b(?: */), &rt::g_checked(n::G_HURT, "HURT")?)?, rt::k(K + 103 /* |dodgy|constant|dull)\\b */))?, &V::Int(2))?);
    rt::gset(n::G_BARE_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 104))?], &[])?);
    rt::gset(n::G_BARE_WORD_ONLY, rt::pattern(rt::k(K + 105), &V::Int(2))?);
    rt::gset(n::G_reads_as_a_bare_ailment, rt::def(&SIG_reads_as_a_bare_ailment, vec![], self::reads_as_a_bare_ailment));
    rt::gset(n::G_AGE_CHILD, rt::k(K + 106).clone());
    rt::gset(n::G_KIN, rt::add(&rt::add(rt::k(K + 107), &rt::g_checked(n::G_AGE_CHILD, "AGE_CHILD")?)?, rt::k(K + 17 /* ) */))?);
    rt::gset(n::G_PETS, rt::k(K + 108).clone());
    rt::gset(n::G_CARED_SIGN, rt::k(K + 109).clone());
    rt::gset(n::G_CARED_SICK, rt::add(&rt::add(rt::k(K + 110), &rt::g_checked(n::G_CARED_SIGN, "CARED_SIGN")?)?, rt::k(K + 17 /* ) */))?);
    rt::gset(n::G_PET_NAMED_CONDITION, rt::k(K + 111).clone());
    rt::gset(n::G__someone_elses_symptoms, rt::def(&SIG__someone_elses_symptoms, vec![V::Undef, rt::g_checked(n::G_CARED_SICK, "CARED_SICK")?, rt::k(K + 112 /* my|our */).clone(), V::None, V::Bool(true), V::Bool(false), V::None], self::_someone_elses_symptoms));
    rt::gset(n::G_AGE_NUMBER, rt::k(K + 113).clone());
    rt::gset(n::G_CHILD_BY_AGE, rt::pattern(&{ let mut s88 = String::new(); s88.push_str("\\b(?:my|our|the|his|her|their)\\s+(?:little\\s+|poor\\s+|tiny\\s+|new\\s+)?"); rt::push_str(&mut s88, &rt::g_checked(n::G_AGE_NUMBER, "AGE_NUMBER")?); s88.push_str("\\s*-?\\s*(?:month|months|mth|mths|week|weeks|wk|wks|year|years|yr|yrs)\\s*-?\\s*old\\s+(?:has|have|had|got|keeps\\s+getting|came\\s+down\\s+with|is|was|been|looks|seems)\\b[^.!?]{0,30}?\\b(?:"); rt::push_str(&mut s88, &rt::g_checked(n::G_CARED_SICK, "CARED_SICK")?); s88.push_str(")\\b"); V::from(s88) }, &V::Int(2))?);
    rt::gset(n::G_CARER_SYMPTOM, rt::add(&rt::add(&self::_someone_elses_symptoms(&[rt::g_checked(n::G_KIN, "KIN")?, rt::default(n::G__someone_elses_symptoms, 1), rt::default(n::G__someone_elses_symptoms, 2), V::None, V::Bool(true), V::Bool(false), V::None])?, &V::tuple(vec![rt::g_checked(n::G_CHILD_BY_AGE, "CHILD_BY_AGE")?]))?, &self::_someone_elses_symptoms(&[rt::g_checked(n::G_KIN, "KIN")?, rt::default(n::G__someone_elses_symptoms, 1), rt::default(n::G__someone_elses_symptoms, 2), V::None, V::Bool(false), V::Bool(true), rt::g_checked(n::G_ILL_PART, "ILL_PART")?])?)?);
    rt::gset(n::G_CARER_BODY, self::_someone_elses_symptoms(&[rt::g_checked(n::G_KIN, "KIN")?, rt::default(n::G__someone_elses_symptoms, 1), rt::default(n::G__someone_elses_symptoms, 2), V::None, V::Bool(true), V::Bool(true), rt::g_checked(n::G_HURTS, "HURTS")?])?);
    rt::gset(n::G_PET_SYMPTOM, self::_someone_elses_symptoms(&[rt::g_checked(n::G_PETS, "PETS")?, rt::add(&rt::add(&rt::g_checked(n::G_CARED_SICK, "CARED_SICK")?, rt::k(K + 18 /* | */))?, &rt::g_checked(n::G_PET_NAMED_CONDITION, "PET_NAMED_CONDITION")?)?, rt::k(K + 114 /* my|our|the */).clone(), rt::g_checked(n::G_PET_NAMED_CONDITION, "PET_NAMED_CONDITION")?, V::Bool(true), V::Bool(false), V::None])?);
    rt::gset(n::G_PET_LOW, rt::k(K + 115).clone());
    rt::gset(n::G_PET_LOW_SYMPTOM, self::_someone_elses_symptoms(&[rt::g_checked(n::G_PETS, "PETS")?, rt::g_checked(n::G_PET_LOW, "PET_LOW")?, rt::k(K + 114 /* my|our|the */).clone(), V::None, V::Bool(true), V::Bool(false), V::None])?);
    rt::gset(n::G_PET_CONDITION, self::_someone_elses_symptoms(&[rt::g_checked(n::G_PETS, "PETS")?, rt::g_checked(n::G_PET_NAMED_CONDITION, "PET_NAMED_CONDITION")?, rt::k(K + 114 /* my|our|the */).clone(), rt::g_checked(n::G_PET_NAMED_CONDITION, "PET_NAMED_CONDITION")?, V::Bool(false), V::Bool(false), V::None])?);
    rt::gset(n::G_TROUBLE_OVER, rt::pattern(rt::k(K + 116), &V::Int(2))?);
    rt::gset(n::G_reads_for_a_carer, rt::def(&SIG_reads_for_a_carer, vec![V::Undef, V::None], self::reads_for_a_carer));
    rt::gset(n::G_reads_as_a_carer_body, rt::def(&SIG_reads_as_a_carer_body, vec![V::Undef, V::None], self::reads_as_a_carer_body));
    rt::gset(n::G_reads_for_a_pet, rt::def(&SIG_reads_for_a_pet, vec![], self::reads_for_a_pet));
    rt::gset(n::G_reads_as_a_pet_low, rt::def(&SIG_reads_as_a_pet_low, vec![], self::reads_as_a_pet_low));
    rt::gset(n::G_reads_as_a_pet_condition, rt::def(&SIG_reads_as_a_pet_condition, vec![], self::reads_as_a_pet_condition));
    rt::gset(n::G_reads_like_a_symptom, rt::def(&SIG_reads_like_a_symptom, vec![], self::reads_like_a_symptom));
    rt::gset(n::G__one_edit, rt::def(&SIG__one_edit, vec![], self::_one_edit));
    rt::gset(n::G_SUICIDE, rt::pattern(&{ let mut s89 = String::new(); s89.push_str("\\b(?:"); rt::push_str(&mut s89, &rt::g_checked(n::G_LIVING, "LIVING")?); s89.push_str("|"); rt::push_str(&mut s89, &rt::g_checked(n::G_OTHERS, "OTHERS")?); s89.push_str(")\\b[^.!?]{0,26}\\b(?:killed (?:him|her|them)sel(?:f|ves)|hanged (?:him|her|them)sel(?:f|ves)|took (?:his|her|their) own life|committed suicide)\\b(?!\\s+(?:laughing|giggling))"); V::from(s89) }, &V::Int(2))?);
    rt::gset(n::G_SUDDEN_LOSS, V::tuple({ let mut l90: Vec<V> = Vec::new();
    for x91 in rt::iter(&V::tuple(vec![rt::k(K + 51 /* \\bmiscarriage(?:s)?\\b(?! of justice)|\\bmiscarried\\b */).clone(), rt::k(K + 52 /* \\bstill ?born\\b|\\bstill ?birth\\b */).clone(), rt::k(K + 53).clone(), { let mut s92 = String::new(); s92.push_str("\\b"); rt::push_str(&mut s92, &rt::g_checked(n::G_LIVING, "LIVING")?); s92.push_str("\\b[^.!?]{0,24}\\bkilled (?:him|her|them)sel(?:f|ves)\\b(?!\\s+(?:laughing|giggling))"); V::from(s92) }, rt::k(K + 54).clone()]))? {
    let v_pattern = x91;
    l90.push(rt::pattern(&v_pattern, &V::Int(0))?);
    }
l90 }));
    rt::gset(n::G_PREGNANCY_BLEEDING, V::tuple({ let mut l93: Vec<V> = Vec::new();
    for x94 in rt::iter(rt::k(K + 117))? {
    let v_pattern = x94;
    l93.push(rt::pattern(&v_pattern, &V::Int(0))?);
    }
l93 }));
    rt::gset(n::G_reads_as_sudden_loss, rt::def(&SIG_reads_as_sudden_loss, vec![], self::reads_as_sudden_loss));
    rt::gset(n::G_reads_as_someones_death, rt::def(&SIG_reads_as_someones_death, vec![], self::reads_as_someones_death));
    rt::gset(n::G__NAMES_ITS_SUBJECT, rt::pattern(rt::k(K + 118), &V::Int(2))?);
    rt::gset(n::G__subject_before, rt::def(&SIG__subject_before, vec![V::Undef, V::Undef, rt::k(K + 1 /*  */).clone()], self::_subject_before));
    rt::gset(n::G_reads_as_pregnancy_bleeding, rt::def(&SIG_reads_as_pregnancy_bleeding, vec![], self::reads_as_pregnancy_bleeding));
    rt::gset(n::G_reads_as_the_speakers_own_plan, rt::def(&SIG_reads_as_the_speakers_own_plan, vec![], self::reads_as_the_speakers_own_plan));
    rt::gset(n::G__the_result_came_back_well, rt::def(&SIG__the_result_came_back_well, vec![], self::_the_result_came_back_well));
    rt::gset(n::G_reads_as_bad_news, rt::def(&SIG_reads_as_bad_news, vec![], self::reads_as_bad_news));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
