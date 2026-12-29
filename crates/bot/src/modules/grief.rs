//! Generated from `bot/modules/grief.py` by tools/py2rs.py.
//!
//! A loss does not end when the sympathy is said: the next few turns are still about it.
//!
//! The composer reads a death and answers it well (bot/compose/loss.py), but it reads one line at
//! a time. The lines people actually send next — "it was really sudden", "he was 14", "i keep
//! thinking i should have visited more", "i cant sleep properly" — came back as small talk ("Got
//! it. Is there anything you'd like a hand with?"), which reads as if the previous turn never
//! happened. This keeps the loss in `memory["loss"]` and answers those short remarks inside it,
//! naming the person each time, for a few turns.
//!
//! It answers nothing else. A new line about a death is the composer's (it says the sympathy, and
//! the arbiter gives it the turn); a line with no cue, or one that has turned to another subject,
//! passes to the modules that know about that subject.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 451;
const K: u32 = 69479;

/// Where this module keeps its names.
pub mod n {
    pub const G_copy: u32 = 35140;
    pub const G_re: u32 = 35141;
    pub const G_loss: u32 = 35142;
    pub const G_compose_pick: u32 = 35143;
    pub const G_lookup: u32 = 35144;
    pub const G_PRIORITY: u32 = 35145;
    pub const G_ANSWERS: u32 = 35146;
    pub const G_ANSWERS_INSTEAD: u32 = 35147;
    pub const G_defers_to: u32 = 35148;
    pub const G_DEFERS_TO: u32 = 35149;
    pub const G_REMEMBER: u32 = 35150;
    pub const G_SHORT: u32 = 35151;
    pub const G_POSSESSIVE: u32 = 35152;
    pub const G_SUDDEN: u32 = 35153;
    pub const G_EXPECTED: u32 = 35154;
    pub const G_SLEEP: u32 = 35155;
    pub const G_GUILT: u32 = 35156;
    pub const G_HARD: u32 = 35157;
    pub const G_CRYING: u32 = 35158;
    pub const G_TALK_ABOUT: u32 = 35159;
    pub const G__LIVING: u32 = 35160;
    pub const G_MISSING: u32 = 35161;
    pub const G_TALK_TO_SOMEONE: u32 = 35162;
    pub const G_CANT_TALK: u32 = 35163;
    pub const G_SIGNS: u32 = 35164;
    pub const G_AGE: u32 = 35165;
    pub const G_AGE_NUMBER: u32 = 35166;
    pub const G_SHORT_LIFE: u32 = 35167;
    pub const G_ANIMAL_SPAN: u32 = 35168;
    pub const G_BELONGINGS: u32 = 35169;
    pub const G_EULOGY_WRITE: u32 = 35170;
    pub const G_EULOGY: u32 = 35171;
    pub const G_ARRANGEMENTS: u32 = 35172;
    pub const G_REGISTER: u32 = 35173;
    pub const G_COST: u32 = 35174;
    pub const G_WORK_PRESSURE_REPLIES: u32 = 35175;
    pub const G_WORK_REPLIES: u32 = 35176;
    pub const G_PROBATE: u32 = 35177;
    pub const G_PROBATE_REPLIES: u32 = 35178;
    pub const G_PAPERWORK: u32 = 35179;
    pub const G_ARRANGEMENTS_ELSE: u32 = 35180;
    pub const G_FAMILY: u32 = 35181;
    pub const G_TELL: u32 = 35182;
    pub const G_TELLING: u32 = 35183;
    pub const G_SAY_TO: u32 = 35184;
    pub const G_WORK: u32 = 35185;
    pub const G_WORK_WORD: u32 = 35186;
    pub const G_WORK_PRESSURE: u32 = 35187;
    pub const G_ADMIN: u32 = 35188;
    pub const G_ADMIN_REPLIES: u32 = 35189;
    pub const G_PRACTICAL: u32 = 35190;
    pub const G_OTHER_PERSON: u32 = 35191;
    pub const G_EMERGENCY: u32 = 35192;
    pub const G_SUDDEN_REPLIES: u32 = 35193;
    pub const G_EXPECTED_REPLIES: u32 = 35194;
    pub const G_SLEEP_REPLIES: u32 = 35195;
    pub const G_GUILT_REPLIES: u32 = 35196;
    pub const G_HARD_REPLIES: u32 = 35197;
    pub const G_TALK_ABOUT_REPLIES: u32 = 35198;
    pub const G_CRYING_REPLIES: u32 = 35199;
    pub const G_MISSING_REPLIES: u32 = 35200;
    pub const G_CANT_TALK_REPLIES: u32 = 35201;
    pub const G_SIGNS_REPLIES: u32 = 35202;
    pub const G_AGE_REPLIES: u32 = 35203;
    pub const G_PET_OLD_REPLIES: u32 = 35204;
    pub const G_PET_YOUNG_REPLIES: u32 = 35205;
    pub const G_YOUNG_AGE_REPLIES: u32 = 35206;
    pub const G_BELONGINGS_REPLIES: u32 = 35207;
    pub const G_REGISTER_REPLIES: u32 = 35208;
    pub const G_COST_REPLIES: u32 = 35209;
    pub const G_ARRANGEMENTS_REPLIES: u32 = 35210;
    pub const G_PAPERWORK_REPLIES: u32 = 35211;
    pub const G_FAMILY_REPLIES: u32 = 35212;
    pub const G_TELLING_REPLIES: u32 = 35213;
    pub const G_SAY_TO_REPLIES: u32 = 35214;
    pub const G_TELL_REPLIES: u32 = 35215;
    pub const G_COMPANY_REPLIES: u32 = 35216;
    pub const G_DOUBT_IT: u32 = 35217;
    pub const G_DOUBT_ME: u32 = 35218;
    pub const G_DOUBT_IT_REPLIES: u32 = 35219;
    pub const G_DOUBT_ME_REPLIES: u32 = 35220;
    pub const G_OPEN_ASK: u32 = 35221;
    pub const G_OPEN_ASK_REPLIES: u32 = 35222;
    pub const G__words: u32 = 35223;
    pub const G__who: u32 = 35224;
    pub const G__record: u32 = 35225;
    pub const G_THANKS_LINE: u32 = 35226;
    pub const G_LOSS_SPEAKERS: u32 = 35227;
    pub const G__still_here: u32 = 35228;
    pub const G__next_to_the_loss: u32 = 35229;
    pub const G__remembered: u32 = 35230;
    pub const G__age: u32 = 35231;
    pub const G__animal: u32 = 35232;
    pub const G__any_animal: u32 = 35233;
    pub const G__young: u32 = 35234;
    pub const G__age_pool: u32 = 35235;
    pub const G__word: u32 = 35236;
    pub const G__fill: u32 = 35237;
    pub const G_PERSON_ONLY: u32 = 35238;
    pub const G_ANIMAL_PAPERWORK_REPLIES: u32 = 35239;
    pub const G_respond: u32 = 35240;
    pub const G_ASK_OPENERS: u32 = 35241;
    pub const G__asks: u32 = 35242;
    pub const G__composer_pool: u32 = 35243;
    pub const G_observe: u32 = 35244;
    pub const G__the_answer_says_the_animal: u32 = 35245;
    pub const G_PET_LOSS: u32 = 35246;
    pub const G__answered_by_the_knowledge_base: u32 = 35247;
    pub const G__pick: u32 = 35248;
}


