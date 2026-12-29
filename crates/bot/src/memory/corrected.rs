//! Generated from `bot/memory/corrected.py` by tools/py2rs.py.
//!
//! Moved out of bot/modules/memory_store.py whole, to keep that file small.
//!
//! Nothing here is new: the same readers and pools, imported back by the module that
//! used to hold them. See bot/memory/store_lines.py for the same move made earlier.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 306;
const K: u32 = 56444;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 24639;
    pub const G_extract: u32 = 24640;
    pub const G_current: u32 = 24641;
    pub const G_keywords: u32 = 24642;
    pub const G_last_user: u32 = 24643;
    pub const G_log: u32 = 24644;
    pub const G_name: u32 = 24645;
    pub const G_note: u32 = 24646;
    pub const G_others: u32 = 24647;
    pub const G_plan_line: u32 = 24648;
    pub const G_plan_sentence: u32 = 24649;
    pub const G_remember: u32 = 24650;
    pub const G_remember_other: u32 = 24651;
    pub const G_stem: u32 = 24652;
    pub const G_user: u32 = 24653;
    pub const G_AMOUNT_WORD: u32 = 24654;
    pub const G_AT_TIME_VALUE: u32 = 24655;
    pub const G_CORRECTION_BACK: u32 = 24656;
    pub const G_COUNT_WORDS: u32 = 24657;
    pub const G_FACT_FAMILY: u32 = 24658;
    pub const G_NOT_A_UNIT: u32 = 24659;
    pub const G_OTHER_KIND_SAY: u32 = 24660;
    pub const G_OTHER_SAID: u32 = 24661;
    pub const G_PLURAL_PETS: u32 = 24662;
    pub const G_SPELLING_APART: u32 = 24663;
    pub const G_UNIT_FAMILY: u32 = 24664;
    pub const G_plans: u32 = 24665;
    pub const G_carries_a_name: u32 = 24666;
    pub const G__animal_family: u32 = 24667;
    pub const G__tidy_name: u32 = 24668;
    pub const G_OTHER_BARE_NUMBER: u32 = 24669;
    pub const G__number_belongs_to_that_age: u32 = 24670;
    pub const G__a_name_for_a_person: u32 = 24671;
    pub const G__a_new_name_was_said: u32 = 24672;
    pub const G__a_word_of_a_name: u32 = 24673;
    pub const G__denies_and_names: u32 = 24674;
    pub const G__correct_other: u32 = 24675;
    pub const G_MADE_OF_A_VALUE: u32 = 24676;
    pub const G__make_corrects: u32 = 24677;
    pub const G_A_UNIT_SAID: u32 = 24678;
    pub const G__the_unit: u32 = 24679;
    pub const G__stated_families: u32 = 24680;
    pub const G__measured_the_same: u32 = 24681;
    pub const G_NAMING_VERB: u32 = 24682;
    pub const G__without_the_naming_verb: u32 = 24683;
    pub const G__the_plan_on_the_table: u32 = 24684;
    pub const G__the_plan_before: u32 = 24685;
    pub const G__what_took_its_place: u32 = 24686;
    pub const G_NOT_A_FACT_OF_THEIRS: u32 = 24687;
    pub const G_A_DAY_SAID_LONG: u32 = 24688;
    pub const G__a_day_written_the_way_the_store_writes_it: u32 = 24689;
    pub const G__the_person_the_plan_is_about: u32 = 24690;
    pub const G__a_correction_is_not_a_plan: u32 = 24691;
    pub const G__a_value_already_the_plans: u32 = 24692;
    pub const G__apply_correction: u32 = 24693;
    pub const G_NUMBER_VALUE: u32 = 24694;
    pub const G__stated_plan: u32 = 24695;
    pub const G__an_amount_on_the_measure: u32 = 24696;
    pub const G__correct_plan: u32 = 24697;
    pub const G_NUMBER_DIGITS: u32 = 24698;
    pub const G__number_in: u32 = 24699;
    pub const G__correct_a_persons_name: u32 = 24700;
    pub const G__a_spelling_of: u32 = 24701;
    pub const G__letters_apart: u32 = 24702;
    pub const G__correct_clock: u32 = 24703;
    pub const G__the_topic_with_the_new_clock: u32 = 24704;
    pub const G_BARE_HOUR: u32 = 24705;
    pub const G__a_bare_hour: u32 = 24706;
    pub const G__names_a_half_of_the_day: u32 = 24707;
    pub const G__clock_key: u32 = 24708;
    pub const G__correct_number: u32 = 24709;
    pub const G_COUNT_SAID: u32 = 24710;
    pub const G__count_said: u32 = 24711;
    pub const G__a_count: u32 = 24712;
    pub const G__correct_count: u32 = 24713;
    pub const G_ANY_NUMBER: u32 = 24714;
    pub const G_BARE_NEW_COUNT: u32 = 24715;
    pub const G__correct_the_count_on_the_table: u32 = 24716;
    pub const G_A_JOURNEY_GOING: u32 = 24717;
    pub const G__a_fact_of_somebody_else: u32 = 24718;
    pub const G__the_plans_a_journey_moves: u32 = 24719;
    pub const G__correct_when: u32 = 24720;
    pub const G_DATE_DAY: u32 = 24721;
    pub const G_A_DAY_BEFORE_A_MONTH: u32 = 24722;
    pub const G__date_said: u32 = 24723;
    pub const G__a_day_in_the_kind: u32 = 24724;
    pub const G__date_word_case: u32 = 24725;
    pub const G__date_in_plan: u32 = 24726;
    pub const G_WEEKDAY_IN_PLAN: u32 = 24727;
    pub const G__the_weekday_in: u32 = 24728;
    pub const G__names_a_date: u32 = 24729;
    pub const G_RELATIVE_MONTH: u32 = 24730;
    pub const G__a_relative_month: u32 = 24731;
    pub const G__a_relative_line: u32 = 24732;
    pub const G__plan_saying: u32 = 24733;
    pub const G__correct_date: u32 = 24734;
    pub const G_CORRECTABLE: u32 = 24735;
    pub const G__a_name_the_store_keeps: u32 = 24736;
    pub const G__stated_last: u32 = 24737;
    pub const G_AMOUNT: u32 = 24738;
    pub const G_NUMBER_WORD: u32 = 24739;
    pub const G_MONTHS: u32 = 24740;
    pub const G_MONTH_WORD: u32 = 24741;
    pub const G_MONTH_ALT: u32 = 24742;
    pub const G_DATE_PHRASE: u32 = 24743;
    pub const G_AT_TIME: u32 = 24744;
    pub const G_DAY_WORD: u32 = 24745;
    pub const G_CURRENCY: u32 = 24746;
    pub const G__plan_told_line: u32 = 24747;
    pub const G__date_word: u32 = 24748;
    pub const G__kind_of_value: u32 = 24749;
    pub const G__swap_in: u32 = 24750;
    pub const G__plan_the_line_named: u32 = 24751;
    pub const G__carries: u32 = 24752;
    pub const G__fact_naming: u32 = 24753;
    pub const G__a_birthday_on_the_last_line: u32 = 24754;
    pub const G__correct_birthday: u32 = 24755;
    pub const G__a_birthday_for_somebody: u32 = 24756;
    pub const G_NO_SUBJECT_OF_ITS_OWN: u32 = 24757;
    pub const G_STILL_THE_SAME_PERSON: u32 = 24758;
    pub const G__the_line_is_about_that_birthday: u32 = 24759;
    pub const G__correct_their_birthday: u32 = 24760;
    pub const G__correct_fact: u32 = 24761;
    pub const G_ASK_START: u32 = 24762;
    pub const G__keep_unit: u32 = 24763;
    pub const G__drop_wrong: u32 = 24764;
    pub const G_MONTH_WORDS: u32 = 24765;
    pub const G__birthday_words: u32 = 24766;
    pub const G__many: u32 = 24767;
    pub const G__asks: u32 = 24768;
}


/// Whether a bare number can only be the age of the person named before it.
///
/// A number said on its own belongs to the fact the line before it stated. When that line stated
/// that person's age ("my son is 7" then "no, 8") or asked something they want kept ("what should
/// I get her" then "no, 6"), the age is what moves. When it stated something else about the user
/// ("i weigh 80 kilos", "my budget is 30"), the number is that fact's correction, and reading it
/// as the child's age files a weight against the child: "my son is 7", "i weigh 80 kilos", "no,
/// 75" used to keep the son at 75 years old.
pub fn _number_belongs_to_that_age(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_last = V::Undef;
    let mut v_stated = V::Undef;
    let mut v_fixed = V::Undef;
    let mut v_said = V::Undef;
    v_last = rt::strip(&rt::str(&{ let o1 = crate::memory::last_user(&[v_memory.clone(), V::Int(1)])?; if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if !rt::truthy(&v_last) {
        return Ok(V::Bool(true));
    }
    v_stated = V::list({ let mut l2: Vec<V> = Vec::new();
    for x3 in rt::iter(&{ let o4 = rt::get(&v_memory, rt::k(K + 1 /* facts_log */))?; if rt::truthy(&o4) { o4 } else { V::list(vec![]) } })? {
    let v_entry = x3;
    if !(rt::isa(&v_entry, &[B::dict]) && rt::eq_str(&rt::get(&v_entry, rt::k(K + 3 /* key */))?, "other")) { continue; }
    l2.push(v_entry.clone());
    }
l2 });
    if (rt::truthy(&v_stated) && rt::eq(&rt::strip(&rt::str(&{ let o5 = rt::get(&rt::index(&v_stated, &V::Int(-1))?, rt::k(K + 4 /* text */))?; if rt::truthy(&o5) { o5 } else { rt::k(K + 0 /*  */).clone() } }))?, &v_last)) {
        return Ok(V::Bool(true));
    }
    v_fixed = { let o7 = rt::get(&v_memory, rt::k(K + 5 /* correction */))?; if rt::truthy(&o7) { o7 } else { V::dict(rt::Dict::default()) } };
    if (rt::isa(&v_fixed, &[B::dict]) && rt::eq(&rt::strip(&rt::str(&{ let o8 = rt::get(&v_fixed, rt::k(K + 6 /* said */))?; if rt::truthy(&o8) { o8 } else { rt::k(K + 0 /*  */).clone() } }))?, &v_last)) {
        v_said = rt::str(&{ let o9 = rt::get(&v_fixed, rt::k(K + 7 /* line */))?; if rt::truthy(&o9) { o9 } else { rt::k(K + 0 /*  */).clone() } });
        if (rt::truthy(&v_said) && (rt::truthy(&rt::get(&crate::memory::facts::extract(&[v_said.clone(), V::Bool(false)])?, rt::k(K + 8 /* others */))?) || rt::truthy(&V::list(vec![])))) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(rt::truthy(&self::_asks(&[v_last.clone()])?)));
}
static SIG__number_belongs_to_that_age: rt::Sig = rt::Sig { name: "_number_belongs_to_that_age", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Whether a corrected value can be somebody's name at all.
///
/// A rename is only read when what follows is a name: `_not_a_name` turns down the words people
/// use about somebody ("fine", "complicated") and a month or a weekday is never one, so the
/// answer to "what is my sister called" is never "Sunday".
pub fn _a_name_for_a_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_word = V::Undef;
    let mut v_low = V::Undef;
    v_word = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::str(&{ let o10 = v_value.clone(); if rt::truthy(&o10) { o10 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    v_low = rt::lower(&v_word)?;
    if (!rt::truthy(&v_word) || rt::contains(&rt::g(crate::memory::facts::n::G_MONTHS), &v_low)? || rt::contains(&rt::g(crate::memory::facts::n::G_DAYS), &v_low)?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&crate::memory::facts::_not_a_name(&[v_word.clone(), V::Bool(false)])?) {
        return Ok(V::Bool(false));
    }
    if rt::contains(&rt::g(crate::memory::facts::n::G_NAMES_THAT_END_LIKE_A_VERB), &v_low)? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&v_low, "endswith", &[rt::g(crate::memory::facts::n::G_NOT_NAME_ENDING)], &[])?)));
}
static SIG__a_name_for_a_person: rt::Sig = rt::Sig { name: "_a_name_for_a_person", params: &["value"], positional: 1, vararg: false, kwarg: false };

/// Whether the correction gives somebody a name at all, in one of the three shapes.
///
/// The naming word says it in as many words ("no hes called dave"), and so does a denial that
/// gives the name back ("no he isn't, it's Dave") - the pronoun and the negation are the frame
/// there, and the name is what follows them. Away from those, people put a name right with the
/// name and nothing else: "no its dave", "i meant dave", "sorry, dave".
///
/// So the word itself is what has to hold up, and `facts.a_name_could_be` is the test: one word
/// of a name's shape, not a word the bot reads as language ("its fine", "its complicated", "its
/// the plumber"), and not a month or a day ("its sunday" is what day it is).
///
/// A name that runs to two words is a name too, and it is the commonest one people have:
/// "no its mrs jones", "no its elsa bell". Both words have to be a name or the title in front
/// of one, so "no its mrs" is still not a name and "no it was very" still is not.
pub fn _a_new_name_was_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_target = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_word = V::Undef;
    let mut v_parts = V::Undef;
    v_word = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::str(&{ let o11 = v_target.clone(); if rt::truthy(&o11) { o11 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_word) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&crate::memory::named::carries_a_name(&[v_text.clone()])?) || rt::truthy(&self::_denies_and_names(&[v_text.clone()])?)) {
        return Ok(V::Bool(true));
    }
    v_parts = rt::split(&v_word)?;
    if (rt::eq(&V::int(rt::len(&v_parts)?), &V::Int(2)) && rt::truthy(&self::_a_word_of_a_name(&[rt::index(&v_parts, &V::Int(0))?])?) && rt::truthy(&crate::memory::facts::a_name_could_be(&[rt::index(&v_parts, &V::Int(1))?])?)) {
        return Ok(V::Bool(true));
    }
    return Ok(crate::memory::facts::a_name_could_be(&[v_word.clone()])?);
}
static SIG__a_new_name_was_said: rt::Sig = rt::Sig { name: "_a_new_name_was_said", params: &["target", "text"], positional: 2, vararg: false, kwarg: false };

/// Whether a word can lead a name: a title ("mr", "dr") or a name itself.
///
/// Only the first half of a two-word name is checked with this, because the second half is
/// checked as a name, and "no its mr" is a title with nothing behind it.
pub fn _a_word_of_a_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_low = V::Undef;
    v_low = rt::lower(&rt::strip(&rt::method(&rt::str(&{ let o12 = v_word.clone(); if rt::truthy(&o12) { o12 } else { rt::k(K + 0 /*  */).clone() } }), "strip", &[rt::k(K + 10 /* . */).clone()], &[])?)?)?;
    if rt::contains(&rt::g(crate::memory::facts::n::G_TITLE_WORDS), &v_low)? {
        return Ok(V::Bool(true));
    }
    return Ok(crate::memory::facts::a_name_could_be(&[v_low.clone()])?);
}
static SIG__a_word_of_a_name: rt::Sig = rt::Sig { name: "_a_word_of_a_name", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// Whether the line denies the old name and gives the new one: "no he isn't, it's Dave".
///
/// The pronoun and the negation are the frame here, where the other routes look for "called".
/// Only the shape that gives a name back counts: "no he isn't Dave" denies one and names none, and
/// neither does "no he isn't called Dave" - the naming word there belongs to the clause being
/// denied, so the store keeps the name it had rather than the one the person ruled out.
pub fn _denies_and_names(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_denial = V::Undef;
    if rt::truthy(&crate::memory::facts::a_name_is_taken_back(&[v_text.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_denial = rt::method(&rt::g(crate::memory::facts::n::G_DENIAL_OF_A_VALUE), "match", &[rt::strip(&rt::str(&{ let o13 = v_text.clone(); if rt::truthy(&o13) { o13 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    return Ok(V::Bool((rt::truthy(&v_denial) && rt::truthy(&rt::method(&v_denial, "group", &[rt::k(K + 11 /* says */).clone()], &[])?) && rt::truthy(&rt::method(&v_denial, "group", &[rt::k(K + 12 /* value */).clone()], &[])?))));
}
static SIG__denies_and_names: rt::Sig = rt::Sig { name: "_denies_and_names", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The correction of a fact kept against someone else, as the line it lands on plus a note.
///
/// "My mum is allergic to nuts" then "no, peanuts": the fact is the mum's, so the user's own
/// allergies are not what is being corrected, and the correction has to be re-said in her shape
/// to reach it. Returns {"line", "note"}, or None when nothing is kept against anyone that fits.
///
/// `text` is the line the person said, because a name is only corrected by a line that says it
/// is the name ("no shes called dana"), not by the bare word the correction was read from.
pub fn _correct_other(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_target = a[1].clone();
    let mut v_text = a[2].clone();
    let mut v_known = V::Undef;
    let mut v_number = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_who = V::Undef;
    let mut v_age = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_saying = V::Undef;
    let mut v_line = V::Undef;
    let mut v_found = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_item = V::Undef;
    let mut v_shown = V::Undef;
    let mut v_shape = V::Undef;
    v_known = V::list({ let mut l14: Vec<V> = Vec::new();
    for x15 in rt::iter(&crate::memory::others(&[v_memory.clone()])?)? {
    let v_entry = x15;
    if !(rt::isa(&v_entry, &[B::dict]) && rt::truthy(&rt::get(&v_entry, rt::k(K + 13 /* who */))?)) { continue; }
    l14.push(v_entry.clone());
    }
l14 });
    if !rt::truthy(&v_known) {
        return Ok(V::None);
    }
    v_number = rt::method(&rt::g(n::G_OTHER_BARE_NUMBER), "match", &[rt::strip(&rt::str(&{ let o16 = v_target.clone(); if rt::truthy(&o16) { o16 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    if (rt::truthy(&v_number) && !rt::truthy(&self::_number_belongs_to_that_age(&[v_memory.clone()])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&v_number) {
        'l18: for x17 in rt::iter(&rt::b(B::reversed, &[v_known.clone()], &[])?)? {
            v_entry = x17;
            if !rt::isa(&rt::get(&v_entry, rt::k(K + 14 /* age */))?, &[B::int]) {
                continue 'l18;
            }
            v_who = rt::strip(&rt::str(&{ let o19 = rt::get(&v_entry, rt::k(K + 13 /* who */))?; if rt::truthy(&o19) { o19 } else { rt::k(K + 0 /*  */).clone() } }))?;
            v_age = rt::b(B::int, &[rt::method(&v_number, "group", &[V::Int(0)], &[])?], &[])?;
            if (!rt::truthy(&v_who) || !{ let c20_0 = V::Int(0); let c20_1 = v_age.clone(); rt::le(&c20_0, &c20_1)? && { let c20_2 = V::Int(120); rt::le(&c20_1, &c20_2)? } }) {
                return Ok(V::None);
            }
            let _ = crate::memory::remember_other(&[v_memory.clone(), { let mut d21 = rt::Dict::default();
rt::dict_put(&mut d21, rt::k(K + 13 /* who */).clone(), v_who.clone())?;
rt::dict_put(&mut d21, rt::k(K + 14 /* age */).clone(), v_age.clone())?;
V::dict(d21) }, rt::default(crate::memory::n::G_remember_other, 2)])?;
            return Ok({ let mut d22 = rt::Dict::default();
rt::dict_put(&mut d22, rt::k(K + 7 /* line */).clone(), rt::rem(rt::k(K + 15 /* my %s is %d */), &V::tuple(vec![v_who.clone(), v_age.clone()]))?)?;
rt::dict_put(&mut d22, rt::k(K + 16 /* note */).clone(), rt::rem(rt::k(K + 17 /* %d — got it, your %s is %d from now on. */), &V::tuple(vec![v_age.clone(), v_who.clone(), v_age.clone()]))?)?;
V::dict(d22) });
        }
        return Ok(V::None);
    }
    'l24: for x23 in rt::iter(&rt::b(B::reversed, &[v_known.clone()], &[])?)? {
        v_entry = x23;
        v_who = rt::strip(&rt::str(&{ let o25 = rt::get(&v_entry, rt::k(K + 13 /* who */))?; if rt::truthy(&o25) { o25 } else { rt::k(K + 0 /*  */).clone() } }))?;
        if !rt::truthy(&v_who) {
            continue 'l24;
        }
        v_kept = V::list({ let mut l26: Vec<V> = Vec::new();
        for x27 in rt::iter(&rt::g(n::G_OTHER_SAID))? {
        let u28 = rt::unpack(&x27, 2)?;
        let v_kind = u28[0].clone();
        let v__ = u28[1].clone();
        if !rt::truthy(&rt::get(&v_entry, &v_kind)?) { continue; }
        l26.push(v_kind.clone());
        }
l26 });
        'l30: for x29 in rt::iter(&rt::g(n::G_OTHER_SAID))? {
            let w31 = x29;
            let u31 = rt::unpack(&w31, 2)?;
            v_kind = u31[0].clone();
            v_saying = u31[1].clone();
            if (rt::truthy(&v_kept) && !rt::contains(&v_kept, &v_kind)?) {
                continue 'l30;
            }
            if (rt::eq_str(&v_kind, "name") && (!rt::truthy(&self::_a_name_for_a_person(&[v_target.clone()])?) || !rt::truthy(&self::_a_new_name_was_said(&[v_target.clone(), v_text.clone()])?))) {
                continue 'l30;
            }
            v_line = rt::rem(rt::k(K + 19 /* my %s %s %s */), &V::tuple(vec![v_who.clone(), v_saying.clone(), v_target.clone()]))?;
            v_found = crate::memory::facts::extract(&[v_line.clone(), V::Bool(false)])?;
            v_mine = V::list({ let mut l32: Vec<V> = Vec::new();
            for x33 in rt::iter(&{ let o34 = rt::get(&v_found, rt::k(K + 8 /* others */))?; if rt::truthy(&o34) { o34 } else { V::list(vec![]) } })? {
            let v_item = x33;
            if !(rt::isa(&v_item, &[B::dict]) && rt::eq(&rt::lower(&rt::str(&{ let o35 = rt::get(&v_item, rt::k(K + 13 /* who */))?; if rt::truthy(&o35) { o35 } else { rt::k(K + 0 /*  */).clone() } }))?, &rt::lower(&v_who)?)) { continue; }
            l32.push(v_item.clone());
            }
l32 });
            if !{ let mut r36 = false;
            'g36: for x37 in rt::iter(&v_mine)? {
            let v_item = x37;
            if rt::truthy(&rt::get(&v_item, &v_kind)?) { r36 = true; break 'g36; }
            }
r36 } {
                continue 'l30;
            }
            let _ = rt::method(&v_entry, "pop", &[v_kind.clone(), V::None], &[])?;
            'l39: for x38 in rt::iter(&v_mine)? {
                v_item = x38;
                let _ = crate::memory::remember_other(&[v_memory.clone(), v_item.clone(), v_line.clone()])?;
            }
            v_shown = rt::add(&rt::method(&rt::slice(&rt::str(&v_target), &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&rt::str(&v_target), &V::Int(1), &V::None, &V::None)?)?;
            v_shape = rt::method(&rt::g(n::G_OTHER_KIND_SAY), "get", &[v_kind.clone(), rt::k(K + 20 /* {v} it is, then. */).clone()], &[])?;
            return Ok({ let mut d40 = rt::Dict::default();
rt::dict_put(&mut d40, rt::k(K + 7 /* line */).clone(), v_line.clone())?;
rt::dict_put(&mut d40, rt::k(K + 16 /* note */).clone(), rt::method(&v_shape, "format", &[], &[("v", v_shown.clone()), ("who", v_who.clone())])?)?;
V::dict(d40) });
        }
    }
    Ok(V::None)
}
static SIG__correct_other: rt::Sig = rt::Sig { name: "_correct_other", params: &["memory", "target", "text"], positional: 3, vararg: false, kwarg: false };

/// Whether "make it ..." puts a value where a value was.
///
/// "make it 900" after "my budget is 500" and "make it 3 cats" after "we have 2 cats" are
/// corrections, and a number, a date, a day or a time is one on its own. A word is one only when
/// the line it puts right holds a fact to put it in ("we're going to lisbon" / "make it porto").
/// "my boiler is broken" / "make it stop" and "a new sofa" / "make it bigger" are the rest of a
/// sentence, and folding "Stop" into the topic would colour every turn after it.
pub fn _make_corrects(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_target = a[0].clone();
    let mut v_memory = a[1].clone();
    if rt::truthy(&rt::method(&rt::g(n::G_MADE_OF_A_VALUE), "match", &[rt::strip(&rt::str(&{ let o41 = v_target.clone(); if rt::truthy(&o41) { o41 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&crate::memory::facts::extract(&[{ let o42 = crate::memory::last_user(&[v_memory.clone(), V::Int(1)])?; if rt::truthy(&o42) { o42 } else { rt::k(K + 0 /*  */).clone() } }, V::Bool(false)])?)));
}
static SIG__make_corrects: rt::Sig = rt::Sig { name: "_make_corrects", params: &["target", "memory"], positional: 2, vararg: false, kwarg: false };

/// The family of the unit a value is said in, or "" when it names no unit.
pub fn _the_unit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = V::Undef;
    v_match = rt::method(&rt::g(n::G_A_UNIT_SAID), "search", &[rt::lower(&rt::str(&{ let o43 = v_text.clone(); if rt::truthy(&o43) { o43 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(rt::method(&rt::g(n::G_UNIT_FAMILY), "get", &[rt::method(&v_match, "group", &[V::Int(1)], &[])?, rt::k(K + 0 /*  */).clone()], &[])?);
}
static SIG__the_unit: rt::Sig = rt::Sig { name: "_the_unit", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The families of unit a line is said in: the unit it names, and the facts it states.
pub fn _stated_families(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_before = a[0].clone();
    let mut v_families = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_found = V::Undef;
    let mut v_key = V::Undef;
    let mut v_family = V::Undef;
    v_families = rt::b(B::set, &[], &[])?;
    v_unit = self::_the_unit(&[v_before.clone()])?;
    if rt::truthy(&v_unit) {
        let _ = rt::method(&v_families, "add", &[v_unit.clone()], &[])?;
    }
    let r44: Result<(), rt::Exc> = 't44: {
        v_found = rt::tr!('t44, crate::memory::facts::extract(&[{ let o45 = v_before.clone(); if rt::truthy(&o45) { o45 } else { rt::k(K + 0 /*  */).clone() } }, V::Bool(false)]));
        Ok(())
    };
    if let Err(e44) = r44 {
        {
            v_found = V::dict(rt::Dict::default());
        }
    }
    'l48: for x47 in rt::iter(&if rt::isa(&v_found, &[B::dict]) { v_found.clone() } else { rt::k(K + 21).clone() })? {
        v_key = x47;
        v_family = rt::get(&rt::g(n::G_FACT_FAMILY), &v_key)?;
        if rt::truthy(&v_family) {
            let _ = rt::method(&v_families, "add", &[v_family.clone()], &[])?;
        }
    }
    return Ok(v_families.clone());
}
static SIG__stated_families: rt::Sig = rt::Sig { name: "_stated_families", params: &["before"], positional: 1, vararg: false, kwarg: false };

/// True when the line before is measured in the unit the new value is said in.
///
/// Only values that name a unit are checked: a bare number ("make that 800") takes its meaning
/// from the fact it corrects, which is what the readers below decide. The line before answers
/// for it either by naming the same unit ("lose 5 kilos" / "8 kilos") or by stating a fact that
/// is measured in that family at all ("my budget is 400" / "no, 600 pounds").
pub fn _measured_the_same(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_before = a[1].clone();
    let mut v_family = V::Undef;
    v_family = self::_the_unit(&[v_value.clone()])?;
    if !rt::truthy(&v_family) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::b(B::any, &[self::_date_said(&[rt::lower(&rt::str(&{ let o49 = v_value.clone(); if rt::truthy(&o49) { o49 } else { rt::k(K + 0 /*  */).clone() } }))?])?], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::contains(&self::_stated_families(&[v_before.clone()])?, &v_family)?));
}
static SIG__measured_the_same: rt::Sig = rt::Sig { name: "_measured_the_same", params: &["value", "before"], positional: 2, vararg: false, kwarg: false };

/// "no its called max": the value read off that line is the verb and the name both.
///
/// The correction reader takes up to two words for a value, so a name given with its verb
/// ("called max") arrived with the verb in it - and the store then kept a dog called "Called
/// max", which is what the bot said back. The name is the word after the verb.
///
/// The pronoun in front is the same fault in another shape: "no hes max" was kept as a cat
/// called "Hes max", and "no shes called milly" as "Shes called milly". The pronoun names the
/// pet the correction is about, so it is never part of the name either.
pub fn _without_the_naming_verb(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_fixed = V::Undef;
    v_said = rt::strip(&rt::str(&{ let o50 = v_value.clone(); if rt::truthy(&o50) { o50 } else { rt::k(K + 0 /*  */).clone() } }))?;
    v_fixed = rt::method(&rt::g(n::G_NAMING_VERB), "sub", &[rt::k(K + 0 /*  */).clone(), v_said.clone()], &[])?;
    if rt::eq(&v_fixed, &v_said) {
        return Ok(v_said.clone());
    }
    return Ok(rt::add(&rt::method(&rt::slice(&v_fixed, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_fixed, &V::Int(1), &V::None, &V::None)?)?);
}
static SIG__without_the_naming_verb: rt::Sig = rt::Sig { name: "_without_the_naming_verb", params: &["value"], positional: 1, vararg: false, kwarg: false };

/// The plan as the chat holds it right now, in the words the store keeps it in.
///
/// A second correction has no line in `facts_log` to lean on: the log holds the plan as it was
/// first said ("sons birthday on 3 may"), while the chat has already moved it to "on 4 may", so
/// "no the 5th" would find nothing to stand in place of. The plan on the table is the one the
/// correction is about to rewrite, and it is read here before that happens.
pub fn _the_plan_on_the_table(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_key = V::Undef;
    let mut v_value = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::None);
    }
    'l52: for x51 in rt::iter(rt::k(K + 22))? {
        v_key = x51;
        v_value = rt::get(&{ let o54 = rt::get(&v_memory, rt::k(K + 23 /* user */))?; if rt::truthy(&o54) { o54 } else { V::dict(rt::Dict::default()) } }, &v_key)?;
        if (rt::isa(&v_value, &[B::str]) && rt::truthy(&rt::strip(&v_value)?)) {
            return Ok(v_value.clone());
        }
    }
    'l59: for x55 in rt::iter(&{ let o56 = rt::get(&{ let o58 = rt::get(&v_memory, rt::k(K + 23 /* user */))?; if rt::truthy(&o58) { o58 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 24 /* plans */))?; if rt::truthy(&o56) { o56 } else { rt::k(K + 21).clone() } })? {
        v_value = x55;
        if (rt::isa(&v_value, &[B::str]) && rt::truthy(&rt::strip(&v_value)?)) {
            return Ok(v_value.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_plan_on_the_table: rt::Sig = rt::Sig { name: "_the_plan_on_the_table", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The plan a correction came from: the newest one in the log that is not the new one.
///
/// A plan keeps no key of its own that can be read back, so the plan the person put right is
/// found where it was written down: the log holds every plan in the words it arrived in, and
/// the one the correction replaced is the newest that is not the value they now mean.
pub fn _the_plan_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_plan_after = a[1].clone();
    let mut v_after = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_value = V::Undef;
    v_after = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o60 = v_plan_after.clone(); if rt::truthy(&o60) { o60 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    'l65: for x61 in rt::iter(&rt::b(B::reversed, &[V::list({ let mut l62: Vec<V> = Vec::new();
    for x63 in rt::iter(&{ let o64 = rt::get(&v_memory, rt::k(K + 1 /* facts_log */))?; if rt::truthy(&o64) { o64 } else { rt::k(K + 21).clone() } })? {
    let v_e = x63;
    if !rt::isa(&v_e, &[B::dict]) { continue; }
    l62.push(v_e.clone());
    }
l62 })], &[])?)? {
        v_entry = x61;
        if !rt::contains(rt::k(K + 25), &rt::get(&v_entry, rt::k(K + 3 /* key */))?)? {
            continue 'l65;
        }
        v_value = rt::get(&v_entry, rt::k(K + 12 /* value */))?;
        if (!rt::isa(&v_value, &[B::str]) || !rt::truthy(&rt::strip(&v_value)?)) {
            continue 'l65;
        }
        if !rt::eq(&rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::lower(&v_value)?)?], &[])?, &v_after) {
            return Ok(v_value.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_plan_before: rt::Sig = rt::Sig { name: "_the_plan_before", params: &["memory", "plan_after"], positional: 2, vararg: false, kwarg: false };

/// The words of `after` that stand where `value` stood in `before`, or None.
///
/// "sons birthday on 3 may" corrected to "sons birthday on 4 may" says the fact "3 may" is now
/// "4 may": the plan changed inside that fact, so the part of the new plan between the common
/// start and the common end is what the fact now says, with the words the change left alone
/// kept on either side of it. A plan that changed somewhere else returns None, so a value the
/// correction did not touch is never rewritten.
pub fn _what_took_its_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_before = a[0].clone();
    let mut v_after = a[1].clone();
    let mut v_value = a[2].clone();
    let mut v_start = V::Undef;
    let mut v_end = V::Undef;
    let mut v_head = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_change_start = V::Undef;
    let mut v_change_end = V::Undef;
    let mut v_kept_head = V::Undef;
    let mut v_kept_tail = V::Undef;
    let mut v_new_middle = V::Undef;
    let mut v_fixed = V::Undef;
    v_before = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o66 = v_before.clone(); if rt::truthy(&o66) { o66 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    v_after = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o67 = v_after.clone(); if rt::truthy(&o67) { o67 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    v_value = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o68 = v_value.clone(); if rt::truthy(&o68) { o68 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_value) || !rt::truthy(&v_before) || !rt::truthy(&v_after) || !rt::contains(&v_before, &v_value)?) {
        return Ok(V::None);
    }
    v_start = rt::method(&v_before, "index", &[v_value.clone()], &[])?;
    v_end = rt::add(&v_start, &V::int(rt::len(&v_value)?))?;
    v_head = V::Int(0);
    'l69: loop {
        if !(rt::lt(&v_head, &rt::b(B::min, &[V::int(rt::len(&v_before)?), V::int(rt::len(&v_after)?)], &[])?)? && rt::eq(&rt::index(&v_before, &v_head)?, &rt::index(&v_after, &v_head)?)) { break 'l69; }
        let z70 = V::Int(1);
        rt::iadd(&mut v_head, &z70)?;
    }
    v_tail = V::Int(0);
    'l71: loop {
        if !(rt::lt(&v_tail, &rt::sub(&rt::b(B::min, &[V::int(rt::len(&v_before)?), V::int(rt::len(&v_after)?)], &[])?, &v_head)?)? && rt::eq(&rt::index(&v_before, &rt::sub(&rt::sub(&V::int(rt::len(&v_before)?), &V::Int(1))?, &v_tail)?)?, &rt::index(&v_after, &rt::sub(&rt::sub(&V::int(rt::len(&v_after)?), &V::Int(1))?, &v_tail)?)?)) { break 'l71; }
        let z72 = V::Int(1);
        rt::iadd(&mut v_tail, &z72)?;
    }
    let p73_0 = v_head.clone();
    let p73_1 = rt::sub(&V::int(rt::len(&v_before)?), &v_tail)?;
    v_change_start = p73_0;
    v_change_end = p73_1;
    if (rt::le(&v_change_end, &v_start)? || rt::ge(&v_change_start, &v_end)?) {
        return Ok(V::None);
    }
    v_kept_head = rt::slice(&v_before, &v_start, &rt::b(B::min, &[v_change_start.clone(), v_end.clone()], &[])?, &V::None)?;
    v_kept_tail = if rt::lt(&v_change_end, &v_end)? { rt::slice(&v_before, &rt::b(B::max, &[v_change_end.clone(), v_start.clone()], &[])?, &v_end, &V::None)? } else { rt::k(K + 0 /*  */).clone() };
    v_new_middle = rt::slice(&v_after, &v_change_start, &rt::b(B::max, &[v_change_start.clone(), rt::sub(&V::int(rt::len(&v_after)?), &v_tail)?], &[])?, &V::None)?;
    v_fixed = rt::strip(&rt::add(&rt::add(&v_kept_head, &v_new_middle)?, &v_kept_tail)?)?;
    return Ok({ let o74 = v_fixed.clone(); if rt::truthy(&o74) { o74 } else { V::None } });
}
static SIG__what_took_its_place: rt::Sig = rt::Sig { name: "_what_took_its_place", params: &["before", "after", "value"], positional: 3, vararg: false, kwarg: false };

/// The day without the little words it was said with, when the fact is a day.
pub fn _a_day_written_the_way_the_store_writes_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_fact = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_found = V::Undef;
    v_text = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::str(&{ let o75 = v_fact.clone(); if rt::truthy(&o75) { o75 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    v_found = rt::method(&rt::g(n::G_A_DAY_SAID_LONG), "match", &[v_text.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(v_text.clone());
    }
    return Ok(rt::rem(rt::k(K + 26 /* %s %s */), &V::tuple(vec![rt::method(&v_found, "group", &[V::Int(1)], &[])?, rt::method(&v_found, "group", &[V::Int(2)], &[])?]))?);
}
static SIG__a_day_written_the_way_the_store_writes_it: rt::Sig = rt::Sig { name: "_a_day_written_the_way_the_store_writes_it", params: &["fact"], positional: 1, vararg: false, kwarg: false };

/// A fact kept against a person moves with the plan the person put right.
///
/// "my sons birthday is 3 may" then "actually its on 4 may" corrects the plan to "sons birthday
/// on 4 may" and leaves the son's birthday at 3 May, so "when is my sons birthday" reads back
/// the date they took back. The plan is the same fact the person carries, so a value the plan
/// held and no longer holds is written on the person with what took its place. Nothing is moved
/// on a plan that mentions nobody, so a trip keeps to itself.
pub fn _the_person_the_plan_is_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_correction = a[1].clone();
    let mut v_before = a[2].clone();
    let mut v_plan_after = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_moved = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_who = V::Undef;
    let mut v_key = V::Undef;
    let mut v_value = V::Undef;
    let mut v_said = V::Undef;
    let mut v_taken = V::Undef;
    let mut v_kept = V::Undef;
    v_plan_after = if rt::isa(&v_correction, &[B::dict]) { rt::get(&v_correction, rt::k(K + 12 /* value */))? } else { V::None };
    if !rt::truthy(&v_before) {
        v_before = self::_the_plan_before(&[v_memory.clone(), v_plan_after.clone()])?;
    }
    if !rt::truthy(&v_before) {
        return Ok(V::Int(0));
    }
    v_sentence = rt::strip(&rt::str(&{ let o76 = rt::get(&v_correction, rt::k(K + 27 /* sentence */))?; if rt::truthy(&o76) { o76 } else { rt::k(K + 0 /*  */).clone() } }))?;
    v_moved = V::Int(0);
    'l79: for x77 in rt::iter(&{ let o78 = crate::memory::others(&[v_memory.clone()])?; if rt::truthy(&o78) { o78 } else { rt::k(K + 21).clone() } })? {
        v_entry = x77;
        if !rt::isa(&v_entry, &[B::dict]) {
            continue 'l79;
        }
        v_who = rt::strip(&rt::str(&{ let o82 = rt::get(&v_entry, rt::k(K + 13 /* who */))?; if rt::truthy(&o82) { o82 } else { { let o81 = rt::get(&v_entry, rt::k(K + 28 /* pronoun */))?; if rt::truthy(&o81) { o81 } else { { let o80 = rt::get(&v_entry, rt::k(K + 18 /* name */))?; if rt::truthy(&o80) { o80 } else { rt::k(K + 0 /*  */).clone() } } } } } }))?;
        if (!rt::truthy(&v_who) || !rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 29 /* \\b */), &rt::b(B::re_escape, &[rt::lower(&v_who)?], &[])?)?, rt::k(K + 30 /* \\w*\\b */))?, v_before.clone()], &[])?)) {
            continue 'l79;
        }
        if (rt::truthy(&v_plan_after) && !rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 29 /* \\b */), &rt::b(B::re_escape, &[rt::lower(&v_who)?], &[])?)?, rt::k(K + 30 /* \\w*\\b */))?, rt::lower(&rt::str(&v_plan_after))?], &[])?)) {
            continue 'l79;
        }
        'l84: for x83 in rt::iter(&rt::b(B::list, &[rt::method(&v_entry, "items", &[], &[])?], &[])?)? {
            let w85 = x83;
            let u85 = rt::unpack(&w85, 2)?;
            v_key = u85[0].clone();
            v_value = u85[1].clone();
            if rt::contains(&rt::g(n::G_NOT_A_FACT_OF_THEIRS), &v_key)? {
                continue 'l84;
            }
            v_said = if rt::isa(&v_value, &[B::str]) { v_value.clone() } else { rt::k(K + 0 /*  */).clone() };
            v_taken = self::_what_took_its_place(&[v_before.clone(), v_plan_after.clone(), v_said.clone()])?;
            if (!rt::truthy(&v_taken) || rt::eq(&v_taken, &rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::lower(&v_said)?)?], &[])?)) {
                continue 'l84;
            }
            v_taken = self::_a_day_written_the_way_the_store_writes_it(&[v_taken.clone()])?;
            let w86 = v_taken.clone();
            rt::set_index(&v_entry, &v_key, w86)?;
            v_kept = { let mut d87 = rt::Dict::default();
rt::dict_put(&mut d87, if rt::truthy(&rt::get(&v_entry, rt::k(K + 13 /* who */))?) { rt::k(K + 13 /* who */).clone() } else { rt::k(K + 28 /* pronoun */).clone() }, { let o88 = rt::get(&v_entry, rt::k(K + 13 /* who */))?; if rt::truthy(&o88) { o88 } else { rt::get(&v_entry, rt::k(K + 28 /* pronoun */))? } })?;
rt::dict_put(&mut d87, v_key.clone(), v_taken.clone())?;
V::dict(d87) };
            let _ = rt::method(&crate::memory::log(&[v_memory.clone()])?, "append", &[{ let mut d89 = rt::Dict::default();
rt::dict_put(&mut d89, rt::k(K + 3 /* key */).clone(), rt::k(K + 2 /* other */).clone())?;
rt::dict_put(&mut d89, rt::k(K + 12 /* value */).clone(), v_kept.clone())?;
rt::dict_put(&mut d89, rt::k(K + 31 /* turn */).clone(), V::int(rt::len(&{ let o90 = rt::get(&v_memory, rt::k(K + 32 /* turns */))?; if rt::truthy(&o90) { o90 } else { V::list(vec![]) } })?))?;
rt::dict_put(&mut d89, rt::k(K + 4 /* text */).clone(), { let o92 = v_sentence.clone(); if rt::truthy(&o92) { o92 } else { rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::str(&{ let o91 = v_plan_after.clone(); if rt::truthy(&o91) { o91 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])? } })?;
V::dict(d89) }], &[])?;
            let z93 = V::Int(1);
            rt::iadd(&mut v_moved, &z93)?;
        }
    }
    return Ok(v_moved.clone());
}
static SIG__the_person_the_plan_is_about: rt::Sig = rt::Sig { name: "_the_person_the_plan_is_about", params: &["memory", "correction", "before"], positional: 3, vararg: false, kwarg: false };

/// A line that put a value right is not also a plan of its own.
///
/// "im going to spain in june" then "actually we fly in july now": the line says which month the
/// trip moved to, and the trip it moved is the one already in the store. Read as a plan of its
/// own as well, the list held "Spain in July" and "we fly in july now", and the reply said the
/// second one back - "Got it - July." where the person had named the trip, not a month on its
/// own. The words the line corrects with are not part of what it says, so the plan to drop is
/// the line without them.
pub fn _a_correction_is_not_a_plan(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_body = V::Undef;
    let mut v_known = V::Undef;
    let mut v_plans = V::Undef;
    let mut v_kept = V::Undef;
    v_said = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o94 = v_text.clone(); if rt::truthy(&o94) { o94 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    v_body = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::method(&rt::g(crate::memory::facts::n::G_CORRECTION_LEAD_RE), "sub", &[rt::k(K + 0 /*  */).clone(), v_said.clone()], &[])?)?], &[])?;
    v_known = crate::memory::user(&[v_memory.clone()])?;
    v_plans = rt::get(&v_known, rt::k(K + 24 /* plans */))?;
    if !rt::isa(&v_plans, &[B::list]) {
        return Ok(V::None);
    }
    v_kept = V::list({ let mut l95: Vec<V> = Vec::new();
    for x96 in rt::iter(&v_plans)? {
    let v_one = x96;
    if !!rt::contains(&V::tuple(vec![v_said.clone(), v_body.clone()]), &rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&v_one))?)?], &[])?)? { continue; }
    l95.push(v_one.clone());
    }
l95 });
    if !rt::eq(&V::int(rt::len(&v_kept)?), &V::int(rt::len(&v_plans)?)) {
        let w97 = v_kept.clone();
        rt::set_index(&v_known, rt::k(K + 24 /* plans */), w97)?;
    }
    Ok(V::None)
}
static SIG__a_correction_is_not_a_plan: rt::Sig = rt::Sig { name: "_a_correction_is_not_a_plan", params: &["memory", "text"], positional: 2, vararg: false, kwarg: false };

