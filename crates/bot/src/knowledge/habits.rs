//! Generated from `bot/knowledge/habits.py` by tools/py2rs.py.
//!
//! Stopping something: vaping, drinking. The ask is always "how do I stop".
//!
//! The smoking half lives in `science.py` (#1413, entry `quit-smoking`), which is approved and
//! answers `how do i quit smoking` with the same method; this table answers the two habits that
//! were still a shrug and must not take the smoking line back.
//!
//! These are the everyday habits people decide to give up on a Monday, and the answer is not
//! a lecture: it is the one method that is known to work, how long the bad part lasts, and
//! what to do when it does. Each entry needs the habit and a word for stopping, so
//! "does smoking cause cancer" and "how many units in a pint" stay with the entries that
//! answer them, and "i spilled beer on my shirt" stays with the stain answer.
//!
//! The avoid lists hold whole phrases ("smoked salmon", "smoke alarm") rather than the bare
//! word, because an avoid matches the inflections of what it lists: avoiding "smoked" also
//! throws away "smoking", which is the line every entry here is for.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 189;
const K: u32 = 27935;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 16110;
    pub const G_a_thing_has_stopped: u32 = 16111;
    pub const G_entry: u32 = 16112;
    pub const G_screens_are_somebody_elses: u32 = 16113;
    pub const G_PET_SUBJECT: u32 = 16114;
    pub const G__PET_ANY: u32 = 16115;
    pub const G__about_a_pet: u32 = 16116;
    pub const G_MOUTH_TIP: u32 = 16117;
    pub const G__pet_row_answers_before_it: u32 = 16118;
    pub const G__mouth_tip: u32 = 16119;
    pub const G__ANOTHER_ADULT: u32 = 16120;
    pub const G__FORGOTTEN: u32 = 16121;
    pub const G__SOMEONE_ELSE_FORGETTING: u32 = 16122;
    pub const G__MY_AGE: u32 = 16123;
    pub const G__FORGETTING: u32 = 16124;
    pub const G__my_own_memory_and_my_age: u32 = 16125;
    pub const G__words_of: u32 = 16126;
    pub const G__someone_else_is_forgetting: u32 = 16127;
    pub const G__A_RELATIVE: u32 = 16128;
    pub const G__SOMEBODY_ELSE: u32 = 16129;
    pub const G__SOMETHING_FORGOTTEN: u32 = 16130;
    pub const G__the_writer_is_the_one_forgetting: u32 = 16131;
    pub const G_FEEL_BAD: u32 = 16132;
    pub const G_THIRD_PARTY: u32 = 16133;
    pub const G_STOP: u32 = 16134;
    pub const G_SMALL_HABITS: u32 = 16135;
    pub const G_STOP_SMALL: u32 = 16136;
    pub const G_HABIT_WORDS: u32 = 16137;
    pub const G_HABIT_TIME_WORDS: u32 = 16138;
    pub const G_NOT_A_SMALL_HABIT: u32 = 16139;
    pub const G_SMALL_HABIT_EXTRA_AVOID: u32 = 16140;
    pub const G_WORRY_ASK: u32 = 16141;
    pub const G_SMALL_HABIT_ASK: u32 = 16142;
    pub const G__ANOTHER_PERSONS_MEMORY: u32 = 16143;
    pub const G__the_errand_is_the_speakers_own: u32 = 16144;
    pub const G_SMALL_HABIT_ENTRIES: u32 = 16145;
    pub const G_EXTRA_ENTRIES: u32 = 16146;
    pub const G__PUTTING_A_CHARGE_UP: u32 = 16147;
    pub const G_ENTRIES: u32 = 16148;
    pub const G_ANSWERS: u32 = 16149;
}