/// True when the pets entry is the right answer to this line, so it keeps the turn.
pub fn defers_to(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_line = a[1].clone();
    if !(rt::truthy(&crate::compose::loss::a_pet_died(&[v_line.clone()])?) && rt::truthy(&crate::compose::loss::asks_about_the_remains(&[v_line.clone(), V::None])?)) {
        return Ok(V::Bool(false));
    }
    return Ok({ let o1 = V::Bool(!rt::truthy(&crate::compose::loss::names_a_feeling(&[v_line.clone()])?)); if rt::truthy(&o1) { o1 } else { crate::compose::loss::feeling_about_the_body(&[v_line.clone()])? } });
}
static SIG_defers_to: rt::Sig = rt::Sig { name: "defers_to", params: &["reply", "line"], positional: 2, vararg: false, kwarg: false };

/// The line as words: lower case, apostrophes flattened, punctuation off the ends.
pub fn _words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    v_text = rt::method(&rt::lower(&rt::str(&{ let o2 = v_text.clone(); if rt::truthy(&o2) { o2 } else { rt::k(K + 0 /*  */).clone() } }))?, "replace", &[rt::k(K + 1 /* ’ */).clone(), rt::k(K + 2 /* ' */).clone()], &[])?;
    return Ok(V::list({ let mut l3: Vec<V> = Vec::new();
    for x4 in rt::iter(&rt::split(&v_text)?)? {
    let v_word = x4;
    if !rt::truthy(&rt::method(&v_word, "strip", &[rt::k(K + 3 /* .,!?;:\"'() */).clone()], &[])?) { continue; }
    l3.push(rt::method(&v_word, "strip", &[rt::k(K + 3 /* .,!?;:\"'() */).clone()], &[])?);
    }
l3 }));
}
static SIG__words: rt::Sig = rt::Sig { name: "_words", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// (the one who died, said back as the user would — "your nan" — and whether it is a pet),
/// or (None, False) when the line names neither.
pub fn _who(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_animal = V::Undef;
    let mut v_word = V::Undef;
    let mut v_singular = V::Undef;
    v_animal = crate::compose::loss::the_animal(&[rt::method(rt::k(K + 4 /*   */), "join", &[v_words.clone()], &[])?])?;
    if rt::truthy(&v_animal) {
        return Ok(V::tuple(vec![rt::add(rt::k(K + 5 /* your  */), &v_animal)?, V::Bool(true)]));
    }
    'l6: for x5 in rt::iter(&v_words)? {
        v_word = x5;
        v_singular = if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 6 /* s */).clone()], &[])?) && rt::contains(&rt::g(crate::compose::loss::n::G_PET_WORDS), &rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?)?) { rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)? } else { v_word.clone() };
        if (rt::contains(&rt::g(crate::compose::loss::n::G_PEOPLE), &v_singular)? || rt::contains(&rt::g(crate::compose::loss::n::G_PET_WORDS), &v_singular)?) {
            return Ok(V::tuple(vec![rt::add(rt::k(K + 5 /* your  */), &v_singular)?, V::Bool(rt::contains(&rt::g(crate::compose::loss::n::G_PET_WORDS), &v_singular)?)]));
        }
    }
    return Ok(rt::k(K + 7).clone());
}
static SIG__who: rt::Sig = rt::Sig { name: "_who", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// Write the loss this turn is about, so the turns after it are read in it.
pub fn _record(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_who = V::Undef;
    let mut v_pet = V::Undef;
    if (!rt::isa(&v_text, &[B::str]) || !rt::truthy(&rt::strip(&v_text)?)) {
        return Ok(V::None);
    }
    v_clean = rt::method(rt::k(K + 4 /*   */), "join", &[self::_words(&[v_text.clone()])?], &[])?;
    if (!rt::truthy(&v_clean) || !rt::truthy(&crate::compose::loss::reads_as_loss(&[v_clean.clone(), V::None, V::Bool(false)])?)) {
        return Ok(V::None);
    }
    if !rt::eq_str(&crate::compose::loss::whose(&[v_clean.clone()])?, "own") {
        return Ok(V::None);
    }
    let w7 = self::_who(&[self::_words(&[v_text.clone()])?])?;
    let u7 = rt::unpack(&w7, 2)?;
    v_who = u7[0].clone();
    v_pet = u7[1].clone();
    if !rt::truthy(&v_who) {
        return Ok(V::None);
    }
    let w10 = { let mut d8 = rt::Dict::default();
rt::dict_put(&mut d8, rt::k(K + 9 /* who */).clone(), v_who.clone())?;
rt::dict_put(&mut d8, rt::k(K + 10 /* pet */).clone(), v_pet.clone())?;
rt::dict_put(&mut d8, rt::k(K + 11 /* turn */).clone(), V::int(rt::len(&{ let o9 = rt::get(&v_memory, rt::k(K + 12 /* turns */))?; if rt::truthy(&o9) { o9 } else { V::list(vec![]) } })?))?;
rt::dict_put(&mut d8, rt::k(K + 13 /* ahead */).clone(), crate::compose::loss::is_dying_now(&[v_clean.clone()])?)?;
V::dict(d8) };
    rt::set_index(&v_memory, rt::k(K + 14 /* loss */), w10)?;
    Ok(V::None)
}
static SIG__record: rt::Sig = rt::Sig { name: "_record", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the turn before this one was about the loss (either speaker), so a thanks
/// belongs here and not to the small-talk module.
pub fn _still_here(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    v_turns = V::list({ let mut l11: Vec<V> = Vec::new();
    for x12 in rt::iter(&{ let o13 = rt::get(&v_memory, rt::k(K + 12 /* turns */))?; if rt::truthy(&o13) { o13 } else { V::list(vec![]) } })? {
    let v_t = x12;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l11.push(v_t.clone());
    }
l11 });
    if !rt::truthy(&v_turns) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::contains(&rt::g(n::G_LOSS_SPEAKERS), &rt::str(&{ let o14 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 15 /* module */))?; if rt::truthy(&o14) { o14 } else { rt::k(K + 0 /*  */).clone() } }))?));
}
static SIG__still_here: rt::Sig = rt::Sig { name: "_still_here", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the loss is the thing in hand, not just somewhere in the thread.
///
/// A short doubt ("am i ok", "is that bad") is about the loss only when the loss is what was
/// just being talked about: either the last reply was this module's own, or the line before the
/// doubt reads as grief itself. A promotion, a broken boiler or a child's temperature said
/// between a death and "is that bad" is that subject's turn - the pools would otherwise read
/// every doubt in a bereaved thread as a doubt about grief, which is how "my dad died last week"
/// / "my boiler is broken" / "is that bad" got the waves of grief.
pub fn _next_to_the_loss(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_record = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_previous = V::Undef;
    v_turns = V::list({ let mut l15: Vec<V> = Vec::new();
    for x16 in rt::iter(&{ let o17 = rt::get(&v_memory, rt::k(K + 12 /* turns */))?; if rt::truthy(&o17) { o17 } else { V::list(vec![]) } })? {
    let v_t = x16;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l15.push(v_t.clone());
    }
l15 });
    if !rt::truthy(&v_turns) {
        return Ok(V::Bool(false));
    }
    if (rt::isa(&v_record, &[B::dict]) && rt::eq(&rt::get(&v_record, rt::k(K + 16 /* replied */))?, &rt::sub(&V::int(rt::len(&v_turns)?), &V::Int(1))?)) {
        return Ok(V::Bool(true));
    }
    if rt::contains(&rt::g(n::G_LOSS_SPEAKERS), &rt::str(&{ let o18 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 15 /* module */))?; if rt::truthy(&o18) { o18 } else { rt::k(K + 0 /*  */).clone() } }))? {
        return Ok(V::Bool(true));
    }
    v_previous = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::str(&{ let o19 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 17 /* user */))?; if rt::truthy(&o19) { o19 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_previous) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&crate::compose::loss::reads_as_loss(&[v_previous.clone(), V::None, V::Bool(false)])?) || rt::truthy(&rt::method(&rt::g(n::G_FAMILY), "search", &[v_previous.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_GUILT), "search", &[v_previous.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_CRYING), "search", &[v_previous.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_SLEEP), "search", &[v_previous.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_HARD), "search", &[v_previous.clone()], &[])?))));
}
static SIG__next_to_the_loss: rt::Sig = rt::Sig { name: "_next_to_the_loss", params: &["record", "memory"], positional: 2, vararg: false, kwarg: false };