/// Whether the value a line corrects to is already what the person's own plan says.
///
/// A correction is applied once per turn but the store is written two or three times, and each
/// later pass found the old month still in a twin of the plan: "im booking a trip to croatia in
/// july" / "my mums birthday is 2 april" / "actually we fly out in october" moved "Croatia in
/// july" to October and then moved "A trip to croatia in july" as well, and the value the answer
/// reads the place from became the twin - so "whats the food like" lost Croatia and answered the
/// birthday as a party. The line's own words do not count: the store files the correction as a
/// plan on the way in ("we fly out in october"), and that is not a second thing to move.
pub fn _a_value_already_the_plans(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_target = a[1].clone();
    let mut v_text = a[2].clone();
    let mut v_said = V::Undef;
    let mut v_line = V::Undef;
    let mut v_known = V::Undef;
    let mut v_plans = V::Undef;
    let mut v_latest = V::Undef;
    let mut v_one = V::Undef;
    let mut v_held = V::Undef;
    v_said = rt::lower(&rt::strip(&rt::str(&{ let o98 = v_target.clone(); if rt::truthy(&o98) { o98 } else { rt::k(K + 0 /*  */).clone() } }))?)?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    v_line = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o99 = v_text.clone(); if rt::truthy(&o99) { o99 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    v_known = crate::memory::user(&[v_memory.clone()])?;
    v_plans = V::list({ let mut l100: Vec<V> = Vec::new();
    for x101 in rt::iter(&{ let o102 = rt::get(&v_known, rt::k(K + 24 /* plans */))?; if rt::truthy(&o102) { o102 } else { V::list(vec![]) } })? {
    let v_p = x101;
    if !(rt::isa(&v_p, &[B::str]) && rt::truthy(&rt::strip(&v_p)?)) { continue; }
    l100.push(v_p.clone());
    }
l100 });
    v_latest = rt::get(&v_known, rt::k(K + 33 /* plan */))?;
    if (rt::isa(&v_latest, &[B::str]) && rt::truthy(&rt::strip(&v_latest)?)) {
        let _ = rt::method(&v_plans, "append", &[v_latest.clone()], &[])?;
    }
    'l104: for x103 in rt::iter(&v_plans)? {
        v_one = x103;
        v_held = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::lower(&v_one)?)?], &[])?;
        if (rt::truthy(&v_line) && (rt::contains(&v_line, &v_held)? || rt::contains(&v_held, &v_line)?)) {
            continue 'l104;
        }
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 29 /* \\b */), &rt::b(B::re_escape, &[v_said.clone()], &[])?)?, rt::k(K + 29 /* \\b */))?, v_held.clone()], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_value_already_the_plans: rt::Sig = rt::Sig { name: "_a_value_already_the_plans", params: &["memory", "target", "text"], positional: 3, vararg: false, kwarg: false };

/// 'Sorry, I meant Florence, not Rome' replaces Rome in the topic it corrects.
pub fn _apply_correction(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_correction = a[1].clone();
    let mut v_text = a[2].clone();
    let mut v_target = V::Undef;
    let mut v_wrong = V::Undef;
    let mut v_both_numbers = V::Undef;
    let mut v_plan_on_the_table = V::Undef;
    let mut v_fixed = V::Undef;
    let mut v_said = V::Undef;
    let mut v_other = V::Undef;
    let mut v_record = V::Undef;
    let mut v_moved_off_the_topic = V::Undef;
    let mut v_line = V::Undef;
    let mut v_fresh = V::Undef;
    let mut v_topics = V::Undef;
    let mut v_before = V::Undef;
    let mut v_stated = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_theirs = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_hated = V::Undef;
    let mut v_held = V::Undef;
    let mut v_month = V::Undef;
    let mut v_places = V::Undef;
    v_target = if rt::isa(&v_correction, &[B::dict]) { rt::get(&v_correction, rt::k(K + 34 /* to */))? } else { V::None };
    if rt::truthy(&v_target) {
        v_target = self::_without_the_naming_verb(&[v_target.clone()])?;
        let w105 = v_target.clone();
        rt::set_index(&v_correction, rt::k(K + 34 /* to */), w105)?;
    }
    v_wrong = if rt::isa(&v_correction, &[B::dict]) { rt::get(&v_correction, rt::k(K + 35 /* from */))? } else { V::None };
    if !rt::truthy(&v_target) {
        return Ok(V::None);
    }
    if (rt::isa(&v_correction, &[B::dict]) && rt::truthy(&rt::get(&v_correction, rt::k(K + 36 /* applied */))?)) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_a_value_already_the_plans(&[v_memory.clone(), v_target.clone(), v_text.clone()])?) {
        return Ok(V::None);
    }
    if (!rt::truthy(&v_wrong) && !rt::truthy(&self::_measured_the_same(&[v_target.clone(), { let o106 = crate::memory::last_user(&[v_memory.clone(), V::Int(1)])?; if rt::truthy(&o106) { o106 } else { rt::k(K + 0 /*  */).clone() } }])?)) {
        return Ok(V::None);
    }
    if (rt::isa(&v_correction, &[B::dict]) && rt::truthy(&rt::get(&v_correction, rt::k(K + 37 /* make */))?) && !rt::truthy(&self::_make_corrects(&[v_target.clone(), v_memory.clone()])?)) {
        return Ok(V::None);
    }
    v_both_numbers = V::Bool((!rt::truthy(&crate::memory::facts::a_clock_time(&[v_target.clone()])?) && rt::truthy(&rt::method(&rt::g(n::G_NUMBER_VALUE), "match", &[{ let o107 = rt::strip(&rt::str(&{ let o108 = v_target.clone(); if rt::truthy(&o108) { o108 } else { rt::k(K + 0 /*  */).clone() } }))?; if rt::truthy(&o107) { o107 } else { rt::k(K + 38 /* - */).clone() } }], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_NUMBER_VALUE), "match", &[{ let o109 = rt::strip(&rt::str(&{ let o110 = v_wrong.clone(); if rt::truthy(&o110) { o110 } else { rt::k(K + 0 /*  */).clone() } }))?; if rt::truthy(&o109) { o109 } else { rt::k(K + 38 /* - */).clone() } }], &[])?)));
    v_plan_on_the_table = self::_the_plan_on_the_table(&[v_memory.clone()])?;
    v_fixed = self::_correct_plan(&[v_memory.clone(), v_target.clone(), v_wrong.clone(), v_text.clone()])?;
    if (!rt::truthy(&v_fixed) && !(rt::truthy(&v_both_numbers) && rt::truthy(&self::_stated_plan(&[v_memory.clone()])?))) {
        v_fixed = { let o119 = self::_correct_date(&[v_memory.clone(), v_target.clone(), v_text.clone(), { let o120 = v_wrong.clone(); if rt::truthy(&o120) { o120 } else { rt::k(K + 0 /*  */).clone() } }])?; if rt::truthy(&o119) { o119 } else { { let o117 = self::_correct_clock(&[v_memory.clone(), v_target.clone(), v_text.clone(), { let o118 = v_wrong.clone(); if rt::truthy(&o118) { o118 } else { rt::k(K + 0 /*  */).clone() } }])?; if rt::truthy(&o117) { o117 } else { { let o116 = self::_correct_number(&[v_memory.clone(), v_target.clone(), v_text.clone()])?; if rt::truthy(&o116) { o116 } else { { let o115 = self::_correct_count(&[v_memory.clone(), v_target.clone(), v_text.clone()])?; if rt::truthy(&o115) { o115 } else { { let o114 = self::_correct_fact(&[v_memory.clone(), v_target.clone(), v_wrong.clone(), v_text.clone()])?; if rt::truthy(&o114) { o114 } else { { let o112 = self::_correct_a_persons_name(&[v_memory.clone(), v_target.clone(), v_text.clone(), { let o113 = v_wrong.clone(); if rt::truthy(&o113) { o113 } else { rt::k(K + 0 /*  */).clone() } }])?; if rt::truthy(&o112) { o112 } else { { let o111 = self::_correct_when(&[v_memory.clone(), v_target.clone(), v_text.clone()])?; if rt::truthy(&o111) { o111 } else { self::_correct_the_count_on_the_table(&[v_memory.clone(), v_target.clone(), v_text.clone()])? } } } } } } } } } } } } } };
    }
    if (rt::truthy(&v_fixed) && rt::truthy(&rt::get(&v_fixed, rt::k(K + 35 /* from */))?) && !rt::truthy(&v_wrong)) {
        v_wrong = rt::index(&v_fixed, rt::k(K + 35 /* from */))?;
        let w121 = v_wrong.clone();
        rt::set_index(&v_correction, rt::k(K + 35 /* from */), w121)?;
    }
    v_said = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o122 = v_text.clone(); if rt::truthy(&o122) { o122 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    v_other = if rt::truthy(&v_fixed) { V::None } else { self::_correct_other(&[v_memory.clone(), v_target.clone(), v_text.clone()])? };
    if rt::truthy(&v_other) {
        let w123 = v_said.clone();
        rt::set_index(&v_other, rt::k(K + 6 /* said */), w123)?;
        let w124 = V::Bool(true);
        rt::set_index(&v_other, rt::k(K + 36 /* applied */), w124)?;
        let w125 = v_other.clone();
        rt::set_index(&v_memory, rt::k(K + 5 /* correction */), w125)?;
    }
    if rt::truthy(&v_fixed) {
        if rt::eq_str(&rt::get(&v_fixed, rt::k(K + 3 /* key */))?, "plan") {
            let _ = self::_the_person_the_plan_is_about(&[v_memory.clone(), v_fixed.clone(), v_plan_on_the_table.clone()])?;
            let _ = self::_a_correction_is_not_a_plan(&[v_memory.clone(), v_text.clone()])?;
        }
        let w126 = v_said.clone();
        rt::set_index(&v_fixed, rt::k(K + 6 /* said */), w126)?;
        let w127 = V::Bool(true);
        rt::set_index(&v_fixed, rt::k(K + 36 /* applied */), w127)?;
        let w128 = v_fixed.clone();
        rt::set_index(&v_memory, rt::k(K + 5 /* correction */), w128)?;
    }
    if (!rt::truthy(&v_fixed) && !rt::truthy(&v_wrong)) {
        return Ok(V::None);
    }
    v_record = crate::memory::topics::current(&[v_memory.clone()])?;
    if !rt::truthy(&v_record) {
        return Ok(V::None);
    }
    v_text = rt::index(&v_record, rt::k(K + 4 /* text */))?;
    v_moved_off_the_topic = V::Bool((rt::truthy(&v_fixed) && rt::eq_str(&rt::get(&v_fixed, rt::k(K + 3 /* key */))?, "plan") && rt::truthy(&rt::get(&v_fixed, rt::k(K + 35 /* from */))?) && !rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 29 /* \\b */), &rt::b(B::re_escape, &[rt::str(&rt::index(&v_fixed, rt::k(K + 35 /* from */))?)], &[])?)?, rt::k(K + 29 /* \\b */))?, v_text.clone()], &[("flags", V::Int(2))])?)));
    if rt::truthy(&v_moved_off_the_topic) {
        v_line = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::str(&{ let o129 = v_said.clone(); if rt::truthy(&o129) { o129 } else { v_text.clone() } }))?], &[])?;
        if rt::truthy(&v_line) {
            v_fresh = { let mut d130 = rt::Dict::default();
rt::dict_put(&mut d130, rt::k(K + 31 /* turn */).clone(), V::int(rt::len(&{ let o131 = rt::get(&v_memory, rt::k(K + 32 /* turns */))?; if rt::truthy(&o131) { o131 } else { V::list(vec![]) } })?))?;
rt::dict_put(&mut d130, rt::k(K + 4 /* text */).clone(), v_line.clone())?;
rt::dict_put(&mut d130, rt::k(K + 39 /* words */).clone(), crate::memory::topics::keywords(&[v_line.clone()])?)?;
V::dict(d130) };
            let w132 = v_fresh.clone();
            rt::set_index(&v_memory, rt::k(K + 40 /* topic */), w132)?;
            v_topics = rt::get(&v_memory, rt::k(K + 41 /* topics */))?;
            if !rt::isa(&v_topics, &[B::list]) {
                let q133 = V::list(vec![]);
                v_topics = q133.clone();
                let w134 = q133.clone();
                rt::set_index(&v_memory, rt::k(K + 41 /* topics */), w134)?;
            }
            if (!rt::truthy(&v_topics) || !rt::eq(&rt::get(&rt::index(&v_topics, &V::Int(-1))?, rt::k(K + 4 /* text */))?, &v_line)) {
                let _ = rt::method(&v_topics, "append", &[v_fresh.clone()], &[])?;
            }
        }
        return Ok(V::None);
    } else {
        if rt::truthy(&v_other) {
            v_text = { let o135 = rt::get(&v_other, rt::k(K + 7 /* line */))?; if rt::truthy(&o135) { o135 } else { v_text.clone() } };
        } else {
            if (rt::truthy(&v_fixed) && rt::truthy(&rt::get(&v_fixed, rt::k(K + 7 /* line */))?)) {
                v_text = rt::index(&v_fixed, rt::k(K + 7 /* line */))?;
            } else {
                if (rt::truthy(&v_wrong) && rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 29 /* \\b */), &rt::b(B::re_escape, &[v_wrong.clone()], &[])?)?, rt::k(K + 29 /* \\b */))?, v_text.clone()], &[("flags", V::Int(2))])?)) {
                    v_text = rt::add(&rt::add(&rt::add(&v_text, rt::k(K + 42 /*  (mean  */))?, &v_target)?, rt::k(K + 43 /* ) */))?;
                } else {
                    if (rt::truthy(&v_fixed) && rt::eq_str(&rt::get(&v_fixed, rt::k(K + 3 /* key */))?, "plan") && rt::truthy(&self::_the_topic_with_the_new_clock(&[v_text.clone(), rt::str(&{ let o136 = rt::get(&crate::memory::user(&[v_memory.clone()])?, rt::k(K + 33 /* plan */))?; if rt::truthy(&o136) { o136 } else { rt::k(K + 0 /*  */).clone() } })])?)) {
                        v_text = self::_the_topic_with_the_new_clock(&[v_text.clone(), rt::str(&{ let o137 = rt::get(&crate::memory::user(&[v_memory.clone()])?, rt::k(K + 33 /* plan */))?; if rt::truthy(&o137) { o137 } else { rt::k(K + 0 /*  */).clone() } })])?;
                    } else {
                        if !rt::contains(&rt::lower(&v_text)?, &rt::lower(&v_target)?)? {
                            v_text = rt::add(&rt::add(&rt::add(&v_text, rt::k(K + 42 /*  (mean  */))?, &v_target)?, rt::k(K + 43 /* ) */))?;
                        }
                    }
                }
            }
        }
    }
    let w138 = v_text.clone();
    rt::set_index(&v_record, rt::k(K + 4 /* text */), w138)?;
    let w139 = crate::memory::topics::keywords(&[v_text.clone()])?;
    rt::set_index(&v_record, rt::k(K + 39 /* words */), w139)?;
    v_before = rt::b(B::re_sub, &[rt::k(K + 44 /* \\s*\\(mean [^)]*\\)\\s*$ */).clone(), rt::k(K + 0 /*  */).clone(), v_text.clone()], &[("flags", V::Int(2))])?;
    v_stated = { let o140 = if rt::truthy(&v_wrong) { self::_swap_in(&[v_before.clone(), v_target.clone(), v_wrong.clone()])? } else { V::None }; if rt::truthy(&o140) { o140 } else { v_before.clone() } };
    'l144: for x141 in rt::iter(&{ let o142 = rt::get(&crate::memory::facts::extract(&[{ let o143 = v_stated.clone(); if rt::truthy(&o143) { o143 } else { v_text.clone() } }, V::Bool(false)])?, rt::k(K + 8 /* others */))?; if rt::truthy(&o142) { o142 } else { V::list(vec![]) } })? {
        v_entry = x141;
        if !rt::truthy(&rt::sub(&rt::b(B::set, &[v_entry.clone()], &[])?, &rt::const_set(rt::k(K + 45), false))?) {
            continue 'l144;
        }
        v_fresh = rt::get(&v_entry, rt::k(K + 46 /* birthday */))?;
        v_theirs = 'n145: {         for x146 in rt::iter(&crate::memory::others(&[v_memory.clone()])?)? {
        let v_one = x146;
        if !rt::eq(&rt::get(&v_one, rt::k(K + 13 /* who */))?, &rt::get(&v_entry, rt::k(K + 13 /* who */))?) { continue; }
        break 'n145 v_one.clone();
        }