/// Whether the subject this line points back to is an animal.
///
/// Only the carried subject counts - the "it"/"them" of the line, or the subject of the line
/// it leans on - never the words the person typed, because a line that types an animal already
/// reaches the pet entry on its own words.
pub fn _about_a_pet(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_remembered = V::Undef;
    let mut v_leans = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_text = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_said = V::list(vec![]);
    v_remembered = rt::get(&v_understood, rt::k(K + 0 /* ref */))?;
    if rt::isa(&v_remembered, &[B::dict]) {
        let _ = rt::method(&v_said, "extend", &[rt::generator({ let mut l1: Vec<V> = Vec::new();
        for x2 in rt::iter(&rt::method(&v_remembered, "values", &[], &[])?)? {
        let v_value = x2;
        if !rt::isa(&v_value, &[B::str]) { continue; }
        l1.push(v_value.clone());
        }
l1 })], &[])?;
    }
    v_leans = rt::get(&v_understood, rt::k(K + 1 /* leans_on */))?;
    if rt::isa(&v_leans, &[B::dict]) {
        v_subject = rt::get(&v_leans, rt::k(K + 2 /* subject */))?;
        if rt::isa(&v_subject, &[B::str]) {
            let _ = rt::method(&v_said, "append", &[v_subject.clone()], &[])?;
        }
        v_text = rt::get(&v_leans, rt::k(K + 3 /* text */))?;
        if rt::isa(&v_text, &[B::str]) {
            let _ = rt::method(&v_said, "append", &[v_text.clone()], &[])?;
        }
    }
    return Ok(V::Bool((rt::truthy(&v_said) && rt::truthy(&rt::method(&rt::g(n::G__PET_ANY), "search", &[rt::lower(&rt::method(rt::k(K + 4 /*   */), "join", &[v_said.clone()], &[])?)?], &[])?))));
}
static SIG__about_a_pet: rt::Sig = rt::Sig { name: "_about_a_pet", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whether a row about the animal itself can answer this line instead of the mouth one.
///
/// Standing aside is only worth it when an answer is waiting: the composer's next reading of
/// a follow-up is the line with the earlier subject put back in, and when that reading reaches
/// nothing the turn can end on a shape answer about something else. So the reading is made
/// here, and this row steps aside only for a match in the animals' own domain.
pub fn _pet_row_answers_before_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_leans = V::Undef;
    let mut v_carried = V::Undef;
    let mut v_words = V::Undef;
    let mut v_together = V::Undef;
    let mut v_item = V::Undef;
    let _ = rt::import_from(crate::knowledge::ID, "entries")?;
    let _ = rt::import_from(crate::knowledge::lookup::ID, "score")?;
    let _ = rt::import_from(crate::knowledge::lookup::ID, "_forms")?;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_leans = rt::get(&v_understood, rt::k(K + 1 /* leans_on */))?;
    v_carried = V::list(vec![]);
    if (rt::isa(&v_leans, &[B::dict]) && rt::isa(&rt::get(&v_leans, rt::k(K + 5 /* words */))?, &[B::list])) {
        v_carried = V::list({ let mut l3: Vec<V> = Vec::new();
        for x4 in rt::iter(&rt::index(&v_leans, rt::k(K + 5 /* words */))?)? {
        let v_word = x4;
        if !rt::isa(&v_word, &[B::str]) { continue; }
        l3.push(v_word.clone());
        }
l3 });
    }
    v_words = V::list({ let mut l5: Vec<V> = Vec::new();
    for x6 in rt::iter(&{ let o7 = rt::get(&v_understood, rt::k(K + 5 /* words */))?; if rt::truthy(&o7) { o7 } else { V::list(vec![]) } })? {
    let v_word = x6;
    if !rt::isa(&v_word, &[B::str]) { continue; }
    l5.push(v_word.clone());
    }
l5 });
    v_together = V::list({ let mut l8: Vec<V> = Vec::new();
    for x9 in rt::iter(&rt::add(&v_carried, &v_words)?)? {
    let v_word = x9;
    l8.push(crate::knowledge::lookup::_forms(&[v_word.clone()])?);
    }
l8 });
    if !rt::truthy(&v_together) {
        return Ok(V::Bool(false));
    }
    let r10: Result<(), rt::Exc> = 't10: {
        'l12: for x11 in rt::tr!('t10, rt::iter(&rt::tr!('t10, crate::knowledge::entries(&[])))) {
            v_item = x11;
            if (rt::eq_str(&rt::tr!('t10, rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 7 /* domain */).clone(), rt::k(K + 8 /*  */).clone()], &[])), "pets") && rt::truthy(&rt::tr!('t10, crate::knowledge::lookup::score(&[v_item.clone(), v_together.clone(), rt::tr!('t10, rt::add(&v_carried, &v_words)), V::None, V::Bool(true), V::Bool(false)])))) {
                return Ok(V::Bool(true));
            }
        }
        Ok(())
    };
    if let Err(e10) = r10 {
        {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__pet_row_answers_before_it: rt::Sig = rt::Sig { name: "_pet_row_answers_before_it", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The mouth tip, unless the thing being chewed is an animal's habit and not a person's.
pub fn _mouth_tip(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    if (rt::truthy(&self::_about_a_pet(&[v_understood.clone()])?) && rt::truthy(&self::_pet_row_answers_before_it(&[v_memory.clone(), v_understood.clone()])?)) {
        return Ok(V::None);
    }
    return Ok(rt::g(n::G_MOUTH_TIP));
}
static SIG__mouth_tip: rt::Sig = rt::Sig { name: "_mouth_tip", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Whether the speaker is asking about their own memory coming with age. A `guard=` test.
pub fn _my_own_memory_and_my_age(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_text = V::Undef;
    let _ = rt::import_from(crate::compose::repair::ID, "line_of")?;
    v_said = crate::compose::repair::line_of(&[v_understood.clone()])?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    v_text = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&v_said))?, "replace", &[rt::k(K + 9 /* ’ */).clone(), rt::k(K + 10 /* ' */).clone()], &[])?)?], &[])?;
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__MY_AGE), "search", &[v_text.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__FORGETTING), "search", &[v_text.clone()], &[])?))));
}
static SIG__my_own_memory_and_my_age: rt::Sig = rt::Sig { name: "_my_own_memory_and_my_age", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The line and whatever the reading carried with it, as one lower-case string.
///
/// A follow-up is answered on the words of the line before it as well ("thats scary" after "my
/// mum keeps forgetting things" is still her memory), so a guard about *whose* forgetting it is
/// has to read the carried words too, not only the line as typed.
pub fn _words_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_key = V::Undef;
    let mut v_value = V::Undef;
    let mut v_words = V::Undef;
    let _ = rt::import_from(crate::compose::repair::ID, "line_of")?;
    v_said = V::list(vec![crate::compose::repair::line_of(&[v_understood.clone()])?]);
    if rt::isa(&v_understood, &[B::dict]) {
        'l14: for x13 in rt::iter(rt::k(K + 11))? {
            v_key = x13;
            v_value = rt::get(&v_understood, &v_key)?;
            if rt::isa(&v_value, &[B::dict]) {
                let _ = rt::method(&v_said, "extend", &[rt::generator({ let mut l15: Vec<V> = Vec::new();
                for x16 in rt::iter(&rt::method(&v_value, "values", &[], &[])?)? {
                let v_item = x16;
                if !rt::isa(&v_item, &[B::str, B::int]) { continue; }
                l15.push(rt::str(&v_item));
                }
l15 })], &[])?;
                v_words = rt::get(&v_value, rt::k(K + 5 /* words */))?;
                if rt::isa(&v_words, &[B::list, B::tuple]) {
                    let _ = rt::method(&v_said, "extend", &[rt::generator({ let mut l17: Vec<V> = Vec::new();
                    for x18 in rt::iter(&v_words)? {
                    let v_word = x18;
                    if !rt::isa(&v_word, &[B::str]) { continue; }
                    l17.push(v_word.clone());
                    }
l17 })], &[])?;
                }
            } else {
                if rt::isa(&v_value, &[B::list, B::tuple]) {
                    let _ = rt::method(&v_said, "extend", &[rt::generator({ let mut l19: Vec<V> = Vec::new();
                    for x20 in rt::iter(&v_value)? {
                    let v_word = x20;
                    if !rt::isa(&v_word, &[B::str]) { continue; }
                    l19.push(v_word.clone());
                    }
l19 })], &[])?;
                }
            }
        }
    }
    return Ok(rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::method(rt::k(K + 4 /*   */), "join", &[v_said.clone()], &[])?)?, "replace", &[rt::k(K + 9 /* ’ */).clone(), rt::k(K + 10 /* ' */).clone()], &[])?)?], &[])?);
}
static SIG__words_of: rt::Sig = rt::Sig { name: "_words_of", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whether another adult, not the speaker, is the one forgetting. A `guard=` test.
pub fn _someone_else_is_forgetting(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = self::_words_of(&[v_understood.clone()])?;
    if !rt::truthy(&v_text) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__SOMEONE_ELSE_FORGETTING), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__MY_AGE), "search", &[v_text.clone()], &[])?))));
}
static SIG__someone_else_is_forgetting: rt::Sig = rt::Sig { name: "_someone_else_is_forgetting", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the writer is the one with the errand, so the reminder card may answer.
///
/// A guard says whether its entry may answer, so this is the positive form: the card stands
/// down when the line names somebody else as the forgetter.
pub fn _the_writer_is_the_one_forgetting(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_relative = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_said = rt::lower(&rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::str(&{ let o22 = rt::get(&v_understood, rt::k(K + 12 /* clean */))?; if rt::truthy(&o22) { o22 } else { { let o21 = rt::get(&v_understood, rt::k(K + 3 /* text */))?; if rt::truthy(&o21) { o21 } else { rt::k(K + 8 /*  */).clone() } } } }))?], &[])?)?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__SOMEBODY_ELSE), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_relative = rt::method(&rt::g(n::G__A_RELATIVE), "search", &[v_said.clone()], &[])?;
    if (rt::truthy(&v_relative) && rt::truthy(&rt::method(&rt::g(n::G__SOMETHING_FORGOTTEN), "search", &[rt::slice(&v_said, &rt::method(&v_relative, "end", &[], &[])?, &V::None, &V::None)?], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__the_writer_is_the_one_forgetting: rt::Sig = rt::Sig { name: "_the_writer_is_the_one_forgetting", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the forgetting is somebody else's, so `parent-memory` answers it instead.
///
/// The job shape stays here: "my mum keeps forgetting to pay her bills" and "my brother keeps
/// forgetting to ring me" name a task with "to", and that is what this card tells you how to
/// remember, whoever ends up doing it.
pub fn _the_errand_is_the_speakers_own(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o23 = rt::get(&v_understood, rt::k(K + 12 /* clean */))?; if rt::truthy(&o23) { o23 } else { rt::k(K + 8 /*  */).clone() } }))?;
    if !rt::truthy(&rt::method(&rt::g(n::G__ANOTHER_PERSONS_MEMORY), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 13 /* \\bto\\b */).clone(), v_said.clone()], &[])?)));
}
static SIG__the_errand_is_the_speakers_own: rt::Sig = rt::Sig { name: "_the_errand_is_the_speakers_own", params: &["understood"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_a_thing_has_stopped, rt::import_from(crate::knowledge::lookup::ID, "a_thing_has_stopped")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_screens_are_somebody_elses, rt::import_from(crate::knowledge::wording::ID, "screens_are_somebody_elses")?);
    rt::gset(n::G_PET_SUBJECT, rt::k(K + 14).clone());
    rt::gset(n::G__PET_ANY, rt::pattern(&rt::add(&rt::add(rt::k(K + 15 /* \\b(?: */), &rt::join(rt::k(K + 16 /* | */), { let mut l24: Vec<V> = Vec::new();
    for x25 in rt::iter(&rt::g_checked(n::G_PET_SUBJECT, "PET_SUBJECT")?)? {
    let v_word = x25;
    l24.push(rt::b(B::re_escape, &[v_word.clone()], &[])?);
    }
l24 })?)?, rt::k(K + 17 /* )\\b */))?, &V::Int(0))?);
    rt::gset(n::G__about_a_pet, rt::def(&SIG__about_a_pet, vec![], self::_about_a_pet));
    rt::gset(n::G_MOUTH_TIP, rt::k(K + 18).clone());
    rt::gset(n::G__pet_row_answers_before_it, rt::def(&SIG__pet_row_answers_before_it, vec![], self::_pet_row_answers_before_it));
    rt::gset(n::G__mouth_tip, rt::def(&SIG__mouth_tip, vec![], self::_mouth_tip));
    rt::gset(n::G__ANOTHER_ADULT, rt::k(K + 19).clone());
    rt::gset(n::G__FORGOTTEN, rt::k(K + 20).clone());
    rt::gset(n::G__SOMEONE_ELSE_FORGETTING, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 21 /* \\b(?:my|his|her|our|their|the)\\s+(?:\\w+\\s+){0,2} */), &rt::g_checked(n::G__ANOTHER_ADULT, "_ANOTHER_ADULT")?)?, rt::k(K + 22 /* \\b[^.!?]{0,30}?\\b */))?, &rt::g_checked(n::G__FORGOTTEN, "_FORGOTTEN")?)?, rt::k(K + 23))?, &rt::g_checked(n::G__FORGOTTEN, "_FORGOTTEN")?)?, rt::k(K + 24 /* \\b */))?, &V::Int(0))?);
    rt::gset(n::G__MY_AGE, rt::pattern(rt::k(K + 25), &V::Int(0))?);
    rt::gset(n::G__FORGETTING, rt::pattern(rt::k(K + 26), &V::Int(0))?);
    rt::gset(n::G__my_own_memory_and_my_age, rt::def(&SIG__my_own_memory_and_my_age, vec![], self::_my_own_memory_and_my_age));
    rt::gset(n::G__words_of, rt::def(&SIG__words_of, vec![], self::_words_of));
    rt::gset(n::G__someone_else_is_forgetting, rt::def(&SIG__someone_else_is_forgetting, vec![], self::_someone_else_is_forgetting));
    rt::gset(n::G__A_RELATIVE, rt::pattern(rt::k(K + 27), &V::Int(0))?);
    rt::gset(n::G__SOMEBODY_ELSE, rt::pattern(rt::k(K + 28), &V::Int(0))?);
    rt::gset(n::G__SOMETHING_FORGOTTEN, rt::pattern(rt::k(K + 29), &V::Int(0))?);
    rt::gset(n::G__the_writer_is_the_one_forgetting, rt::def(&SIG__the_writer_is_the_one_forgetting, vec![], self::_the_writer_is_the_one_forgetting));
    rt::gset(n::G_FEEL_BAD, rt::k(K + 30).clone());
    rt::gset(n::G_THIRD_PARTY, rt::k(K + 31).clone());
    rt::gset(n::G_STOP, rt::k(K + 32).clone());
    rt::gset(n::G_SMALL_HABITS, V::tuple(vec![rt::k(K + 33).clone(), rt::k(K + 34).clone(), rt::k(K + 35).clone(), rt::k(K + 36).clone(), rt::k(K + 37).clone(), rt::k(K + 38).clone(), rt::k(K + 39).clone(), V::tuple(vec![rt::k(K + 40 /* mouth */).clone(), rt::k(K + 41).clone(), rt::g(n::G__mouth_tip)])]));
    rt::gset(n::G_STOP_SMALL, rt::k(K + 42).clone());
    rt::gset(n::G_HABIT_WORDS, rt::k(K + 43).clone());
    rt::gset(n::G_HABIT_TIME_WORDS, rt::k(K + 44).clone());
    rt::gset(n::G_NOT_A_SMALL_HABIT, rt::k(K + 45).clone());
    rt::gset(n::G_SMALL_HABIT_EXTRA_AVOID, rt::k(K + 46).clone());
    rt::gset(n::G_WORRY_ASK, rt::add(&rt::g_checked(n::G_STOP_SMALL, "STOP_SMALL")?, rt::k(K + 47))?);
    rt::gset(n::G_WORRY_ASK, rt::add(&rt::g_checked(n::G_WORRY_ASK, "WORRY_ASK")?, rt::k(K + 48))?);
    let w26 = rt::add(&rt::method(&rt::g_checked(n::G_SMALL_HABIT_EXTRA_AVOID, "SMALL_HABIT_EXTRA_AVOID")?, "get", &[rt::k(K + 49 /* worry */).clone(), rt::k(K + 50).clone()], &[])?, rt::k(K + 51))?;
    rt::set_index(&rt::g_checked(n::G_SMALL_HABIT_EXTRA_AVOID, "SMALL_HABIT_EXTRA_AVOID")?, rt::k(K + 49 /* worry */), w26)?;
    rt::gset(n::G_SMALL_HABIT_ASK, { let mut d27 = rt::Dict::default();
rt::dict_put(&mut d27, rt::k(K + 49 /* worry */).clone(), rt::g_checked(n::G_WORRY_ASK, "WORRY_ASK")?)?;
V::dict(d27) });
    rt::gset(n::G__ANOTHER_PERSONS_MEMORY, rt::pattern(rt::k(K + 52), &V::Int(0))?);
    rt::gset(n::G__the_errand_is_the_speakers_own, rt::def(&SIG__the_errand_is_the_speakers_own, vec![], self::_the_errand_is_the_speakers_own));
    rt::gset(n::G_SMALL_HABIT_ENTRIES, V::list({ let mut l28: Vec<V> = Vec::new();
    for x29 in rt::iter(&rt::g_checked(n::G_SMALL_HABITS, "SMALL_HABITS")?)? {
    let u30 = rt::unpack(&x29, 3)?;
    let v_name = u30[0].clone();
    let v_keys = u30[1].clone();
    let v_tip = u30[2].clone();
    l28.push(crate::knowledge::lookup::entry(&[rt::add(rt::k(K + 53 /* stop- */), &v_name)?, V::tuple(vec![v_keys.clone(), rt::method(&rt::g_checked(n::G_SMALL_HABIT_ASK, "SMALL_HABIT_ASK")?, "get", &[v_name.clone(), rt::g_checked(n::G_STOP_SMALL, "STOP_SMALL")?], &[])?]), v_tip.clone(), rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_NOT_A_SMALL_HABIT, "NOT_A_SMALL_HABIT")?, &rt::g_checked(n::G_THIRD_PARTY, "THIRD_PARTY")?)?, &rt::g_checked(n::G_FEEL_BAD, "FEEL_BAD")?)?, &rt::method(&rt::g_checked(n::G_SMALL_HABIT_EXTRA_AVOID, "SMALL_HABIT_EXTRA_AVOID")?, "get", &[v_name.clone(), rt::k(K + 50).clone()], &[])?)?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    }
l28 }));
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_EXTRA_ENTRIES, rt::add(&V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 54 /* habit-time */).clone(), V::tuple(vec![rt::g_checked(n::G_HABIT_WORDS, "HABIT_WORDS")?, rt::g_checked(n::G_HABIT_TIME_WORDS, "HABIT_TIME_WORDS")?]), rt::k(K + 55).clone(), rt::k(K + 56).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 57 /* habit-build */).clone(), V::tuple(vec![rt::add(&rt::g_checked(n::G_HABIT_WORDS, "HABIT_WORDS")?, rt::k(K + 58))?, rt::k(K + 59).clone()]), rt::k(K + 60).clone(), rt::k(K + 61).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 62 /* retired-and-at-a-loss */).clone(), rt::k(K + 63).clone(), rt::k(K + 64).clone(), rt::k(K + 65).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok(V::Bool(!rt::truthy(&crate::knowledge::lookup::a_thing_has_stopped(&[v_understood.clone()])?)))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 66 /* always-late */).clone(), rt::k(K + 67).clone(), rt::k(K + 68).clone(), rt::k(K + 69).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 70 /* meditate-start */).clone(), rt::k(K + 71).clone(), rt::k(K + 72).clone(), rt::k(K + 73).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 74 /* meditation-what-it-is */).clone(), rt::k(K + 75).clone(), rt::k(K + 76).clone(), rt::k(K + 73).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]), &rt::g_checked(n::G_SMALL_HABIT_ENTRIES, "SMALL_HABIT_ENTRIES")?)?);
    rt::gset(n::G__PUTTING_A_CHARGE_UP, rt::k(K + 77).clone());
    rt::gset(n::G_ENTRIES, rt::add(&rt::g_checked(n::G_EXTRA_ENTRIES, "EXTRA_ENTRIES")?, &V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 78 /* putting-things-off */).clone(), rt::k(K + 79).clone(), rt::k(K + 80).clone(), rt::add(rt::k(K + 81), &rt::g_checked(n::G__PUTTING_A_CHARGE_UP, "_PUTTING_A_CHARGE_UP")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_writer_is_the_one_forgetting), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 82 /* quit-vaping */).clone(), V::tuple(vec![rt::k(K + 83).clone(), rt::g_checked(n::G_STOP, "STOP")?]), rt::k(K + 84).clone(), rt::add(&rt::add(rt::k(K + 85), &rt::g_checked(n::G_THIRD_PARTY, "THIRD_PARTY")?)?, &rt::g_checked(n::G_FEEL_BAD, "FEEL_BAD")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 86 /* cut-down-drinking */).clone(), V::tuple(vec![rt::k(K + 87).clone(), rt::add(&rt::g_checked(n::G_STOP, "STOP")?, rt::k(K + 88))?]), rt::k(K + 89).clone(), rt::add(&rt::add(rt::k(K + 90), &rt::g_checked(n::G_THIRD_PARTY, "THIRD_PARTY")?)?, &rt::g_checked(n::G_FEEL_BAD, "FEEL_BAD")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 91 /* their-phone-habit */).clone(), rt::k(K + 92).clone(), rt::k(K + 93).clone(), rt::k(K + 94).clone(), V::Int(0), rt::k(K + 95).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(crate::knowledge::wording::n::G_screens_are_somebody_elses), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 96 /* forgotten-errand */).clone(), rt::k(K + 97).clone(), rt::k(K + 98).clone(), rt::k(K + 99).clone(), V::Int(0), rt::k(K + 100).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["reading"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    Ok({ let o32 = self::_the_errand_is_the_speakers_own(&[v_reading.clone()])?; if !rt::truthy(&o32) { o32 } else { { let o31 = V::Bool(!rt::truthy(&self::_someone_else_is_forgetting(&[v_reading.clone()])?)); if !rt::truthy(&o31) { o31 } else { V::Bool(!rt::truthy(&self::_my_own_memory_and_my_age(&[v_reading.clone()])?)) } } } })
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]))?);
    rt::gset(n::G_ANSWERS, rt::k(K + 101).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 102 /* a-worry-about-me */).clone(), rt::k(K + 103).clone(), rt::k(K + 104).clone(), rt::k(K + 105).clone(), V::Int(3), rt::k(K + 106).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    Ok(())
}