/// The loss the last few turns were about, or None when it is older than that.
pub fn _remembered(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_record = V::Undef;
    v_record = rt::get(&v_memory, rt::k(K + 14 /* loss */))?;
    if (!rt::isa(&v_record, &[B::dict]) || !rt::truthy(&rt::get(&v_record, rt::k(K + 9 /* who */))?)) {
        return Ok(V::None);
    }
    if rt::lt(&rt::method(&v_record, "get", &[rt::k(K + 11 /* turn */).clone(), V::Int(0)], &[])?, &rt::sub(&V::int(rt::len(&{ let o20 = rt::get(&v_memory, rt::k(K + 12 /* turns */))?; if rt::truthy(&o20) { o20 } else { V::list(vec![]) } })?), &rt::g(n::G_REMEMBER))?)? {
        return Ok(V::None);
    }
    return Ok(v_record.clone());
}
static SIG__remembered: rt::Sig = rt::Sig { name: "_remembered", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The number the line gives, or None.
pub fn _age(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_match = V::Undef;
    v_match = rt::method(&rt::g(n::G_AGE_NUMBER), "search", &[v_clean.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    return Ok(rt::b(B::int, &[{ let o22 = rt::method(&v_match, "group", &[V::Int(1)], &[])?; if rt::truthy(&o22) { o22 } else { { let o21 = rt::method(&v_match, "group", &[V::Int(2)], &[])?; if rt::truthy(&o21) { o21 } else { rt::add(&rt::method(&v_match, "group", &[V::Int(3)], &[])?, rt::k(K + 18 /* 0 */))? } } } }], &[])?);
}
static SIG__age: rt::Sig = rt::Sig { name: "_age", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The animal the loss is about, or None when it is a person.
pub fn _animal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_who = a[0].clone();
    let mut v_word = V::Undef;
    'l24: for x23 in rt::iter(&rt::b(B::sorted, &[rt::g(n::G_ANIMAL_SPAN)], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
        v_word = x23;
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 19 /* \\b */), &v_word)?, rt::k(K + 19 /* \\b */))?, { let o25 = v_who.clone(); if rt::truthy(&o25) { o25 } else { rt::k(K + 0 /*  */).clone() } }, V::Int(2)], &[])?) {
            return Ok(v_word.clone());
        }
    }
    return Ok(V::None);
}
static SIG__animal: rt::Sig = rt::Sig { name: "_animal", params: &["who"], positional: 1, vararg: false, kwarg: false };

/// The animal, named or generic: "my pet died" is a pet as much as "my dog died" is.
pub fn _any_animal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_who = a[0].clone();
    let mut v_animal = V::Undef;
    v_animal = self::_animal(&[v_who.clone()])?;
    if rt::truthy(&v_animal) {
        return Ok(v_animal.clone());
    }
    return Ok(if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 20 /* \\b(?:your )?pets?\\b */).clone(), { let o26 = v_who.clone(); if rt::truthy(&o26) { o26 } else { rt::k(K + 0 /*  */).clone() } }, V::Int(2)], &[])?) { rt::k(K + 10 /* pet */).clone() } else { V::None });
}
static SIG__any_animal: rt::Sig = rt::Sig { name: "_any_animal", params: &["who"], positional: 1, vararg: false, kwarg: false };

/// Whether the age in the line is a life cut short rather than a long one.
///
/// Against the animal's own span for a pet, and against a person's for a person.
pub fn _young(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_who = a[1].clone();
    let mut v_number = V::Undef;
    let mut v_animal = V::Undef;
    v_number = self::_age(&[v_clean.clone()])?;
    if rt::is_none(&v_number) {
        return Ok(V::Bool(false));
    }
    v_animal = self::_animal(&[v_who.clone()])?;
    if rt::truthy(&v_animal) {
        return Ok(V::Bool(rt::lt(&v_number, &rt::mul(&rt::index(&rt::g(n::G_ANIMAL_SPAN), &v_animal)?, &V::Float(0.8))?)?));
    }
    return Ok(V::Bool(rt::lt(&v_number, &rt::g(n::G_SHORT_LIFE))?));
}
static SIG__young: rt::Sig = rt::Sig { name: "_young", params: &["clean", "who"], positional: 2, vararg: false, kwarg: false };

/// The pool the age asks for, filled with the number and the animal the loss is about.
pub fn _age_pool(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_who = a[1].clone();
    let mut v_number = V::Undef;
    let mut v_animal = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_filled = V::Undef;
    let mut v_reply = V::Undef;
    v_number = self::_age(&[v_clean.clone()])?;
    v_animal = self::_animal(&[v_who.clone()])?;
    v_pool = if rt::truthy(&self::_young(&[v_clean.clone(), v_who.clone()])?) { rt::g(n::G_YOUNG_AGE_REPLIES) } else { rt::g(n::G_AGE_REPLIES) };
    if rt::truthy(&v_animal) {
        v_pool = if rt::truthy(&self::_young(&[v_clean.clone(), v_who.clone()])?) { rt::g(n::G_PET_YOUNG_REPLIES) } else { rt::g(n::G_PET_OLD_REPLIES) };
    }
    v_filled = V::list(vec![]);
    'l28: for x27 in rt::iter(&v_pool)? {
        v_reply = x27;
        v_reply = rt::method(&rt::method(&v_reply, "replace", &[rt::k(K + 21 /* {who} */).clone(), v_who.clone()], &[])?, "replace", &[rt::k(K + 22 /* {Who} */).clone(), rt::add(&rt::method(&rt::slice(&v_who, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_who, &V::Int(1), &V::None, &V::None)?)?], &[])?;
        v_reply = rt::method(&rt::method(&v_reply, "replace", &[rt::k(K + 23 /* {animal} */).clone(), { let o29 = v_animal.clone(); if rt::truthy(&o29) { o29 } else { rt::k(K + 0 /*  */).clone() } }], &[])?, "replace", &[rt::k(K + 24 /* {Age} */).clone(), self::_word(&[v_number.clone()])?], &[])?;
        let _ = rt::method(&v_filled, "append", &[v_reply.clone()], &[])?;
    }
    return Ok(v_filled.clone());
}
static SIG__age_pool: rt::Sig = rt::Sig { name: "_age_pool", params: &["clean", "who"], positional: 2, vararg: false, kwarg: false };