V::None };
        v_kept = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o147 = rt::get(&{ let o149 = v_theirs.clone(); if rt::truthy(&o149) { o149 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 46 /* birthday */))?; if rt::truthy(&o147) { o147 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
        if (rt::truthy(&v_fresh) && rt::truthy(&v_wrong) && rt::truthy(&v_kept)) {
            v_hated = V::list({ let mut l150: Vec<V> = Vec::new();
            for x151 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 47 /* [^a-z0-9]+ */).clone(), rt::lower(&rt::str(&v_wrong))?], &[])?)? {
            let v_part = x151;
            if !(rt::truthy(&v_part) && !rt::contains(rt::k(K + 48), &v_part)?) { continue; }
            l150.push(v_part.clone());
            }
l150 });
            if (rt::truthy(&v_hated) && !{ let mut r152 = false;
            'g152: for x153 in rt::iter(&v_hated)? {
            let v_part = x153;
            if rt::contains(&v_kept, &v_part)? { r152 = true; break 'g152; }
            }
r152 }) {
                continue 'l144;
            }
        }
        if rt::truthy(&v_fresh) {
            v_held = 'n154: {             for x155 in rt::iter(&crate::memory::others(&[v_memory.clone()])?)? {
            let v_one = x155;
            if !rt::eq(&rt::get(&v_one, rt::k(K + 13 /* who */))?, &rt::get(&v_entry, rt::k(K + 13 /* who */))?) { continue; }
            break 'n154 v_one.clone();
            }
V::None };
            v_before = rt::lower(&rt::str(&{ let o156 = rt::get(&{ let o158 = v_held.clone(); if rt::truthy(&o158) { o158 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 46 /* birthday */))?; if rt::truthy(&o156) { o156 } else { rt::k(K + 0 /*  */).clone() } }))?;
            v_month = 'n159: {             for x160 in rt::iter(&rt::g(crate::memory::facts::n::G_MONTHS))? {
            let v_name = x160;
            if !rt::contains(&v_before, &v_name)? { continue; }
            break 'n159 v_name.clone();
            }
V::None };
            if (rt::truthy(&v_month) && !{ let mut r161 = false;
            'g161: for x162 in rt::iter(&rt::g(crate::memory::facts::n::G_MONTHS))? {
            let v_name = x162;
            if rt::contains(&rt::lower(&rt::str(&v_fresh))?, &v_name)? { r161 = true; break 'g161; }
            }
r161 }) {
                let w163 = rt::rem(rt::k(K + 26 /* %s %s */), &V::tuple(vec![v_fresh.clone(), v_month.clone()]))?;
                rt::set_index(&v_entry, rt::k(K + 46 /* birthday */), w163)?;
            }
        }
        let _ = crate::memory::remember_other(&[v_memory.clone(), rt::b(B::dict, &[v_entry.clone()], &[])?, { let o164 = v_stated.clone(); if rt::truthy(&o164) { o164 } else { v_text.clone() } }])?;
    }
    v_places = rt::get(&crate::memory::user(&[v_memory.clone()])?, rt::k(K + 49 /* places */))?;
    if (rt::isa(&v_places, &[B::list]) && rt::truthy(&v_wrong) && rt::truthy(&crate::memory::facts::place_value(&[v_target.clone()])?)) {
        if !{ let mut r165 = false;
        'g165: for x166 in rt::iter(&v_places)? {
        let v_place = x166;
        if rt::eq(&rt::lower(&rt::str(&v_place))?, &rt::lower(&v_target)?) { r165 = true; break 'g165; }
        }
r165 } {
            let _ = rt::method(&v_places, "append", &[v_target.clone()], &[])?;
        }
    }
    v_topics = rt::get(&v_memory, rt::k(K + 41 /* topics */))?;
    if (rt::isa(&v_topics, &[B::list]) && rt::truthy(&v_topics) && !rt::is(&rt::index(&v_topics, &V::Int(-1))?, &v_record) && rt::truthy(&rt::method(&rt::method(&rt::index(&v_topics, &V::Int(-1))?, "get", &[rt::k(K + 4 /* text */).clone(), rt::k(K + 0 /*  */).clone()], &[])?, "startswith", &[rt::slice(&rt::index(&v_record, rt::k(K + 4 /* text */))?, &V::None, &V::Int(10), &V::None)?], &[])?)) {
        let w167 = v_record.clone();
        rt::set_index(&v_topics, &V::Int(-1), w167)?;
    }
    let _ = crate::memory::topics::note(&[v_memory.clone(), v_text.clone(), V::None])?;
    Ok(V::None)
}
static SIG__apply_correction: rt::Sig = rt::Sig { name: "_apply_correction", params: &["memory", "correction", "text"], positional: 3, vararg: false, kwarg: false };

/// The plan the line before this one stated, or None.
///
/// A plan has no fact key of its own ("plan", "plans"), so the correction path cannot read it
/// the way it reads a name or an age; the value it replaces is a number inside the plan.
pub fn _stated_plan(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_entries = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_value = V::Undef;
    v_said = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o168 = crate::memory::last_user(&[v_memory.clone(), V::Int(1)])?; if rt::truthy(&o168) { o168 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    v_entries = rt::get(&v_memory, rt::k(K + 1 /* facts_log */))?;
    if (!rt::truthy(&v_said) || !rt::isa(&v_entries, &[B::list])) {
        return Ok(V::None);
    }
    'l170: for x169 in rt::iter(&rt::b(B::reversed, &[v_entries.clone()], &[])?)? {
        v_entry = x169;
        if !rt::isa(&v_entry, &[B::dict]) {
            continue 'l170;
        }
        if !rt::eq(&rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o171 = rt::get(&v_entry, rt::k(K + 4 /* text */))?; if rt::truthy(&o171) { o171 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?, &v_said) {
            return Ok(V::None);
        }
        if rt::contains(rt::k(K + 25), &rt::get(&v_entry, rt::k(K + 3 /* key */))?)? {
            v_value = rt::get(&v_entry, rt::k(K + 12 /* value */))?;
            return Ok(if (rt::isa(&v_value, &[B::str]) && rt::truthy(&rt::strip(&v_value)?)) { v_value.clone() } else { V::None });
        }
        return Ok(V::None);
    }
    return Ok(V::None);
}
static SIG__stated_plan: rt::Sig = rt::Sig { name: "_stated_plan", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The plan with the amount they named now in it: "Lose a stone" / "i meant half a stone".
///
/// The correction of a plan was read only when both values were figures ("lose 5 kilos" / "i
/// meant 8 kilos"), so an amount said in words was dropped without a word: "i want to lose a
/// stone" then "i meant half a stone" kept "Lose a stone" and answered "Thanks for telling me -
/// I'm here if you want to dig into any of that", which says the correction did not land.
///
/// What makes the two amounts the same fact is the measure after them, so the measure is what is
/// matched: the word the new amount counts ("stone" in "half a stone", "minutes" in "30 minutes")
/// has to be a measure the plan already says, and the amount in front of it is what moves. A plan
/// that does not say that measure is a different fact and is left alone ("lose a stone" with
/// "i meant a week" corrects nothing), and so is a measure with no amount in front of it.
pub fn _an_amount_on_the_measure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_plan = a[0].clone();
    let mut v_target = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_measure = V::Undef;
    let mut v_stem = V::Undef;
    let mut v_found = V::Undef;
    let mut v_before = V::Undef;
    let mut v_said = V::Undef;
    v_words = rt::b(B::re_findall, &[rt::k(K + 50 /* [a-z0-9']+ */).clone(), rt::lower(&rt::str(&{ let o172 = v_target.clone(); if rt::truthy(&o172) { o172 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    if rt::lt(&V::int(rt::len(&v_words)?), &V::Int(2))? {
        return Ok(V::None);
    }
    v_measure = rt::index(&v_words, &V::Int(-1))?;
    v_stem = if (rt::truthy(&rt::method(&v_measure, "endswith", &[rt::k(K + 51 /* s */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_measure)?), &V::Int(3))?) { rt::slice(&v_measure, &V::None, &V::Int(-1), &V::None)? } else { v_measure.clone() };
    if rt::lt(&V::int(rt::len(&v_stem)?), &V::Int(3))? {
        return Ok(V::None);
    }
    v_found = rt::b(B::re_search, &[rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 52 /* (?<![\\w])( */), &rt::g(n::G_AMOUNT_WORD))?, rt::k(K + 53 /* \\s+)( */))?, &rt::b(B::re_escape, &[v_stem.clone()], &[])?)?, rt::k(K + 54 /* (?:s|es)?)(?![\\w]) */))?, rt::str(&{ let o173 = v_plan.clone(); if rt::truthy(&o173) { o173 } else { rt::k(K + 0 /*  */).clone() } }), V::Int(2)], &[])?;
    if rt::is_none(&v_found) {
        return Ok(V::None);
    }
    v_before = rt::slice(&v_plan, &V::None, &rt::method(&v_found, "start", &[], &[])?, &V::None)?;
    v_said = rt::strip(&rt::str(&{ let o174 = v_target.clone(); if rt::truthy(&o174) { o174 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if rt::truthy(&rt::strip(&v_before)?) {
        v_said = rt::add(&rt::lower(&rt::slice(&v_said, &V::None, &V::Int(1), &V::None)?)?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?;
    }
    return Ok({ let mut d175 = rt::Dict::default();
rt::dict_put(&mut d175, rt::k(K + 33 /* plan */).clone(), rt::add(&rt::add(&v_before, &v_said)?, &rt::slice(&v_plan, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?)?)?;
rt::dict_put(&mut d175, rt::k(K + 12 /* value */).clone(), rt::strip(&rt::str(&v_target))?)?;
rt::dict_put(&mut d175, rt::k(K + 55 /* in_the_sentence */).clone(), v_said.clone())?;
rt::dict_put(&mut d175, rt::k(K + 56 /* was */).clone(), rt::method(&v_found, "group", &[V::Int(0)], &[])?)?;
V::dict(d175) });
}
static SIG__an_amount_on_the_measure: rt::Sig = rt::Sig { name: "_an_amount_on_the_measure", params: &["plan", "target"], positional: 2, vararg: false, kwarg: false };

/// A number corrected inside a plan: "lose 5 kilos" / "i meant 8 kilos not 5".
///
/// Both values have to be numbers, and the plan has to say the wrong one, or nothing is
/// touched: "no, sesame" is a list fact and "no, thursday not tuesday" is a day. The unit is
/// the plan's own, so "i meant 8" after "lose 5 kilos" gives "lose 8 kilos".
pub fn _correct_plan(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_target = a[1].clone();
    let mut v_wrong = a[2].clone();
    let mut v_text = a[3].clone();
    let mut v_plan = V::Undef;
    let mut v_amount = V::Undef;
    let mut v_fixed = V::Undef;
    let v_shown = rt::cell(V::Undef);
    let mut v_known = V::Undef;
    let mut v_plans = V::Undef;
    let mut v_origin = V::Undef;
    let mut v_was = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_right = V::Undef;
    let mut v_number = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_swap = V::Undef;
    let mut v_count = V::Undef;
    let mut v_there = V::Undef;
    v_plan = self::_stated_plan(&[v_memory.clone()])?;
    if (rt::truthy(&v_plan) && !rt::truthy(&v_wrong)) {
        v_amount = self::_an_amount_on_the_measure(&[v_plan.clone(), v_target.clone()])?;
        if rt::truthy(&v_amount) {
            let p176_0 = rt::index(&v_amount, rt::k(K + 33 /* plan */))?;
            let p176_1 = rt::index(&v_amount, rt::k(K + 12 /* value */))?;
            v_fixed = p176_0;
            v_shown.set(p176_1);
            v_known = crate::memory::user(&[v_memory.clone()])?;
            let w177 = v_fixed.clone();
            rt::set_index(&v_known, rt::k(K + 33 /* plan */), w177)?;
            v_plans = rt::get(&v_known, rt::k(K + 24 /* plans */))?;
            if rt::isa(&v_plans, &[B::list]) {
                let w180 = V::list({ let mut l178: Vec<V> = Vec::new();
                for x179 in rt::iter(&v_plans)? {
                let v_p = x179;
                l178.push(if rt::eq(&v_p, &v_plan) { v_fixed.clone() } else { v_p.clone() });
                }
l178 });
                rt::set_index(&v_known, rt::k(K + 24 /* plans */), w180)?;
            }
            let _ = crate::memory::topics::note(&[v_memory.clone(), v_fixed.clone(), V::None])?;
            v_origin = crate::memory::plan_line(&[v_memory.clone(), v_plan.clone()])?;
            if rt::truthy(&v_origin) {
                v_was = rt::index(&v_amount, rt::k(K + 56 /* was */))?;
                v_origin = rt::b(B::re_sub, &[rt::add(&rt::add(rt::k(K + 57 /* (?<![\\w]) */), &rt::b(B::re_escape, &[v_was.clone()], &[])?)?, rt::k(K + 58 /* (?![\\w]) */))?, rt::index(&v_amount, rt::k(K + 55 /* in_the_sentence */))?, v_origin.clone()], &[("count", V::Int(1)), ("flags", V::Int(2))])?;
            }
            v_sentence = crate::memory::plan_sentence(&[v_fixed.clone(), v_origin.clone()])?;
            return Ok({ let mut d181 = rt::Dict::default();
rt::dict_put(&mut d181, rt::k(K + 3 /* key */).clone(), rt::k(K + 33 /* plan */).clone())?;
rt::dict_put(&mut d181, rt::k(K + 12 /* value */).clone(), v_shown.get())?;
rt::dict_put(&mut d181, rt::k(K + 27 /* sentence */).clone(), { let o182 = v_sentence.clone(); if rt::truthy(&o182) { o182 } else { v_fixed.clone() } })?;
rt::dict_put(&mut d181, rt::k(K + 7 /* line */).clone(), { let o183 = v_origin.clone(); if rt::truthy(&o183) { o183 } else { V::None } })?;
rt::dict_put(&mut d181, rt::k(K + 59 /* quiet */).clone(), V::Bool(true))?;
V::dict(d181) });
        }
    }
    v_right = rt::method(&rt::g(n::G_NUMBER_VALUE), "match", &[rt::strip(&rt::str(&{ let o184 = v_target.clone(); if rt::truthy(&o184) { o184 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    if (!rt::truthy(&v_plan) || !rt::truthy(&v_right) || !rt::truthy(&v_wrong)) {
        return Ok(V::None);
    }
    if (rt::truthy(&crate::memory::facts::a_clock_time(&[v_target.clone()])?) || rt::truthy(&crate::memory::facts::a_clock_time(&[v_wrong.clone()])?)) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_NUMBER_VALUE), "match", &[rt::strip(&rt::str(&v_wrong))?], &[])?) {
        return Ok(V::None);
    }
    let p185_0 = rt::method(&v_right, "group", &[V::Int(1)], &[])?;
    let p185_1 = rt::lower(&{ let o186 = rt::method(&v_right, "group", &[V::Int(2)], &[])?; if rt::truthy(&o186) { o186 } else { rt::k(K + 0 /*  */).clone() } })?;
    v_number = p185_0;
    v_unit = p185_1;
    v_pattern = rt::add(rt::k(K + 60 /* (?<![\\d.]) */), &rt::b(B::re_escape, &[rt::strip(&rt::str(&v_wrong))?], &[])?)?;
    if rt::truthy(&v_unit) {
        let z187 = rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 61 /* (\\s+ */), &rt::b(B::re_escape, &[v_unit.clone()], &[])?)?, rt::k(K + 62 /* \\b|\\s+(?! */))?, &rt::g(n::G_NOT_A_UNIT))?, rt::k(K + 63 /* \\b)[a-z]+\\b)? */))?;
        rt::iadd(&mut v_pattern, &z187)?;
    }
    v_shown.set(V::list(vec![]));
    v_swap = { static SIG: rt::Sig = rt::Sig { name: "swap", params: &["match"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_number = v_number.clone(); let v_shown = v_shown.clone(); let v_unit = v_unit.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    let mut v_found = V::Undef;
    v_found = if rt::truthy(&v_unit) { rt::add(&rt::add(&v_number, rt::k(K + 9 /*   */))?, &v_unit)? } else { v_number.clone() };
    let _ = rt::method(&rt::bound(&v_shown.get(), "shown")?, "append", &[v_found.clone()], &[])?;
    return Ok(v_found.clone());
}) };
    let w188 = rt::b(B::re_subn, &[v_pattern.clone(), v_swap.clone(), v_plan.clone()], &[("count", V::Int(1)), ("flags", V::Int(2))])?;
    let u188 = rt::unpack(&w188, 2)?;
    v_fixed = u188[0].clone();
    v_count = u188[1].clone();
    if !rt::truthy(&v_count) {
        return Ok(V::None);
    }
    if !rt::truthy(&v_unit) {
        v_there = rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 60 /* (?<![\\d.]) */), &rt::b(B::re_escape, &[v_number.clone()], &[])?)?, rt::k(K + 64 /* (\\s+[a-z]+)? */))?, v_fixed.clone(), V::Int(2)], &[])?;
        if (rt::truthy(&v_there) && rt::truthy(&rt::method(&v_there, "group", &[V::Int(1)], &[])?)) {
            let w189 = rt::add(&v_number, &rt::method(&v_there, "group", &[V::Int(1)], &[])?)?;
            rt::set_index(&v_shown.get(), &V::Int(0), w189)?;
        }
    }
    v_known = crate::memory::user(&[v_memory.clone()])?;
    let w190 = v_fixed.clone();
    rt::set_index(&v_known, rt::k(K + 33 /* plan */), w190)?;
    v_plans = rt::get(&v_known, rt::k(K + 24 /* plans */))?;
    if rt::isa(&v_plans, &[B::list]) {
        let w193 = V::list({ let mut l191: Vec<V> = Vec::new();
        for x192 in rt::iter(&v_plans)? {
        let v_p = x192;
        l191.push(if rt::eq(&v_p, &v_plan) { v_fixed.clone() } else { v_p.clone() });
        }
l191 });
        rt::set_index(&v_known, rt::k(K + 24 /* plans */), w193)?;
    }
    let _ = crate::memory::topics::note(&[v_memory.clone(), v_fixed.clone(), V::None])?;
    return Ok({ let mut d194 = rt::Dict::default();
rt::dict_put(&mut d194, rt::k(K + 3 /* key */).clone(), rt::k(K + 33 /* plan */).clone())?;
rt::dict_put(&mut d194, rt::k(K + 12 /* value */).clone(), rt::index(&v_shown.get(), &V::Int(0))?)?;
rt::dict_put(&mut d194, rt::k(K + 65 /* wrong */).clone(), rt::strip(&rt::str(&v_wrong))?)?;
V::dict(d194) });
}
static SIG__correct_plan: rt::Sig = rt::Sig { name: "_correct_plan", params: &["memory", "target", "wrong", "text"], positional: 4, vararg: false, kwarg: false };

/// The digits of a value, so "£500" and "500" are the same number.
pub fn _number_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_match = V::Undef;
    v_match = rt::method(&rt::g(n::G_NUMBER_DIGITS), "search", &[rt::str(&{ let o195 = v_value.clone(); if rt::truthy(&o195) { o195 } else { rt::k(K + 0 /*  */).clone() } })], &[])?;
    return Ok(if rt::truthy(&v_match) { rt::strip(&rt::method(&rt::method(&v_match, "group", &[V::Int(0)], &[])?, "lstrip", &[rt::k(K + 66 /* £$€ */).clone()], &[])?)? } else { rt::k(K + 0 /*  */).clone() });
}
static SIG__number_in: rt::Sig = rt::Sig { name: "_number_in", params: &["value"], positional: 1, vararg: false, kwarg: false };

/// A name given for somebody else is put right when the right name is said.
///
/// "my sister is called ana" and then "actually its anna" is the same sister spelled right, not
/// a second person: the name is filed against the person, and "what is my sister called" answers
/// from it, so it is the filed name that moves. Only a line that gave one person a name and
/// nothing else is corrected, and only with a single word that reads as a name, so "my sister is
/// called ana" then "i meant the plumber" corrects nothing, and no pet or the person typing is
/// touched here - those have their own paths and are answered before this one.
pub fn _correct_a_persons_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_target = a[1].clone();
    let mut v_text = a[2].clone();
    let mut v_wrong = a[3].clone();
    let mut v_new = V::Undef;
    let mut v_taken_back = V::Undef;
    let mut v_moved = V::Undef;
    let mut v_said = V::Undef;
    let mut v_named = V::Undef;
    let mut v_who = V::Undef;
    let mut v_old = V::Undef;
    let mut v_was = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_said_back = V::Undef;
    v_new = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::str(&{ let o196 = v_target.clone(); if rt::truthy(&o196) { o196 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    if (!rt::truthy(&v_new) || !rt::truthy(&rt::method(&rt::g(crate::memory::facts::n::G_NAME_WORD), "match", &[v_new.clone()], &[])?) || rt::contains(&rt::g(crate::memory::facts::n::G_NOT_A_NAME), &rt::lower(&v_new)?)?) {
        return Ok(V::None);
    }
    v_taken_back = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::lower(&rt::strip(&rt::str(&{ let o197 = v_wrong.clone(); if rt::truthy(&o197) { o197 } else { rt::k(K + 0 /*  */).clone() } }))?)?)?], &[])?;
    if (rt::truthy(&v_taken_back) && !rt::eq(&v_taken_back, &rt::lower(&v_new)?)) {
        v_moved = self::_a_name_the_store_keeps(&[v_memory.clone(), v_taken_back.clone(), v_new.clone()])?;
        if !rt::is_none(&v_moved) {
            return Ok(v_moved.clone());
        }
    }
    v_said = rt::str(&{ let o198 = crate::memory::last_user(&[v_memory.clone(), V::Int(1)])?; if rt::truthy(&o198) { o198 } else { rt::k(K + 0 /*  */).clone() } });
    v_named = V::list({ let mut l199: Vec<V> = Vec::new();
    for x200 in rt::iter(&{ let o201 = rt::get(&crate::memory::facts::extract(&[v_said.clone(), V::Bool(false)])?, rt::k(K + 8 /* others */))?; if rt::truthy(&o201) { o201 } else { V::list(vec![]) } })? {
    let v_entry = x200;
    if !(rt::isa(&v_entry, &[B::dict]) && rt::truthy(&rt::get(&v_entry, rt::k(K + 13 /* who */))?) && rt::truthy(&rt::get(&v_entry, rt::k(K + 18 /* name */))?)) { continue; }
    l199.push(v_entry.clone());
    }
l199 });
    if !rt::eq(&V::int(rt::len(&v_named)?), &V::Int(1)) {
        return Ok(V::None);
    }
    v_who = rt::str(&rt::index(&rt::index(&v_named, &V::Int(0))?, rt::k(K + 13 /* who */))?);
    v_old = rt::str(&rt::index(&rt::index(&v_named, &V::Int(0))?, rt::k(K + 18 /* name */))?);
    v_was = V::list({ let mut l202: Vec<V> = Vec::new();
    for x203 in rt::iter(&{ let o204 = rt::get(&rt::index(&v_named, &V::Int(0))?, rt::k(K + 56 /* was */))?; if rt::truthy(&o204) { o204 } else { V::list(vec![]) } })? {
    let v_one = x203;
    l202.push(rt::str(&v_one));
    }
l202 });
    if rt::eq(&rt::lower(&v_old)?, &rt::lower(&v_new)?) {
        return Ok(V::None);
    }
    v_taken_back = rt::lower(&rt::strip(&rt::str(&{ let o205 = v_wrong.clone(); if rt::truthy(&o205) { o205 } else { rt::k(K + 0 /*  */).clone() } }))?)?;
    if (!rt::truthy(&self::_a_spelling_of(&[v_new.clone(), v_old.clone()])?) && !rt::eq(&v_taken_back, &rt::lower(&v_old)?) && !rt::contains(&V::list({ let mut l206: Vec<V> = Vec::new();
    for x207 in rt::iter(&v_was)? {
    let v_one = x207;
    l206.push(rt::lower(&v_one)?);
    }
l206 }), &v_taken_back)? && !(rt::truthy(&self::_a_new_name_was_said(&[v_new.clone(), v_text.clone()])?) && rt::truthy(&self::_a_name_for_a_person(&[v_new.clone()])?))) {
        return Ok(V::None);
    }
    'l209: for x208 in rt::iter(&crate::memory::others(&[v_memory.clone()])?)? {
        v_entry = x208;
        if (rt::isa(&v_entry, &[B::dict]) && rt::eq(&rt::get(&v_entry, rt::k(K + 13 /* who */))?, &v_who) && rt::truthy(&rt::get(&v_entry, rt::k(K + 18 /* name */))?)) {
            let w210 = v_new.clone();
            rt::set_index(&v_entry, rt::k(K + 18 /* name */), w210)?;
            let w216 = V::list({ let mut l211: Vec<V> = Vec::new();
            for x212 in rt::iter(&rt::add(&V::list({ let mut l213: Vec<V> = Vec::new();
            for x214 in rt::iter(&{ let o215 = rt::get(&v_entry, rt::k(K + 56 /* was */))?; if rt::truthy(&o215) { o215 } else { V::list(vec![]) } })? {
            let v_o = x214;
            l213.push(rt::str(&v_o));
            }
l213 }), &V::list(vec![v_old.clone()]))?)? {
            let v_one = x212;
            if !!rt::eq(&rt::lower(&v_one)?, &rt::lower(&v_new)?) { continue; }
            l211.push(v_one.clone());
            }
l211 });
            rt::set_index(&v_entry, rt::k(K + 56 /* was */), w216)?;
            v_said_back = rt::add(&rt::method(&rt::slice(&v_old, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_old, &V::Int(1), &V::None, &V::None)?)?;
            return Ok({ let mut d217 = rt::Dict::default();
rt::dict_put(&mut d217, rt::k(K + 3 /* key */).clone(), rt::k(K + 67 /* person_name */).clone())?;
rt::dict_put(&mut d217, rt::k(K + 12 /* value */).clone(), v_new.clone())?;
rt::dict_put(&mut d217, rt::k(K + 65 /* wrong */).clone(), v_said_back.clone())?;
rt::dict_put(&mut d217, rt::k(K + 35 /* from */).clone(), v_old.clone())?;
V::dict(d217) });
        }
    }
    return Ok(V::None);
}
static SIG__correct_a_persons_name: rt::Sig = rt::Sig { name: "_correct_a_persons_name", params: &["memory", "target", "text", "wrong"], positional: 4, vararg: false, kwarg: false };