/// The age as a word, because "14 is a good age" reads like a form.
pub fn _word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_number = a[0].clone();
    let mut v_words = V::Undef;
    v_words = { let mut d30 = rt::Dict::default();
rt::dict_put(&mut d30, V::Int(1), rt::k(K + 25 /* One */).clone())?;
rt::dict_put(&mut d30, V::Int(2), rt::k(K + 26 /* Two */).clone())?;
rt::dict_put(&mut d30, V::Int(3), rt::k(K + 27 /* Three */).clone())?;
rt::dict_put(&mut d30, V::Int(4), rt::k(K + 28 /* Four */).clone())?;
rt::dict_put(&mut d30, V::Int(5), rt::k(K + 29 /* Five */).clone())?;
rt::dict_put(&mut d30, V::Int(6), rt::k(K + 30 /* Six */).clone())?;
rt::dict_put(&mut d30, V::Int(7), rt::k(K + 31 /* Seven */).clone())?;
rt::dict_put(&mut d30, V::Int(8), rt::k(K + 32 /* Eight */).clone())?;
rt::dict_put(&mut d30, V::Int(9), rt::k(K + 33 /* Nine */).clone())?;
rt::dict_put(&mut d30, V::Int(10), rt::k(K + 34 /* Ten */).clone())?;
rt::dict_put(&mut d30, V::Int(11), rt::k(K + 35 /* Eleven */).clone())?;
rt::dict_put(&mut d30, V::Int(12), rt::k(K + 36 /* Twelve */).clone())?;
rt::dict_put(&mut d30, V::Int(13), rt::k(K + 37 /* Thirteen */).clone())?;
rt::dict_put(&mut d30, V::Int(14), rt::k(K + 38 /* Fourteen */).clone())?;
rt::dict_put(&mut d30, V::Int(15), rt::k(K + 39 /* Fifteen */).clone())?;
rt::dict_put(&mut d30, V::Int(16), rt::k(K + 40 /* Sixteen */).clone())?;
rt::dict_put(&mut d30, V::Int(17), rt::k(K + 41 /* Seventeen */).clone())?;
rt::dict_put(&mut d30, V::Int(18), rt::k(K + 42 /* Eighteen */).clone())?;
rt::dict_put(&mut d30, V::Int(19), rt::k(K + 43 /* Nineteen */).clone())?;
rt::dict_put(&mut d30, V::Int(20), rt::k(K + 44 /* Twenty */).clone())?;
V::dict(d30) };
    if rt::is_none(&v_number) {
        return Ok(rt::k(K + 45 /* That */).clone());
    }
    return Ok(rt::method(&v_words, "get", &[v_number.clone(), rt::str(&v_number)], &[])?);
}
static SIG__word: rt::Sig = rt::Sig { name: "_word", params: &["number"], positional: 1, vararg: false, kwarg: false };