/// Whether a word reads as another go at the same name: the same first letter, and close.
///
/// A month or a weekday is never a name, so a word the date readers already take is refused
/// even when it is a letter or two from the name.
pub fn _a_spelling_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_new = a[0].clone();
    let mut v_old = a[1].clone();
    let mut v_one = V::Undef;
    let mut v_other = V::Undef;
    v_one = rt::lower(&rt::strip(&rt::str(&{ let o218 = v_new.clone(); if rt::truthy(&o218) { o218 } else { rt::k(K + 0 /*  */).clone() } }))?)?;
    v_other = rt::lower(&rt::strip(&rt::str(&{ let o219 = v_old.clone(); if rt::truthy(&o219) { o219 } else { rt::k(K + 0 /*  */).clone() } }))?)?;
    if (!rt::truthy(&v_one) || !rt::truthy(&v_other) || !rt::eq(&rt::index(&v_one, &V::Int(0))?, &rt::index(&v_other, &V::Int(0))?)) {
        return Ok(V::Bool(false));
    }
    if (rt::contains(&rt::g(crate::memory::facts::n::G_MONTHS), &v_one)? || rt::contains(&rt::g(crate::memory::facts::n::G_DAYS), &v_one)?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&v_one, "startswith", &[v_other.clone()], &[])?) || rt::truthy(&rt::method(&v_other, "startswith", &[v_one.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::le(&self::_letters_apart(&[v_one.clone(), v_other.clone()])?, &rt::g(n::G_SPELLING_APART))?));
}
static SIG__a_spelling_of: rt::Sig = rt::Sig { name: "_a_spelling_of", params: &["new", "old"], positional: 2, vararg: false, kwarg: false };

/// How many single letters have to be added, dropped or changed to turn one into other.
pub fn _letters_apart(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_one = a[0].clone();
    let mut v_other = a[1].clone();
    let mut v_before = V::Undef;
    let mut v_i = V::Undef;
    let mut v_letter = V::Undef;
    let mut v_after = V::Undef;
    let mut v_j = V::Undef;
    let mut v_other_letter = V::Undef;
    if rt::lt(&V::int(rt::len(&v_one)?), &V::int(rt::len(&v_other)?))? {
        let p220_0 = v_other.clone();
        let p220_1 = v_one.clone();
        v_one = p220_0;
        v_other = p220_1;
    }
    v_before = rt::b(B::list, &[rt::b(B::range, &[rt::add(&V::int(rt::len(&v_other)?), &V::Int(1))?], &[])?], &[])?;
    'l222: for x221 in rt::iter(&rt::b(B::enumerate, &[v_one.clone(), V::Int(1)], &[])?)? {
        let w223 = x221;
        let u223 = rt::unpack(&w223, 2)?;
        v_i = u223[0].clone();
        v_letter = u223[1].clone();
        v_after = V::list(vec![v_i.clone()]);
        'l225: for x224 in rt::iter(&rt::b(B::enumerate, &[v_other.clone(), V::Int(1)], &[])?)? {
            let w226 = x224;
            let u226 = rt::unpack(&w226, 2)?;
            v_j = u226[0].clone();
            v_other_letter = u226[1].clone();
            let _ = rt::method(&v_after, "append", &[rt::b(B::min, &[rt::add(&rt::index(&v_before, &v_j)?, &V::Int(1))?, rt::add(&rt::index(&v_after, &rt::sub(&v_j, &V::Int(1))?)?, &V::Int(1))?, rt::add(&rt::index(&v_before, &rt::sub(&v_j, &V::Int(1))?)?, &V::Bool(!rt::eq(&v_letter, &v_other_letter)))?], &[])?], &[])?;
        }
        v_before = v_after.clone();
    }
    return Ok(rt::index(&v_before, &V::Int(-1))?);
}
static SIG__letters_apart: rt::Sig = rt::Sig { name: "_letters_apart", params: &["one", "other"], positional: 2, vararg: false, kwarg: false };

/// A clock inside a plan is put right: "the meeting is at 10am" then "make it 2pm".
///
/// The plan keeps everything else it says and takes the new time, so "what time is the
/// meeting" answers with the hour they corrected it to. It could not be done by putting the
/// figure right: a figure in a plan was swapped on a word boundary, and `10` does not find
/// the 10 in "10am", so the store said "Meeting at 10am - got it" over a plan it had left as
/// it was. A bare figure is a clock only where the plan's own clock names no half of the day
/// ("dinner at 8" then "make it 9"): beside "at 10am", "make it 2" could be either.
pub fn _correct_clock(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_target = a[1].clone();
    let mut v_text = a[2].clone();
    let mut v_wrong = a[3].clone();
    let mut v_new = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_known = V::Undef;
    let mut v_plans = V::Undef;
    let mut v_latest = V::Undef;
    let mut v_named = V::Undef;
    let mut v_plan = V::Undef;
    let mut v_found = V::Undef;
    let mut v_old = V::Undef;
    let mut v_fixed = V::Undef;
    let mut v_held = V::Undef;
    v_new = crate::memory::facts::a_clock_time(&[v_target.clone()])?;
    v_bare = if rt::truthy(&v_new) { rt::k(K + 0 /*  */).clone() } else { self::_a_bare_hour(&[v_target.clone()])? };
    if (!rt::truthy(&v_new) && !rt::truthy(&v_bare)) {
        return Ok(V::None);
    }
    v_known = crate::memory::user(&[v_memory.clone()])?;
    v_plans = V::list({ let mut l227: Vec<V> = Vec::new();
    for x228 in rt::iter(&{ let o229 = rt::get(&v_known, rt::k(K + 24 /* plans */))?; if rt::truthy(&o229) { o229 } else { V::list(vec![]) } })? {
    let v_p = x228;
    if !(rt::isa(&v_p, &[B::str]) && rt::truthy(&rt::strip(&v_p)?)) { continue; }
    l227.push(v_p.clone());
    }
l227 });
    v_latest = rt::get(&v_known, rt::k(K + 33 /* plan */))?;
    if (rt::isa(&v_latest, &[B::str]) && rt::truthy(&rt::strip(&v_latest)?) && !rt::contains(&v_plans, &v_latest)?) {
        let _ = rt::method(&v_plans, "append", &[v_latest.clone()], &[])?;
    }
    if rt::truthy(&v_wrong) {
        v_named = V::list({ let mut l230: Vec<V> = Vec::new();
        for x231 in rt::iter(&v_plans)? {
        let v_p = x231;
        if !rt::eq(&self::_clock_key(&[crate::memory::facts::the_clock_in(&[v_p.clone()])?])?, &self::_clock_key(&[v_wrong.clone()])?) { continue; }
        l230.push(v_p.clone());
        }
l230 });
        v_plans = { let o232 = v_named.clone(); if rt::truthy(&o232) { o232 } else { v_plans.clone() } };
    }
    'l234: for x233 in rt::iter(&rt::b(B::reversed, &[v_plans.clone()], &[])?)? {
        v_plan = x233;
        v_found = crate::memory::facts::the_clock_in(&[v_plan.clone()])?;
        if !rt::truthy(&v_found) {
            continue 'l234;
        }
        v_old = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::method(&v_found, "group", &[V::Int(0)], &[])?)?], &[])?;
        if !rt::truthy(&v_new) {
            if rt::truthy(&self::_names_a_half_of_the_day(&[v_old.clone()])?) {
                continue 'l234;
            }
            v_new = v_bare.clone();
        }
        if rt::eq(&self::_clock_key(&[v_old.clone()])?, &self::_clock_key(&[v_new.clone()])?) {
            return Ok(V::None);
        }
        v_fixed = rt::strip(&rt::add(&rt::add(&rt::slice(&v_plan, &V::None, &rt::method(&v_found, "start", &[], &[])?, &V::None)?, &v_new)?, &rt::slice(&v_plan, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?)?)?;
        let _ = crate::memory::remember(&[v_memory.clone(), rt::k(K + 33 /* plan */).clone(), v_fixed.clone(), v_text.clone()])?;
        v_held = rt::get(&v_known, rt::k(K + 24 /* plans */))?;
        if rt::isa(&v_held, &[B::list]) {
            let w237 = V::list({ let mut l235: Vec<V> = Vec::new();
            for x236 in rt::iter(&v_held)? {
            let v_p = x236;
            l235.push(if rt::eq(&rt::str(&v_p), &v_plan) { v_fixed.clone() } else { v_p.clone() });
            }
l235 });
            rt::set_index(&v_known, rt::k(K + 24 /* plans */), w237)?;
        }
        return Ok({ let mut d238 = rt::Dict::default();
rt::dict_put(&mut d238, rt::k(K + 3 /* key */).clone(), rt::k(K + 33 /* plan */).clone())?;
rt::dict_put(&mut d238, rt::k(K + 12 /* value */).clone(), v_fixed.clone())?;
rt::dict_put(&mut d238, rt::k(K + 35 /* from */).clone(), v_old.clone())?;
V::dict(d238) });
    }
    return Ok(V::None);
}
static SIG__correct_clock: rt::Sig = rt::Sig { name: "_correct_clock", params: &["memory", "target", "text", "wrong"], positional: 4, vararg: false, kwarg: false };

/// The topic's own line with the plan's new clock in it, or None when the two are not the
/// same line.
///
/// "im flying at 6am" beside a plan that now reads "im flying at 7am" is the same sentence with
/// the hour they meant: the topic takes the new hour and keeps the words the person used, so the
/// next turn is read against one line and not against the hour that was taken back. A plan about
/// something else ("Meeting at 2pm" beside "the meeting is at 10am") is not the topic's line, and
/// nothing is moved: the answer to that one comes from the plan itself ("At 2pm.").
pub fn _the_topic_with_the_new_clock(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_plan_now = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_plan = V::Undef;
    let mut v_was = V::Undef;
    let mut v_now = V::Undef;
    let mut v_words = V::Undef;
    let mut v_fixed = V::Undef;
    v_said = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o239 = v_text.clone(); if rt::truthy(&o239) { o239 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    v_plan = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o240 = v_plan_now.clone(); if rt::truthy(&o240) { o240 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_said) || !rt::truthy(&v_plan)) {
        return Ok(V::None);
    }
    let p241_0 = crate::memory::facts::the_clock_in(&[v_said.clone()])?;
    let p241_1 = crate::memory::facts::the_clock_in(&[v_plan.clone()])?;
    v_was = p241_0;
    v_now = p241_1;
    if (!rt::truthy(&v_was) || !rt::truthy(&v_now) || rt::eq(&self::_clock_key(&[rt::method(&v_was, "group", &[V::Int(0)], &[])?])?, &self::_clock_key(&[rt::method(&v_now, "group", &[V::Int(0)], &[])?])?)) {
        return Ok(V::None);
    }
    v_words = { static SIG: rt::Sig = rt::Sig { name: "words", params: &["line", "found"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_found = a[1].clone();
    let mut v_rest = V::Undef;
    v_rest = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::add(&rt::slice(&v_line, &V::None, &rt::method(&v_found, "start", &[], &[])?, &V::None)?, &rt::slice(&v_line, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?)?)?], &[])?;
    return Ok(V::list({ let mut l242: Vec<V> = Vec::new();
    for x243 in rt::iter(&rt::split(&v_rest)?)? {
    let v_word = x243;
    if !!rt::contains(rt::k(K + 68), &v_word)? { continue; }
    l242.push(v_word.clone());
    }
l242 }));
}) };
    if !rt::eq(&rt::call(&v_words.clone(), &[v_said.clone(), v_was.clone()], &[])?, &rt::call(&v_words.clone(), &[v_plan.clone(), v_now.clone()], &[])?) {
        return Ok(V::None);
    }
    v_fixed = rt::strip(&rt::add(&rt::add(&rt::slice(&v_text, &V::None, &rt::method(&v_was, "start", &[], &[])?, &V::None)?, &rt::method(&v_now, "group", &[V::Int(0)], &[])?)?, &rt::slice(&v_text, &rt::method(&v_was, "end", &[], &[])?, &V::None, &V::None)?)?)?;
    return Ok(v_fixed.clone());
}
static SIG__the_topic_with_the_new_clock: rt::Sig = rt::Sig { name: "_the_topic_with_the_new_clock", params: &["text", "plan_now"], positional: 2, vararg: false, kwarg: false };

/// The hour a bare figure could be, or "" when it is not one.
pub fn _a_bare_hour(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_match = V::Undef;
    v_match = rt::method(&rt::g(n::G_BARE_HOUR), "match", &[rt::strip(&rt::str(&{ let o244 = v_value.clone(); if rt::truthy(&o244) { o244 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    if (!rt::truthy(&v_match) || !{ let c245_0 = V::Int(1); let c245_1 = rt::b(B::int, &[rt::method(&v_match, "group", &[V::Int(1)], &[])?], &[])?; rt::le(&c245_0, &c245_1)? && { let c245_2 = V::Int(24); rt::le(&c245_1, &c245_2)? } }) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    return Ok(rt::method(&v_match, "group", &[V::Int(1)], &[])?);
}
static SIG__a_bare_hour: rt::Sig = rt::Sig { name: "_a_bare_hour", params: &["value"], positional: 1, vararg: false, kwarg: false };

/// True when a clock says which half of the day it is in ("10am", "noon").
pub fn _names_a_half_of_the_day(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clock = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 69 /* am|pm|o'?clock|noon|midday|midnight */).clone(), rt::str(&{ let o246 = v_clock.clone(); if rt::truthy(&o246) { o246 } else { rt::k(K + 0 /*  */).clone() } }), V::Int(2)], &[])?)));
}
static SIG__names_a_half_of_the_day: rt::Sig = rt::Sig { name: "_names_a_half_of_the_day", params: &["clock"], positional: 1, vararg: false, kwarg: false };

/// A clock with everything but its figures and letters taken out, so 10am is 10am.
pub fn _clock_key(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clock = a[0].clone();
    return Ok(rt::b(B::re_sub, &[rt::k(K + 70 /* [^0-9a-z] */).clone(), rt::k(K + 0 /*  */).clone(), rt::lower(&rt::str(&{ let o247 = v_clock.clone(); if rt::truthy(&o247) { o247 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?);
}
static SIG__clock_key: rt::Sig = rt::Sig { name: "_clock_key", params: &["clock"], positional: 1, vararg: false, kwarg: false };

/// A number is not a fact of its own either: it belongs to whatever the line before it
/// was about, so "my budget is 500" then "make that 800" moves the budget, and the user does
/// not have to name the thing again. Only a field that really holds the old number is moved,
/// so a stray digit somewhere in the line corrects nothing.
pub fn _correct_number(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_target = a[1].clone();
    let mut v_text = a[2].clone();
    let mut v_new = V::Undef;
    let mut v_digits = V::Undef;
    let mut v_said = V::Undef;
    let mut v_olds = V::Undef;
    let mut v_known = V::Undef;
    let mut v_old = V::Undef;
    let mut v_key = V::Undef;
    let mut v_value = V::Undef;
    let mut v_same = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_shown = V::Undef;
    let mut v_fixed = V::Undef;
    let mut v_told = V::Undef;
    let mut v_origin = V::Undef;
    let mut v_plans = V::Undef;
    v_new = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::str(&{ let o248 = v_target.clone(); if rt::truthy(&o248) { o248 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    v_digits = self::_number_in(&[v_new.clone()])?;
    if !rt::truthy(&v_digits) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_names_a_date(&[v_new.clone()])?) {
        return Ok(V::None);
    }
    v_said = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::str(&{ let o249 = crate::memory::last_user(&[v_memory.clone(), V::Int(1)])?; if rt::truthy(&o249) { o249 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    if (!rt::truthy(&v_said) || rt::truthy(&self::_a_birthday_on_the_last_line(&[v_memory.clone()])?)) {
        return Ok(V::None);
    }
    v_olds = V::list({ let mut l250: Vec<V> = Vec::new();
    for x251 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 71 /* \\d+(?:[.,]\\d+)? */).clone(), v_said.clone()], &[])?)? {
    let v_n = x251;
    if !!rt::eq(&v_n, &v_digits) { continue; }
    l250.push(v_n.clone());
    }
l250 });
    if !rt::truthy(&v_olds) {
        return Ok(V::None);
    }
    v_known = crate::memory::user(&[v_memory.clone()])?;
    'l253: for x252 in rt::iter(&v_olds)? {
        v_old = x252;
        'l255: for x254 in rt::iter(rt::k(K + 72))? {
            v_key = x254;
            v_value = rt::get(&v_known, &v_key)?;
            if (!rt::is_none(&v_value) && rt::eq(&self::_number_in(&[v_value.clone()])?, &v_old)) {
                if (rt::isa(&v_value, &[B::str]) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 73 /* \\d */).clone(), v_value.clone()], &[])?)) {
                    v_same = rt::b(B::re_sub, &[rt::k(K + 71 /* \\d+(?:[.,]\\d+)? */).clone(), v_digits.clone(), v_value.clone()], &[("count", V::Int(1))])?;
                } else {
                    v_same = if rt::isa(&v_value, &[B::int]) { rt::b(B::int, &[v_digits.clone()], &[])? } else { v_digits.clone() };
                }
                let _ = crate::memory::remember(&[v_memory.clone(), v_key.clone(), v_same.clone(), v_text.clone()])?;
                v_kept = rt::get(&v_known, &v_key)?;
                v_shown = if !rt::contains(rt::k(K + 74), &v_kept)? { v_kept.clone() } else { v_same.clone() };
                return Ok({ let mut d256 = rt::Dict::default();
rt::dict_put(&mut d256, rt::k(K + 3 /* key */).clone(), v_key.clone())?;
rt::dict_put(&mut d256, rt::k(K + 12 /* value */).clone(), v_shown.clone())?;
rt::dict_put(&mut d256, rt::k(K + 35 /* from */).clone(), v_old.clone())?;
V::dict(d256) });
            }
        }
        'l258: for x257 in rt::iter(rt::k(K + 75))? {
            v_key = x257;
            v_value = rt::get(&v_known, &v_key)?;
            if (rt::isa(&v_value, &[B::str]) && rt::contains(&v_value, &v_old)? && !rt::contains(&v_value, &v_digits)?) {
                v_fixed = rt::b(B::re_sub, &[rt::add(&rt::add(rt::k(K + 29 /* \\b */), &v_old)?, rt::k(K + 29 /* \\b */))?, v_digits.clone(), v_value.clone()], &[("count", V::Int(1))])?;
                if rt::eq(&v_fixed, &v_value) {
                    continue 'l258;
                }
                v_told = v_text.clone();
                if rt::eq_str(&v_key, "plan") {
                    v_origin = crate::memory::plan_line(&[v_memory.clone(), v_value.clone()])?;
                    v_told = { let o259 = if rt::truthy(&v_origin) { self::_swap_in(&[v_origin.clone(), v_digits.clone(), v_old.clone()])? } else { rt::k(K + 0 /*  */).clone() }; if rt::truthy(&o259) { o259 } else { v_text.clone() } };
                }
                let _ = crate::memory::remember(&[v_memory.clone(), v_key.clone(), v_fixed.clone(), v_told.clone()])?;
                v_plans = rt::get(&v_known, rt::k(K + 24 /* plans */))?;
                if (rt::eq_str(&v_key, "plan") && rt::isa(&v_plans, &[B::list])) {
                    let w262 = V::list({ let mut l260: Vec<V> = Vec::new();
                    for x261 in rt::iter(&v_plans)? {
                    let v_p = x261;
                    l260.push(if rt::eq(&rt::lower(&rt::str(&v_p))?, &rt::lower(&v_value)?) { v_fixed.clone() } else { v_p.clone() });
                    }
l260 });
                    rt::set_index(&v_known, rt::k(K + 24 /* plans */), w262)?;
                }
                if rt::eq_str(&v_key, "plan") {
                    return Ok({ let mut d263 = rt::Dict::default();
rt::dict_put(&mut d263, rt::k(K + 3 /* key */).clone(), rt::k(K + 33 /* plan */).clone())?;
rt::dict_put(&mut d263, rt::k(K + 12 /* value */).clone(), v_fixed.clone())?;
rt::dict_put(&mut d263, rt::k(K + 27 /* sentence */).clone(), v_told.clone())?;
rt::dict_put(&mut d263, rt::k(K + 35 /* from */).clone(), v_old.clone())?;
V::dict(d263) });
                }
                return Ok({ let mut d264 = rt::Dict::default();
rt::dict_put(&mut d264, rt::k(K + 3 /* key */).clone(), rt::k(K + 7 /* line */).clone())?;
rt::dict_put(&mut d264, rt::k(K + 12 /* value */).clone(), rt::add(&rt::lower(&rt::slice(&v_fixed, &V::None, &V::Int(1), &V::None)?)?, &rt::slice(&v_fixed, &V::Int(1), &V::None, &V::None)?)?)?;
rt::dict_put(&mut d264, rt::k(K + 35 /* from */).clone(), v_old.clone())?;
V::dict(d264) });
            }
        }
    }
    return Ok(V::None);
}
static SIG__correct_number: rt::Sig = rt::Sig { name: "_correct_number", params: &["memory", "target", "text"], positional: 3, vararg: false, kwarg: false };