pub fn _fill(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_pool = a[0].clone();
    let mut v_who = a[1].clone();
    return Ok(V::list({ let mut l31: Vec<V> = Vec::new();
    for x32 in rt::iter(&v_pool)? {
    let v_reply = x32;
    l31.push(rt::method(&rt::method(&v_reply, "replace", &[rt::k(K + 21 /* {who} */).clone(), v_who.clone()], &[])?, "replace", &[rt::k(K + 22 /* {Who} */).clone(), rt::add(&rt::method(&rt::slice(&v_who, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_who, &V::Int(1), &V::None, &V::None)?)?], &[])?);
    }
l31 }));
}
static SIG__fill: rt::Sig = rt::Sig { name: "_fill", params: &["pool", "who"], positional: 2, vararg: false, kwarg: false };

/// Answer a short remark inside a recent loss, naming the person; else None.
pub fn respond(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_clean = V::Undef;
    let mut v_record = V::Undef;
    let mut v_pool = V::Undef;
    let mut v_practical = V::Undef;
    let mut v_who = V::Undef;
    let mut v_next_to_the_loss = V::Undef;
    let mut v_doubt = V::Undef;
    let mut v_pattern = V::Undef;
    v_words = self::_words(&[v_text.clone()])?;
    if (!rt::truthy(&v_words) || rt::gt(&V::int(rt::len(&v_words)?), &rt::g(n::G_SHORT))?) {
        return Ok(V::None);
    }
    v_clean = rt::method(rt::k(K + 4 /*   */), "join", &[v_words.clone()], &[])?;
    if (rt::truthy(&rt::method(&rt::g(n::G_OTHER_PERSON), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_EMERGENCY), "search", &[v_clean.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&crate::knowledge::lookup::a_colour_is_worn(&[{ let o34 = rt::get(&v_memory, rt::k(K + 46 /* understood */))?; if rt::truthy(&o34) { o34 } else { V::dict(rt::Dict::default()) } }])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(crate::compose::loss::n::G_FUNERAL), "search", &[v_clean.clone()], &[])?) && rt::truthy(&crate::compose::loss::a_part_of_the_day_asked(&[v_clean.clone()])?)) {
        return Ok(V::None);
    }
    v_record = self::_remembered(&[v_memory.clone()])?;
    if !rt::truthy(&v_record) {
        return Ok(V::None);
    }
    if (rt::truthy(&crate::compose::loss::dying_in_the_chat(&[v_memory.clone(), V::Int(6)])?) && (rt::truthy(&rt::method(&rt::g(crate::compose::loss::n::G_SAY_GOODBYE), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_TELLING), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_SAY_TO), "search", &[v_clean.clone()], &[])?))) {
        return Ok(V::None);
    }
    v_pool = if rt::truthy(&rt::method(&rt::g(n::G_SLEEP), "search", &[v_clean.clone()], &[])?) { V::None } else { self::_composer_pool(&[v_text.clone(), v_memory.clone()])? };
    if !rt::is_none(&v_pool) {
        v_practical = { let o37 = { let o38 = self::_asks(&[v_clean.clone()])?; if rt::truthy(&o38) { o38 } else { rt::method(&rt::g(n::G_ADMIN), "search", &[v_clean.clone()], &[])? } }; if !rt::truthy(&o37) { o37 } else { V::Bool({ let mut r35 = false;
        'g35: for x36 in rt::iter(&rt::g(n::G_PRACTICAL))? {
        let v_p = x36;
        if rt::truthy(&rt::method(&v_p, "search", &[v_clean.clone()], &[])?) { r35 = true; break 'g35; }
        }
r35 }) } };
        if !(rt::truthy(&v_practical) && (rt::is(&v_pool, &rt::g(crate::compose::loss::n::G_LOSS_REPLIES)) || rt::truthy(&rt::method(&rt::g(n::G_WORK), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_WORK_PRESSURE), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_TELLING), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_TELL), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ADMIN), "search", &[v_clean.clone()], &[])?))) {
            return Ok(V::None);
        }
    }
    if (rt::truthy(&crate::compose::loss::reads_as_loss(&[v_clean.clone(), V::None, V::Bool(false)])?) && !{ let mut r39 = false;
    'g39: for x40 in rt::iter(&rt::g(n::G_PRACTICAL))? {
    let v_p = x40;
    if rt::truthy(&rt::method(&v_p, "search", &[v_clean.clone()], &[])?) { r39 = true; break 'g39; }
    }
r39 }) {
        return Ok(V::None);
    }
    v_who = rt::index(&v_record, rt::k(K + 9 /* who */))?;
    if (rt::truthy(&rt::method(&rt::g(n::G_CANT_TALK), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_TALK_TO_SOMEONE), "search", &[v_clean.clone()], &[])?)) {
        let w42 = V::int(rt::len(&{ let o41 = rt::get(&v_memory, rt::k(K + 12 /* turns */))?; if rt::truthy(&o41) { o41 } else { V::list(vec![]) } })?);
        rt::set_index(&v_record, rt::k(K + 16 /* replied */), w42)?;
        return Ok(self::_pick(&[self::_fill(&[rt::g(n::G_CANT_TALK_REPLIES), v_who.clone()])?, v_memory.clone(), v_clean.clone()])?);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_OPEN_ASK), "match", &[v_clean.clone()], &[])?) && !{ let mut r43 = false;
    'g43: for x44 in rt::iter(&rt::g(n::G_PRACTICAL))? {
    let v_p = x44;
    if rt::truthy(&rt::method(&v_p, "search", &[v_clean.clone()], &[])?) { r43 = true; break 'g43; }
    }
r43 } && !rt::truthy(&self::_answered_by_the_knowledge_base(&[v_text.clone(), v_memory.clone()])?)) {
        let w46 = V::int(rt::len(&{ let o45 = rt::get(&v_memory, rt::k(K + 12 /* turns */))?; if rt::truthy(&o45) { o45 } else { V::list(vec![]) } })?);
        rt::set_index(&v_record, rt::k(K + 16 /* replied */), w46)?;
        return Ok(self::_pick(&[self::_fill(&[rt::g(n::G_OPEN_ASK_REPLIES), v_who.clone()])?, v_memory.clone(), v_clean.clone()])?);
    }
    v_next_to_the_loss = self::_next_to_the_loss(&[v_record.clone(), v_memory.clone()])?;
    if rt::truthy(&v_next_to_the_loss) {
        'l48: for x47 in rt::iter(&V::tuple(vec![V::tuple(vec![rt::g(n::G_DOUBT_IT), rt::g(n::G_DOUBT_IT_REPLIES)]), V::tuple(vec![rt::g(n::G_DOUBT_ME), rt::g(n::G_DOUBT_ME_REPLIES)])]))? {
            let w49 = x47;
            let u49 = rt::unpack(&w49, 2)?;
            v_doubt = u49[0].clone();
            v_pool = u49[1].clone();
            if rt::truthy(&rt::method(&v_doubt, "match", &[v_clean.clone()], &[])?) {
                let w51 = V::int(rt::len(&{ let o50 = rt::get(&v_memory, rt::k(K + 12 /* turns */))?; if rt::truthy(&o50) { o50 } else { V::list(vec![]) } })?);
                rt::set_index(&v_record, rt::k(K + 16 /* replied */), w51)?;
                return Ok(self::_pick(&[v_pool.clone(), v_memory.clone(), v_clean.clone()])?);
            }
        }
    }
    'l53: for x52 in rt::iter(&V::tuple(vec![V::tuple(vec![rt::g(n::G_FAMILY), rt::g(n::G_FAMILY_REPLIES)]), V::tuple(vec![rt::g(n::G_WORK_PRESSURE), rt::g(n::G_WORK_PRESSURE_REPLIES)]), V::tuple(vec![rt::g(n::G_WORK), rt::g(n::G_WORK_REPLIES)]), V::tuple(vec![rt::g(n::G_TELL), rt::g(n::G_TELL_REPLIES)]), V::tuple(vec![rt::g(n::G_TELLING), rt::g(n::G_TELLING_REPLIES)]), V::tuple(vec![rt::g(n::G_SAY_TO), rt::g(n::G_SAY_TO_REPLIES)]), V::tuple(vec![rt::g(n::G_REGISTER), rt::g(n::G_REGISTER_REPLIES)]), V::tuple(vec![rt::g(n::G_COST), rt::g(n::G_COST_REPLIES)]), V::tuple(vec![rt::g(n::G_PROBATE), rt::g(n::G_PROBATE_REPLIES)]), V::tuple(vec![rt::g(n::G_PAPERWORK), rt::g(n::G_PAPERWORK_REPLIES)]), V::tuple(vec![rt::g(n::G_ADMIN), rt::g(n::G_ADMIN_REPLIES)]), V::tuple(vec![rt::g(n::G_ARRANGEMENTS), rt::g(n::G_ARRANGEMENTS_REPLIES)]), V::tuple(vec![rt::g(n::G_BELONGINGS), rt::g(n::G_BELONGINGS_REPLIES)]), V::tuple(vec![rt::g(n::G_EXPECTED), rt::g(n::G_EXPECTED_REPLIES)]), V::tuple(vec![rt::g(n::G_SUDDEN), rt::g(n::G_SUDDEN_REPLIES)]), V::tuple(vec![rt::g(n::G_SLEEP), rt::g(n::G_SLEEP_REPLIES)]), V::tuple(vec![rt::g(n::G_HARD), rt::g(n::G_HARD_REPLIES)]), V::tuple(vec![rt::g(n::G_TALK_ABOUT), rt::g(n::G_TALK_ABOUT_REPLIES)]), V::tuple(vec![rt::g(n::G_GUILT), rt::g(n::G_GUILT_REPLIES)]), V::tuple(vec![rt::g(n::G_CRYING), rt::g(n::G_CRYING_REPLIES)]), V::tuple(vec![rt::g(n::G_AGE), V::None]), V::tuple(vec![rt::g(n::G_SIGNS), rt::g(n::G_SIGNS_REPLIES)]), V::tuple(vec![rt::g(n::G_MISSING), rt::g(n::G_MISSING_REPLIES)])]))? {
        let w54 = x52;
        let u54 = rt::unpack(&w54, 2)?;
        v_pattern = u54[0].clone();
        v_pool = u54[1].clone();
        if (rt::contains(&rt::g(n::G_PERSON_ONLY), &v_pattern)? && rt::truthy(&self::_any_animal(&[v_who.clone()])?)) {
            if rt::truthy(&self::_the_answer_says_the_animal(&[v_text.clone(), v_memory.clone(), self::_any_animal(&[v_who.clone()])?])?) {
                continue 'l53;
            }
            if rt::truthy(&rt::method(&v_pattern, "search", &[v_clean.clone()], &[])?) {
                let w56 = V::int(rt::len(&{ let o55 = rt::get(&v_memory, rt::k(K + 12 /* turns */))?; if rt::truthy(&o55) { o55 } else { V::list(vec![]) } })?);
                rt::set_index(&v_record, rt::k(K + 16 /* replied */), w56)?;
                return Ok(self::_pick(&[self::_fill(&[rt::g(n::G_ANIMAL_PAPERWORK_REPLIES), v_who.clone()])?, v_memory.clone(), rt::default(n::G__pick, 2)])?);
            }
        }
        if (rt::is(&v_pattern, &rt::g(n::G_ARRANGEMENTS)) && (rt::truthy(&rt::method(&rt::g(n::G_ARRANGEMENTS_ELSE), "search", &[v_clean.clone()], &[])?) || rt::truthy(&crate::compose::loss::a_part_of_the_day_asked(&[v_clean.clone()])?))) {
            continue 'l53;
        }
        if (rt::is(&v_pattern, &rt::g(n::G_ARRANGEMENTS)) && rt::truthy(&rt::method(&rt::g(n::G_EULOGY), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_EULOGY_WRITE), "search", &[v_clean.clone()], &[])?)) {
            continue 'l53;
        }
        if rt::truthy(&rt::method(&v_pattern, "search", &[v_clean.clone()], &[])?) {
            let w58 = V::int(rt::len(&{ let o57 = rt::get(&v_memory, rt::k(K + 12 /* turns */))?; if rt::truthy(&o57) { o57 } else { V::list(vec![]) } })?);
            rt::set_index(&v_record, rt::k(K + 16 /* replied */), w58)?;
            if rt::is_none(&v_pool) {
                v_pool = self::_age_pool(&[v_clean.clone(), v_who.clone()])?;
            }
            return Ok(self::_pick(&[self::_fill(&[v_pool.clone(), v_who.clone()])?, v_memory.clone(), rt::default(n::G__pick, 2)])?);
        }
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_THANKS_LINE), "match", &[v_clean.clone()], &[])?) && rt::truthy(&self::_still_here(&[v_memory.clone()])?)) {
        let w60 = V::int(rt::len(&{ let o59 = rt::get(&v_memory, rt::k(K + 12 /* turns */))?; if rt::truthy(&o59) { o59 } else { V::list(vec![]) } })?);
        rt::set_index(&v_record, rt::k(K + 16 /* replied */), w60)?;
        return Ok(self::_pick(&[self::_fill(&[rt::g(n::G_COMPANY_REPLIES), v_who.clone()])?, v_memory.clone(), rt::default(n::G__pick, 2)])?);
    }
    return Ok(V::None);
}
static SIG_respond: rt::Sig = rt::Sig { name: "respond", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the line asks something, rather than telling the bot the news.
pub fn _asks(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    return Ok(V::Bool((rt::contains(&v_clean, rt::k(K + 47 /* ? */))? || rt::contains(&rt::g(n::G_ASK_OPENERS), &rt::index(&{ let o62 = rt::split(&v_clean)?; if rt::truthy(&o62) { o62 } else { V::list(vec![rt::k(K + 0 /*  */).clone()]) } }, &V::Int(0))?)?)));
}
static SIG__asks: rt::Sig = rt::Sig { name: "_asks", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The pool the composer would answer this line from, or None when it has no line for it.
pub fn _composer_pool(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let r63: Result<(), rt::Exc> = 't63: {
        return Ok(rt::tr!('t63, crate::compose::loss::reply_for(&[v_text.clone(), v_memory.clone(), V::None, V::None, V::None])));
        Ok(())
    };
    if let Err(e63) = r63 {
        {
            return Ok(V::None);
        }
    }
    unreachable!();
}
static SIG__composer_pool: rt::Sig = rt::Sig { name: "_composer_pool", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

pub fn observe(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let _ = self::_record(&[v_text.clone(), v_memory.clone()])?;
    Ok(V::None)
}
static SIG_observe: rt::Sig = rt::Sig { name: "observe", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the answer on the table for this line is about the animal.
///
/// The paperwork pools are a person's, so for an animal they stand down - but only into an
/// answer that is the pet's own. A line that names the species reaches the pet-loss card (the
/// vet, the cremation, the paw print); a bare "where do i register the death" inside a pet's
/// thread reaches the register office for a person, and swapping this module's register line
/// for that one helps nobody.
pub fn _the_answer_says_the_animal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_animal = a[2].clone();
    let mut v_topic = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_got = V::Undef;
    let mut v_low = V::Undef;
    let r64: Result<(), rt::Exc> = 't64: {
        let _ = rt::tr!('t64, rt::import_from(crate::modules::ID, "answers"));
        v_topic = rt::tr!('t64, rt::get(&v_memory, rt::k(K + 48 /* topic */)));
        v_topic = if rt::isa(&v_topic, &[B::dict]) { rt::tr!('t64, rt::method(&v_topic, "get", &[rt::k(K + 49 /* text */).clone(), rt::k(K + 0 /*  */).clone()], &[])) } else { rt::k(K + 0 /*  */).clone() };
        v_asked = if rt::truthy(&v_topic) { rt::tr!('t64, rt::strip(&rt::tr!('t64, rt::add(&rt::tr!('t64, rt::add(&v_topic, rt::k(K + 4 /*   */))), &v_text)))) } else { v_text.clone() };
        v_got = rt::tr!('t64, rt::call(&rt::g(crate::modules::answers::n::G_respond), &[v_asked.clone(), rt::tr!('t64, rt::b(B::copy_deepcopy, &[v_memory.clone()], &[]))], &[]));
        Ok(())
    };
    if let Err(e64) = r64 {
        {
            return Ok(V::Bool(false));
        }
    }
    if rt::isa(&v_got, &[B::dict]) {
        v_got = { let o65 = rt::get(&v_got, rt::k(K + 50 /* reply */))?; if rt::truthy(&o65) { o65 } else { rt::k(K + 0 /*  */).clone() } };
    }
    v_low = rt::lower(&rt::str(&{ let o66 = v_got.clone(); if rt::truthy(&o66) { o66 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if !(rt::contains(&v_low, rt::k(K + 51 /* vet */))? || (rt::truthy(&v_animal) && rt::contains(&v_low, &v_animal)?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_PET_LOSS), "search", &[v_low.clone()], &[])?)));
}
static SIG__the_answer_says_the_animal: rt::Sig = rt::Sig { name: "_the_answer_says_the_animal", params: &["text", "memory", "animal"], positional: 3, vararg: false, kwarg: false };

/// True when the knowledge base has a real answer for this line.
///
/// The modules are asked in order and grief comes before answers, so an open ask claimed here
/// takes away the answer the person was about to get: "my dog is dying" / "where do i start"
/// has the vet, the cremation and the paw print in it, and that is the whole turn. The answer
/// is asked for on a copy of memory so nothing is written twice.
///
/// A bare ask has no thing in it, so the thing the chat is on goes in front of it: "my dog is
/// dying" / "what do i do now" is a question about the dog, and the pet-loss entry answers it
/// once the line carries the dog. Without the join the entry is never reached and the pool of
/// lines for a loss takes a turn that had a real answer.
pub fn _answered_by_the_knowledge_base(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_topic = V::Undef;
    let mut v_asked = V::Undef;
    let r67: Result<(), rt::Exc> = 't67: {
        let _ = rt::tr!('t67, rt::import_from(crate::modules::ID, "answers"));
        v_topic = rt::tr!('t67, rt::get(&v_memory, rt::k(K + 48 /* topic */)));
        v_topic = if rt::isa(&v_topic, &[B::dict]) { rt::tr!('t67, rt::method(&v_topic, "get", &[rt::k(K + 49 /* text */).clone(), rt::k(K + 0 /*  */).clone()], &[])) } else { rt::k(K + 0 /*  */).clone() };
        v_asked = if rt::truthy(&v_topic) { rt::tr!('t67, rt::strip(&rt::tr!('t67, rt::add(&rt::tr!('t67, rt::add(&v_topic, rt::k(K + 4 /*   */))), &v_text)))) } else { v_text.clone() };
        return Ok(V::Bool(rt::truthy(&rt::tr!('t67, rt::call(&rt::g(crate::modules::answers::n::G_respond), &[v_asked.clone(), rt::tr!('t67, rt::b(B::copy_deepcopy, &[v_memory.clone()], &[]))], &[])))));
        Ok(())
    };
    if let Err(e67) = r67 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__answered_by_the_knowledge_base: rt::Sig = rt::Sig { name: "_answered_by_the_knowledge_base", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// One of the replies, not the one the bot said last time.
///
/// `seed_text` is the person's line where the caller has it, so two people asking the same open
/// question in their own words do not get the same sentence just because both are turn two.
pub fn _pick(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_options = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_seed_text = a[2].clone();
    let r68: Result<(), rt::Exc> = 't68: {
        return Ok(rt::tr!('t68, crate::compose::pick(&[rt::tr!('t68, rt::b(B::list, &[v_options.clone()], &[])), v_memory.clone(), v_seed_text.clone()])));
        Ok(())
    };
    if let Err(e68) = r68 {
        {
            return Ok(rt::index(&v_options, &V::Int(0))?);
        }
    }
    unreachable!();
}
static SIG__pick: rt::Sig = rt::Sig { name: "_pick", params: &["options", "memory", "seed_text"], positional: 3, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_loss, rt::import_from(crate::compose::ID, "loss")?);
    rt::gset(n::G_compose_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_lookup, rt::import_from(crate::knowledge::ID, "lookup")?);
    rt::gset(n::G_PRIORITY, V::Int(2100));
    rt::gset(n::G_ANSWERS, rt::k(K + 52).clone());
    rt::gset(n::G_ANSWERS_INSTEAD, rt::k(K + 52).clone());
    rt::gset(n::G_defers_to, rt::def(&SIG_defers_to, vec![], self::defers_to));
    rt::gset(n::G_DEFERS_TO, rt::g(n::G_defers_to));
    rt::gset(n::G_REMEMBER, V::Int(3));
    rt::gset(n::G_SHORT, V::Int(16));
    rt::gset(n::G_POSSESSIVE, rt::pattern(rt::k(K + 53 /* \\b(?:my|our|his|her|their)\\s+$ */), &V::Int(0))?);
    rt::gset(n::G_SUDDEN, rt::pattern(rt::k(K + 54), &V::Int(0))?);
    rt::gset(n::G_EXPECTED, rt::pattern(rt::k(K + 55), &V::Int(0))?);
    rt::gset(n::G_SLEEP, rt::pattern(rt::k(K + 56), &V::Int(0))?);
    rt::gset(n::G_GUILT, rt::pattern(rt::k(K + 57), &V::Int(0))?);
    rt::gset(n::G_HARD, rt::pattern(rt::k(K + 58), &V::Int(0))?);
    rt::gset(n::G_CRYING, rt::pattern(rt::k(K + 59 /* \\b(?:cry|crying|cried|tears|sobbing)\\b|\\bi broke down\\b */), &V::Int(0))?);
    rt::gset(n::G_TALK_ABOUT, rt::pattern(rt::k(K + 60), &V::Int(0))?);
    rt::gset(n::G__LIVING, rt::method(rt::k(K + 61 /* | */), "join", &[rt::b(B::sorted, &[rt::bit_or(&rt::g_checked(crate::compose::loss::n::G_PEOPLE, "PEOPLE")?, &rt::g_checked(crate::compose::loss::n::G_PET_WORDS, "PET_WORDS")?)?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?);
    rt::gset(n::G_MISSING, rt::pattern(&rt::add(&rt::add(rt::k(K + 62 /* \\b(?:miss (?:her|him|them)|i miss my (?: */), &rt::g_checked(n::G__LIVING, "_LIVING")?)?, rt::k(K + 63))?, &V::Int(0))?);
    rt::gset(n::G_TALK_TO_SOMEONE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 64 /* \\b(?:talk|talking|speak|speaking)\\s+(?:to|with)\\s+(?: */), &rt::g_checked(n::G__LIVING, "_LIVING")?)?, rt::k(K + 65))?, &rt::g_checked(n::G__LIVING, "_LIVING")?)?, rt::k(K + 66 /* |my|our|the|his|her|a|an)\\b */))?, &V::Int(0))?);
    rt::gset(n::G_CANT_TALK, rt::pattern(rt::k(K + 67), &V::Int(0))?);
    rt::gset(n::G_SIGNS, rt::pattern(rt::k(K + 68), &V::Int(0))?);
    rt::gset(n::G_AGE, rt::pattern(rt::k(K + 69), &V::Int(0))?);
    rt::gset(n::G_AGE_NUMBER, rt::pattern(rt::k(K + 70), &V::Int(0))?);
    rt::gset(n::G_SHORT_LIFE, V::Int(70));
    rt::gset(n::G_ANIMAL_SPAN, rt::k(K + 71).clone());
    rt::gset(n::G_BELONGINGS, rt::pattern(rt::k(K + 72), &V::Int(0))?);
    rt::gset(n::G_EULOGY_WRITE, rt::pattern(rt::k(K + 73), &V::Int(0))?);
    rt::gset(n::G_EULOGY, rt::pattern(rt::k(K + 74 /* \\b(?:eulogy|eulogies)\\b */), &V::Int(0))?);
    rt::gset(n::G_ARRANGEMENTS, rt::pattern(rt::k(K + 75), &V::Int(0))?);
    rt::gset(n::G_REGISTER, rt::pattern(rt::k(K + 76), &V::Int(0))?);
    rt::gset(n::G_COST, rt::pattern(rt::k(K + 77), &V::Int(0))?);
    rt::gset(n::G_WORK_PRESSURE_REPLIES, rt::k(K + 78).clone());
    rt::gset(n::G_WORK_REPLIES, rt::k(K + 79).clone());
    rt::gset(n::G_PROBATE, rt::pattern(rt::k(K + 80 /* \\b(?:probate|grant of probate|letters of administration)\\b */), &V::Int(0))?);
    rt::gset(n::G_PROBATE_REPLIES, rt::k(K + 81).clone());
    rt::gset(n::G_PAPERWORK, rt::pattern(rt::k(K + 82), &V::Int(0))?);
    rt::gset(n::G_ARRANGEMENTS_ELSE, rt::pattern(rt::k(K + 83), &V::Int(0))?);
    rt::gset(n::G_FAMILY, rt::pattern(rt::k(K + 84), &V::Int(0))?);
    rt::gset(n::G_TELL, rt::pattern(rt::k(K + 85), &V::Int(0))?);
    rt::gset(n::G_TELLING, rt::pattern(rt::k(K + 86), &V::Int(0))?);
    rt::gset(n::G_SAY_TO, rt::pattern(rt::k(K + 87 /* \\bwhat (?:do|should|can) i say\\b|\\bwhat to say\\b */), &V::Int(0))?);
    rt::gset(n::G_WORK, rt::pattern(rt::k(K + 88), &V::Int(0))?);
    rt::gset(n::G_WORK_WORD, rt::k(K + 89).clone());
    rt::gset(n::G_WORK_PRESSURE, rt::pattern(&rt::add(&rt::add(rt::k(K + 90 /* (?:(?=.* */), &rt::g_checked(n::G_WORK_WORD, "WORK_WORD")?)?, rt::k(K + 91))?, &V::Int(0))?);
    rt::gset(n::G_ADMIN, rt::pattern(rt::k(K + 92), &V::Int(0))?);
    rt::gset(n::G_ADMIN_REPLIES, rt::k(K + 93).clone());
    rt::gset(n::G_PRACTICAL, V::tuple(vec![rt::g_checked(n::G_TELL, "TELL")?, rt::g_checked(n::G_TELLING, "TELLING")?, rt::g_checked(n::G_SAY_TO, "SAY_TO")?, rt::g_checked(n::G_WORK_PRESSURE, "WORK_PRESSURE")?, rt::g_checked(n::G_WORK, "WORK")?, rt::g_checked(n::G_REGISTER, "REGISTER")?, rt::g_checked(n::G_COST, "COST")?, rt::g_checked(n::G_PROBATE, "PROBATE")?, rt::g_checked(n::G_ADMIN, "ADMIN")?, rt::g_checked(n::G_PAPERWORK, "PAPERWORK")?, rt::g_checked(n::G_ARRANGEMENTS, "ARRANGEMENTS")?, rt::g_checked(n::G_BELONGINGS, "BELONGINGS")?]));
    rt::gset(n::G_OTHER_PERSON, rt::pattern(rt::k(K + 94), &V::Int(0))?);
    rt::gset(n::G_EMERGENCY, rt::pattern(rt::k(K + 95), &V::Int(0))?);
    rt::gset(n::G_SUDDEN_REPLIES, rt::k(K + 96).clone());
    rt::gset(n::G_EXPECTED_REPLIES, rt::k(K + 97).clone());
    rt::gset(n::G_SLEEP_REPLIES, rt::k(K + 98).clone());
    rt::gset(n::G_GUILT_REPLIES, rt::k(K + 99).clone());
    rt::gset(n::G_HARD_REPLIES, rt::k(K + 100).clone());
    rt::gset(n::G_TALK_ABOUT_REPLIES, rt::k(K + 101).clone());
    rt::gset(n::G_CRYING_REPLIES, rt::k(K + 102).clone());
    rt::gset(n::G_MISSING_REPLIES, rt::k(K + 103).clone());
    rt::gset(n::G_CANT_TALK_REPLIES, rt::k(K + 104).clone());
    rt::gset(n::G_SIGNS_REPLIES, rt::k(K + 105).clone());
    rt::gset(n::G_AGE_REPLIES, rt::k(K + 106).clone());
    rt::gset(n::G_PET_OLD_REPLIES, rt::k(K + 107).clone());
    rt::gset(n::G_PET_YOUNG_REPLIES, rt::k(K + 108).clone());
    rt::gset(n::G_YOUNG_AGE_REPLIES, rt::k(K + 109).clone());
    rt::gset(n::G_BELONGINGS_REPLIES, rt::k(K + 110).clone());
    rt::gset(n::G_REGISTER_REPLIES, rt::k(K + 111).clone());
    rt::gset(n::G_COST_REPLIES, rt::k(K + 112).clone());
    rt::gset(n::G_ARRANGEMENTS_REPLIES, rt::k(K + 113).clone());
    rt::gset(n::G_PAPERWORK_REPLIES, rt::k(K + 114).clone());
    rt::gset(n::G_FAMILY_REPLIES, rt::k(K + 115).clone());
    rt::gset(n::G_TELLING_REPLIES, rt::k(K + 116).clone());
    rt::gset(n::G_SAY_TO_REPLIES, rt::k(K + 117).clone());
    rt::gset(n::G_TELL_REPLIES, rt::k(K + 118).clone());
    rt::gset(n::G_COMPANY_REPLIES, rt::k(K + 119).clone());
    rt::gset(n::G_DOUBT_IT, rt::pattern(rt::k(K + 120), &V::Int(0))?);
    rt::gset(n::G_DOUBT_ME, rt::pattern(rt::k(K + 121), &V::Int(0))?);
    rt::gset(n::G_DOUBT_IT_REPLIES, rt::k(K + 122).clone());
    rt::gset(n::G_DOUBT_ME_REPLIES, rt::k(K + 123).clone());
    rt::gset(n::G_OPEN_ASK, rt::pattern(rt::k(K + 124), &V::Int(0))?);
    rt::gset(n::G_OPEN_ASK_REPLIES, rt::k(K + 125).clone());
    rt::gset(n::G__words, rt::def(&SIG__words, vec![], self::_words));
    rt::gset(n::G__who, rt::def(&SIG__who, vec![], self::_who));
    rt::gset(n::G__record, rt::def(&SIG__record, vec![], self::_record));
    rt::gset(n::G_THANKS_LINE, rt::pattern(rt::k(K + 126), &V::Int(0))?);
    rt::gset(n::G_LOSS_SPEAKERS, rt::k(K + 127).clone());
    rt::gset(n::G__still_here, rt::def(&SIG__still_here, vec![], self::_still_here));
    rt::gset(n::G__next_to_the_loss, rt::def(&SIG__next_to_the_loss, vec![], self::_next_to_the_loss));
    rt::gset(n::G__remembered, rt::def(&SIG__remembered, vec![], self::_remembered));
    rt::gset(n::G__age, rt::def(&SIG__age, vec![], self::_age));
    rt::gset(n::G__animal, rt::def(&SIG__animal, vec![], self::_animal));
    rt::gset(n::G__any_animal, rt::def(&SIG__any_animal, vec![], self::_any_animal));
    rt::gset(n::G__young, rt::def(&SIG__young, vec![V::Undef, rt::k(K + 0 /*  */).clone()], self::_young));
    rt::gset(n::G__age_pool, rt::def(&SIG__age_pool, vec![], self::_age_pool));
    rt::gset(n::G__word, rt::def(&SIG__word, vec![], self::_word));
    rt::gset(n::G__fill, rt::def(&SIG__fill, vec![], self::_fill));
    rt::gset(n::G_PERSON_ONLY, V::tuple(vec![rt::g_checked(n::G_REGISTER, "REGISTER")?, rt::g_checked(n::G_COST, "COST")?, rt::g_checked(n::G_PROBATE, "PROBATE")?, rt::g_checked(n::G_PAPERWORK, "PAPERWORK")?, rt::g_checked(n::G_ARRANGEMENTS, "ARRANGEMENTS")?, rt::g_checked(n::G_TELL, "TELL")?, rt::g_checked(n::G_ADMIN, "ADMIN")?]));
    rt::gset(n::G_ANIMAL_PAPERWORK_REPLIES, rt::k(K + 128).clone());
    rt::gset(n::G_respond, rt::def(&SIG_respond, vec![], self::respond));
    rt::gset(n::G_ASK_OPENERS, rt::b(B::frozenset, &[rt::k(K + 129).clone()], &[])?);
    rt::gset(n::G__asks, rt::def(&SIG__asks, vec![], self::_asks));
    rt::gset(n::G__composer_pool, rt::def(&SIG__composer_pool, vec![], self::_composer_pool));
    rt::gset(n::G_observe, rt::def(&SIG_observe, vec![], self::observe));
    rt::gset(n::G__the_answer_says_the_animal, rt::def(&SIG__the_answer_says_the_animal, vec![], self::_the_answer_says_the_animal));
    rt::gset(n::G_PET_LOSS, rt::pattern(rt::k(K + 130), &V::Int(0))?);
    rt::gset(n::G__answered_by_the_knowledge_base, rt::def(&SIG__answered_by_the_knowledge_base, vec![], self::_answered_by_the_knowledge_base));
    rt::gset(n::G__pick, rt::def(&SIG__pick, vec![V::Undef, V::Undef, rt::k(K + 0 /*  */).clone()], self::_pick));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