/// The number a line says, as a number: "3", "three cats", "a couple of dogs".
pub fn _count_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_word = V::Undef;
    v_match = rt::method(&rt::g(n::G_COUNT_SAID), "search", &[rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o265 = v_text.clone(); if rt::truthy(&o265) { o265 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::Int(0));
    }
    v_word = rt::lower(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?;
    if rt::truthy(&rt::method(&v_word, "isdigit", &[], &[])?) {
        return Ok(rt::b(B::int, &[v_word.clone()], &[])?);
    }
    return Ok(rt::b(B::int, &[{ let o266 = rt::get(&rt::g(crate::memory::facts::n::G_PET_COUNT_WORDS), &v_word)?; if rt::truthy(&o266) { o266 } else { V::Int(0) } }], &[])?);
}
static SIG__count_said: rt::Sig = rt::Sig { name: "_count_said", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// A count of an animal said back as a person says it: "three cats", "two fish".
pub fn _a_count(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_count = a[0].clone();
    let mut v_animal = a[1].clone();
    let mut v_many = V::Undef;
    v_animal = rt::lower(&rt::strip(&rt::str(&{ let o267 = v_animal.clone(); if rt::truthy(&o267) { o267 } else { rt::k(K + 76 /* pet */).clone() } }))?)?;
    if (rt::truthy(&rt::method(&v_animal, "endswith", &[rt::k(K + 77).clone()], &[])?) || rt::eq(&v_count, &V::Int(1))) {
        v_many = v_animal.clone();
    } else {
        v_many = rt::add(&v_animal, rt::k(K + 51 /* s */))?;
    }
    return Ok(rt::method(rt::k(K + 78 /* {} {} */), "format", &[v_count.clone(), v_many.clone()], &[])?);
}
static SIG__a_count: rt::Sig = rt::Sig { name: "_a_count", params: &["count", "animal"], positional: 2, vararg: false, kwarg: false };

/// A count of an animal already on the store is put right by saying the new count.
///
/// "we have two cats" then "sorry, 3 cats" is the same house with one more cat, not a second
/// animal: the store keeps one record per animal, so the number in that record is what moves.
/// A bare "no, 3" moves the count of the animal the line before it named, the way "make that
/// 800" moves a budget, and only when that line gave a count for the same animal to replace -
/// "i have a cat" then "no, 3" says nothing about how many, so nothing is guessed at.
pub fn _correct_count(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_target = a[1].clone();
    let mut v_text = a[2].clone();
    let mut v_new = V::Undef;
    let mut v_held = V::Undef;
    let mut v_said = V::Undef;
    let mut v_named = V::Undef;
    let mut v_told = V::Undef;
    let mut v_old = V::Undef;
    let mut v_pet = V::Undef;
    v_new = self::_count_said(&[v_target.clone()])?;
    if (rt::lt(&v_new, &V::Int(1))? || rt::gt(&v_new, &V::Int(30))?) {
        return Ok(V::None);
    }
    v_held = V::list({ let mut l268: Vec<V> = Vec::new();
    for x269 in rt::iter(&{ let o270 = rt::get(&crate::memory::user(&[v_memory.clone()])?, rt::k(K + 79 /* pets */))?; if rt::truthy(&o270) { o270 } else { V::list(vec![]) } })? {
    let v_pet = x269;
    if !rt::isa(&v_pet, &[B::dict]) { continue; }
    l268.push(v_pet.clone());
    }
l268 });
    if !rt::truthy(&v_held) {
        return Ok(V::None);
    }
    v_said = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o271 = crate::memory::last_user(&[v_memory.clone(), V::Int(1)])?; if rt::truthy(&o271) { o271 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    v_named = V::list({ let mut l272: Vec<V> = Vec::new();
    for x273 in rt::iter(&{ let o274 = rt::get(&crate::memory::facts::extract(&[rt::str(&{ let o275 = v_target.clone(); if rt::truthy(&o275) { o275 } else { rt::k(K + 0 /*  */).clone() } }), V::Bool(false)])?, rt::k(K + 79 /* pets */))?; if rt::truthy(&o274) { o274 } else { V::list(vec![]) } })? {
    let v_pet = x273;
    l272.push(rt::str(&{ let o276 = rt::get(&v_pet, rt::k(K + 80 /* animal */))?; if rt::truthy(&o276) { o276 } else { rt::k(K + 0 /*  */).clone() } }));
    }
l272 });
    if !rt::truthy(&v_named) {
        v_named = V::list({ let mut l277: Vec<V> = Vec::new();
        for x278 in rt::iter(&{ let o279 = rt::get(&crate::memory::facts::extract(&[v_said.clone(), V::Bool(false)])?, rt::k(K + 79 /* pets */))?; if rt::truthy(&o279) { o279 } else { V::list(vec![]) } })? {
        let v_pet = x278;
        l277.push(rt::str(&{ let o280 = rt::get(&v_pet, rt::k(K + 80 /* animal */))?; if rt::truthy(&o280) { o280 } else { rt::k(K + 0 /*  */).clone() } }));
        }
l277 });
    }
    v_named = V::list({ let mut l281: Vec<V> = Vec::new();
    for x282 in rt::iter(&v_named)? {
    let v_animal = x282;
    if !rt::truthy(&v_animal) { continue; }
    l281.push(v_animal.clone());
    }
l281 });
    if !rt::truthy(&v_named) {
        return Ok(V::None);
    }
    v_told = V::list({ let mut l283: Vec<V> = Vec::new();
    for x284 in rt::iter(&{ let o285 = rt::get(&crate::memory::facts::extract(&[v_said.clone(), V::Bool(false)])?, rt::k(K + 79 /* pets */))?; if rt::truthy(&o285) { o285 } else { V::list(vec![]) } })? {
    let v_pet = x284;
    if !rt::truthy(&rt::get(&v_pet, rt::k(K + 81 /* count */))?) { continue; }
    l283.push(v_pet.clone());
    }
l283 });
    v_old = if rt::truthy(&v_told) { rt::b(B::int, &[rt::index(&rt::index(&v_told, &V::Int(0))?, rt::k(K + 81 /* count */))?], &[])? } else { V::Int(0) };
    if (!rt::truthy(&v_old) || rt::eq(&v_old, &v_new)) {
        return Ok(V::None);
    }
    'l287: for x286 in rt::iter(&rt::b(B::reversed, &[v_held.clone()], &[])?)? {
        v_pet = x286;
        if !rt::eq(&crate::memory::relations::_animal_family(&[rt::get(&v_pet, rt::k(K + 80 /* animal */))?])?, &crate::memory::relations::_animal_family(&[rt::index(&v_named, &V::Int(0))?])?) {
            continue 'l287;
        }
        let w288 = v_new.clone();
        rt::set_index(&v_pet, rt::k(K + 81 /* count */), w288)?;
        return Ok({ let mut d289 = rt::Dict::default();
rt::dict_put(&mut d289, rt::k(K + 3 /* key */).clone(), rt::k(K + 82 /* pets_count */).clone())?;
rt::dict_put(&mut d289, rt::k(K + 12 /* value */).clone(), self::_a_count(&[v_new.clone(), rt::get(&v_pet, rt::k(K + 80 /* animal */))?])?)?;
rt::dict_put(&mut d289, rt::k(K + 35 /* from */).clone(), self::_a_count(&[v_old.clone(), rt::get(&v_pet, rt::k(K + 80 /* animal */))?])?)?;
V::dict(d289) });
    }
    return Ok(V::None);
}
static SIG__correct_count: rt::Sig = rt::Sig { name: "_correct_count", params: &["memory", "target", "text"], positional: 3, vararg: false, kwarg: false };

/// Put a corrected count on what the line before it counted.
///
/// "i have two kids" then "actually three" is the same household with one more child: the store
/// already keeps the count under the thing counted, so a line that only says the new number
/// moves that number and the person does not have to name the thing again. Only a line that is
/// nothing but the new number counts, and only when the line before it gave one number - "i have
/// two kids and 3 dogs" then "no, 4" says nothing about which of them is 4. A count of an animal
/// never gets here: `_correct_count` reads it first and knows the animal the line named.
pub fn _correct_the_count_on_the_table(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_target = a[1].clone();
    let mut v_text = a[2].clone();
    let mut v_line = V::Undef;
    let mut v_new = V::Undef;
    let mut v_said = V::Undef;
    let mut v_known = V::Undef;
    let mut v_counted = V::Undef;
    let mut v_old = V::Undef;
    v_line = rt::method(&rt::g(n::G_BARE_NEW_COUNT), "match", &[rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::str(&{ let o290 = v_text.clone(); if rt::truthy(&o290) { o290 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?], &[])?;
    if !rt::truthy(&v_line) {
        return Ok(V::None);
    }
    v_new = self::_count_said(&[rt::method(&v_line, "group", &[rt::k(K + 81 /* count */).clone()], &[])?])?;
    if !{ let c291_0 = V::Int(0); let c291_1 = v_new.clone(); rt::lt(&c291_0, &c291_1)? && { let c291_2 = V::Int(30); rt::le(&c291_1, &c291_2)? } } {
        return Ok(V::None);
    }
    v_said = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::str(&{ let o292 = crate::memory::last_user(&[v_memory.clone(), V::Int(1)])?; if rt::truthy(&o292) { o292 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    if (!rt::truthy(&v_said) || rt::gt(&V::int(rt::len(&rt::method(&rt::g(n::G_ANY_NUMBER), "findall", &[v_said.clone()], &[])?)?), &V::Int(1))?) {
        return Ok(V::None);
    }
    v_known = crate::memory::user(&[v_memory.clone()])?;
    v_counted = rt::get(&crate::memory::facts::extract(&[v_said.clone(), V::Bool(false)])?, rt::k(K + 83 /* kids */))?;
    if (!rt::isa(&v_counted, &[B::int]) || !rt::isa(&rt::get(&v_known, rt::k(K + 83 /* kids */))?, &[B::int])) {
        return Ok(V::None);
    }
    if rt::eq(&v_counted, &v_new) {
        return Ok(V::None);
    }
    v_old = rt::index(&v_known, rt::k(K + 83 /* kids */))?;
    let _ = crate::memory::remember(&[v_memory.clone(), rt::k(K + 83 /* kids */).clone(), v_new.clone(), v_text.clone()])?;
    return Ok({ let mut d293 = rt::Dict::default();
rt::dict_put(&mut d293, rt::k(K + 3 /* key */).clone(), rt::k(K + 83 /* kids */).clone())?;
rt::dict_put(&mut d293, rt::k(K + 12 /* value */).clone(), self::_a_count(&[v_new.clone(), rt::k(K + 84 /* kid */).clone()])?)?;
rt::dict_put(&mut d293, rt::k(K + 35 /* from */).clone(), self::_a_count(&[v_old.clone(), rt::k(K + 84 /* kid */).clone()])?)?;
V::dict(d293) });
}
static SIG__correct_the_count_on_the_table: rt::Sig = rt::Sig { name: "_correct_the_count_on_the_table", params: &["memory", "target", "text"], positional: 3, vararg: false, kwarg: false };

/// Whether a plan is a date kept for another person ("mums birthday on 2 april"), not a plan.
///
/// The store says whose it is in `others`, so the person's own word for them ("mum", "son") in
/// the plan is what marks it: their birthday is a fact about them, and a trip of the person's own
/// is not.
pub fn _a_fact_of_somebody_else(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_plan = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_who = V::Undef;
    let mut v_word = V::Undef;
    v_said = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o294 = v_plan.clone(); if rt::truthy(&o294) { o294 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    'l299: for x295 in rt::iter(&{ let o296 = rt::get(&{ let o298 = v_memory.clone(); if rt::truthy(&o298) { o298 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* others */))?; if rt::truthy(&o296) { o296 } else { V::list(vec![]) } })? {
        v_entry = x295;
        v_who = rt::lower(&rt::strip(&rt::str(&{ let o300 = rt::get(&{ let o302 = v_entry.clone(); if rt::truthy(&o302) { o302 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 13 /* who */))?; if rt::truthy(&o300) { o300 } else { rt::k(K + 0 /*  */).clone() } }))?)?;
        if !rt::truthy(&v_who) {
            continue 'l299;
        }
        v_word = rt::index(&rt::split(&v_who)?, &V::Int(0))?;
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 29 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 85 /* (?:'?s)?\\b */))?, v_said.clone()], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_fact_of_somebody_else: rt::Sig = rt::Sig { name: "_a_fact_of_somebody_else", params: &["memory", "plan"], positional: 2, vararg: false, kwarg: false };

/// The plans a line about a journey can move, or None when the line names no journey.
///
/// None means the line names no going of that kind, so every date held is a candidate the way it
/// always was ("make it july", "no, in august").
pub fn _the_plans_a_journey_moves(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_plans = a[1].clone();
    let mut v_text = a[2].clone();
    if !rt::truthy(&rt::method(&rt::g(n::G_A_JOURNEY_GOING), "search", &[rt::str(&{ let o303 = v_text.clone(); if rt::truthy(&o303) { o303 } else { rt::k(K + 0 /*  */).clone() } })], &[])?) {
        return Ok(V::None);
    }
    return Ok(V::list({ let mut l304: Vec<V> = Vec::new();
    for x305 in rt::iter(&v_plans)? {
    let v_one = x305;
    if !!rt::truthy(&self::_a_fact_of_somebody_else(&[v_memory.clone(), v_one.clone()])?) { continue; }
    l304.push(v_one.clone());
    }
l304 }));
}
static SIG__the_plans_a_journey_moves: rt::Sig = rt::Sig { name: "_the_plans_a_journey_moves", params: &["memory", "plans", "text"], positional: 3, vararg: false, kwarg: false };

/// A month or a day is not a fact of its own: it lives inside the plan the line before it
/// stated, so "my holiday is in june" then "make that july" moves the holiday to July. The
/// old month is the one that plan holds, which is why the user does not have to name it.
pub fn _correct_when(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_target = a[1].clone();
    let mut v_text = a[2].clone();
    let mut v_low = V::Undef;
    let mut v_known = V::Undef;
    let mut v_plans = V::Undef;
    let mut v_latest = V::Undef;
    let mut v_group = V::Undef;
    let mut v_journeys = V::Undef;
    let mut v_plan = V::Undef;
    let mut v_word = V::Undef;
    let mut v_fixed = V::Undef;
    let mut v_told = V::Undef;
    let mut v_plans_list = V::Undef;
    let mut v_read_back = V::Undef;
    v_low = rt::lower(&rt::str(&{ let o306 = v_target.clone(); if rt::truthy(&o306) { o306 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if (!rt::contains(&rt::g(crate::memory::facts::n::G_MONTHS), &v_low)? && !rt::contains(&rt::g(crate::memory::facts::n::G_DAYS), &v_low)?) {
        return Ok(V::None);
    }
    v_known = crate::memory::user(&[v_memory.clone()])?;
    v_plans = V::list({ let mut l307: Vec<V> = Vec::new();
    for x308 in rt::iter(&{ let o309 = rt::get(&v_known, rt::k(K + 24 /* plans */))?; if rt::truthy(&o309) { o309 } else { V::list(vec![]) } })? {
    let v_p = x308;
    if !(rt::isa(&v_p, &[B::str]) && rt::truthy(&rt::strip(&v_p)?)) { continue; }
    l307.push(v_p.clone());
    }
l307 });
    v_latest = rt::get(&v_known, rt::k(K + 33 /* plan */))?;
    if (rt::isa(&v_latest, &[B::str]) && rt::truthy(&rt::strip(&v_latest)?) && !rt::contains(&v_plans, &v_latest)?) {
        let _ = rt::method(&v_plans, "append", &[v_latest.clone()], &[])?;
    }
    v_group = if rt::contains(&rt::g(crate::memory::facts::n::G_MONTHS), &v_low)? { rt::g(crate::memory::facts::n::G_MONTHS) } else { rt::g(crate::memory::facts::n::G_DAYS) };
    v_journeys = self::_the_plans_a_journey_moves(&[v_memory.clone(), v_plans.clone(), v_text.clone()])?;
    if !rt::is_none(&v_journeys) {
        if !rt::truthy(&v_journeys) {
            return Ok(V::None);
        }
        v_plans = v_journeys.clone();
    }
    'l311: for x310 in rt::iter(&rt::b(B::reversed, &[v_plans.clone()], &[])?)? {
        v_plan = x310;
        'l313: for x312 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 86 /* [a-z]+ */).clone(), rt::lower(&v_plan)?], &[])?)? {
            v_word = x312;
            if (rt::contains(&v_group, &v_word)? && !rt::eq(&v_word, &v_low)) {
                v_fixed = rt::b(B::re_sub, &[rt::add(&rt::add(rt::k(K + 29 /* \\b */), &v_word)?, rt::k(K + 29 /* \\b */))?, v_target.clone(), v_plan.clone()], &[("count", V::Int(1)), ("flags", V::Int(2))])?;
                v_told = self::_plan_told_line(&[v_memory.clone(), v_plan.clone(), v_fixed.clone(), v_text.clone()])?;
                let _ = crate::memory::remember(&[v_memory.clone(), rt::k(K + 33 /* plan */).clone(), v_fixed.clone(), v_told.clone()])?;
                v_plans_list = rt::get(&v_known, rt::k(K + 24 /* plans */))?;
                if rt::isa(&v_plans_list, &[B::list]) {
                    let w316 = V::list({ let mut l314: Vec<V> = Vec::new();
                    for x315 in rt::iter(&v_plans_list)? {
                    let v_p = x315;
                    l314.push(if rt::eq(&rt::lower(&rt::str(&v_p))?, &rt::lower(&v_plan)?) { v_fixed.clone() } else { v_p.clone() });
                    }
l314 });
                    rt::set_index(&v_known, rt::k(K + 24 /* plans */), w316)?;
                }
                v_read_back = crate::memory::plan_sentence(&[v_fixed.clone(), v_told.clone()])?;
                if rt::truthy(&rt::method(&rt::lower(&v_read_back)?, "startswith", &[rt::k(K + 87 /* you're planning  */).clone()], &[])?) {
                    v_read_back = rt::k(K + 0 /*  */).clone();
                }
                return Ok({ let mut d317 = rt::Dict::default();
rt::dict_put(&mut d317, rt::k(K + 3 /* key */).clone(), rt::k(K + 33 /* plan */).clone())?;
rt::dict_put(&mut d317, rt::k(K + 12 /* value */).clone(), rt::method(&v_fixed, "rstrip", &[rt::k(K + 88 /*  . */).clone()], &[])?)?;
rt::dict_put(&mut d317, rt::k(K + 35 /* from */).clone(), rt::add(&rt::method(&rt::slice(&v_word, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_word, &V::Int(1), &V::None, &V::None)?)?)?;
rt::dict_put(&mut d317, rt::k(K + 27 /* sentence */).clone(), v_read_back.clone())?;
V::dict(d317) });
            }
        }
    }
    return Ok(V::None);
}
static SIG__correct_when: rt::Sig = rt::Sig { name: "_correct_when", params: &["memory", "target", "text"], positional: 3, vararg: false, kwarg: false };

/// The day and the month a value states, either of them None.
pub fn _date_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_low = a[0].clone();
    let mut v_day = V::Undef;
    let mut v_month = V::Undef;
    let mut v_name = V::Undef;
    let mut v_bare = V::Undef;
    v_day = rt::method(&rt::g(n::G_DATE_DAY), "search", &[v_low.clone()], &[])?;
    v_month = V::None;
    'l319: for x318 in rt::iter(&rt::b(B::sorted, &[rt::g(crate::memory::facts::n::G_MONTHS)], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
        v_name = x318;
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 29 /* \\b */), &v_name)?, rt::k(K + 29 /* \\b */))?, v_low.clone()], &[])?) {
            v_month = v_name.clone();
            break 'l319;
        }
    }
    if (rt::is_none(&v_day) && rt::truthy(&v_month)) {
        v_bare = rt::method(&rt::g(n::G_A_DAY_BEFORE_A_MONTH), "search", &[v_low.clone()], &[])?;
        if rt::truthy(&v_bare) {
            return Ok(V::tuple(vec![rt::method(&v_bare, "group", &[V::Int(1)], &[])?, v_month.clone()]));
        }
    }
    return Ok(V::tuple(vec![if rt::truthy(&v_day) { rt::method(&v_day, "group", &[V::Int(0)], &[])? } else { V::None }, v_month.clone()]));
}
static SIG__date_said: rt::Sig = rt::Sig { name: "_date_said", params: &["low"], positional: 1, vararg: false, kwarg: false };

/// A day written the way the plan already writes its days: "3 may" put right stays a number.
///
/// "my sons birthday is 3 may" then "sorry, its the 4th of may" kept the plan's day as "4th",
/// which reads fine but is a different kind of day from the one the plan had, so the store's
/// own value changed shape for no reason. An ordinal plan keeps the ordinal, a plain one the
/// number.
pub fn _a_day_in_the_kind(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_old_day = a[0].clone();
    let mut v_day = a[1].clone();
    let mut v_number = V::Undef;
    let mut v_count = V::Undef;
    let mut v_suffix = V::Undef;
    v_number = rt::b(B::re_match, &[rt::k(K + 89 /* (\\d{1,2}) */).clone(), rt::str(&{ let o320 = v_day.clone(); if rt::truthy(&o320) { o320 } else { rt::k(K + 0 /*  */).clone() } })], &[])?;
    if !rt::truthy(&v_number) {
        return Ok(self::_date_word_case(&[v_day.clone()])?);
    }
    if rt::truthy(&rt::b(B::re_match, &[rt::k(K + 90 /* \\d{1,2}(?:st|nd|rd|th)$ */).clone(), rt::str(&{ let o321 = v_old_day.clone(); if rt::truthy(&o321) { o321 } else { rt::k(K + 0 /*  */).clone() } }), V::Int(2)], &[])?) {
        v_count = rt::b(B::int, &[rt::method(&v_number, "group", &[V::Int(1)], &[])?], &[])?;
        v_suffix = if { let c322_0 = V::Int(11); let c322_1 = rt::rem(&v_count, &V::Int(100))?; rt::le(&c322_0, &c322_1)? && { let c322_2 = V::Int(13); rt::le(&c322_1, &c322_2)? } } { rt::k(K + 91 /* th */).clone() } else { rt::method(&{ let mut d323 = rt::Dict::default();
rt::dict_put(&mut d323, V::Int(1), rt::k(K + 92 /* st */).clone())?;
rt::dict_put(&mut d323, V::Int(2), rt::k(K + 93 /* nd */).clone())?;
rt::dict_put(&mut d323, V::Int(3), rt::k(K + 94 /* rd */).clone())?;
V::dict(d323) }, "get", &[rt::rem(&v_count, &V::Int(10))?, rt::k(K + 91 /* th */).clone()], &[])? };
        return Ok(rt::add(&rt::method(&v_number, "group", &[V::Int(1)], &[])?, &v_suffix)?);
    }
    return Ok(rt::method(&v_number, "group", &[V::Int(1)], &[])?);
}
static SIG__a_day_in_the_kind: rt::Sig = rt::Sig { name: "_a_day_in_the_kind", params: &["old_day", "day"], positional: 2, vararg: false, kwarg: false };

/// "july" is written "July", and a day said as "13th" is left as it is said.
pub fn _date_word_case(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::str(&{ let o324 = v_value.clone(); if rt::truthy(&o324) { o324 } else { rt::k(K + 0 /*  */).clone() } });
    return Ok(if rt::truthy(&rt::method(&rt::slice(&v_text, &V::None, &V::Int(1), &V::None)?, "isalpha", &[], &[])?) { rt::add(&rt::method(&rt::slice(&v_text, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_text, &V::Int(1), &V::None, &V::None)?)? } else { v_text.clone() });
}
static SIG__date_word_case: rt::Sig = rt::Sig { name: "_date_word_case", params: &["value"], positional: 1, vararg: false, kwarg: false };

/// The day and the month the plan already says, either of them None.
pub fn _date_in_plan(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_plan = a[0].clone();
    return Ok(self::_date_said(&[rt::lower(&rt::str(&{ let o325 = v_plan.clone(); if rt::truthy(&o325) { o325 } else { rt::k(K + 0 /*  */).clone() } }))?])?);
}
static SIG__date_in_plan: rt::Sig = rt::Sig { name: "_date_in_plan", params: &["plan"], positional: 1, vararg: false, kwarg: false };

/// The weekday a plan says its day as, or None ("the dentist is on tuesday at 9").
pub fn _the_weekday_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_plan = a[0].clone();
    return Ok(rt::method(&rt::g(n::G_WEEKDAY_IN_PLAN), "search", &[rt::str(&{ let o326 = v_plan.clone(); if rt::truthy(&o326) { o326 } else { rt::k(K + 0 /*  */).clone() } })], &[])?);
}
static SIG__the_weekday_in: rt::Sig = rt::Sig { name: "_the_weekday_in", params: &["plan"], positional: 1, vararg: false, kwarg: false };

/// True when a value states a date: a month, or a day of the month ("5 june", "the 5th").
pub fn _names_a_date(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_day = V::Undef;
    let mut v_month = V::Undef;
    let w328 = self::_date_said(&[rt::lower(&rt::str(&{ let o327 = v_value.clone(); if rt::truthy(&o327) { o327 } else { rt::k(K + 0 /*  */).clone() } }))?])?;
    let u328 = rt::unpack(&w328, 2)?;
    v_day = u328[0].clone();
    v_month = u328[1].clone();
    return Ok(V::Bool((rt::truthy(&v_day) || rt::truthy(&v_month))));
}
static SIG__names_a_date: rt::Sig = rt::Sig { name: "_names_a_date", params: &["value"], positional: 1, vararg: false, kwarg: false };

/// The plan with a relative month replaced by the month they named, and what moved.
///
/// "Rome next month" and "no in july" gives "Rome in July": the preposition is added with
/// the month, because the plan said when with no preposition of its own. A day with it
/// ("no, the 12th of july") writes both, and the relative words go.
pub fn _a_relative_month(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_plan = a[0].clone();
    let mut v_day = a[1].clone();
    let mut v_month = a[2].clone();
    let mut v_found = V::Undef;
    let mut v_said = V::Undef;
    let mut v_fixed = V::Undef;
    if (!rt::truthy(&v_month) || !rt::isa(&v_plan, &[B::str])) {
        return Ok(V::None);
    }
    v_found = rt::method(&rt::g(n::G_RELATIVE_MONTH), "search", &[v_plan.clone()], &[])?;
    if rt::is_none(&v_found) {
        return Ok(V::None);
    }
    v_said = self::_date_word_case(&[v_month.clone()])?;
    if rt::truthy(&v_day) {
        v_said = rt::method(rt::k(K + 95 /* on the {day} of {month} */), "format", &[], &[("day", v_day.clone()), ("month", v_said.clone())])?;
    } else {
        v_said = rt::add(rt::k(K + 96 /* in  */), &v_said)?;
    }
    v_fixed = rt::strip(&rt::add(&rt::add(&rt::slice(&v_plan, &V::None, &rt::method(&v_found, "start", &[], &[])?, &V::None)?, &v_said)?, &rt::slice(&v_plan, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?)?)?;
    v_fixed = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::method(&v_fixed, "replace", &[rt::k(K + 97 /*  , */).clone(), rt::k(K + 98 /* , */).clone()], &[])?)?], &[])?;
    return Ok(V::tuple(vec![v_fixed.clone(), rt::lower(&rt::method(&v_found, "group", &[V::Int(0)], &[])?)?, v_said.clone()]));
}
static SIG__a_relative_month: rt::Sig = rt::Sig { name: "_a_relative_month", params: &["plan", "day", "month"], positional: 3, vararg: false, kwarg: false };

/// The line the plan was stated in, with the relative date said as the date they mean.
///
/// "im going to rome next month" and "no in july" gives "im going to rome in July", which
/// plan_sentence says back as "You're going to rome in July".
pub fn _a_relative_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_plan = a[1].clone();
    let mut v_was = a[2].clone();
    let mut v_said = a[3].clone();
    let mut v_told = V::Undef;
    v_told = crate::memory::plan_line(&[v_memory.clone(), v_plan.clone()])?;
    if (!rt::truthy(&v_told) || !rt::truthy(&v_was) || !rt::truthy(&v_said)) {
        return Ok(V::None);
    }
    return Ok(rt::b(B::re_sub, &[rt::add(&rt::add(rt::k(K + 29 /* \\b */), &rt::b(B::re_escape, &[v_was.clone()], &[])?)?, rt::k(K + 29 /* \\b */))?, v_said.clone(), v_told.clone()], &[("count", V::Int(1)), ("flags", V::Int(2))])?);
}
static SIG__a_relative_line: rt::Sig = rt::Sig { name: "_a_relative_line", params: &["memory", "plan", "was", "said"], positional: 4, vararg: false, kwarg: false };

/// The plan in the store that says the date being taken back, or None.
///
/// "im going to portugal in june" / "my sons birthday is in august" / "sorry, july not
/// june" is the trip that is wrong, not the birthday: the value they name as wrong says
/// which plan the correction is about. The newest plan that says it wins.
pub fn _plan_saying(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_day = a[1].clone();
    let mut v_month = a[2].clone();
    let mut v_plans = V::Undef;
    let mut v_plan = V::Undef;
    let mut v_found_day = V::Undef;
    let mut v_found_month = V::Undef;
    if (!rt::truthy(&v_day) && !rt::truthy(&v_month)) {
        return Ok(V::None);
    }
    v_plans = V::list({ let mut l329: Vec<V> = Vec::new();
    for x330 in rt::iter(&{ let o331 = rt::get(&{ let o333 = rt::get(&v_memory, rt::k(K + 23 /* user */))?; if rt::truthy(&o333) { o333 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 24 /* plans */))?; if rt::truthy(&o331) { o331 } else { V::list(vec![]) } })? {
    let v_p = x330;
    if !rt::isa(&v_p, &[B::str]) { continue; }
    l329.push(v_p.clone());
    }
l329 });
    'l335: for x334 in rt::iter(&rt::b(B::reversed, &[v_plans.clone()], &[])?)? {
        v_plan = x334;
        let w336 = self::_date_in_plan(&[v_plan.clone()])?;
        let u336 = rt::unpack(&w336, 2)?;
        v_found_day = u336[0].clone();
        v_found_month = u336[1].clone();
        if (rt::truthy(&v_month) && !rt::eq(&v_found_month, &v_month)) {
            continue 'l335;
        }
        if (rt::truthy(&v_day) && rt::truthy(&v_found_day) && !rt::eq(&v_found_day, &v_day)) {
            continue 'l335;
        }
        return Ok(v_plan.clone());
    }
    return Ok(V::None);
}
static SIG__plan_saying: rt::Sig = rt::Sig { name: "_plan_saying", params: &["memory", "day", "month"], positional: 3, vararg: false, kwarg: false };

/// A date said again moves the date in the plan it belongs to, part by part.
///
/// "im going to portugal on the 12th of june" / "sorry i meant the 13th of june" moves the day;
/// "sorry i meant the 13th" moves the day and keeps June, because a month nobody took back is
/// still the month. Nothing is moved on a value that names no day and no month, and a plan that
/// says neither is not a plan this reader can fix.
pub fn _correct_date(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_target = a[1].clone();
    let mut v_text = a[2].clone();
    let mut v_wrong = a[3].clone();
    let mut v_low = V::Undef;
    let mut v_day = V::Undef;
    let mut v_month = V::Undef;
    let mut v_plan = V::Undef;
    let mut v_gone_day = V::Undef;
    let mut v_gone_month = V::Undef;
    let mut v_saying = V::Undef;
    let mut v_old_day = V::Undef;
    let mut v_old_month = V::Undef;
    let mut v_fixed = V::Undef;
    let mut v_moved = V::Undef;
    let mut v_told = V::Undef;
    let mut v_weekday = V::Undef;
    let mut v_said = V::Undef;
    let mut v_was = V::Undef;
    let mut v_relative = V::Undef;
    let mut v_with_a_day = V::Undef;
    let mut v_found = V::Undef;
    let mut v_join = V::Undef;
    let mut v_known = V::Undef;
    let mut v_plans_list = V::Undef;
    let mut v_read_back = V::Undef;
    v_low = rt::lower(&rt::str(&{ let o337 = v_target.clone(); if rt::truthy(&o337) { o337 } else { rt::k(K + 0 /*  */).clone() } }))?;
    let w338 = self::_date_said(&[v_low.clone()])?;
    let u338 = rt::unpack(&w338, 2)?;
    v_day = u338[0].clone();
    v_month = u338[1].clone();
    if (!rt::truthy(&v_day) && !rt::truthy(&v_month)) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_a_birthday_on_the_last_line(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    v_plan = { let o339 = self::_stated_plan(&[v_memory.clone()])?; if rt::truthy(&o339) { o339 } else { rt::get(&crate::memory::user(&[v_memory.clone()])?, rt::k(K + 33 /* plan */))? } };
    let w341 = self::_date_said(&[rt::lower(&rt::str(&{ let o340 = v_wrong.clone(); if rt::truthy(&o340) { o340 } else { rt::k(K + 0 /*  */).clone() } }))?])?;
    let u341 = rt::unpack(&w341, 2)?;
    v_gone_day = u341[0].clone();
    v_gone_month = u341[1].clone();
    v_saying = self::_plan_saying(&[v_memory.clone(), v_gone_day.clone(), v_gone_month.clone()])?;
    if rt::truthy(&v_saying) {
        v_plan = v_saying.clone();
    }
    if (!rt::isa(&v_plan, &[B::str]) || !rt::truthy(&rt::strip(&v_plan)?)) {
        return Ok(V::None);
    }
    let w342 = self::_date_in_plan(&[v_plan.clone()])?;
    let u342 = rt::unpack(&w342, 2)?;
    v_old_day = u342[0].clone();
    v_old_month = u342[1].clone();
    let p343_0 = v_plan.clone();
    let p343_1 = V::list(vec![]);
    v_fixed = p343_0;
    v_moved = p343_1;
    v_told = V::None;
    if (!rt::truthy(&v_old_day) && !rt::truthy(&v_old_month)) {
        v_weekday = self::_the_weekday_in(&[v_plan.clone()])?;
        if (rt::truthy(&v_day) && rt::truthy(&v_month) && rt::truthy(&v_weekday)) {
            v_said = rt::method(rt::k(K + 99 /* the {day} of {month} */), "format", &[], &[("day", self::_date_word_case(&[v_day.clone()])?), ("month", self::_date_word_case(&[v_month.clone()])?)])?;
            v_fixed = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::add(&rt::add(&rt::slice(&v_plan, &V::None, &rt::method(&v_weekday, "start", &[], &[])?, &V::None)?, &v_said)?, &rt::slice(&v_plan, &rt::method(&v_weekday, "end", &[], &[])?, &V::None, &V::None)?)?)?], &[])?;
            v_was = rt::lower(&rt::method(&v_weekday, "group", &[V::Int(0)], &[])?)?;
            let _ = rt::method(&v_moved, "append", &[v_was.clone()], &[])?;
        } else {
            v_relative = self::_a_relative_month(&[v_plan.clone(), v_day.clone(), v_month.clone()])?;
            if rt::is_none(&v_relative) {
                return Ok(V::None);
            }
            let w344 = v_relative.clone();
            let u344 = rt::unpack(&w344, 3)?;
            v_fixed = u344[0].clone();
            v_was = u344[1].clone();
            v_said = u344[2].clone();
            let _ = rt::method(&v_moved, "append", &[v_was.clone()], &[])?;
        }
        v_told = self::_a_relative_line(&[v_memory.clone(), v_plan.clone(), v_was.clone(), v_said.clone()])?;
    }
    if (rt::truthy(&v_day) && !rt::truthy(&v_old_day) && rt::truthy(&v_old_month)) {
        v_with_a_day = rt::b(B::re_compile, &[rt::add(&rt::add(rt::k(K + 100), &rt::b(B::re_escape, &[v_old_month.clone()], &[])?)?, rt::k(K + 29 /* \\b */))?, V::Int(2)], &[])?;
        v_found = rt::method(&v_with_a_day, "search", &[v_fixed.clone()], &[])?;
        if rt::truthy(&v_found) {
            v_join = if rt::eq_str(&rt::lower(&rt::method(&v_found, "group", &[V::Int(1)], &[])?)?, "in") { rt::k(K + 102 /* on */).clone() } else { rt::lower(&rt::method(&v_found, "group", &[V::Int(1)], &[])?)? };
            v_fixed = rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::slice(&v_fixed, &V::None, &rt::method(&v_found, "start", &[], &[])?, &V::None)?, &v_join)?, rt::k(K + 103 /*  the  */))?, &self::_date_word_case(&[v_day.clone()])?)?, rt::k(K + 104 /*  of  */))?, &self::_date_word_case(&[v_old_month.clone()])?)?, &rt::slice(&v_fixed, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?)?;
            let _ = rt::method(&v_moved, "append", &[v_old_month.clone()], &[])?;
        }
    }
    if (rt::truthy(&v_day) && rt::truthy(&v_old_day) && !rt::eq(&rt::lower(&v_day)?, &rt::lower(&v_old_day)?)) {
        v_fixed = rt::b(B::re_sub, &[rt::add(&rt::add(rt::k(K + 29 /* \\b */), &v_old_day)?, rt::k(K + 29 /* \\b */))?, self::_a_day_in_the_kind(&[v_old_day.clone(), v_day.clone()])?, v_fixed.clone()], &[("count", V::Int(1)), ("flags", V::Int(2))])?;
        let _ = rt::method(&v_moved, "append", &[v_old_day.clone()], &[])?;
    }
    if (rt::truthy(&v_month) && rt::truthy(&v_old_month) && !rt::eq(&v_month, &v_old_month)) {
        v_fixed = rt::b(B::re_sub, &[rt::add(&rt::add(rt::k(K + 29 /* \\b */), &v_old_month)?, rt::k(K + 29 /* \\b */))?, self::_date_word_case(&[v_month.clone()])?, v_fixed.clone()], &[("count", V::Int(1)), ("flags", V::Int(2))])?;
        let _ = rt::method(&v_moved, "append", &[v_old_month.clone()], &[])?;
    }
    if rt::eq(&v_fixed, &v_plan) {
        return Ok(V::None);
    }
    if rt::is_none(&v_told) {
        v_told = self::_plan_told_line(&[v_memory.clone(), v_plan.clone(), v_fixed.clone(), v_text.clone()])?;
    }
    let _ = crate::memory::remember(&[v_memory.clone(), rt::k(K + 33 /* plan */).clone(), v_fixed.clone(), v_told.clone()])?;
    v_known = crate::memory::user(&[v_memory.clone()])?;
    v_plans_list = rt::get(&v_known, rt::k(K + 24 /* plans */))?;
    if rt::isa(&v_plans_list, &[B::list]) {
        let w347 = V::list({ let mut l345: Vec<V> = Vec::new();
        for x346 in rt::iter(&v_plans_list)? {
        let v_p = x346;
        l345.push(if rt::eq(&rt::lower(&rt::str(&v_p))?, &rt::lower(&v_plan)?) { v_fixed.clone() } else { v_p.clone() });
        }
l345 });
        rt::set_index(&v_known, rt::k(K + 24 /* plans */), w347)?;
    }
    v_read_back = crate::memory::plan_sentence(&[v_fixed.clone(), v_told.clone()])?;
    if rt::truthy(&rt::method(&rt::lower(&v_read_back)?, "startswith", &[rt::k(K + 87 /* you're planning  */).clone()], &[])?) {
        v_read_back = rt::k(K + 0 /*  */).clone();
    }
    return Ok({ let mut d348 = rt::Dict::default();
rt::dict_put(&mut d348, rt::k(K + 3 /* key */).clone(), rt::k(K + 33 /* plan */).clone())?;
rt::dict_put(&mut d348, rt::k(K + 12 /* value */).clone(), rt::method(&v_fixed, "rstrip", &[rt::k(K + 88 /*  . */).clone()], &[])?)?;
rt::dict_put(&mut d348, rt::k(K + 35 /* from */).clone(), rt::method(rt::k(K + 9 /*   */), "join", &[v_moved.clone()], &[])?)?;
rt::dict_put(&mut d348, rt::k(K + 27 /* sentence */).clone(), v_read_back.clone())?;
V::dict(d348) });
}
static SIG__correct_date: rt::Sig = rt::Sig { name: "_correct_date", params: &["memory", "target", "text", "wrong"], positional: 4, vararg: false, kwarg: false };

/// The correction that moves the name of the one person the store keeps under it.
///
/// "my sister is called anna and my brother is called tom" then "its hannah not anna": the name
/// taken back is on record for the sister, so it is her name that moves - the person named last
/// in the chat is not the one being put right.
pub fn _a_name_the_store_keeps(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_taken_back = a[1].clone();
    let mut v_new = a[2].clone();
    let mut v_entry = V::Undef;
    let mut v_before = V::Undef;
    let mut v_was = V::Undef;
    'l350: for x349 in rt::iter(&crate::memory::others(&[v_memory.clone()])?)? {
        v_entry = x349;
        if (!rt::isa(&v_entry, &[B::dict]) || !rt::truthy(&rt::get(&v_entry, rt::k(K + 18 /* name */))?)) {
            continue 'l350;
        }
        if !rt::eq(&rt::lower(&rt::strip(&rt::str(&rt::index(&v_entry, rt::k(K + 18 /* name */))?))?)?, &v_taken_back) {
            continue 'l350;
        }
        if !rt::truthy(&self::_a_name_for_a_person(&[v_new.clone()])?) {
            return Ok(V::None);
        }
        v_before = rt::str(&{ let o351 = rt::get(&v_entry, rt::k(K + 18 /* name */))?; if rt::truthy(&o351) { o351 } else { rt::k(K + 0 /*  */).clone() } });
        let w352 = v_new.clone();
        rt::set_index(&v_entry, rt::k(K + 18 /* name */), w352)?;
        if (rt::truthy(&v_before) && !rt::eq(&rt::lower(&v_before)?, &rt::lower(&v_new)?)) {
            v_was = V::list({ let mut l353: Vec<V> = Vec::new();
            for x354 in rt::iter(&{ let o355 = rt::get(&v_entry, rt::k(K + 56 /* was */))?; if rt::truthy(&o355) { o355 } else { V::list(vec![]) } })? {
            let v_old = x354;
            if !!rt::eq(&rt::lower(&rt::str(&v_old))?, &rt::lower(&v_new)?) { continue; }
            l353.push(rt::str(&v_old));
            }
l353 });
            let w356 = rt::add(&v_was, &V::list(vec![v_before.clone()]))?;
            rt::set_index(&v_entry, rt::k(K + 56 /* was */), w356)?;
        }
        let _ = rt::method(&v_entry, "pop", &[rt::k(K + 32 /* turns */).clone(), V::None], &[])?;
        let _ = rt::method(&crate::memory::log(&[v_memory.clone()])?, "append", &[{ let mut d357 = rt::Dict::default();
rt::dict_put(&mut d357, rt::k(K + 3 /* key */).clone(), rt::k(K + 2 /* other */).clone())?;
rt::dict_put(&mut d357, rt::k(K + 12 /* value */).clone(), rt::b(B::dict, &[v_entry.clone()], &[])?)?;
rt::dict_put(&mut d357, rt::k(K + 31 /* turn */).clone(), V::int(rt::len(&{ let o358 = rt::get(&v_memory, rt::k(K + 32 /* turns */))?; if rt::truthy(&o358) { o358 } else { V::list(vec![]) } })?))?;
rt::dict_put(&mut d357, rt::k(K + 4 /* text */).clone(), rt::rem(rt::k(K + 105 /* my %s is called %s */), &V::tuple(vec![rt::get(&v_entry, rt::k(K + 13 /* who */))?, v_new.clone()]))?)?;
V::dict(d357) }], &[])?;
        return Ok({ let mut d359 = rt::Dict::default();
rt::dict_put(&mut d359, rt::k(K + 3 /* key */).clone(), rt::k(K + 67 /* person_name */).clone())?;
rt::dict_put(&mut d359, rt::k(K + 12 /* value */).clone(), v_new.clone())?;
rt::dict_put(&mut d359, rt::k(K + 65 /* wrong */).clone(), rt::add(&rt::method(&rt::slice(&v_taken_back, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_taken_back, &V::Int(1), &V::None, &V::None)?)?)?;
rt::dict_put(&mut d359, rt::k(K + 35 /* from */).clone(), v_taken_back.clone())?;
V::dict(d359) });
    }
    return Ok(V::None);
}
static SIG__a_name_the_store_keeps: rt::Sig = rt::Sig { name: "_a_name_the_store_keeps", params: &["memory", "taken_back", "new"], positional: 3, vararg: false, kwarg: false };

/// The key of the fact the correction fixes, or None.
///
/// A correction fixes the thing just said, and that is usually the previous line. It is not
/// always: people ask about a fact first and correct it once they hear it back ("im a nurse",
/// "whats my job?", "no i mean a teacher"). So the lines are walked back over the questions
/// between, and the search stops at the first line that said something of its own - a fact that
/// cannot be corrected, or a deed - because the person has moved on and an older age is not what
/// "no I mean 43" is about.
pub fn _stated_last(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_entries = V::Undef;
    let mut v_by_line = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_said = V::Undef;
    let mut v_line = V::Undef;
    let mut v_keys = V::Undef;
    let mut v_key = V::Undef;
    v_entries = rt::get(&v_memory, rt::k(K + 1 /* facts_log */))?;
    if !rt::isa(&v_entries, &[B::list]) {
        return Ok(V::None);
    }
    v_by_line = V::dict(rt::Dict::default());
    'l362: for x361 in rt::iter(&v_entries)? {
        v_entry = x361;
        if !rt::isa(&v_entry, &[B::dict]) {
            continue 'l362;
        }
        v_said = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o363 = rt::get(&v_entry, rt::k(K + 4 /* text */))?; if rt::truthy(&o363) { o363 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
        let _ = rt::method(&rt::method(&v_by_line, "setdefault", &[v_said.clone(), V::list(vec![])], &[])?, "append", &[rt::get(&v_entry, rt::k(K + 3 /* key */))?], &[])?;
    }
    'l366: for x364 in rt::iter(&rt::b(B::reversed, &[{ let o365 = crate::memory::last_user(&[v_memory.clone(), rt::g(n::G_CORRECTION_BACK)])?; if rt::truthy(&o365) { o365 } else { V::list(vec![]) } }], &[])?)? {
        v_line = x364;
        v_said = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o367 = v_line.clone(); if rt::truthy(&o367) { o367 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
        if !rt::truthy(&v_said) {
            continue 'l366;
        }
        v_keys = rt::get(&v_by_line, &v_said)?;
        if rt::truthy(&v_keys) {
            'l369: for x368 in rt::iter(&rt::b(B::reversed, &[v_keys.clone()], &[])?)? {
                v_key = x368;
                if rt::contains(&rt::g(n::G_CORRECTABLE), &v_key)? {
                    return Ok(v_key.clone());
                }
            }
            if !rt::truthy(&self::_asks(&[v_said.clone()])?) {
                return Ok(V::None);
            }
            continue 'l366;
        }
        if !rt::truthy(&self::_asks(&[v_said.clone()])?) {
            return Ok(V::None);
        }
    }
    return Ok(V::None);
}
static SIG__stated_last: rt::Sig = rt::Sig { name: "_stated_last", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The line to keep with a plan whose date was changed.
///
/// A plan is said back in the words it was stated in ("You're going to portugal in July", not
/// "You're planning portugal in July"), and the line they stated it in still holds the date
/// they said first, so the date moves in the line too. Only a change of the date carries the
/// original line: correcting the thing itself ("sorry, i meant porto") is a new line, and the
/// old one would name the place they have just corrected.
pub fn _plan_told_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_old = a[1].clone();
    let mut v_new = a[2].clone();
    let mut v_text = a[3].clone();
    let mut v_told = V::Undef;
    let mut v_was = V::Undef;
    let mut v_now = V::Undef;
    v_told = crate::memory::plan_line(&[v_memory.clone(), v_old.clone()])?;
    let p370_0 = self::_date_word(&[v_old.clone()])?;
    let p370_1 = self::_date_word(&[v_new.clone()])?;
    v_was = p370_0;
    v_now = p370_1;
    if (!rt::truthy(&v_told) || !rt::truthy(&v_was) || !rt::truthy(&v_now) || rt::eq(&rt::lower(&v_was)?, &rt::lower(&v_now)?)) {
        return Ok(v_text.clone());
    }
    return Ok(rt::b(B::re_sub, &[rt::add(&rt::add(rt::k(K + 29 /* \\b */), &rt::b(B::re_escape, &[v_was.clone()], &[])?)?, rt::k(K + 29 /* \\b */))?, v_now.clone(), v_told.clone()], &[("count", V::Int(1)), ("flags", V::Int(2))])?);
}
static SIG__plan_told_line: rt::Sig = rt::Sig { name: "_plan_told_line", params: &["memory", "old", "new", "text"], positional: 4, vararg: false, kwarg: false };

/// The month or day a phrase names, as it was written there, or "" - the value a change moves.
pub fn _date_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_match = V::Undef;
    v_match = { let o372 = rt::method(&rt::g(n::G_MONTH_WORD), "search", &[rt::str(&{ let o373 = v_phrase.clone(); if rt::truthy(&o373) { o373 } else { rt::k(K + 0 /*  */).clone() } })], &[])?; if rt::truthy(&o372) { o372 } else { rt::method(&rt::g(n::G_DAY_WORD), "search", &[rt::str(&{ let o371 = v_phrase.clone(); if rt::truthy(&o371) { o371 } else { rt::k(K + 0 /*  */).clone() } })], &[])? } };
    return Ok(if rt::truthy(&v_match) { rt::method(&v_match, "group", &[V::Int(0)], &[])? } else { rt::k(K + 0 /*  */).clone() });
}
static SIG__date_word: rt::Sig = rt::Sig { name: "_date_word", params: &["phrase"], positional: 1, vararg: false, kwarg: false };

/// What part of the fact's sentence a corrected value is a value of.
///
/// "August" after "we're going to Lisbon in May" is the month, so the month moves and Lisbon
/// stays. "500" after "400 pounds" is the amount, so the pounds stay. A bare number after
/// "leave for the airport at 4" is the time. Anything else names the thing the line was
/// about, and the place it replaces is the one the sentence carries.
pub fn _kind_of_value(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_target = a[0].clone();
    let mut v_told = a[1].clone();
    let mut v_low = V::Undef;
    v_low = rt::lower(&v_target)?;
    if rt::contains(&rt::g(n::G_MONTHS), &v_low)? {
        return Ok(rt::k(K + 106 /* month */).clone());
    }
    if rt::contains(&rt::g(crate::memory::facts::n::G_DAYS), &v_low)? {
        return Ok(rt::k(K + 107 /* day */).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_AMOUNT), "fullmatch", &[v_target.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_AT_TIME), "search", &[v_told.clone()], &[])?)) {
        return Ok(rt::k(K + 108 /* amount */).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_AT_TIME), "search", &[v_told.clone()], &[])?) && (rt::truthy(&rt::method(&rt::g(n::G_AMOUNT), "fullmatch", &[v_target.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NUMBER_WORD), "fullmatch", &[v_target.clone()], &[])?))) {
        return Ok(rt::k(K + 109 /* time */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_DATE_PHRASE), "search", &[v_target.clone()], &[])?) {
        return Ok(rt::k(K + 110 /* date */).clone());
    }
    return Ok(V::None);
}
static SIG__kind_of_value: rt::Sig = rt::Sig { name: "_kind_of_value", params: &["target", "told"], positional: 2, vararg: false, kwarg: false };

/// The fact's own sentence with the corrected value in place of the one it corrects.
///
/// "A trip to Lisbon in May" and "sorry, I meant Porto" (or "no, Porto") tells the whole
/// sentence: only the place moved. "400 pounds" and "I meant 500" is 500 pounds, because the
/// pounds are still how the budget is counted. A value only moves the part of the sentence it
/// is a value of: "I meant August" moves the month, not the city. Nothing is swapped when the
/// sentence does not carry the thing being corrected, so a correction about something else
/// leaves the fact be.
pub fn _swap_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_told = a[0].clone();
    let mut v_target = a[1].clone();
    let mut v_wrong = a[2].clone();
    let mut v_kind = V::Undef;
    let mut v_wanted = V::Undef;
    let mut v_found = V::Undef;
    let mut v_last = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_said = V::Undef;
    let mut v_half = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_named = V::Undef;
    if (!rt::isa(&v_told, &[B::str]) || !rt::truthy(&rt::strip(&v_told)?) || !rt::truthy(&v_target)) {
        return Ok(V::None);
    }
    v_target = rt::strip(&rt::str(&v_target))?;
    v_kind = self::_kind_of_value(&[v_target.clone(), v_told.clone()])?;
    if rt::contains(rt::k(K + 111), &v_kind)? {
        v_wanted = if rt::eq_str(&v_kind, "month") { rt::g(n::G_MONTH_WORD) } else { rt::g(n::G_DAY_WORD) };
        v_found = rt::b(B::list, &[rt::method(&v_wanted, "finditer", &[v_told.clone()], &[])?], &[])?;
        if !rt::truthy(&v_found) {
            return Ok(V::None);
        }
        v_last = rt::index(&v_found, &V::Int(-1))?;
        return Ok(rt::add(&rt::add(&rt::slice(&v_told, &V::None, &rt::method(&v_last, "start", &[], &[])?, &V::None)?, &v_target)?, &rt::slice(&v_told, &rt::method(&v_last, "end", &[], &[])?, &V::None, &V::None)?)?);
    }
    if rt::eq_str(&v_kind, "amount") {
        v_found = rt::b(B::list, &[rt::method(&rt::g(n::G_AMOUNT), "finditer", &[v_told.clone()], &[])?], &[])?;
        if !rt::truthy(&v_found) {
            return Ok(V::None);
        }
        v_last = rt::index(&v_found, &V::Int(-1))?;
        v_unit = rt::method(&rt::g(n::G_CURRENCY), "match", &[rt::slice(&v_told, &rt::method(&v_last, "start", &[], &[])?, &V::None, &V::None)?], &[])?;
        v_tail = rt::slice(&v_told, &rt::method(&v_last, "end", &[], &[])?, &V::None, &V::None)?;
        if (rt::truthy(&v_unit) && !rt::truthy(&rt::method(&rt::g(n::G_CURRENCY), "match", &[v_target.clone()], &[])?)) {
            v_target = rt::add(&rt::add(&rt::strip(&rt::method(&v_unit, "group", &[V::Int(0)], &[])?)?, &if rt::truthy(&rt::method(&rt::method(&v_unit, "group", &[V::Int(0)], &[])?, "endswith", &[rt::k(K + 9 /*   */).clone()], &[])?) { rt::k(K + 9 /*   */).clone() } else { rt::k(K + 0 /*  */).clone() })?, &v_target)?;
        } else {
            if rt::truthy(&rt::method(&rt::g(n::G_CURRENCY), "match", &[v_target.clone()], &[])?) {
                v_tail = rt::b(B::re_sub, &[rt::k(K + 112 /* ^\\s*(?:pounds?|dollars?|euros?|quid|bucks?)\\b */).clone(), rt::k(K + 0 /*  */).clone(), v_tail.clone()], &[("count", V::Int(1)), ("flags", V::Int(2))])?;
            }
        }
        return Ok(rt::add(&rt::add(&rt::slice(&v_told, &V::None, &rt::method(&v_last, "start", &[], &[])?, &V::None)?, &v_target)?, &v_tail)?);
    }
    if rt::eq_str(&v_kind, "date") {
        v_found = rt::b(B::list, &[rt::method(&rt::g(n::G_DATE_PHRASE), "finditer", &[v_told.clone()], &[])?], &[])?;
        if !rt::truthy(&v_found) {
            return Ok(V::None);
        }
        v_last = rt::index(&v_found, &V::Int(-1))?;
        v_said = if rt::truthy(&rt::method(&rt::lower(&v_target)?, "startswith", &[rt::k(K + 113).clone()], &[])?) { rt::lower(&v_target)? } else { v_target.clone() };
        return Ok(rt::add(&rt::add(&rt::slice(&v_told, &V::None, &rt::method(&v_last, "start", &[], &[])?, &V::None)?, &v_said)?, &rt::slice(&v_told, &rt::method(&v_last, "end", &[], &[])?, &V::None, &V::None)?)?);
    }
    if rt::eq_str(&v_kind, "time") {
        v_found = rt::b(B::list, &[rt::method(&rt::g(n::G_AT_TIME), "finditer", &[v_told.clone()], &[])?], &[])?;
        if !rt::truthy(&v_found) {
            return Ok(V::None);
        }
        v_last = rt::index(&v_found, &V::Int(-1))?;
        v_said = rt::method(&v_last, "group", &[V::Int(0)], &[])?;
        v_half = rt::b(B::re_search, &[rt::k(K + 114 /* (am|pm|o'?clock)\\b */).clone(), v_said.clone(), V::Int(2)], &[])?;
        if (rt::truthy(&v_half) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 69 /* am|pm|o'?clock|noon|midday|midnight */).clone(), v_target.clone(), V::Int(2)], &[])?)) {
            v_target = rt::add(&rt::add(&v_target, &if rt::truthy(&rt::method(&rt::slice(&v_target, &V::Int(-1), &V::None, &V::None)?, "isdigit", &[], &[])?) { rt::k(K + 0 /*  */).clone() } else { rt::k(K + 9 /*   */).clone() })?, &rt::method(&v_half, "group", &[V::Int(1)], &[])?)?;
        }
        v_rest = rt::b(B::re_sub, &[rt::add(rt::k(K + 115 /* ^at\\s+ */), &rt::g(n::G_AT_TIME_VALUE))?, rt::add(rt::k(K + 116 /* at  */), &v_target)?, v_said.clone()], &[("count", V::Int(1)), ("flags", V::Int(2))])?;
        return Ok(rt::add(&rt::add(&rt::slice(&v_told, &V::None, &rt::method(&v_last, "start", &[], &[])?, &V::None)?, &v_rest)?, &rt::slice(&v_told, &rt::method(&v_last, "end", &[], &[])?, &V::None, &V::None)?)?);
    }
    if rt::truthy(&v_wrong) {
        v_named = rt::b(B::re_compile, &[rt::add(&rt::add(rt::k(K + 29 /* \\b */), &rt::b(B::re_escape, &[rt::strip(&rt::str(&v_wrong))?], &[])?)?, rt::k(K + 29 /* \\b */))?, V::Int(2)], &[])?;
        if !rt::truthy(&rt::method(&v_named, "search", &[v_told.clone()], &[])?) {
            return Ok(V::None);
        }
        return Ok(rt::method(&v_named, "sub", &[v_target.clone(), v_told.clone()], &[("count", V::Int(1))])?);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_AMOUNT), "fullmatch", &[v_target.clone()], &[])?) {
        return Ok(V::None);
    }
    v_found = rt::b(B::list, &[rt::method(&rt::g(n::G_AMOUNT), "finditer", &[v_told.clone()], &[])?], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    v_last = rt::index(&v_found, &V::Int(-1))?;
    return Ok(rt::add(&rt::add(&rt::slice(&v_told, &V::None, &rt::method(&v_last, "start", &[], &[])?, &V::None)?, &v_target)?, &rt::slice(&v_told, &rt::method(&v_last, "end", &[], &[])?, &V::None, &V::None)?)?);
}
static SIG__swap_in: rt::Sig = rt::Sig { name: "_swap_in", params: &["told", "target", "wrong"], positional: 3, vararg: false, kwarg: false };

/// The plan in the list that the corrected sentence was kept as, or None.
///
/// The plan is stored as the phrase the person used ("Portugal in june"), while the line in the
/// log is the whole sentence ("im going to portugal in june"), so the one that came from this
/// sentence is the entry one holds the other. Left in the list, it is a plan they have already
/// corrected, and "what am I up to?" reads both.
pub fn _plan_the_line_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_plans = a[0].clone();
    let mut v_told = a[1].clone();
    let mut v_low = V::Undef;
    let mut v_plan = V::Undef;
    let mut v_said = V::Undef;
    v_low = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o374 = v_told.clone(); if rt::truthy(&o374) { o374 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_low) {
        return Ok(V::None);
    }
    'l376: for x375 in rt::iter(&v_plans)? {
        v_plan = x375;
        v_said = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&v_plan))?)?], &[])?;
        if (rt::truthy(&v_said) && (rt::eq(&v_said, &v_low) || rt::contains(&v_low, &v_said)? || rt::contains(&v_said, &v_low)?)) {
            return Ok(v_plan.clone());
        }
    }
    return Ok(V::None);
}
static SIG__plan_the_line_named: rt::Sig = rt::Sig { name: "_plan_the_line_named", params: &["plans", "told"], positional: 2, vararg: false, kwarg: false };

/// Whether a kept value's own wording carries `word` as a word.
pub fn _carries(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_word = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o377 = v_value.clone(); if rt::truthy(&o377) { o377 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    v_word = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o378 = v_word.clone(); if rt::truthy(&o378) { o378 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    return Ok(V::Bool((rt::truthy(&v_said) && rt::truthy(&v_word) && rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 29 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 29 /* \\b */))?, v_said.clone()], &[])?))));
}
static SIG__carries: rt::Sig = rt::Sig { name: "_carries", params: &["value", "word"], positional: 2, vararg: false, kwarg: false };

/// (key, sentence) of the fact whose own wording carries the value being corrected.
///
/// "im going to portugal in june" / "my sons birthday is in august" / "sorry, july not june":
/// the month they named as wrong is in the trip, so the trip is what moves. The newest stated
/// fact is the birthday, and correcting the newest one moves a plan the line never mentioned.
/// Only a value the person actually names gets this reading; "make that july" names nothing and
/// the fact to correct is the one just said.
pub fn _fact_naming(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_wrong = a[1].clone();
    let mut v_value = V::Undef;
    let mut v_entries = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_said = V::Undef;
    v_value = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o379 = v_wrong.clone(); if rt::truthy(&o379) { o379 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    v_entries = rt::get(&v_memory, rt::k(K + 1 /* facts_log */))?;
    if (!rt::truthy(&v_value) || !rt::isa(&v_entries, &[B::list])) {
        return Ok(V::None);
    }
    v_pattern = rt::b(B::re_compile, &[rt::add(&rt::add(rt::k(K + 29 /* \\b */), &rt::b(B::re_escape, &[v_value.clone()], &[])?)?, rt::k(K + 29 /* \\b */))?, V::Int(2)], &[])?;
    'l381: for x380 in rt::iter(&rt::b(B::reversed, &[v_entries.clone()], &[])?)? {
        v_entry = x380;
        if (!rt::isa(&v_entry, &[B::dict]) || !rt::contains(&rt::g(n::G_CORRECTABLE), &rt::get(&v_entry, rt::k(K + 3 /* key */))?)?) {
            continue 'l381;
        }
        v_said = rt::str(&{ let o382 = rt::get(&v_entry, rt::k(K + 4 /* text */))?; if rt::truthy(&o382) { o382 } else { rt::k(K + 0 /*  */).clone() } });
        if rt::truthy(&rt::method(&v_pattern, "search", &[v_said.clone()], &[])?) {
            return Ok(V::tuple(vec![rt::get(&v_entry, rt::k(K + 3 /* key */))?, v_said.clone()]));
        }
    }
    return Ok(V::None);
}
static SIG__fact_naming: rt::Sig = rt::Sig { name: "_fact_naming", params: &["memory", "wrong"], positional: 2, vararg: false, kwarg: false };

/// Whether the line before this one stated a birthday, whichever entry it was logged as.
///
/// "my birthday is in may" is read as their birthday and as the date it names, so the log holds
/// both. A correction of the date is a correction of the birthday, and the plan the same line was
/// kept as is not what moves.
pub fn _a_birthday_on_the_last_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_entry = V::Undef;
    v_said = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o383 = crate::memory::last_user(&[v_memory.clone(), V::Int(1)])?; if rt::truthy(&o383) { o383 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    'l386: for x384 in rt::iter(&rt::b(B::reversed, &[{ let o385 = rt::get(&v_memory, rt::k(K + 1 /* facts_log */))?; if rt::truthy(&o385) { o385 } else { V::list(vec![]) } }], &[])?)? {
        v_entry = x384;
        if !rt::isa(&v_entry, &[B::dict]) {
            continue 'l386;
        }
        if !rt::eq(&rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o387 = rt::get(&v_entry, rt::k(K + 4 /* text */))?; if rt::truthy(&o387) { o387 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?, &v_said) {
            continue 'l386;
        }
        if rt::eq_str(&rt::get(&v_entry, rt::k(K + 3 /* key */))?, "birthday") {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_birthday_on_the_last_line: rt::Sig = rt::Sig { name: "_a_birthday_on_the_last_line", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The birthday a person gives again is the one the store keeps.
///
/// "my birthday is 3rd may" / "sorry, its the 4th may" left the day as it first said it, so
/// "when is my birthday" answered with the date they had just taken back. The date said now
/// replaces the one said before, and a line that names only the month or only the day moves that
/// part of it and keeps the rest - "sorry, the 4th" keeps May, because a month nobody took back
/// is still the month. A line that names no date at all leaves the birthday alone.
pub fn _correct_birthday(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_target = a[1].clone();
    let mut v_text = a[2].clone();
    let mut v_known = V::Undef;
    let mut v_held = V::Undef;
    let mut v_day = V::Undef;
    let mut v_month = V::Undef;
    let mut v_old_day = V::Undef;
    let mut v_old_month = V::Undef;
    let mut v_value = V::Undef;
    let mut v_told = V::Undef;
    let mut v_entry = V::Undef;
    v_known = crate::memory::user(&[v_memory.clone()])?;
    v_held = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::str(&{ let o388 = rt::get(&v_known, rt::k(K + 46 /* birthday */))?; if rt::truthy(&o388) { o388 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    let w390 = self::_date_said(&[rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o389 = v_target.clone(); if rt::truthy(&o389) { o389 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?])?;
    let u390 = rt::unpack(&w390, 2)?;
    v_day = u390[0].clone();
    v_month = u390[1].clone();
    if (!rt::truthy(&v_day) && !rt::truthy(&v_month)) {
        return Ok(V::None);
    }
    let w391 = self::_date_said(&[rt::lower(&v_held)?])?;
    let u391 = rt::unpack(&w391, 2)?;
    v_old_day = u391[0].clone();
    v_old_month = u391[1].clone();
    v_day = { let o392 = v_day.clone(); if rt::truthy(&o392) { o392 } else { v_old_day.clone() } };
    v_month = { let o393 = v_month.clone(); if rt::truthy(&o393) { o393 } else { v_old_month.clone() } };
    if (!rt::truthy(&v_day) && !rt::truthy(&v_month)) {
        return Ok(V::None);
    }
    v_value = if (rt::truthy(&v_day) && rt::truthy(&v_month)) { rt::add(&rt::add(&v_day, rt::k(K + 104 /*  of  */))?, &v_month)? } else { { let o394 = v_month.clone(); if rt::truthy(&o394) { o394 } else { v_day.clone() } } };
    if rt::eq(&rt::lower(&v_value)?, &rt::lower(&v_held)?) {
        return Ok(V::None);
    }
    v_told = v_text.clone();
    'l397: for x395 in rt::iter(&rt::b(B::reversed, &[{ let o396 = rt::get(&v_memory, rt::k(K + 1 /* facts_log */))?; if rt::truthy(&o396) { o396 } else { V::list(vec![]) } }], &[])?)? {
        v_entry = x395;
        if (rt::isa(&v_entry, &[B::dict]) && rt::eq_str(&rt::get(&v_entry, rt::k(K + 3 /* key */))?, "birthday")) {
            v_told = { let o398 = rt::get(&v_entry, rt::k(K + 4 /* text */))?; if rt::truthy(&o398) { o398 } else { v_text.clone() } };
            break 'l397;
        }
    }
    let _ = crate::memory::remember(&[v_memory.clone(), rt::k(K + 46 /* birthday */).clone(), v_value.clone(), v_told.clone()])?;
    return Ok({ let mut d399 = rt::Dict::default();
rt::dict_put(&mut d399, rt::k(K + 3 /* key */).clone(), rt::k(K + 46 /* birthday */).clone())?;
rt::dict_put(&mut d399, rt::k(K + 12 /* value */).clone(), v_value.clone())?;
rt::dict_put(&mut d399, rt::k(K + 27 /* sentence */).clone(), self::_birthday_words(&[v_value.clone()])?)?;
V::dict(d399) });
}
static SIG__correct_birthday: rt::Sig = rt::Sig { name: "_correct_birthday", params: &["memory", "target", "text"], positional: 3, vararg: false, kwarg: false };

/// The person the line before this one gave a birthday to, as the store keeps them, or None.
///
/// "my daughters birthday is the 3 may" is filed on the daughter rather than as a plan, so a
/// date said again after it has to be moved on the person - the person's own birthday goes
/// through `_correct_birthday`, and this is that same seam one person along.
pub fn _a_birthday_for_somebody(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_who = V::Undef;
    v_said = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o400 = crate::memory::last_user(&[v_memory.clone(), V::Int(1)])?; if rt::truthy(&o400) { o400 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_said) || (!rt::contains(&v_said, rt::k(K + 46 /* birthday */))? && !rt::contains(&v_said, rt::k(K + 117 /* born */))?)) {
        return Ok(V::None);
    }
    'l402: for x401 in rt::iter(&rt::b(B::reversed, &[crate::memory::others(&[v_memory.clone()])?], &[])?)? {
        v_entry = x401;
        if (!rt::isa(&v_entry, &[B::dict]) || !rt::truthy(&rt::get(&v_entry, rt::k(K + 46 /* birthday */))?)) {
            continue 'l402;
        }
        v_who = rt::lower(&rt::strip(&rt::str(&{ let o403 = rt::get(&v_entry, rt::k(K + 13 /* who */))?; if rt::truthy(&o403) { o403 } else { rt::k(K + 0 /*  */).clone() } }))?)?;
        if (!rt::truthy(&v_who) || !rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 29 /* \\b */), &rt::b(B::re_escape, &[v_who.clone()], &[])?)?, rt::k(K + 118 /* s?\\b */))?, v_said.clone()], &[])?)) {
            continue 'l402;
        }
        return Ok(v_entry.clone());
    }
    return Ok(V::None);
}
static SIG__a_birthday_for_somebody: rt::Sig = rt::Sig { name: "_a_birthday_for_somebody", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Whether a line naming a date is about the birthday the line before it gave.
///
/// "no the 4th" and "sorry, september" say nothing but the value, so the birthday on the table
/// is what they move. A line with a subject and a verb of its own is about that thing instead:
/// "my sons birthday is 3 may" then "actually we fly in september" moved the birthday to 3
/// September and the flight stayed in June, because a month said again was read as a correction
/// of the last date in the chat whatever the line was about. Naming the person or the birthday
/// again keeps the birthday the subject.
pub fn _the_line_is_about_that_birthday(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_held = a[1].clone();
    let mut v_target = a[2].clone();
    let mut v_value = V::Undef;
    let mut v_left = V::Undef;
    let mut v_who = V::Undef;
    let mut v_theirs = V::Undef;
    v_value = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 119 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o404 = v_target.clone(); if rt::truthy(&o404) { o404 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?], &[])?;
    v_left = V::list({ let mut l405: Vec<V> = Vec::new();
    for x406 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 119 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o407 = v_text.clone(); if rt::truthy(&o407) { o407 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)? {
    let v_word = x406;
    if !(!rt::contains(&rt::g(n::G_NO_SUBJECT_OF_ITS_OWN), &v_word)? && !rt::contains(&v_value, &v_word)?) { continue; }
    l405.push(v_word.clone());
    }
l405 });
    if !rt::truthy(&v_left) {
        return Ok(V::Bool(true));
    }
    v_who = rt::lower(&rt::strip(&rt::str(&{ let o408 = rt::get(&{ let o410 = v_held.clone(); if rt::truthy(&o410) { o410 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 13 /* who */))?; if rt::truthy(&o408) { o408 } else { rt::k(K + 0 /*  */).clone() } }))?)?;
    v_theirs = if rt::truthy(&v_who) { rt::set(vec![v_who.clone(), rt::add(&v_who, rt::k(K + 51 /* s */))?])? } else { rt::b(B::set, &[], &[])? };
    return Ok(V::Bool({ let mut r411 = true;
    'g411: for x412 in rt::iter(&v_left)? {
    let v_word = x412;
    if !(rt::contains(&rt::g(n::G_STILL_THE_SAME_PERSON), &v_word)? || rt::contains(&v_theirs, &v_word)?) { r411 = false; break 'g411; }
    }
r411 }));
}
static SIG__the_line_is_about_that_birthday: rt::Sig = rt::Sig { name: "_the_line_is_about_that_birthday", params: &["text", "held", "target"], positional: 3, vararg: false, kwarg: false };

/// A date said again after somebody else's birthday is that person's birthday, moved.
///
/// "my daughters birthday is the 3 may" / "no the 4th" kept the 3rd and answered "Got it. Is
/// there anything you'd like a hand with?", because a bare day names no fact of its own: the
/// birthday is kept on the daughter, and the reader for it only knew the person using the bot.
/// The day said here moves the day and keeps the month nobody took back - the same rule the
/// person's own birthday follows - and the line is said back about them, not about the user.
///
/// Nothing moves when the value they take back is not part of that birthday: "im going to
/// portugal in june" / "my sons birthday is in august" / "sorry, july not june" is the trip
/// that is wrong, and the birthday the line after it gave is not the thing being corrected.
pub fn _correct_their_birthday(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_target = a[1].clone();
    let mut v_wrong = a[2].clone();
    let mut v_text = a[3].clone();
    let mut v_held = V::Undef;
    let mut v_low = V::Undef;
    let mut v_day = V::Undef;
    let mut v_month = V::Undef;
    let mut v_known = V::Undef;
    let mut v_old_day = V::Undef;
    let mut v_old_month = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_gone_day = V::Undef;
    let mut v_gone_month = V::Undef;
    let mut v_value = V::Undef;
    let mut v_who = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_line = V::Undef;
    let mut v_link = V::Undef;
    let mut v_said_back = V::Undef;
    v_held = self::_a_birthday_for_somebody(&[v_memory.clone()])?;
    if !rt::truthy(&v_held) {
        return Ok(V::None);
    }
    v_low = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o413 = v_target.clone(); if rt::truthy(&o413) { o413 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    let w414 = self::_date_said(&[v_low.clone()])?;
    let u414 = rt::unpack(&w414, 2)?;
    v_day = u414[0].clone();
    v_month = u414[1].clone();
    if (!rt::truthy(&v_day) && !rt::truthy(&v_month)) {
        return Ok(V::None);
    }
    v_known = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o415 = rt::get(&v_held, rt::k(K + 46 /* birthday */))?; if rt::truthy(&o415) { o415 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    let w416 = self::_date_said(&[v_known.clone()])?;
    let u416 = rt::unpack(&w416, 2)?;
    v_old_day = u416[0].clone();
    v_old_month = u416[1].clone();
    if !rt::truthy(&v_old_day) {
        v_bare = rt::b(B::re_search, &[rt::k(K + 120 /* \\b(\\d{1,2})\\b */).clone(), v_known.clone()], &[])?;
        v_old_day = if rt::truthy(&v_bare) { rt::method(&v_bare, "group", &[V::Int(1)], &[])? } else { V::None };
    }
    let w418 = self::_date_said(&[rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o417 = v_wrong.clone(); if rt::truthy(&o417) { o417 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?])?;
    let u418 = rt::unpack(&w418, 2)?;
    v_gone_day = u418[0].clone();
    v_gone_month = u418[1].clone();
    if ((rt::truthy(&v_gone_day) || rt::truthy(&v_gone_month)) && !((rt::truthy(&v_gone_day) && rt::eq(&v_gone_day, &v_old_day)) || (rt::truthy(&v_gone_month) && rt::eq(&v_gone_month, &v_old_month)))) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_the_line_is_about_that_birthday(&[v_text.clone(), v_held.clone(), v_target.clone()])?) {
        return Ok(V::None);
    }
    v_day = { let o419 = v_day.clone(); if rt::truthy(&o419) { o419 } else { v_old_day.clone() } };
    v_month = { let o420 = v_month.clone(); if rt::truthy(&o420) { o420 } else { v_old_month.clone() } };
    v_value = if (rt::truthy(&v_day) && rt::truthy(&v_month)) { rt::add(&rt::add(&v_day, &if rt::contains(&v_known, rt::k(K + 104 /*  of  */))? { rt::k(K + 104 /*  of  */).clone() } else { rt::k(K + 9 /*   */).clone() })?, &v_month)? } else { { let o421 = v_month.clone(); if rt::truthy(&o421) { o421 } else { v_day.clone() } } };
    if rt::eq(&rt::lower(&v_value)?, &rt::lower(&v_known)?) {
        return Ok(V::None);
    }
    v_who = rt::strip(&rt::str(&{ let o422 = rt::get(&v_held, rt::k(K + 13 /* who */))?; if rt::truthy(&o422) { o422 } else { rt::k(K + 0 /*  */).clone() } }))?;
    v_entry = { let mut d423 = rt::Dict::default();
rt::dict_put(&mut d423, rt::k(K + 13 /* who */).clone(), v_who.clone())?;
rt::dict_put(&mut d423, rt::k(K + 46 /* birthday */).clone(), v_value.clone())?;
V::dict(d423) };
    if rt::truthy(&rt::get(&v_held, rt::k(K + 18 /* name */))?) {
        let w424 = rt::get(&v_held, rt::k(K + 18 /* name */))?;
        rt::set_index(&v_entry, rt::k(K + 18 /* name */), w424)?;
    }
    let _ = crate::memory::remember_other(&[v_memory.clone(), v_entry.clone(), { let o425 = crate::memory::last_user(&[v_memory.clone(), V::Int(1)])?; if rt::truthy(&o425) { o425 } else { v_text.clone() } }])?;
    v_line = rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 121 /* my  */), &v_who)?, rt::k(K + 122 /* s birthday is  */))?, &if rt::truthy(&v_day) { rt::k(K + 123 /* on  */).clone() } else { rt::k(K + 96 /* in  */).clone() })?, &v_value)?;
    v_link = if rt::truthy(&v_day) { rt::k(K + 123 /* on  */).clone() } else { rt::k(K + 0 /*  */).clone() };
    v_said_back = rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 124 /* your  */), &v_who)?, rt::k(K + 122 /* s birthday is  */))?, &v_link)?, &self::_birthday_words(&[v_value.clone()])?)?;
    return Ok({ let mut d426 = rt::Dict::default();
rt::dict_put(&mut d426, rt::k(K + 3 /* key */).clone(), rt::k(K + 46 /* birthday */).clone())?;
rt::dict_put(&mut d426, rt::k(K + 12 /* value */).clone(), v_value.clone())?;
rt::dict_put(&mut d426, rt::k(K + 35 /* from */).clone(), v_known.clone())?;
rt::dict_put(&mut d426, rt::k(K + 7 /* line */).clone(), v_line.clone())?;
rt::dict_put(&mut d426, rt::k(K + 16 /* note */).clone(), rt::add(&rt::add(rt::k(K + 125 /* Got it —  */), &v_said_back)?, rt::k(K + 10 /* . */))?)?;
V::dict(d426) });
}
static SIG__correct_their_birthday: rt::Sig = rt::Sig { name: "_correct_their_birthday", params: &["memory", "target", "wrong", "text"], positional: 4, vararg: false, kwarg: false };

/// Replace the fact the previous line stated with the value the user corrected it to.
///
/// The value is read in the shape its fact arrives in ("i live in Bristol", "i am 43", "my
/// name is Jen"), and kept only when it reads as that same kind of fact. A wrong first value
/// stays in the list of places, because "which did I say first?" still has an answer.
pub fn _correct_fact(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_target = a[1].clone();
    let mut v_wrong = a[2].clone();
    let mut v_text = a[3].clone();
    let mut v_theirs = V::Undef;
    let mut v_known = V::Undef;
    let mut v_counted = V::Undef;
    let mut v_pets = V::Undef;
    let mut v_moved = V::Undef;
    let mut v_said = V::Undef;
    let mut v_pet = V::Undef;
    let mut v_named = V::Undef;
    let mut v_key = V::Undef;
    let mut v_told = V::Undef;
    let mut v_held = V::Undef;
    let mut v_replaced = V::Undef;
    let mut v_places = V::Undef;
    let mut v_old = V::Undef;
    let mut v_swapped = V::Undef;
    let mut v_origin = V::Undef;
    let mut v_plans = V::Undef;
    let mut v_holder = V::Undef;
    let mut v_note = V::Undef;
    let mut v_found = V::Undef;
    let mut v_place = V::Undef;
    let mut v_value = V::Undef;
    v_theirs = self::_correct_their_birthday(&[v_memory.clone(), v_target.clone(), v_wrong.clone(), v_text.clone()])?;
    if rt::truthy(&v_theirs) {
        return Ok(v_theirs.clone());
    }
    v_known = crate::memory::user(&[v_memory.clone()])?;
    v_counted = crate::memory::facts::pet_counts(&[v_target.clone()])?;
    v_pets = V::list({ let mut l427: Vec<V> = Vec::new();
    for x428 in rt::iter(&{ let o429 = rt::get(&v_known, rt::k(K + 79 /* pets */))?; if rt::truthy(&o429) { o429 } else { V::list(vec![]) } })? {
    let v_p = x428;
    if !rt::isa(&v_p, &[B::dict]) { continue; }
    l427.push(v_p.clone());
    }
l427 });
    if (rt::truthy(&v_counted) && rt::truthy(&v_pets)) {
        v_moved = rt::k(K + 0 /*  */).clone();
        'l431: for x430 in rt::iter(&v_counted)? {
            v_said = x430;
            'l433: for x432 in rt::iter(&v_pets)? {
                v_pet = x432;
                if !rt::eq(&crate::memory::relations::_animal_family(&[rt::get(&v_pet, rt::k(K + 80 /* animal */))?])?, &crate::memory::relations::_animal_family(&[rt::index(&v_said, rt::k(K + 80 /* animal */))?])?) {
                    continue 'l433;
                }
                if rt::eq(&rt::get(&v_pet, rt::k(K + 81 /* count */))?, &rt::index(&v_said, rt::k(K + 81 /* count */))?) {
                    continue 'l433;
                }
                let w434 = rt::index(&v_said, rt::k(K + 81 /* count */))?;
                rt::set_index(&v_pet, rt::k(K + 81 /* count */), w434)?;
                v_moved = self::_many(&[rt::index(&v_said, rt::k(K + 81 /* count */))?, { let o435 = rt::get(&v_pet, rt::k(K + 80 /* animal */))?; if rt::truthy(&o435) { o435 } else { rt::k(K + 76 /* pet */).clone() } }])?;
            }
        }
        if rt::truthy(&v_moved) {
            let w436 = v_pets.clone();
            rt::set_index(&v_known, rt::k(K + 79 /* pets */), w436)?;
            return Ok({ let mut d437 = rt::Dict::default();
rt::dict_put(&mut d437, rt::k(K + 3 /* key */).clone(), rt::k(K + 79 /* pets */).clone())?;
rt::dict_put(&mut d437, rt::k(K + 12 /* value */).clone(), v_moved.clone())?;
V::dict(d437) });
        }
    }
    v_named = self::_fact_naming(&[v_memory.clone(), v_wrong.clone()])?;
    v_key = if rt::truthy(&v_named) { rt::index(&v_named, &V::Int(0))? } else { self::_stated_last(&[v_memory.clone()])? };
    if !rt::truthy(&v_key) {
        return Ok(V::None);
    }
    if (rt::contains(rt::k(K + 126), &v_key)? && !rt::truthy(&crate::memory::facts::place_value(&[v_target.clone()])?)) {
        return Ok(V::None);
    }
    if (!rt::eq_str(&v_key, "birthday") && rt::truthy(&self::_a_birthday_on_the_last_line(&[v_memory.clone()])?)) {
        v_key = rt::k(K + 46 /* birthday */).clone();
    }
    if rt::eq_str(&v_key, "birthday") {
        return Ok(self::_correct_birthday(&[v_memory.clone(), v_target.clone(), v_text.clone()])?);
    }
    v_known = crate::memory::user(&[v_memory.clone()])?;
    if rt::contains(rt::k(K + 127), &v_key)? {
        v_pets = rt::get(&v_known, rt::k(K + 79 /* pets */))?;
        if !rt::isa(&v_pets, &[B::list]) {
            return Ok(V::None);
        }
        'l439: for x438 in rt::iter(&rt::b(B::reversed, &[v_pets.clone()], &[])?)? {
            v_pet = x438;
            if (!rt::isa(&v_pet, &[B::dict]) || !rt::truthy(&rt::get(&v_pet, rt::k(K + 18 /* name */))?)) {
                continue 'l439;
            }
            if (rt::truthy(&v_wrong) && !rt::eq(&rt::lower(&rt::str(&rt::get(&v_pet, rt::k(K + 18 /* name */))?))?, &rt::lower(&v_wrong)?)) {
                continue 'l439;
            }
            let w440 = crate::memory::relations::_tidy_name(&[v_target.clone()])?;
            rt::set_index(&v_pet, rt::k(K + 18 /* name */), w440)?;
            return Ok({ let mut d441 = rt::Dict::default();
rt::dict_put(&mut d441, rt::k(K + 3 /* key */).clone(), rt::k(K + 76 /* pet */).clone())?;
rt::dict_put(&mut d441, rt::k(K + 12 /* value */).clone(), rt::index(&v_pet, rt::k(K + 18 /* name */))?)?;
rt::dict_put(&mut d441, rt::k(K + 80 /* animal */).clone(), { let o442 = rt::get(&v_pet, rt::k(K + 80 /* animal */))?; if rt::truthy(&o442) { o442 } else { rt::k(K + 76 /* pet */).clone() } })?;
V::dict(d441) });
        }
        return Ok(V::None);
    }
    v_told = V::None;
    v_held = rt::get(&v_known, &v_key)?;
    if (rt::truthy(&v_named) && !rt::truthy(&self::_carries(&[v_held.clone(), v_wrong.clone()])?)) {
        v_told = rt::index(&v_named, &V::Int(1))?;
    }
    if rt::contains(rt::k(K + 128), &v_key)? {
        v_replaced = v_wrong.clone();
        if (!rt::truthy(&v_replaced) && rt::eq_str(&v_key, "plan")) {
            v_places = V::list({ let mut l443: Vec<V> = Vec::new();
            for x444 in rt::iter(&{ let o445 = rt::get(&v_known, rt::k(K + 49 /* places */))?; if rt::truthy(&o445) { o445 } else { V::list(vec![]) } })? {
            let v_p = x444;
            if !rt::isa(&v_p, &[B::str]) { continue; }
            l443.push(v_p.clone());
            }
l443 });
            v_replaced = if rt::truthy(&v_places) { rt::index(&v_places, &V::Int(-1))? } else { V::None };
        }
        if (rt::eq_str(&v_key, "plan") && rt::truthy(&v_replaced) && !rt::truthy(&crate::memory::facts::place_value(&[rt::str(&v_target)])?)) {
            return Ok(V::None);
        }
        v_old = if !rt::is_none(&v_told) { v_told.clone() } else { rt::get(&v_known, &v_key)? };
        v_swapped = self::_swap_in(&[v_old.clone(), v_target.clone(), v_replaced.clone()])?;
        if rt::truthy(&v_swapped) {
            v_said = v_text.clone();
            if rt::eq_str(&v_key, "plan") {
                v_origin = crate::memory::plan_line(&[v_memory.clone(), v_old.clone()])?;
                v_said = { let o446 = self::_swap_in(&[v_origin.clone(), v_target.clone(), v_replaced.clone()])?; if rt::truthy(&o446) { o446 } else { self::_plan_told_line(&[v_memory.clone(), v_old.clone(), v_swapped.clone(), v_text.clone()])? } };
            }
            let _ = crate::memory::remember(&[v_memory.clone(), v_key.clone(), v_swapped.clone(), v_said.clone()])?;
            if rt::eq_str(&v_key, "plan") {
                v_plans = V::list({ let mut l447: Vec<V> = Vec::new();
                for x448 in rt::iter(&{ let o449 = rt::get(&v_known, rt::k(K + 24 /* plans */))?; if rt::truthy(&o449) { o449 } else { V::list(vec![]) } })? {
                let v_p = x448;
                if !rt::isa(&v_p, &[B::str]) { continue; }
                l447.push(v_p.clone());
                }
l447 });
                v_holder = self::_plan_the_line_named(&[v_plans.clone(), v_old.clone()])?;
                if !rt::is_none(&v_holder) {
                    let w452 = V::list({ let mut l450: Vec<V> = Vec::new();
                    for x451 in rt::iter(&v_plans)? {
                    let v_p = x451;
                    l450.push(if rt::eq(&v_p, &v_holder) { v_swapped.clone() } else { v_p.clone() });
                    }
l450 });
                    rt::set_index(&v_known, rt::k(K + 24 /* plans */), w452)?;
                } else {
                    if !rt::contains(&v_plans, &v_swapped)? {
                        let w453 = rt::slice(&rt::add(&v_plans, &V::list(vec![v_swapped.clone()]))?, &V::Int(-6), &V::None, &V::None)?;
                        rt::set_index(&v_known, rt::k(K + 24 /* plans */), w453)?;
                    }
                }
                v_places = V::list({ let mut l454: Vec<V> = Vec::new();
                for x455 in rt::iter(&{ let o456 = rt::get(&v_known, rt::k(K + 49 /* places */))?; if rt::truthy(&o456) { o456 } else { V::list(vec![]) } })? {
                let v_p = x455;
                if !rt::isa(&v_p, &[B::str]) { continue; }
                l454.push(v_p.clone());
                }
l454 });
                if (rt::truthy(&v_replaced) && rt::is_none(&self::_kind_of_value(&[v_target.clone(), v_old.clone()])?) && { let mut r457 = false;
                'g457: for x458 in rt::iter(&v_places)? {
                let v_p = x458;
                if rt::eq(&rt::lower(&v_p)?, &rt::lower(&rt::str(&v_replaced))?) { r457 = true; break 'g457; }
                }
r457 } && !{ let mut r459 = false;
                'g459: for x460 in rt::iter(&v_places)? {
                let v_p = x460;
                if rt::eq(&rt::lower(&v_p)?, &rt::lower(&v_target)?) { r459 = true; break 'g459; }
                }
r459 }) {
                    let w461 = rt::add(&v_places, &V::list(vec![v_target.clone()]))?;
                    rt::set_index(&v_known, rt::k(K + 49 /* places */), w461)?;
                }
            }
            v_note = v_swapped.clone();
            if rt::eq_str(&v_key, "plan") {
                v_note = { let o462 = crate::memory::plan_sentence(&[v_swapped.clone(), v_said.clone()])?; if rt::truthy(&o462) { o462 } else { v_swapped.clone() } };
                if rt::truthy(&rt::method(&rt::lower(&v_note)?, "startswith", &[rt::k(K + 87 /* you're planning  */).clone()], &[])?) {
                    v_note = v_swapped.clone();
                }
            }
            return Ok({ let mut d463 = rt::Dict::default();
rt::dict_put(&mut d463, rt::k(K + 3 /* key */).clone(), v_key.clone())?;
rt::dict_put(&mut d463, rt::k(K + 12 /* value */).clone(), v_target.clone())?;
rt::dict_put(&mut d463, rt::k(K + 27 /* sentence */).clone(), v_note.clone())?;
V::dict(d463) });
        }
    }
    if (rt::isa(&v_held, &[B::str]) && !rt::is_none(&self::_kind_of_value(&[v_target.clone(), v_held.clone()])?)) {
        return Ok(V::None);
    }
    v_found = crate::memory::facts::reread(&[v_target.clone(), v_key.clone()])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    if rt::contains(rt::k(K + 126), &v_key)? {
        v_place = { let o465 = rt::get(&v_found, rt::k(K + 129 /* city */))?; if rt::truthy(&o465) { o465 } else { rt::index(&{ let o464 = rt::get(&v_found, rt::k(K + 49 /* places */))?; if rt::truthy(&o464) { o464 } else { V::list(vec![V::None]) } }, &V::Int(0))? } };
        if !rt::truthy(&v_place) {
            return Ok(V::None);
        }
        let w469 = V::list({ let mut l466: Vec<V> = Vec::new();
        for x467 in rt::iter(&{ let o468 = rt::get(&v_known, rt::k(K + 49 /* places */))?; if rt::truthy(&o468) { o468 } else { V::list(vec![]) } })? {
        let v_p = x467;
        if !rt::isa(&v_p, &[B::str]) { continue; }
        l466.push(v_p.clone());
        }
l466 });
        rt::set_index(&v_known, rt::k(K + 49 /* places */), w469)?;
        let _ = crate::memory::remember(&[v_memory.clone(), rt::k(K + 49 /* places */).clone(), V::list(vec![v_place.clone()]), v_text.clone()])?;
        let _ = crate::memory::remember(&[v_memory.clone(), rt::k(K + 129 /* city */).clone(), v_place.clone(), v_text.clone()])?;
        return Ok({ let mut d470 = rt::Dict::default();
rt::dict_put(&mut d470, rt::k(K + 3 /* key */).clone(), rt::k(K + 129 /* city */).clone())?;
rt::dict_put(&mut d470, rt::k(K + 12 /* value */).clone(), v_place.clone())?;
V::dict(d470) });
    }
    v_value = rt::get(&v_found, &v_key)?;
    if rt::isa(&v_value, &[B::list]) {
        v_value = if rt::truthy(&v_value) { rt::index(&v_value, &V::Int(0))? } else { V::None };
    }
    if rt::contains(&V::tuple(vec![V::None, rt::k(K + 0 /*  */).clone(), V::list(vec![]), V::dict(rt::Dict::default())]), &v_value)? {
        return Ok(V::None);
    }
    if rt::eq_str(&v_key, "budget") {
        v_value = self::_keep_unit(&[v_value.clone(), rt::get(&v_known, rt::k(K + 130 /* budget */))?])?;
    }
    if rt::contains(rt::k(K + 131), &v_key)? {
        let _ = self::_drop_wrong(&[v_known.clone(), v_key.clone(), v_wrong.clone(), v_target.clone()])?;
    }
    let _ = crate::memory::remember(&[v_memory.clone(), v_key.clone(), v_value.clone(), v_text.clone()])?;
    return Ok({ let mut d472 = rt::Dict::default();
rt::dict_put(&mut d472, rt::k(K + 3 /* key */).clone(), v_key.clone())?;
rt::dict_put(&mut d472, rt::k(K + 12 /* value */).clone(), v_value.clone())?;
rt::dict_put(&mut d472, rt::k(K + 35 /* from */).clone(), v_wrong.clone())?;
V::dict(d472) });
}
static SIG__correct_fact: rt::Sig = rt::Sig { name: "_correct_fact", params: &["memory", "target", "wrong", "text"], positional: 4, vararg: false, kwarg: false };

/// "no, i mean 500" after "my budget is 300 pounds" is still pounds: a bare number takes the
/// unit the fact it replaces was said in.
pub fn _keep_unit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_was = a[1].clone();
    let mut v_unit = V::Undef;
    v_value = rt::strip(&rt::str(&{ let o473 = v_value.clone(); if rt::truthy(&o473) { o473 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if (!rt::truthy(&v_value) || rt::truthy(&rt::b(B::re_search, &[rt::k(K + 132 /* [a-z] */).clone(), v_value.clone()], &[])?)) {
        return Ok(v_value.clone());
    }
    v_unit = rt::b(B::re_search, &[rt::k(K + 133 /* ([a-z]+)\\s*$ */).clone(), rt::strip(&rt::str(&{ let o474 = v_was.clone(); if rt::truthy(&o474) { o474 } else { rt::k(K + 0 /*  */).clone() } }))?, V::Int(2)], &[])?;
    return Ok(if rt::truthy(&v_unit) { rt::add(&rt::add(&v_value, rt::k(K + 9 /*   */))?, &rt::lower(&rt::method(&v_unit, "group", &[V::Int(1)], &[])?)?)? } else { v_value.clone() });
}
static SIG__keep_unit: rt::Sig = rt::Sig { name: "_keep_unit", params: &["value", "was"], positional: 2, vararg: false, kwarg: false };

/// A correction said which value was wrong ("tree nuts, not peanuts"): that one goes.
///
/// It is the difference between replacing a fact and adding to it, and it only ever touches a
/// list of things the person named, never the history of where they have lived.
pub fn _drop_wrong(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_known = a[0].clone();
    let mut v_key = a[1].clone();
    let mut v_wrong = a[2].clone();
    let mut v_target = a[3].clone();
    let mut v_kept = V::Undef;
    let mut v_doomed = V::Undef;
    let mut v_left = V::Undef;
    v_kept = V::list({ let mut l475: Vec<V> = Vec::new();
    for x476 in rt::iter(&{ let o477 = rt::get(&v_known, &v_key)?; if rt::truthy(&o477) { o477 } else { V::list(vec![]) } })? {
    let v_v = x476;
    if !rt::isa(&v_v, &[B::str]) { continue; }
    l475.push(v_v.clone());
    }
l475 });
    if !rt::truthy(&v_kept) {
        return Ok(V::None);
    }
    v_doomed = V::set({ let mut t478 = rt::Set::default();
    for x479 in rt::iter(&V::tuple(vec![v_wrong.clone(), v_target.clone()]))? {
    let v_w = x479;
    if !rt::truthy(&v_w) { continue; }
    let y478 = rt::lower(&rt::str(&v_w))?;
    rt::set_put(&mut t478, y478)?;
    }
t478 });
    v_left = V::list({ let mut l480: Vec<V> = Vec::new();
    for x481 in rt::iter(&v_kept)? {
    let v_v = x481;
    if !!rt::contains(&v_doomed, &rt::lower(&v_v)?)? { continue; }
    l480.push(v_v.clone());
    }
l480 });
    if (rt::eq(&v_left, &v_kept) && rt::eq(&V::int(rt::len(&v_kept)?), &V::Int(1))) {
        v_left = V::list(vec![]);
    }
    let w482 = v_left.clone();
    rt::set_index(&v_known, &v_key, w482)?;
    Ok(V::None)
}
static SIG__drop_wrong: rt::Sig = rt::Sig { name: "_drop_wrong", params: &["known", "key", "wrong", "target"], positional: 4, vararg: false, kwarg: false };

/// The date the way it reads in a sentence: "3rd of may" -> "the 3rd of May".
pub fn _birthday_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_date = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_word = V::Undef;
    let mut v_day = V::Undef;
    let mut v_month = V::Undef;
    v_said = rt::method(rt::k(K + 9 /*   */), "join", &[rt::split(&rt::str(&v_date))?], &[])?;
    v_parts = V::list(vec![]);
    'l484: for x483 in rt::iter(&rt::split(&v_said)?)? {
        v_word = x483;
        let _ = rt::method(&v_parts, "append", &[if rt::contains(&rt::g(n::G_MONTH_WORDS), &v_word)? { rt::method(&v_word, "capitalize", &[], &[])? } else { v_word.clone() }], &[])?;
    }
    v_said = rt::method(rt::k(K + 9 /*   */), "join", &[v_parts.clone()], &[])?;
    if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 73 /* \\d */).clone(), v_said.clone()], &[])?) {
        return Ok(rt::add(rt::k(K + 96 /* in  */), &v_said)?);
    }
    if !rt::truthy(&rt::b(B::re_match, &[rt::k(K + 134 /* \\d{1,2}(?:st|nd|rd|th)\\b */).clone(), v_said.clone()], &[])?) {
        return Ok(v_said.clone());
    }
    if rt::truthy(&rt::b(B::re_match, &[rt::k(K + 135 /* \\d{1,2}(?:st|nd|rd|th)\\s+[A-Z][a-z]+$ */).clone(), v_said.clone()], &[])?) {
        let w485 = rt::split(&v_said)?;
        let u485 = rt::unpack(&w485, 2)?;
        v_day = u485[0].clone();
        v_month = u485[1].clone();
        return Ok(rt::rem(rt::k(K + 136 /* the %s of %s */), &V::tuple(vec![v_day.clone(), v_month.clone()]))?);
    }
    return Ok(rt::add(rt::k(K + 137 /* the  */), &v_said)?);
}
static SIG__birthday_words: rt::Sig = rt::Sig { name: "_birthday_words", params: &["date"], positional: 1, vararg: false, kwarg: false };

/// "two cats": how many animals, said the way a person says it.
pub fn _many(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_count = a[0].clone();
    let mut v_animal = a[1].clone();
    let mut v_noun = V::Undef;
    v_noun = rt::method(&rt::g(n::G_PLURAL_PETS), "get", &[rt::lower(&rt::str(&v_animal))?, rt::add(&rt::str(&v_animal), rt::k(K + 51 /* s */))?], &[])?;
    return Ok(rt::add(&rt::add(&rt::method(&rt::g(n::G_COUNT_WORDS), "get", &[v_count.clone(), rt::str(&v_count)], &[])?, rt::k(K + 9 /*   */))?, &v_noun)?);
}
static SIG__many: rt::Sig = rt::Sig { name: "_many", params: &["count", "animal"], positional: 2, vararg: false, kwarg: false };

/// True when the user's line is a question rather than something they told us.
pub fn _asks(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_ASK_START), "match", &[{ let o486 = v_line.clone(); if rt::truthy(&o486) { o486 } else { rt::k(K + 0 /*  */).clone() } }], &[])?)));
}
static SIG__asks: rt::Sig = rt::Sig { name: "_asks", params: &["line"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_extract, rt::import_from(crate::memory::ID, "facts")?);
    rt::gset(n::G_current, rt::import_from(crate::memory::ID, "current")?);
    rt::gset(n::G_keywords, rt::import_from(crate::memory::ID, "keywords")?);
    rt::gset(n::G_last_user, rt::import_from(crate::memory::ID, "last_user")?);
    rt::gset(n::G_log, rt::import_from(crate::memory::ID, "log")?);
    rt::gset(n::G_name, rt::import_from(crate::memory::ID, "name")?);
    rt::gset(n::G_note, rt::import_from(crate::memory::ID, "note")?);
    rt::gset(n::G_others, rt::import_from(crate::memory::ID, "others")?);
    rt::gset(n::G_plan_line, rt::import_from(crate::memory::ID, "plan_line")?);
    rt::gset(n::G_plan_sentence, rt::import_from(crate::memory::ID, "plan_sentence")?);
    rt::gset(n::G_remember, rt::import_from(crate::memory::ID, "remember")?);
    rt::gset(n::G_remember_other, rt::import_from(crate::memory::ID, "remember_other")?);
    rt::gset(n::G_stem, rt::import_from(crate::memory::ID, "stem")?);
    rt::gset(n::G_user, rt::import_from(crate::memory::ID, "user")?);
    rt::gset(n::G_AMOUNT_WORD, rt::import_from(crate::memory::store_lines::ID, "AMOUNT_WORD")?);
    rt::gset(n::G_AT_TIME_VALUE, rt::import_from(crate::memory::store_lines::ID, "AT_TIME_VALUE")?);
    rt::gset(n::G_CORRECTION_BACK, rt::import_from(crate::memory::store_lines::ID, "CORRECTION_BACK")?);
    rt::gset(n::G_COUNT_WORDS, rt::import_from(crate::memory::store_lines::ID, "COUNT_WORDS")?);
    rt::gset(n::G_FACT_FAMILY, rt::import_from(crate::memory::store_lines::ID, "FACT_FAMILY")?);
    rt::gset(n::G_NOT_A_UNIT, rt::import_from(crate::memory::store_lines::ID, "NOT_A_UNIT")?);
    rt::gset(n::G_OTHER_KIND_SAY, rt::import_from(crate::memory::store_lines::ID, "OTHER_KIND_SAY")?);
    rt::gset(n::G_OTHER_SAID, rt::import_from(crate::memory::store_lines::ID, "OTHER_SAID")?);
    rt::gset(n::G_PLURAL_PETS, rt::import_from(crate::memory::store_lines::ID, "PLURAL_PETS")?);
    rt::gset(n::G_SPELLING_APART, rt::import_from(crate::memory::store_lines::ID, "SPELLING_APART")?);
    rt::gset(n::G_UNIT_FAMILY, rt::import_from(crate::memory::store_lines::ID, "UNIT_FAMILY")?);
    rt::gset(n::G_plans, rt::import_from(crate::memory::ID, "plans")?);
    rt::gset(n::G_carries_a_name, rt::import_from(crate::memory::named::ID, "carries_a_name")?);
    rt::gset(n::G__animal_family, rt::import_from(crate::memory::relations::ID, "_animal_family")?);
    rt::gset(n::G__tidy_name, rt::import_from(crate::memory::relations::ID, "_tidy_name")?);
    rt::gset(n::G_OTHER_BARE_NUMBER, rt::pattern(rt::k(K + 138 /* \\d{1,3} */), &V::Int(0))?);
    rt::gset(n::G__number_belongs_to_that_age, rt::def(&SIG__number_belongs_to_that_age, vec![], self::_number_belongs_to_that_age));
    rt::gset(n::G__a_name_for_a_person, rt::def(&SIG__a_name_for_a_person, vec![], self::_a_name_for_a_person));
    rt::gset(n::G__a_new_name_was_said, rt::def(&SIG__a_new_name_was_said, vec![], self::_a_new_name_was_said));
    rt::gset(n::G__a_word_of_a_name, rt::def(&SIG__a_word_of_a_name, vec![], self::_a_word_of_a_name));
    rt::gset(n::G__denies_and_names, rt::def(&SIG__denies_and_names, vec![], self::_denies_and_names));
    rt::gset(n::G__correct_other, rt::def(&SIG__correct_other, vec![V::Undef, V::Undef, rt::k(K + 0 /*  */).clone()], self::_correct_other));
    rt::gset(n::G_MADE_OF_A_VALUE, rt::pattern(rt::k(K + 139), &V::Int(2))?);
    rt::gset(n::G__make_corrects, rt::def(&SIG__make_corrects, vec![], self::_make_corrects));
    rt::gset(n::G_A_UNIT_SAID, rt::pattern(rt::k(K + 140 /* (?<![\\w.])\\d[\\d,]*(?:\\.\\d+)?\\s*([a-z]+) */), &V::Int(2))?);
    rt::gset(n::G__the_unit, rt::def(&SIG__the_unit, vec![], self::_the_unit));
    rt::gset(n::G__stated_families, rt::def(&SIG__stated_families, vec![], self::_stated_families));
    rt::gset(n::G__measured_the_same, rt::def(&SIG__measured_the_same, vec![], self::_measured_the_same));
    rt::gset(n::G_NAMING_VERB, rt::pattern(rt::k(K + 141), &V::Int(2))?);
    rt::gset(n::G__without_the_naming_verb, rt::def(&SIG__without_the_naming_verb, vec![], self::_without_the_naming_verb));
    rt::gset(n::G__the_plan_on_the_table, rt::def(&SIG__the_plan_on_the_table, vec![], self::_the_plan_on_the_table));
    rt::gset(n::G__the_plan_before, rt::def(&SIG__the_plan_before, vec![], self::_the_plan_before));
    rt::gset(n::G__what_took_its_place, rt::def(&SIG__what_took_its_place, vec![], self::_what_took_its_place));
    rt::gset(n::G_NOT_A_FACT_OF_THEIRS, rt::b(B::frozenset, &[rt::split(rt::k(K + 142 /* who pronoun names name */))?], &[])?);
    rt::gset(n::G_A_DAY_SAID_LONG, rt::pattern(rt::k(K + 143 /* ^(?:the\\s+)?(\\d{1,2}(?:st|nd|rd|th)?)\\s+(?:of\\s+)?([a-z]+)$ */), &V::Int(2))?);
    rt::gset(n::G__a_day_written_the_way_the_store_writes_it, rt::def(&SIG__a_day_written_the_way_the_store_writes_it, vec![], self::_a_day_written_the_way_the_store_writes_it));
    rt::gset(n::G__the_person_the_plan_is_about, rt::def(&SIG__the_person_the_plan_is_about, vec![V::Undef, V::Undef, V::None], self::_the_person_the_plan_is_about));
    rt::gset(n::G__a_correction_is_not_a_plan, rt::def(&SIG__a_correction_is_not_a_plan, vec![], self::_a_correction_is_not_a_plan));
    rt::gset(n::G__a_value_already_the_plans, rt::def(&SIG__a_value_already_the_plans, vec![V::Undef, V::Undef, rt::k(K + 0 /*  */).clone()], self::_a_value_already_the_plans));
    rt::gset(n::G__apply_correction, rt::def(&SIG__apply_correction, vec![V::Undef, V::Undef, rt::k(K + 0 /*  */).clone()], self::_apply_correction));
    rt::gset(n::G_NUMBER_VALUE, rt::pattern(rt::k(K + 144 /* ^(\\d+(?:\\.\\d+)?)\\s*([a-z]+)?$ */), &V::Int(2))?);
    rt::gset(n::G__stated_plan, rt::def(&SIG__stated_plan, vec![], self::_stated_plan));
    rt::gset(n::G__an_amount_on_the_measure, rt::def(&SIG__an_amount_on_the_measure, vec![], self::_an_amount_on_the_measure));
    rt::gset(n::G__correct_plan, rt::def(&SIG__correct_plan, vec![V::Undef, V::Undef, V::Undef, rt::k(K + 0 /*  */).clone()], self::_correct_plan));
    rt::gset(n::G_NUMBER_DIGITS, rt::pattern(rt::k(K + 145 /* [£$€]?\\d+(?:[.,]\\d+)? */), &V::Int(0))?);
    rt::gset(n::G__number_in, rt::def(&SIG__number_in, vec![], self::_number_in));
    rt::gset(n::G__correct_a_persons_name, rt::def(&SIG__correct_a_persons_name, vec![V::Undef, V::Undef, rt::k(K + 0 /*  */).clone(), rt::k(K + 0 /*  */).clone()], self::_correct_a_persons_name));
    rt::gset(n::G__a_spelling_of, rt::def(&SIG__a_spelling_of, vec![], self::_a_spelling_of));
    rt::gset(n::G__letters_apart, rt::def(&SIG__letters_apart, vec![], self::_letters_apart));
    rt::gset(n::G__correct_clock, rt::def(&SIG__correct_clock, vec![V::Undef, V::Undef, rt::k(K + 0 /*  */).clone(), rt::k(K + 0 /*  */).clone()], self::_correct_clock));
    rt::gset(n::G__the_topic_with_the_new_clock, rt::def(&SIG__the_topic_with_the_new_clock, vec![], self::_the_topic_with_the_new_clock));
    rt::gset(n::G_BARE_HOUR, rt::pattern(rt::k(K + 146 /* ^(\\d{1,2})$ */), &V::Int(0))?);
    rt::gset(n::G__a_bare_hour, rt::def(&SIG__a_bare_hour, vec![], self::_a_bare_hour));
    rt::gset(n::G__names_a_half_of_the_day, rt::def(&SIG__names_a_half_of_the_day, vec![], self::_names_a_half_of_the_day));
    rt::gset(n::G__clock_key, rt::def(&SIG__clock_key, vec![], self::_clock_key));
    rt::gset(n::G__correct_number, rt::def(&SIG__correct_number, vec![V::Undef, V::Undef, rt::k(K + 0 /*  */).clone()], self::_correct_number));
    rt::gset(n::G_COUNT_SAID, rt::pattern(&rt::add(&rt::add(rt::k(K + 147 /* \\b( */), &rt::method(rt::k(K + 148 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(crate::memory::facts::n::G_PET_COUNT_WORDS, "PET_COUNT_WORDS")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?)?, rt::k(K + 149 /* |\\d{1,2})\\b */))?, &V::Int(2))?);
    rt::gset(n::G__count_said, rt::def(&SIG__count_said, vec![], self::_count_said));
    rt::gset(n::G__a_count, rt::def(&SIG__a_count, vec![], self::_a_count));
    rt::gset(n::G__correct_count, rt::def(&SIG__correct_count, vec![V::Undef, V::Undef, rt::k(K + 0 /*  */).clone()], self::_correct_count));
    rt::gset(n::G_ANY_NUMBER, rt::pattern(rt::k(K + 150), &V::Int(2))?);
    rt::gset(n::G_BARE_NEW_COUNT, rt::pattern(rt::k(K + 151), &V::Int(2))?);
    rt::gset(n::G__correct_the_count_on_the_table, rt::def(&SIG__correct_the_count_on_the_table, vec![V::Undef, V::Undef, rt::k(K + 0 /*  */).clone()], self::_correct_the_count_on_the_table));
    rt::gset(n::G_A_JOURNEY_GOING, rt::pattern(rt::k(K + 152), &V::Int(2))?);
    rt::gset(n::G__a_fact_of_somebody_else, rt::def(&SIG__a_fact_of_somebody_else, vec![], self::_a_fact_of_somebody_else));
    rt::gset(n::G__the_plans_a_journey_moves, rt::def(&SIG__the_plans_a_journey_moves, vec![], self::_the_plans_a_journey_moves));
    rt::gset(n::G__correct_when, rt::def(&SIG__correct_when, vec![V::Undef, V::Undef, rt::k(K + 0 /*  */).clone()], self::_correct_when));
    rt::gset(n::G_DATE_DAY, rt::pattern(rt::k(K + 153 /* \\b(\\d{1,2})(?:st|nd|rd|th)\\b */), &V::Int(2))?);
    rt::gset(n::G_A_DAY_BEFORE_A_MONTH, rt::pattern(&rt::rem(rt::k(K + 154 /* \\b(?:the\\s+)?(\\d{1,2})\\s+(?:of\\s+)?(?:%s)\\b */), &rt::method(rt::k(K + 148 /* | */), "join", &[rt::b(B::sorted, &[rt::generator({ let mut l487: Vec<V> = Vec::new();
    for x488 in rt::iter(&rt::g_checked(crate::memory::facts::n::G_MONTHS, "MONTHS")?)? {
    let v_name = x488;
    l487.push(rt::b(B::re_escape, &[v_name.clone()], &[])?);
    }
l487 })], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?)?, &V::Int(2))?);
    rt::gset(n::G__date_said, rt::def(&SIG__date_said, vec![], self::_date_said));
    rt::gset(n::G__a_day_in_the_kind, rt::def(&SIG__a_day_in_the_kind, vec![], self::_a_day_in_the_kind));
    rt::gset(n::G__date_word_case, rt::def(&SIG__date_word_case, vec![], self::_date_word_case));
    rt::gset(n::G__date_in_plan, rt::def(&SIG__date_in_plan, vec![], self::_date_in_plan));
    rt::gset(n::G_WEEKDAY_IN_PLAN, rt::pattern(&rt::add(&rt::add(rt::k(K + 155 /* \\b(?:(?:this|next|last|coming|the)\\s+)?(?: */), &rt::method(rt::k(K + 148 /* | */), "join", &[rt::b(B::sorted, &[rt::sub(&rt::g_checked(crate::memory::facts::n::G_DAYS, "DAYS")?, &rt::const_set(rt::k(K + 156), false))?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?)?, rt::k(K + 157 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G__the_weekday_in, rt::def(&SIG__the_weekday_in, vec![], self::_the_weekday_in));
    rt::gset(n::G__names_a_date, rt::def(&SIG__names_a_date, vec![], self::_names_a_date));
    rt::gset(n::G_RELATIVE_MONTH, rt::pattern(rt::k(K + 158), &V::Int(2))?);
    rt::gset(n::G__a_relative_month, rt::def(&SIG__a_relative_month, vec![], self::_a_relative_month));
    rt::gset(n::G__a_relative_line, rt::def(&SIG__a_relative_line, vec![], self::_a_relative_line));
    rt::gset(n::G__plan_saying, rt::def(&SIG__plan_saying, vec![], self::_plan_saying));
    rt::gset(n::G__correct_date, rt::def(&SIG__correct_date, vec![V::Undef, V::Undef, rt::k(K + 0 /*  */).clone(), rt::k(K + 0 /*  */).clone()], self::_correct_date));
    rt::gset(n::G_CORRECTABLE, rt::b(B::frozenset, &[rt::k(K + 159).clone()], &[])?);
    rt::gset(n::G__a_name_the_store_keeps, rt::def(&SIG__a_name_the_store_keeps, vec![], self::_a_name_the_store_keeps));
    rt::gset(n::G__stated_last, rt::def(&SIG__stated_last, vec![], self::_stated_last));
    rt::gset(n::G_AMOUNT, rt::pattern(rt::k(K + 160), &V::Int(2))?);
    rt::gset(n::G_NUMBER_WORD, rt::pattern(rt::k(K + 161), &V::Int(2))?);
    rt::gset(n::G_MONTHS, rt::b(B::frozenset, &[rt::split(rt::k(K + 162))?], &[])?);
    rt::gset(n::G_MONTH_WORD, rt::pattern(&rt::add(&rt::add(rt::k(K + 163 /* \\b(?: */), &rt::method(rt::k(K + 148 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_MONTHS, "MONTHS")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?)?, rt::k(K + 157 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G_MONTH_ALT, rt::method(rt::k(K + 148 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_MONTHS, "MONTHS")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?);
    rt::gset(n::G_DATE_PHRASE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 164 /* \\b(?:the\\s+)?\\d{1,2}(?:st|nd|rd|th)\\b(?:\\s+of\\s+(?: */), &rt::g_checked(n::G_MONTH_ALT, "MONTH_ALT")?)?, rt::k(K + 165 /* ))?|\\b(?:the\\s+)?\\d{1,2}\\s+(?: */))?, &rt::g_checked(n::G_MONTH_ALT, "MONTH_ALT")?)?, rt::k(K + 166 /* )\\b|\\b(?: */))?, &rt::g_checked(n::G_MONTH_ALT, "MONTH_ALT")?)?, rt::k(K + 167 /* )\\s+(?:the\\s+)?\\d{1,2}(?:st|nd|rd|th)?\\b */))?, &V::Int(2))?);
    rt::gset(n::G_AT_TIME, rt::pattern(&rt::add(rt::k(K + 168 /* \\bat\\s+ */), &rt::g_checked(n::G_AT_TIME_VALUE, "AT_TIME_VALUE")?)?, &V::Int(2))?);
    rt::gset(n::G_DAY_WORD, rt::pattern(&rt::add(&rt::add(rt::k(K + 163 /* \\b(?: */), &rt::method(rt::k(K + 148 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(crate::memory::facts::n::G_DAYS, "DAYS")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?)?, rt::k(K + 157 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G_CURRENCY, rt::pattern(rt::k(K + 169 /* [£$\\u20ac]\\s? */), &V::Int(0))?);
    rt::gset(n::G__plan_told_line, rt::def(&SIG__plan_told_line, vec![V::Undef, V::Undef, V::Undef, rt::k(K + 0 /*  */).clone()], self::_plan_told_line));
    rt::gset(n::G__date_word, rt::def(&SIG__date_word, vec![], self::_date_word));
    rt::gset(n::G__kind_of_value, rt::def(&SIG__kind_of_value, vec![], self::_kind_of_value));
    rt::gset(n::G__swap_in, rt::def(&SIG__swap_in, vec![V::Undef, V::Undef, V::None], self::_swap_in));
    rt::gset(n::G__plan_the_line_named, rt::def(&SIG__plan_the_line_named, vec![], self::_plan_the_line_named));
    rt::gset(n::G__carries, rt::def(&SIG__carries, vec![], self::_carries));
    rt::gset(n::G__fact_naming, rt::def(&SIG__fact_naming, vec![], self::_fact_naming));
    rt::gset(n::G__a_birthday_on_the_last_line, rt::def(&SIG__a_birthday_on_the_last_line, vec![], self::_a_birthday_on_the_last_line));
    rt::gset(n::G__correct_birthday, rt::def(&SIG__correct_birthday, vec![V::Undef, V::Undef, rt::k(K + 0 /*  */).clone()], self::_correct_birthday));
    rt::gset(n::G__a_birthday_for_somebody, rt::def(&SIG__a_birthday_for_somebody, vec![], self::_a_birthday_for_somebody));
    rt::gset(n::G_NO_SUBJECT_OF_ITS_OWN, rt::b(B::frozenset, &[rt::split(rt::k(K + 170))?], &[])?);
    rt::gset(n::G_STILL_THE_SAME_PERSON, rt::b(B::frozenset, &[rt::split(rt::k(K + 171))?], &[])?);
    rt::gset(n::G__the_line_is_about_that_birthday, rt::def(&SIG__the_line_is_about_that_birthday, vec![], self::_the_line_is_about_that_birthday));
    rt::gset(n::G__correct_their_birthday, rt::def(&SIG__correct_their_birthday, vec![V::Undef, V::Undef, V::Undef, rt::k(K + 0 /*  */).clone()], self::_correct_their_birthday));
    rt::gset(n::G__correct_fact, rt::def(&SIG__correct_fact, vec![V::Undef, V::Undef, V::Undef, rt::k(K + 0 /*  */).clone()], self::_correct_fact));
    rt::gset(n::G_ASK_START, rt::pattern(rt::k(K + 172), &V::Int(2))?);
    rt::gset(n::G__keep_unit, rt::def(&SIG__keep_unit, vec![], self::_keep_unit));
    rt::gset(n::G__drop_wrong, rt::def(&SIG__drop_wrong, vec![], self::_drop_wrong));
    rt::gset(n::G_MONTH_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 173))?], &[])?);
    rt::gset(n::G__birthday_words, rt::def(&SIG__birthday_words, vec![], self::_birthday_words));
    rt::gset(n::G__many, rt::def(&SIG__many, vec![], self::_many));
    rt::gset(n::G_ASK_START, rt::pattern(rt::k(K + 174), &V::Int(2))?);
    rt::gset(n::G__asks, rt::def(&SIG__asks, vec![], self::_asks));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
