//! Generated from `bot/memory/relations.py` by tools/py2rs.py.
//!
//! The people and animals in the store: a relation, the group it belongs to, the name they were given,
//! the age they were said to be, and the answer to a question about them.
//!
//! Moved out of `bot/modules/memory_store.py` whole, name by name, with nothing changed but the
//! import lines: the file is over the Hub's 1 MiB limit, which stops every PR in the swarm until it
//! is under it again. The set is closed - these names need nothing from the module they left - and
//! the module imports them back, so no call site and no reply changes.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 363;
const K: u32 = 60663;

/// Where this module keeps its names.
pub mod n {
    pub const G_pick: u32 = 27867;
    pub const G_history: u32 = 27868;
    pub const G_extract: u32 = 27869;
    pub const G_last_bot: u32 = 27870;
    pub const G_others: u32 = 27871;
    pub const G_stem: u32 = 27872;
    pub const G_user: u32 = 27873;
    pub const G_CHILD: u32 = 27874;
    pub const G_CHILD_OF: u32 = 27875;
    pub const G_CHILD_RELATIONS: u32 = 27876;
    pub const G_FAMILY_GROUP: u32 = 27877;
    pub const G_GROUP_OF: u32 = 27878;
    pub const G_HAVE_ANY_WORDS: u32 = 27879;
    pub const G_HER_WORD: u32 = 27880;
    pub const G_PERSON_GROUP: u32 = 27881;
    pub const G_PET_WORDS: u32 = 27882;
    pub const G_PRONOUN_PEOPLE: u32 = 27883;
    pub const G_RELATION_ALIKE: u32 = 27884;
    pub const G__ABOUT_WHO: u32 = 27885;
    pub const G_breeds: u32 = 27886;
    pub const G_normalise: u32 = 27887;
    pub const G_re: u32 = 27888;
    pub const G_CHAT_TAIL: u32 = 27889;
    pub const G__folded: u32 = 27890;
    pub const G__person_from_pronoun: u32 = 27891;
    pub const G__gender_of: u32 = 27892;
    pub const G__pronoun_fits: u32 = 27893;
    pub const G__newest_first: u32 = 27894;
    pub const G_PERSON_AFTER: u32 = 27895;
    pub const G__named_person: u32 = 27896;
    pub const G__a_person_in_the_store: u32 = 27897;
    pub const G_ABOUT_PERSON_ASK: u32 = 27898;
    pub const G_ANOTHER_PERSON: u32 = 27899;
    pub const G__continues_an_about_ask: u32 = 27900;
    pub const G_AGE_ASK: u32 = 27901;
    pub const G_AGE_RULE_WORD: u32 = 27902;
    pub const G_AGE_YOU_SAY: u32 = 27903;
    pub const G_AGE_COPULA: u32 = 27904;
    pub const G_AGE_ADVERB: u32 = 27905;
    pub const G_AGE_DETERMINER: u32 = 27906;
    pub const G_AGE_PERSON_WORD: u32 = 27907;
    pub const G__a_word_the_store_knows: u32 = 27908;
    pub const G__age_is_about_a_person: u32 = 27909;
    pub const G_AGE_AGAIN: u32 = 27910;
    pub const G_NAME_AGAIN: u32 = 27911;
    pub const G_AGE_SAID: u32 = 27912;
    pub const G_THE_KIDS: u32 = 27913;
    pub const G_CHILD_WORD: u32 = 27914;
    pub const G__IRREGULAR_PLURAL: u32 = 27915;
    pub const G_AGE_WORD: u32 = 27916;
    pub const G_AGE_AS_A_CAUSE: u32 = 27917;
    pub const G_GROUP_ASK: u32 = 27918;
    pub const G__tidy_name: u32 = 27919;
    pub const G__same_as_last: u32 = 27920;
    pub const G__animal_family: u32 = 27921;
    pub const G__a: u32 = 27922;
    pub const G_THEIR_NAME: u32 = 27923;
    pub const G_THEIR_AGE: u32 = 27924;
    pub const G_GROUP_WORDS: u32 = 27925;
    pub const G_GROUP_NAME_ASK: u32 = 27926;
    pub const G_THEIR_TASTE_WHAT: u32 = 27927;
    pub const G_THEIR_TASTE_INTO: u32 = 27928;
    pub const G_THEIR_TASTE_NOT: u32 = 27929;
    pub const G_THEIR_TASTE_NOT_INTO: u32 = 27930;
    pub const G_THEIR_TASTE_A_YES_NO: u32 = 27931;
    pub const G__their_taste: u32 = 27932;
    pub const G__same_thing: u32 = 27933;
    pub const G__PLURAL: u32 = 27934;
    pub const G__plural_person: u32 = 27935;
    pub const G__they_like_sentence: u32 = 27936;
    pub const G_THEIR_JOB: u32 = 27937;
    pub const G__their_job: u32 = 27938;
    pub const G__kin_forms: u32 = 27939;
    pub const G__a_kept_person: u32 = 27940;
    pub const G__same_name_however_they_wrote_it: u32 = 27941;
    pub const G__same_name: u32 = 27942;
    pub const G__more_than_one: u32 = 27943;
    pub const G__canon_relation: u32 = 27944;
    pub const G__relations_of: u32 = 27945;
    pub const G__in_the_group: u32 = 27946;
    pub const G__a_list_of_names: u32 = 27947;
    pub const G__mentioned_the_group: u32 = 27948;
    pub const G_HAVE_ANY: u32 = 27949;
    pub const G__whether_they_have: u32 = 27950;
    pub const G__a_list_of_words: u32 = 27951;
    pub const G__more_than_one_word: u32 = 27952;
    pub const G__with_article: u32 = 27953;
    pub const G__a_or_any: u32 = 27954;
    pub const G__a_plural_list: u32 = 27955;
    pub const G_GROUP_NAMES_TYPED: u32 = 27956;
    pub const G__the_group_names_typed: u32 = 27957;
    pub const G_THEY_ARE_NAMED: u32 = 27958;
    pub const G__the_names_a_pronoun_gave: u32 = 27959;
    pub const G__the_names_from: u32 = 27960;
    pub const G_PEOPLE_MANY: u32 = 27961;
    pub const G_SEVERAL_PEOPLE_NAMED: u32 = 27962;
    pub const G_TWO_OF_KIN: u32 = 27963;
    pub const G__the_several_named_before: u32 = 27964;
    pub const G__the_names_tail: u32 = 27965;
    pub const G__the_names_of_them_all: u32 = 27966;
    pub const G__the_names_they_typed: u32 = 27967;
    pub const G__the_names_of_the_group: u32 = 27968;
    pub const G__did_you_mean: u32 = 27969;
    pub const G__relation_reply: u32 = 27970;
    pub const G__pronoun_for: u32 = 27971;
    pub const G__the_group_word: u32 = 27972;
    pub const G__the_group_was_said: u32 = 27973;
    pub const G__ages_reply: u32 = 27974;
    pub const G__THE_YOUNGER_END: u32 = 27975;
    pub const G__THE_OLDER_END: u32 = 27976;
    pub const G__A_PLACE_ASK: u32 = 27977;
    pub const G__THE_PLACE_STANDS_ALONE: u32 = 27978;
    pub const G__the_place_end: u32 = 27979;
    pub const G__the_child_ages_on_file: u32 = 27980;
    pub const G__the_place_word_filed: u32 = 27981;
    pub const G_PET_ASK: u32 = 27982;
    pub const G_BREED_ASK: u32 = 27983;
    pub const G__PET_WORD: u32 = 27984;
    pub const G__pet_ages: u32 = 27985;
    pub const G_the_pronoun_said_with_a_name: u32 = 27986;
    pub const G__pet_age_reply: u32 = 27987;
    pub const G_PLURAL_ANIMAL: u32 = 27988;
    pub const G__pet_named: u32 = 27989;
    pub const G__a_pet_age: u32 = 27990;
    pub const G__pet_ages_sentence: u32 = 27991;
    pub const G__one_age: u32 = 27992;
    pub const G__just_gave_an_age: u32 = 27993;
    pub const G_MANY_OF_THEM: u32 = 27994;
    pub const G_ALREADY_MANY: u32 = 27995;
    pub const G__the_many: u32 = 27996;
    pub const G__ages_sentence: u32 = 27997;
    pub const G__ask_gender: u32 = 27998;
    pub const G__called: u32 = 27999;
    pub const G__every_line: u32 = 28000;
}


/// The line with chat-speak folded to plain words ("whats my name" -> "what is my name"),
/// from the understanding engine when it has read this very line, else read here.
pub fn _folded(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_low = V::Undef;
    let mut v_seen = V::Undef;
    let mut v_folded = V::Undef;
    v_low = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1 = v_text.clone(); if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_low) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_seen = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 2 /* understood */))? } else { V::None };
    if (rt::isa(&v_seen, &[B::dict]) && rt::eq(&rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o2 = rt::get(&v_seen, rt::k(K + 3 /* text */))?; if rt::truthy(&o2) { o2 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?, &v_low)) {
        v_folded = { let o3 = rt::get(&v_seen, rt::k(K + 4 /* norm_text */))?; if rt::truthy(&o3) { o3 } else { rt::k(K + 1 /*  */).clone() } };
        if rt::truthy(&v_folded) {
            return Ok(rt::method(&rt::method(&rt::g(n::G_CHAT_TAIL), "sub", &[rt::k(K + 1 /*  */).clone(), rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::method(&v_folded, "replace", &[rt::k(K + 5 /*  |  */).clone(), rt::k(K + 0 /*   */).clone()], &[])?)?)?], &[])?], &[])?, "strip", &[rt::k(K + 6 /*  ,.;:!? */).clone()], &[])?);
        }
    }
    let r4: Result<(), rt::Exc> = 't4: {
        v_folded = { let o5 = rt::tr!('t4, rt::get(&rt::tr!('t4, crate::understanding::normalize::normalise(&[v_text.clone()])), rt::k(K + 4 /* norm_text */))); if rt::truthy(&o5) { o5 } else { rt::k(K + 1 /*  */).clone() } };
        Ok(())
    };
    if let Err(e4) = r4 {
        {
            v_folded = rt::k(K + 1 /*  */).clone();
        }
    }
    return Ok(rt::method(&rt::method(&rt::g(n::G_CHAT_TAIL), "sub", &[rt::k(K + 1 /*  */).clone(), rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::method(&{ let o6 = v_folded.clone(); if rt::truthy(&o6) { o6 } else { v_low.clone() } }, "replace", &[rt::k(K + 5 /*  |  */).clone(), rt::k(K + 0 /*   */).clone()], &[])?)?)?], &[])?], &[])?, "strip", &[rt::k(K + 6 /*  ,.;:!? */).clone()], &[])?);
}
static SIG__folded: rt::Sig = rt::Sig { name: "_folded", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Who a bare "she"/"he" in this line is: the last person named whose pronoun fits.
///
/// "my mum is coming on sunday" then "she doesnt eat meat" is a fact about the mum, not about
/// nobody: without this the diet is kept against "", and the next "what did i say about my mum"
/// has nothing to find.
pub fn _person_from_pronoun(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_named_here = a[2].clone();
    let mut v_low = V::Undef;
    let mut v_people = V::Undef;
    let mut v_pronoun = V::Undef;
    let mut v_fits = V::Undef;
    let mut v_who = V::Undef;
    v_low = rt::lower(&v_text)?;
    v_people = V::list({ let mut l7: Vec<V> = Vec::new();
    for x8 in rt::iter(&{ let o9 = rt::get(&crate::memory::user(&[v_memory.clone()])?, rt::k(K + 7 /* people */))?; if rt::truthy(&o9) { o9 } else { V::list(vec![]) } })? {
    let v_who = x8;
    if !rt::isa(&v_who, &[B::str]) { continue; }
    l7.push(v_who.clone());
    }
l7 });
    let z10 = V::list({ let mut l11: Vec<V> = Vec::new();
    for x12 in rt::iter(&crate::memory::others(&[v_memory.clone()])?)? {
    let v_entry = x12;
    if !rt::truthy(&rt::get(&v_entry, rt::k(K + 8 /* who */))?) { continue; }
    l11.push(rt::str(&rt::get(&v_entry, rt::k(K + 8 /* who */))?));
    }
l11 });
    rt::iadd(&mut v_people, &z10)?;
    v_people = rt::add(&rt::b(B::list, &[v_named_here.clone()], &[])?, &v_people)?;
    'l14: for x13 in rt::iter(&V::tuple(vec![V::tuple(vec![rt::k(K + 9 /* she|her */).clone(), rt::g(crate::memory::facts::n::G_SHE)]), V::tuple(vec![rt::k(K + 10 /* he|his */).clone(), rt::g(crate::memory::facts::n::G_HE)])]))? {
        let w15 = x13;
        let u15 = rt::unpack(&w15, 2)?;
        v_pronoun = u15[0].clone();
        v_fits = u15[1].clone();
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 11 /* \\b(?: */), &v_pronoun)?, rt::k(K + 12 /* )(?:'s|s)?\\b */))?, v_low.clone()], &[])?) {
            'l17: for x16 in rt::iter(&self::_newest_first(&[v_people.clone(), v_memory.clone()])?)? {
                v_who = x16;
                if (rt::truthy(&rt::method(&v_who, "endswith", &[rt::k(K + 13 /* s */).clone()], &[])?) && !rt::contains(&v_fits, &v_who)?) {
                    continue 'l17;
                }
                if rt::truthy(&self::_pronoun_fits(&[v_who.clone(), v_fits.clone()])?) {
                    return Ok(v_who.clone());
                }
            }
            return Ok(rt::k(K + 1 /*  */).clone());
        }
    }
    v_people = self::_newest_first(&[v_people.clone(), v_memory.clone()])?;
    return Ok(if rt::truthy(&v_people) { rt::index(&v_people, &V::Int(0))? } else { rt::k(K + 1 /*  */).clone() });
}
static SIG__person_from_pronoun: rt::Sig = rt::Sig { name: "_person_from_pronoun", params: &["text", "memory", "named_here"], positional: 3, vararg: false, kwarg: false };

/// The gender a person word carries, or "" when it carries none ("partner", "kid").
pub fn _gender_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_who = a[0].clone();
    let mut v_word = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_part = V::Undef;
    let mut v_roots = V::Undef;
    let mut v_gender = V::Undef;
    let mut v_root = V::Undef;
    v_word = rt::lower(&rt::strip(&rt::str(&{ let o18 = v_who.clone(); if rt::truthy(&o18) { o18 } else { rt::k(K + 1 /*  */).clone() } }))?)?;
    if !rt::truthy(&v_word) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_parts = V::list({ let mut l19: Vec<V> = Vec::new();
    for x20 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 14 /* [-\\s]+ */).clone(), v_word.clone()], &[])?)? {
    let v_part = x20;
    if !rt::truthy(&v_part) { continue; }
    l19.push(v_part.clone());
    }
l19 });
    'l22: for x21 in rt::iter(&rt::add(&V::list(vec![v_word.clone()]), &v_parts)?)? {
        v_part = x21;
        if (rt::contains(&rt::g(crate::memory::facts::n::G_SHE), &v_part)? && rt::contains(&rt::g(crate::memory::facts::n::G_HE), &v_part)?) {
            return Ok(rt::k(K + 1 /*  */).clone());
        }
        if rt::contains(&rt::g(crate::memory::facts::n::G_SHE), &v_part)? {
            return Ok(rt::k(K + 15 /* she */).clone());
        }
        if rt::contains(&rt::g(crate::memory::facts::n::G_HE), &v_part)? {
            return Ok(rt::k(K + 16 /* he */).clone());
        }
    }
    'l24: for x23 in rt::iter(&V::tuple(vec![V::tuple(vec![rt::g(crate::memory::facts::n::G_SHE), rt::k(K + 15 /* she */).clone()]), V::tuple(vec![rt::g(crate::memory::facts::n::G_HE), rt::k(K + 16 /* he */).clone()])]))? {
        let w25 = x23;
        let u25 = rt::unpack(&w25, 2)?;
        v_roots = u25[0].clone();
        v_gender = u25[1].clone();
        'l29: for x26 in rt::iter(&rt::b(B::sorted, &[rt::generator({ let mut l27: Vec<V> = Vec::new();
        for x28 in rt::iter(&v_roots)? {
        let v_root = x28;
        if !rt::gt(&V::int(rt::len(&v_root)?), &V::Int(2))? { continue; }
        l27.push(v_root.clone());
        }
l27 })], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
            v_root = x26;
            if rt::truthy(&rt::method(&v_word, "endswith", &[v_root.clone()], &[])?) {
                return Ok(v_gender.clone());
            }
        }
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__gender_of: rt::Sig = rt::Sig { name: "_gender_of", params: &["who"], positional: 1, vararg: false, kwarg: false };

/// Whether a pronoun of that gender can point at this person.
///
/// A word that says no gender either way ("partner", "kid") can be either, so it is reachable by
/// both pronouns; a word that names one gender is only that one, whether the whole word names it
/// ("mum") or only its ending does ("stepmum", "granddad").
pub fn _pronoun_fits(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_who = a[0].clone();
    let mut v_fits = a[1].clone();
    let mut v_gender = V::Undef;
    v_who = rt::lower(&rt::strip(&rt::str(&{ let o30 = v_who.clone(); if rt::truthy(&o30) { o30 } else { rt::k(K + 1 /*  */).clone() } }))?)?;
    if rt::contains(&v_fits, &v_who)? {
        return Ok(V::Bool(true));
    }
    v_gender = self::_gender_of(&[v_who.clone()])?;
    if !rt::truthy(&v_gender) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::is(&if rt::eq_str(&v_gender, "she") { rt::g(crate::memory::facts::n::G_SHE) } else { rt::g(crate::memory::facts::n::G_HE) }, &v_fits)));
}
static SIG__pronoun_fits: rt::Sig = rt::Sig { name: "_pronoun_fits", params: &["who", "fits"], positional: 2, vararg: false, kwarg: false };

/// The people, the one named last in the chat first, each kept once.
///
/// "my son is allergic to nuts" / "my wife is vegetarian" / "my husband is diabetic" makes
/// three people, and a bare "he" in the next line is about the husband. The list is not in
/// that order on its own: the people the store keeps a fact for are added after the list of
/// names, so a stale "son" sat after a fresh "husband" and "is he allergic to anything" was
/// answered from the son. The order of the facts is the order they were said in, so the newest
/// mention of each person comes first; a person named twice takes their newest place.
pub fn _newest_first(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_people = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_order = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_text = V::Undef;
    let mut v_who = V::Undef;
    v_order = V::list(vec![]);
    'l33: for x31 in rt::iter(&rt::b(B::reversed, &[{ let o32 = rt::get(&v_memory, rt::k(K + 18 /* facts_log */))?; if rt::truthy(&o32) { o32 } else { rt::k(K + 17).clone() } }], &[])?)? {
        v_entry = x31;
        if !rt::isa(&v_entry, &[B::dict]) {
            continue 'l33;
        }
        v_text = rt::lower(&rt::str(&{ let o34 = rt::get(&v_entry, rt::k(K + 3 /* text */))?; if rt::truthy(&o34) { o34 } else { rt::k(K + 1 /*  */).clone() } }))?;
        'l36: for x35 in rt::iter(&v_people)? {
            v_who = x35;
            if (rt::truthy(&v_who) && !rt::contains(&v_order, &v_who)? && rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 19 /* \\b */), &rt::b(B::re_escape, &[v_who.clone()], &[])?)?, rt::k(K + 20 /* s?\\b */))?, v_text.clone()], &[])?)) {
                let _ = rt::method(&v_order, "append", &[v_who.clone()], &[])?;
            }
        }
    }
    'l38: for x37 in rt::iter(&rt::b(B::reversed, &[v_people.clone()], &[])?)? {
        v_who = x37;
        if (rt::truthy(&v_who) && !rt::contains(&v_order, &v_who)?) {
            let _ = rt::method(&v_order, "append", &[v_who.clone()], &[])?;
        }
    }
    return Ok(v_order.clone());
}
static SIG__newest_first: rt::Sig = rt::Sig { name: "_newest_first", params: &["people", "memory"], positional: 2, vararg: false, kwarg: false };

/// The relation a line names as a person, or "" when it names their thing.
///
/// A wrong answer is worse than the shrug it replaces, so "how old is my sons school" and "how
/// old is my mums car" name nobody: the possessive takes the word away from the person.
///
/// The family words people use are wider than the ones the store's oldest list names - a stepson
/// and a grandson are their own people - so every word the store can file is a word an ask can
/// name. One of those wider words only counts when the chat was told about that person: with the
/// store empty, "how old are my grandparents" is not "you haven't told me how old your grandparent
/// is", because the line gave the ages itself and the plural is a group the store does not keep.
pub fn _named_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_low = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_chained = V::Undef;
    let mut v_relation = V::Undef;
    let mut v_found = V::Undef;
    let mut v_name = V::Undef;
    v_chained = crate::memory::facts::a_chained_person(&[v_low.clone()])?;
    if rt::truthy(&v_chained) {
        return Ok(crate::memory::facts::a_person_word(&[v_chained.clone()])?);
    }
    'l40: for x39 in rt::iter(&rt::add(&rt::g(crate::memory::facts::n::G_KIN_WORDS), &rt::g(crate::memory::facts::n::G_ALONE_PERSON))?)? {
        v_relation = x39;
        'l42: for x41 in rt::iter(&rt::b(B::re_finditer, &[rt::add(&rt::add(rt::k(K + 19 /* \\b */), &v_relation)?, rt::k(K + 21 /* (?:\\s+in\\s+laws?)?(?:'s|s)?\\b */))?, v_low.clone(), V::Int(2)], &[])?)? {
            v_found = x41;
            if !rt::truthy(&rt::method(&rt::g(n::G_PERSON_AFTER), "match", &[rt::slice(&v_low, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?], &[])?) {
                continue 'l42;
            }
            if (!rt::is_none(&v_memory) && !rt::contains(&rt::g(crate::memory::facts::n::G_RELATIONS), &v_relation)? && !rt::truthy(&self::_a_person_in_the_store(&[v_memory.clone(), v_relation.clone()])?)) {
                continue 'l42;
            }
            v_name = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::method(&v_found, "group", &[V::Int(0)], &[])?)?, "replace", &[rt::k(K + 22 /* 's */).clone(), rt::k(K + 1 /*  */).clone()], &[])?)?], &[])?;
            v_name = rt::b(B::re_sub, &[rt::k(K + 23 /* \\bin laws$ */).clone(), rt::k(K + 24 /* in law */).clone(), v_name.clone()], &[])?;
            v_name = if !rt::truthy(&rt::method(&v_name, "endswith", &[rt::k(K + 25 /* law */).clone()], &[])?) { rt::b(B::re_sub, &[rt::k(K + 26 /* s$ */).clone(), rt::k(K + 1 /*  */).clone(), v_name.clone()], &[])? } else { v_name.clone() };
            return Ok(if rt::eq(&v_name, &v_relation) { v_relation.clone() } else { v_name.clone() });
        }
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__named_person: rt::Sig = rt::Sig { name: "_named_person", params: &["low", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the chat was ever told about this person, by the word the line used.
pub fn _a_person_in_the_store(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_who = a[1].clone();
    let mut v_entry = V::Undef;
    v_who = rt::lower(&rt::str(&{ let o43 = v_who.clone(); if rt::truthy(&o43) { o43 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if !rt::truthy(&v_who) {
        return Ok(V::Bool(false));
    }
    'l45: for x44 in rt::iter(&crate::memory::others(&[v_memory.clone()])?)? {
        v_entry = x44;
        if rt::eq(&rt::lower(&rt::str(&{ let o46 = rt::get(&v_entry, rt::k(K + 8 /* who */))?; if rt::truthy(&o46) { o46 } else { rt::k(K + 1 /*  */).clone() } }))?, &v_who) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(rt::contains(&V::list({ let mut l47: Vec<V> = Vec::new();
    for x48 in rt::iter(&{ let o49 = rt::get(&crate::memory::user(&[v_memory.clone()])?, rt::k(K + 7 /* people */))?; if rt::truthy(&o49) { o49 } else { V::list(vec![]) } })? {
    let v_person = x48;
    l47.push(rt::lower(&rt::str(&v_person))?);
    }
l47 }), &v_who)?));
}
static SIG__a_person_in_the_store: rt::Sig = rt::Sig { name: "_a_person_in_the_store", params: &["memory", "who"], positional: 2, vararg: false, kwarg: false };

/// True when the line is another person named after an ask about a person.
///
/// The ask of the turn before is the one being continued, so "and my dad" reads as "what do you
/// know about my dad" and not as the age question the figure in the earlier line suggests.
pub fn _continues_an_about_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_low = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_users = V::Undef;
    let mut v_here = V::Undef;
    v_line = rt::strip(&rt::str(&{ let o50 = v_low.clone(); if rt::truthy(&o50) { o50 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if (!rt::truthy(&rt::method(&rt::g(n::G_ANOTHER_PERSON), "match", &[v_line.clone()], &[])?) || !rt::truthy(&self::_named_person(&[v_line.clone(), V::None])?)) {
        return Ok(V::Bool(false));
    }
    v_users = V::list({ let mut l51: Vec<V> = Vec::new();
    for x52 in rt::iter(&self::_every_line(&[v_memory.clone()])?)? {
    let v_turn = x52;
    if !rt::truthy(&rt::get(&v_turn, rt::k(K + 27 /* user */))?) { continue; }
    l51.push(rt::str(&{ let o53 = rt::get(&v_turn, rt::k(K + 27 /* user */))?; if rt::truthy(&o53) { o53 } else { rt::k(K + 1 /*  */).clone() } }));
    }
l51 });
    v_here = rt::lower(&v_line)?;
    'l54: loop {
        if !(rt::truthy(&v_users) && rt::eq(&rt::lower(&rt::strip(&rt::index(&v_users, &V::Int(-1))?)?)?, &v_here)) { break 'l54; }
        let _ = rt::method(&v_users, "pop", &[], &[])?;
    }
    return Ok(V::Bool((rt::truthy(&v_users) && rt::truthy(&rt::method(&rt::g(n::G_ABOUT_PERSON_ASK), "search", &[rt::lower(&rt::index(&v_users, &V::Int(-1))?)?], &[])?))));
}
static SIG__continues_an_about_ask: rt::Sig = rt::Sig { name: "_continues_an_about_ask", params: &["memory", "low"], positional: 2, vararg: false, kwarg: false };

/// Whether the word is the name of a person or an animal this chat was told about.
pub fn _a_word_the_store_knows(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_word = a[1].clone();
    let mut v_entry = V::Undef;
    let mut v_pet = V::Undef;
    v_word = rt::lower(&rt::str(&{ let o55 = v_word.clone(); if rt::truthy(&o55) { o55 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if !rt::truthy(&v_word) {
        return Ok(V::Bool(false));
    }
    'l57: for x56 in rt::iter(&crate::memory::others(&[v_memory.clone()])?)? {
        v_entry = x56;
        if rt::contains(&V::tuple(vec![rt::lower(&rt::str(&{ let o58 = rt::get(&v_entry, rt::k(K + 28 /* name */))?; if rt::truthy(&o58) { o58 } else { rt::k(K + 1 /*  */).clone() } }))?, rt::lower(&rt::str(&{ let o59 = rt::get(&v_entry, rt::k(K + 8 /* who */))?; if rt::truthy(&o59) { o59 } else { rt::k(K + 1 /*  */).clone() } }))?]), &v_word)? {
            return Ok(V::Bool(true));
        }
    }
    'l62: for x60 in rt::iter(&{ let o61 = rt::get(&crate::memory::user(&[v_memory.clone()])?, rt::k(K + 29 /* pets */))?; if rt::truthy(&o61) { o61 } else { V::list(vec![]) } })? {
        v_pet = x60;
        if (rt::isa(&v_pet, &[B::dict]) && rt::eq(&rt::lower(&rt::str(&{ let o63 = rt::get(&v_pet, rt::k(K + 28 /* name */))?; if rt::truthy(&o63) { o63 } else { rt::k(K + 1 /*  */).clone() } }))?, &v_word)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(rt::contains(&V::list({ let mut l64: Vec<V> = Vec::new();
    for x65 in rt::iter(&{ let o66 = rt::get(&crate::memory::user(&[v_memory.clone()])?, rt::k(K + 7 /* people */))?; if rt::truthy(&o66) { o66 } else { V::list(vec![]) } })? {
    let v_person = x65;
    l64.push(rt::lower(&rt::str(&v_person))?);
    }
l64 }), &v_word)?));
}
static SIG__a_word_the_store_knows: rt::Sig = rt::Sig { name: "_a_word_the_store_knows", params: &["memory", "word"], positional: 2, vararg: false, kwarg: false };

/// Whether an age ask is about somebody in the chat rather than about the world.
///
/// A rule ask names children or a relation too - "what age do kids stop napping", "how old should
/// a kitten be to leave its mum" - but the age belongs to the rule or to the animal, and the
/// store has nothing to recall about it. The person has to be what the ask asks, so the answer is
/// left to the modules that know the world; the store's own recall asks are untouched.
pub fn _age_is_about_a_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_low = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_ask = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_adverb = V::Undef;
    let mut v_rule = V::Undef;
    let mut v_copula = V::Undef;
    let mut v_determiner = V::Undef;
    let mut v_word = V::Undef;
    let mut v_subject = V::Undef;
    if rt::truthy(&rt::index(&self::_the_place_end(&[v_low.clone()])?, &V::Int(1))?) {
        return Ok(V::Bool(true));
    }
    v_ask = rt::method(&rt::g(n::G_AGE_ASK), "search", &[v_low.clone()], &[])?;
    if !rt::truthy(&v_ask) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&crate::memory::facts::a_chained_person(&[v_low.clone()])?) {
        return Ok(V::Bool(true));
    }
    v_rest = rt::strip(&rt::slice(&v_low, &rt::method(&v_ask, "end", &[], &[])?, &V::None, &V::None)?)?;
    'l67: loop {
        v_adverb = rt::method(&rt::g(n::G_AGE_ADVERB), "match", &[v_rest.clone()], &[])?;
        if !rt::truthy(&v_adverb) {
            break 'l67;
        }
        v_rest = rt::strip(&rt::slice(&v_rest, &rt::method(&v_adverb, "end", &[], &[])?, &V::None, &V::None)?)?;
    }
    v_rule = rt::method(&rt::g(n::G_AGE_RULE_WORD), "match", &[v_rest.clone()], &[])?;
    if rt::truthy(&v_rule) {
        if !rt::truthy(&rt::method(&rt::g(n::G_AGE_YOU_SAY), "match", &[rt::strip(&rt::slice(&v_rest, &rt::method(&v_rule, "end", &[], &[])?, &V::None, &V::None)?)?], &[])?) {
            return Ok(V::Bool(false));
        }
        v_rest = rt::strip(&rt::slice(&v_rest, &rt::method(&v_rule, "end", &[], &[])?, &V::None, &V::None)?)?;
    }
    v_copula = rt::method(&rt::g(n::G_AGE_COPULA), "match", &[v_rest.clone()], &[])?;
    if rt::truthy(&v_copula) {
        v_rest = rt::strip(&rt::slice(&v_rest, &rt::method(&v_copula, "end", &[], &[])?, &V::None, &V::None)?)?;
    }
    v_determiner = rt::method(&rt::g(n::G_AGE_DETERMINER), "match", &[v_rest.clone()], &[])?;
    if rt::truthy(&v_determiner) {
        if rt::contains(rt::k(K + 30), &rt::lower(&rt::method(&v_determiner, "group", &[V::Int(0)], &[])?)?)? {
            return Ok(V::Bool(false));
        }
        v_rest = rt::strip(&rt::slice(&v_rest, &rt::method(&v_determiner, "end", &[], &[])?, &V::None, &V::None)?)?;
    }
    v_word = rt::b(B::re_match, &[rt::k(K + 31 /* [a-z']+ */).clone(), v_rest.clone(), V::Int(2)], &[])?;
    if !rt::truthy(&v_word) {
        return Ok(V::Bool(false));
    }
    v_subject = rt::method(&v_word, "group", &[V::Int(0)], &[])?;
    if (rt::truthy(&rt::method(&rt::g(n::G_AGE_PERSON_WORD), "match", &[v_subject.clone()], &[])?) || rt::contains(&rt::g(crate::memory::facts::n::G_KIN_WORDS), &rt::lower(&v_subject)?)?) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__PET_WORD), "fullmatch", &[v_subject.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__PET_WORD), "fullmatch", &[rt::method(&v_subject, "rstrip", &[rt::k(K + 13 /* s */).clone()], &[])?], &[])?)) {
        return Ok(V::Bool(true));
    }
    return Ok(self::_a_word_the_store_knows(&[v_memory.clone(), v_subject.clone()])?);
}
static SIG__age_is_about_a_person: rt::Sig = rt::Sig { name: "_age_is_about_a_person", params: &["low", "memory"], positional: 2, vararg: false, kwarg: false };

/// "rufus" is the name they mean, and a name reads "Rufus" at the start of a sentence.
pub fn _tidy_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    v_value = rt::method(&rt::str(&{ let o68 = v_value.clone(); if rt::truthy(&o68) { o68 } else { rt::k(K + 1 /*  */).clone() } }), "strip", &[rt::k(K + 32 /*  .,!?;: */).clone()], &[])?;
    return Ok(if (rt::truthy(&v_value) && rt::truthy(&rt::method(&rt::slice(&v_value, &V::None, &V::Int(1), &V::None)?, "islower", &[], &[])?)) { rt::add(&rt::method(&rt::slice(&v_value, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_value, &V::Int(1), &V::None, &V::None)?)? } else { v_value.clone() });
}
static SIG__tidy_name: rt::Sig = rt::Sig { name: "_tidy_name", params: &["value"], positional: 1, vararg: false, kwarg: false };

/// True when this exact sentence was the bot's line in the turn just before.
pub fn _same_as_last(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    v_turns = { let o69 = rt::get(&v_memory, rt::k(K + 33 /* turns */))?; if rt::truthy(&o69) { o69 } else { V::list(vec![]) } };
    'l73: for x70 in rt::iter(&rt::b(B::reversed, &[V::list({ let mut l71: Vec<V> = Vec::new();
    for x72 in rt::iter(&v_turns)? {
    let v_turn = x72;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l71.push(v_turn.clone());
    }
l71 })], &[])?)? {
        v_turn = x70;
        v_said = rt::get(&v_turn, rt::k(K + 34 /* bot */))?;
        if (rt::isa(&v_said, &[B::str]) && rt::truthy(&rt::strip(&v_said)?)) {
            return Ok(V::Bool(rt::eq(&rt::strip(&v_said)?, &rt::strip(&rt::str(&v_reply))?)));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__same_as_last: rt::Sig = rt::Sig { name: "_same_as_last", params: &["reply", "memory"], positional: 2, vararg: false, kwarg: false };

/// The animal a pet word belongs to: a puppy is a dog, a kitten is a cat.
pub fn _animal_family(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_animal = a[0].clone();
    let mut v_word = V::Undef;
    v_word = rt::lower(&rt::str(&{ let o74 = v_animal.clone(); if rt::truthy(&o74) { o74 } else { rt::k(K + 1 /*  */).clone() } }))?;
    return Ok(rt::method(&{ let mut d75 = rt::Dict::default();
rt::dict_put(&mut d75, rt::k(K + 35 /* puppy */).clone(), rt::k(K + 36 /* dog */).clone())?;
rt::dict_put(&mut d75, rt::k(K + 36 /* dog */).clone(), rt::k(K + 36 /* dog */).clone())?;
rt::dict_put(&mut d75, rt::k(K + 37 /* kitten */).clone(), rt::k(K + 38 /* cat */).clone())?;
rt::dict_put(&mut d75, rt::k(K + 38 /* cat */).clone(), rt::k(K + 38 /* cat */).clone())?;
rt::dict_put(&mut d75, rt::k(K + 39 /* bunny */).clone(), rt::k(K + 40 /* rabbit */).clone())?;
rt::dict_put(&mut d75, rt::k(K + 40 /* rabbit */).clone(), rt::k(K + 40 /* rabbit */).clone())?;
rt::dict_put(&mut d75, rt::k(K + 41 /* goldfish */).clone(), rt::k(K + 42 /* fish */).clone())?;
rt::dict_put(&mut d75, rt::k(K + 42 /* fish */).clone(), rt::k(K + 42 /* fish */).clone())?;
rt::dict_put(&mut d75, rt::k(K + 43 /* pony */).clone(), rt::k(K + 44 /* horse */).clone())?;
rt::dict_put(&mut d75, rt::k(K + 44 /* horse */).clone(), rt::k(K + 44 /* horse */).clone())?;
rt::dict_put(&mut d75, rt::k(K + 45 /* bird */).clone(), rt::k(K + 46 /* parrot */).clone())?;
rt::dict_put(&mut d75, rt::k(K + 46 /* parrot */).clone(), rt::k(K + 46 /* parrot */).clone())?;
V::dict(d75) }, "get", &[v_word.clone(), v_word.clone()], &[])?);
}
static SIG__animal_family: rt::Sig = rt::Sig { name: "_animal_family", params: &["animal"], positional: 1, vararg: false, kwarg: false };

pub fn _a(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    return Ok(rt::add(&if rt::contains(rt::k(K + 47 /* aeiou */), &rt::lower(&rt::slice(&v_word, &V::None, &V::Int(1), &V::None)?)?)? { rt::k(K + 48 /* an  */).clone() } else { rt::k(K + 49 /* a  */).clone() }, &v_word)?);
}
static SIG__a: rt::Sig = rt::Sig { name: "_a", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// What a person the chat knows likes, said back for an ask about it.
///
/// Only a fact the store holds is answered, the same rule as a name or an age, and only for a
/// person it can name: "what does she like" with nobody pointed at stays free for whoever can
/// answer it. The verb comes from the ask when the ask has one ("does my mum like gardening")
/// and from the fact when it does not ("what does my mum like").
pub fn _their_taste(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_low = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_how = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_match = V::Undef;
    let mut v_who = V::Undef;
    let mut v_pronoun = V::Undef;
    let mut v_known = V::Undef;
    let mut v_fits = V::Undef;
    let mut v_likes = V::Undef;
    let mut v_dislikes = V::Undef;
    let mut v_item = V::Undef;
    v_said = V::None;
    v_how = rt::k(K + 1 /*  */).clone();
    v_thing = rt::k(K + 1 /*  */).clone();
    'l77: for x76 in rt::iter(&V::tuple(vec![rt::g(n::G_THEIR_TASTE_A_YES_NO), rt::g(n::G_THEIR_TASTE_WHAT), rt::g(n::G_THEIR_TASTE_INTO)]))? {
        v_pattern = x76;
        v_match = rt::method(&v_pattern, "search", &[v_low.clone()], &[])?;
        if rt::truthy(&v_match) {
            v_said = v_match.clone();
            break 'l77;
        }
    }
    if rt::is_none(&v_said) {
        'l79: for x78 in rt::iter(&V::tuple(vec![rt::g(n::G_THEIR_TASTE_NOT), rt::g(n::G_THEIR_TASTE_NOT_INTO)]))? {
            v_pattern = x78;
            v_match = rt::method(&v_pattern, "search", &[v_low.clone()], &[])?;
            if rt::truthy(&v_match) {
                v_said = v_match.clone();
                v_how = rt::k(K + 50 /* not like */).clone();
                break 'l79;
            }
        }
    }
    if rt::is_none(&v_said) {
        return Ok(V::None);
    }
    v_how = { let o81 = v_how.clone(); if rt::truthy(&o81) { o81 } else { rt::lower(&{ let o80 = rt::get(&rt::method(&v_said, "groupdict", &[], &[])?, rt::k(K + 51 /* how */))?; if rt::truthy(&o80) { o80 } else { rt::k(K + 1 /*  */).clone() } })? } };
    v_thing = rt::lower(&rt::strip(&{ let o82 = rt::get(&rt::method(&v_said, "groupdict", &[], &[])?, rt::k(K + 52 /* thing */))?; if rt::truthy(&o82) { o82 } else { rt::k(K + 1 /*  */).clone() } })?)?;
    v_who = rt::lower(&{ let o83 = rt::get(&rt::method(&v_said, "groupdict", &[], &[])?, rt::k(K + 8 /* who */))?; if rt::truthy(&o83) { o83 } else { rt::k(K + 1 /*  */).clone() } })?;
    v_pronoun = rt::lower(&{ let o84 = rt::get(&rt::method(&v_said, "groupdict", &[], &[])?, rt::k(K + 53 /* pronoun */))?; if rt::truthy(&o84) { o84 } else { rt::k(K + 1 /*  */).clone() } })?;
    v_known = V::None;
    if rt::truthy(&v_who) {
        v_known = 'n85: {         for x86 in rt::iter(&crate::memory::others(&[v_memory.clone()])?)? {
        let v_entry = x86;
        if !rt::eq(&rt::lower(&{ let o87 = rt::get(&v_entry, rt::k(K + 8 /* who */))?; if rt::truthy(&o87) { o87 } else { rt::k(K + 1 /*  */).clone() } })?, &v_who) { continue; }
        break 'n85 v_entry.clone();
        }
V::None };
    } else {
        if rt::truthy(&v_pronoun) {
            v_fits = if rt::contains(rt::k(K + 54), &v_pronoun)? { rt::g(crate::memory::facts::n::G_SHE) } else { rt::g(crate::memory::facts::n::G_HE) };
            v_known = 'n88: {             for x89 in rt::iter(&rt::b(B::reversed, &[crate::memory::others(&[v_memory.clone()])?], &[])?)? {
            let v_entry = x89;
            if !(rt::contains(&v_fits, &rt::lower(&{ let o90 = rt::get(&v_entry, rt::k(K + 8 /* who */))?; if rt::truthy(&o90) { o90 } else { rt::k(K + 1 /*  */).clone() } })?)? && (rt::truthy(&rt::get(&v_entry, rt::k(K + 55 /* likes */))?) || rt::truthy(&rt::get(&v_entry, rt::k(K + 56 /* dislikes */))?))) { continue; }
            break 'n88 v_entry.clone();
            }
V::None };
            if !rt::is_none(&v_known) {
                v_who = rt::lower(&{ let o91 = rt::get(&v_known, rt::k(K + 8 /* who */))?; if rt::truthy(&o91) { o91 } else { rt::k(K + 1 /*  */).clone() } })?;
            }
        }
    }
    if rt::is_none(&v_known) {
        return Ok(V::None);
    }
    v_likes = V::list({ let mut l92: Vec<V> = Vec::new();
    for x93 in rt::iter(&{ let o94 = rt::get(&v_known, rt::k(K + 55 /* likes */))?; if rt::truthy(&o94) { o94 } else { V::list(vec![]) } })? {
    let v_item = x93;
    if !rt::truthy(&rt::strip(&rt::str(&v_item))?) { continue; }
    l92.push(rt::str(&v_item));
    }
l92 });
    v_dislikes = V::list({ let mut l95: Vec<V> = Vec::new();
    for x96 in rt::iter(&{ let o97 = rt::get(&v_known, rt::k(K + 56 /* dislikes */))?; if rt::truthy(&o97) { o97 } else { V::list(vec![]) } })? {
    let v_item = x96;
    if !rt::truthy(&rt::strip(&rt::str(&v_item))?) { continue; }
    l95.push(rt::str(&v_item));
    }
l95 });
    if rt::truthy(&v_thing) {
        'l99: for x98 in rt::iter(&v_likes)? {
            v_item = x98;
            if rt::truthy(&self::_same_thing(&[v_item.clone(), v_thing.clone()])?) {
                return Ok(self::_they_like_sentence(&[v_who.clone(), V::list(vec![v_item.clone()]), rt::k(K + 57 /* yes */).clone(), v_pronoun.clone()])?);
            }
        }
        'l101: for x100 in rt::iter(&v_dislikes)? {
            v_item = x100;
            if rt::truthy(&self::_same_thing(&[v_item.clone(), v_thing.clone()])?) {
                return Ok(self::_they_like_sentence(&[v_who.clone(), V::list(vec![v_item.clone()]), rt::k(K + 58 /* no */).clone(), v_pronoun.clone()])?);
            }
        }
        return Ok(V::None);
    }
    if rt::contains(rt::k(K + 59), &v_how)? {
        if !rt::truthy(&v_dislikes) {
            if rt::truthy(&v_likes) {
                v_said = self::_they_like_sentence(&[v_who.clone(), v_likes.clone(), rt::k(K + 57 /* yes */).clone(), v_pronoun.clone()])?;
                return Ok(rt::add(&rt::add(rt::k(K + 60 /* Nothing now —  */), &rt::lower(&rt::slice(&v_said, &V::None, &V::Int(1), &V::None)?)?)?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?);
            }
            return Ok(rt::add(&rt::add(rt::k(K + 61 /* You haven't told me what your  */), &v_who)?, rt::k(K + 62 /*  doesn't like yet. */))?);
        }
        return Ok(self::_they_like_sentence(&[v_who.clone(), v_dislikes.clone(), rt::k(K + 58 /* no */).clone(), v_pronoun.clone()])?);
    }
    if !rt::truthy(&v_likes) {
        return Ok(rt::add(&rt::add(rt::k(K + 61 /* You haven't told me what your  */), &v_who)?, rt::k(K + 63 /*  likes yet. */))?);
    }
    return Ok(self::_they_like_sentence(&[v_who.clone(), v_likes.clone(), rt::k(K + 57 /* yes */).clone(), v_pronoun.clone()])?);
}
static SIG__their_taste: rt::Sig = rt::Sig { name: "_their_taste", params: &["memory", "low"], positional: 2, vararg: false, kwarg: false };

/// Whether two ways of naming a taste are the same thing ("cooking", "cook").
pub fn _same_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_one = a[0].clone();
    let mut v_other = a[1].clone();
    v_one = rt::strip(&rt::lower(&rt::str(&{ let o102 = v_one.clone(); if rt::truthy(&o102) { o102 } else { rt::k(K + 1 /*  */).clone() } }))?)?;
    v_other = rt::strip(&rt::lower(&rt::str(&{ let o103 = v_other.clone(); if rt::truthy(&o103) { o103 } else { rt::k(K + 1 /*  */).clone() } }))?)?;
    if (!rt::truthy(&v_one) || !rt::truthy(&v_other)) {
        return Ok(V::Bool(false));
    }
    if rt::eq(&v_one, &v_other) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::eq(&crate::memory::topics::stem(&[rt::index(&rt::split(&v_one)?, &V::Int(-1))?])?, &crate::memory::topics::stem(&[rt::index(&rt::split(&v_other)?, &V::Int(-1))?])?)));
}
static SIG__same_thing: rt::Sig = rt::Sig { name: "_same_thing", params: &["one", "other"], positional: 2, vararg: false, kwarg: false };

pub fn _plural_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_who = a[0].clone();
    v_who = rt::lower(&rt::str(&{ let o104 = v_who.clone(); if rt::truthy(&o104) { o104 } else { rt::k(K + 1 /*  */).clone() } }))?;
    return Ok({ let o106 = V::Bool(rt::contains(&rt::g(n::G__PLURAL), &v_who)?); if rt::truthy(&o106) { o106 } else { { let o105 = rt::method(&v_who, "endswith", &[rt::k(K + 13 /* s */).clone()], &[])?; if !rt::truthy(&o105) { o105 } else { V::Bool(!rt::contains(rt::k(K + 64), &v_who)?) } } } });
}
static SIG__plural_person: rt::Sig = rt::Sig { name: "_plural_person", params: &["who"], positional: 1, vararg: false, kwarg: false };

/// What they like, said back short: "Your sister loves cooking." / "Your son doesn't like
/// mushrooms." The person comes first when the store can name them, and the pronoun they used
/// when it cannot.
pub fn _they_like_sentence(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_who = a[0].clone();
    let mut v_things = a[1].clone();
    let mut v_how = a[2].clone();
    let mut v_pronoun = a[3].clone();
    let mut v_listed = V::Undef;
    let mut v_head = V::Undef;
    let mut v_some = V::Undef;
    v_listed = rt::method(rt::k(K + 65 /*  and  */), "join", &[rt::slice(&v_things, &V::None, &V::Int(2), &V::None)?], &[])?;
    if rt::truthy(&v_who) {
        v_head = rt::add(&rt::add(rt::k(K + 66 /* Your  */), &v_who)?, rt::k(K + 0 /*   */))?;
        v_some = self::_plural_person(&[v_who.clone()])?;
    } else {
        v_head = if rt::eq_str(&v_pronoun, "they") { rt::k(K + 68 /* They  */).clone() } else { if rt::eq_str(&v_pronoun, "she") { rt::k(K + 69 /* She  */).clone() } else { rt::k(K + 70 /* He  */).clone() } };
        v_some = V::Bool(rt::eq_str(&v_pronoun, "they"));
    }
    if rt::eq_str(&v_how, "no") {
        return Ok(rt::add(&rt::add(&rt::add(&v_head, &if rt::truthy(&v_some) { rt::k(K + 71 /* don't like  */).clone() } else { rt::k(K + 72 /* doesn't like  */).clone() })?, &v_listed)?, rt::k(K + 73 /* . */))?);
    }
    return Ok(rt::add(&rt::add(&rt::add(&v_head, &if rt::truthy(&v_some) { rt::k(K + 74 /* love  */).clone() } else { rt::k(K + 75 /* loves  */).clone() })?, &v_listed)?, rt::k(K + 73 /* . */))?);
}
static SIG__they_like_sentence: rt::Sig = rt::Sig { name: "_they_like_sentence", params: &["who", "things", "how", "pronoun"], positional: 4, vararg: false, kwarg: false };

/// What a person the chat knows does, said back for an ask about it.
///
/// Only a role the store holds is answered, the same rule as a name or an age: "what does my
/// sister do" with nothing kept about a sister stays free for whoever can answer it. The
/// person is the one the ask names, or the one a pronoun points at.
pub fn _their_job(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_low = a[1].clone();
    let mut v_match = V::Undef;
    let mut v_groups = V::Undef;
    let mut v_who = V::Undef;
    let mut v_pronoun = V::Undef;
    let mut v_known = V::Undef;
    let mut v_fits = V::Undef;
    let mut v_who_kept = V::Undef;
    let mut v_job = V::Undef;
    v_match = rt::method(&rt::g(n::G_THEIR_JOB), "search", &[v_low.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_groups = rt::method(&v_match, "groupdict", &[], &[])?;
    v_who = rt::lower(&{ let o109 = rt::get(&v_groups, rt::k(K + 8 /* who */))?; if rt::truthy(&o109) { o109 } else { { let o108 = rt::get(&v_groups, rt::k(K + 77 /* who2 */))?; if rt::truthy(&o108) { o108 } else { { let o107 = rt::get(&v_groups, rt::k(K + 76 /* who3 */))?; if rt::truthy(&o107) { o107 } else { rt::k(K + 1 /*  */).clone() } } } } } })?;
    v_pronoun = rt::lower(&{ let o112 = rt::get(&v_groups, rt::k(K + 53 /* pronoun */))?; if rt::truthy(&o112) { o112 } else { { let o111 = rt::get(&v_groups, rt::k(K + 79 /* pronoun2 */))?; if rt::truthy(&o111) { o111 } else { { let o110 = rt::get(&v_groups, rt::k(K + 78 /* pronoun3 */))?; if rt::truthy(&o110) { o110 } else { rt::k(K + 1 /*  */).clone() } } } } } })?;
    v_known = V::None;
    if rt::truthy(&v_who) {
        v_known = self::_a_kept_person(&[v_memory.clone(), v_who.clone()])?;
        if !rt::is_none(&v_known) {
            v_who = rt::lower(&{ let o113 = rt::get(&v_known, rt::k(K + 8 /* who */))?; if rt::truthy(&o113) { o113 } else { rt::k(K + 1 /*  */).clone() } })?;
        }
    } else {
        if (rt::truthy(&v_pronoun) && !rt::eq_str(&v_pronoun, "they")) {
            v_fits = if rt::eq_str(&v_pronoun, "she") { rt::g(crate::memory::facts::n::G_SHE) } else { rt::g(crate::memory::facts::n::G_HE) };
            v_known = 'n114: {             for x115 in rt::iter(&rt::b(B::reversed, &[crate::memory::others(&[v_memory.clone()])?], &[])?)? {
            let v_entry = x115;
            if !(rt::contains(&v_fits, &rt::lower(&{ let o116 = rt::get(&v_entry, rt::k(K + 8 /* who */))?; if rt::truthy(&o116) { o116 } else { rt::k(K + 1 /*  */).clone() } })?)? && rt::truthy(&rt::get(&v_entry, rt::k(K + 80 /* job */))?)) { continue; }
            break 'n114 v_entry.clone();
            }
V::None };
            if !rt::is_none(&v_known) {
                v_who = rt::lower(&{ let o117 = rt::get(&v_known, rt::k(K + 8 /* who */))?; if rt::truthy(&o117) { o117 } else { rt::k(K + 1 /*  */).clone() } })?;
            }
        }
    }
    if rt::is_none(&v_known) {
        v_who_kept = { let o120 = V::Bool(rt::truthy(&v_who)); if !rt::truthy(&o120) { o120 } else { { let o119 = V::Bool(!rt::truthy(&v_pronoun)); if !rt::truthy(&o119) { o119 } else { { let o118 = V::Bool(rt::contains(&rt::g(crate::memory::facts::n::G_KIN), &v_who)?); if rt::truthy(&o118) { o118 } else { rt::bit_and(&self::_kin_forms(&[v_who.clone()])?, &rt::b(B::set, &[rt::g(crate::memory::facts::n::G_KIN)], &[])?)? } } } } } };
        if rt::truthy(&v_who_kept) {
            return Ok(rt::add(&rt::add(rt::k(K + 61 /* You haven't told me what your  */), &v_who)?, rt::k(K + 81 /*  does yet. */))?);
        }
        return Ok(V::None);
    }
    v_job = rt::strip(&rt::str(&{ let o121 = rt::get(&v_known, rt::k(K + 80 /* job */))?; if rt::truthy(&o121) { o121 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if !rt::truthy(&v_job) {
        return Ok(if rt::truthy(&v_who) { rt::add(&rt::add(rt::k(K + 61 /* You haven't told me what your  */), &v_who)?, rt::k(K + 81 /*  does yet. */))? } else { V::None });
    }
    if (rt::truthy(&v_who) && rt::truthy(&self::_plural_person(&[v_who.clone()])?)) {
        return Ok(rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 66 /* Your  */), &v_who)?, rt::k(K + 82 /*  work as  */))?, &self::_a(&[v_job.clone()])?)?, rt::k(K + 73 /* . */))?);
    }
    if rt::truthy(&v_who) {
        return Ok(rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 66 /* Your  */), &v_who)?, rt::k(K + 83 /*  is  */))?, &self::_a(&[v_job.clone()])?)?, rt::k(K + 73 /* . */))?);
    }
    return Ok(rt::add(&rt::add(&if rt::eq_str(&v_pronoun, "she") { rt::k(K + 84 /* She's  */).clone() } else { rt::k(K + 85 /* He's  */).clone() }, &self::_a(&[v_job.clone()])?)?, rt::k(K + 73 /* . */))?);
}
static SIG__their_job: rt::Sig = rt::Sig { name: "_their_job", params: &["memory", "low"], positional: 2, vararg: false, kwarg: false };

/// The relation words a possessive ask can name: "sisters" and "sister's" are "sister".
///
/// "whats my sisters job" puts the possessive on the relation word, so the word the store
/// holds is the same word without its ending.
pub fn _kin_forms(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_who = a[0].clone();
    let mut v_word = V::Undef;
    let mut v_forms = V::Undef;
    let mut v_bare = V::Undef;
    v_word = rt::strip(&rt::lower(&rt::str(&{ let o122 = v_who.clone(); if rt::truthy(&o122) { o122 } else { rt::k(K + 1 /*  */).clone() } }))?)?;
    v_forms = rt::set(vec![v_word.clone()])?;
    v_bare = rt::b(B::re_sub, &[rt::k(K + 86 /* (?:'s|s'|s)$ */).clone(), rt::k(K + 1 /*  */).clone(), v_word.clone()], &[])?;
    if (rt::truthy(&v_bare) && !rt::eq(&v_bare, &v_word)) {
        let _ = rt::method(&v_forms, "add", &[v_bare.clone()], &[])?;
    }
    let _ = rt::method(&v_forms, "add", &[rt::add(&v_word, rt::k(K + 13 /* s */))?], &[])?;
    return Ok(v_forms.clone());
}
static SIG__kin_forms: rt::Sig = rt::Sig { name: "_kin_forms", params: &["who"], positional: 1, vararg: false, kwarg: false };

/// The entry the store holds for the person an ask names, if it holds one.
pub fn _a_kept_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_who = a[1].clone();
    let mut v_forms = V::Undef;
    let mut v_entry = V::Undef;
    v_forms = self::_kin_forms(&[v_who.clone()])?;
    'l124: for x123 in rt::iter(&crate::memory::others(&[v_memory.clone()])?)? {
        v_entry = x123;
        if rt::contains(&v_forms, &rt::lower(&{ let o125 = rt::get(&v_entry, rt::k(K + 8 /* who */))?; if rt::truthy(&o125) { o125 } else { rt::k(K + 1 /*  */).clone() } })?)? {
            return Ok(v_entry.clone());
        }
    }
    return Ok(V::None);
}
static SIG__a_kept_person: rt::Sig = rt::Sig { name: "_a_kept_person", params: &["memory", "who"], positional: 2, vararg: false, kwarg: false };

/// Whether the line names the person, under the name they have now or the one put right.
///
/// "my daughter is called lily" then "its lilly not lily" keeps Lilly, and the ask after it -
/// "how old is lily" - is about the same daughter: a correction puts a name right, it does not
/// make the person the chat already knows a stranger to the next question.
pub fn _same_name_however_they_wrote_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_entry = a[0].clone();
    let mut v_line = a[1].clone();
    if rt::truthy(&self::_same_name(&[{ let o126 = rt::get(&v_entry, rt::k(K + 28 /* name */))?; if rt::truthy(&o126) { o126 } else { rt::k(K + 1 /*  */).clone() } }, v_line.clone()])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r127 = false;
    'g127: for x128 in rt::iter(&{ let o129 = rt::get(&v_entry, rt::k(K + 87 /* was */))?; if rt::truthy(&o129) { o129 } else { V::list(vec![]) } })? {
    let v_old = x128;
    if rt::truthy(&self::_same_name(&[v_old.clone(), v_line.clone()])?) { r127 = true; break 'g127; }
    }
r127 }));
}
static SIG__same_name_however_they_wrote_it: rt::Sig = rt::Sig { name: "_same_name_however_they_wrote_it", params: &["entry", "line"], positional: 2, vararg: false, kwarg: false };

/// Whether the person the store knows is the one the line names: "how old is janet".
///
/// The line arrives folded, so "ann" is "an" by the time it gets here while the store keeps the
/// name as it was said. Both sides are folded and compared, which is the only way an ask by a
/// short name reaches the person it belongs to.
pub fn _same_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_known = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_tokens = V::Undef;
    let mut v_token = V::Undef;
    let mut v_folded = V::Undef;
    v_known = rt::lower(&rt::strip(&rt::str(&{ let o130 = v_known.clone(); if rt::truthy(&o130) { o130 } else { rt::k(K + 1 /*  */).clone() } }))?)?;
    if !rt::truthy(&v_known) {
        return Ok(V::Bool(false));
    }
    v_tokens = rt::b(B::re_findall, &[rt::k(K + 31 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o131 = v_line.clone(); if rt::truthy(&o131) { o131 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    'l133: for x132 in rt::iter(&v_tokens)? {
        v_token = x132;
        if rt::eq(&v_token, &v_known) {
            return Ok(V::Bool(true));
        }
        v_folded = self::_folded(&[v_token.clone(), V::None])?;
        if rt::eq(&v_folded, &self::_folded(&[v_known.clone(), V::None])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__same_name: rt::Sig = rt::Sig { name: "_same_name", params: &["known", "line"], positional: 2, vararg: false, kwarg: false };

/// Whether the word for the person takes "are": "my kids are 4 and 7", "my mum is 72".
///
/// "boss" ends in an s and is one person, and one rule for it lives in `_plural_person`:
/// "Your boss are called Dave" is not a sentence anybody says.
pub fn _more_than_one(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_who = a[0].clone();
    return Ok(self::_plural_person(&[v_who.clone()])?);
}
static SIG__more_than_one: rt::Sig = rt::Sig { name: "_more_than_one", params: &["who"], positional: 1, vararg: false, kwarg: false };

/// The relation a word names, in the word the store files it under: "mother" is "mum".
pub fn _canon_relation(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    v_word = rt::lower(&rt::method(&rt::str(&{ let o134 = v_word.clone(); if rt::truthy(&o134) { o134 } else { rt::k(K + 1 /*  */).clone() } }), "strip", &[rt::k(K + 88 /*  ., */).clone()], &[])?)?;
    v_word = rt::method(&rt::g(n::G_RELATION_ALIKE), "get", &[v_word.clone(), v_word.clone()], &[])?;
    if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 13 /* s */).clone()], &[])?) && rt::contains(&rt::g(n::G_RELATION_ALIKE), &rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?)?) {
        return Ok(rt::index(&rt::g(n::G_RELATION_ALIKE), &rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?)?);
    }
    if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 13 /* s */).clone()], &[])?) && rt::contains(&rt::g(n::G_CHILD_RELATIONS), &rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?)?) {
        return Ok(rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?);
    }
    return Ok(v_word.clone());
}
static SIG__canon_relation: rt::Sig = rt::Sig { name: "_canon_relation", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The relations a stored word for people stands for: "kids" is every child relation.
pub fn _relations_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_who = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_word = V::Undef;
    let mut v_canon = V::Undef;
    v_found = V::list(vec![]);
    'l137: for x135 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 89 /* \\s+and\\s+|\\s+|, */).clone(), rt::lower(&rt::strip(&rt::str(&{ let o136 = v_who.clone(); if rt::truthy(&o136) { o136 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?)? {
        v_word = x135;
        v_canon = self::_canon_relation(&[v_word.clone()])?;
        if !rt::truthy(&v_canon) {
            continue 'l137;
        }
        if rt::contains(rt::k(K + 90), &v_canon)? {
            let _ = rt::method(&v_found, "extend", &[rt::g(n::G_CHILD_RELATIONS)], &[])?;
        } else {
            if (rt::eq_str(&v_canon, "parent") || rt::eq_str(&v_canon, "parents")) {
                let _ = rt::method(&v_found, "extend", &[rt::index(&rt::g(n::G_GROUP_OF), rt::k(K + 92 /* parents */))?], &[])?;
            } else {
                let _ = rt::method(&v_found, "append", &[v_canon.clone()], &[])?;
            }
        }
    }
    return Ok(rt::b(B::tuple, &[v_found.clone()], &[])?);
}
static SIG__relations_of: rt::Sig = rt::Sig { name: "_relations_of", params: &["who"], positional: 1, vararg: false, kwarg: false };

/// Whether a relation the store holds is one of the people the ask named.
pub fn _in_the_group(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_who = a[0].clone();
    let mut v_group = a[1].clone();
    return Ok(V::Bool({ let mut r138 = false;
    'g138: for x139 in rt::iter(&self::_relations_of(&[v_who.clone()])?)? {
    let v_word = x139;
    if rt::contains(&v_group, &v_word)? { r138 = true; break 'g138; }
    }
r138 }));
}
static SIG__in_the_group: rt::Sig = rt::Sig { name: "_in_the_group", params: &["who", "group"], positional: 2, vararg: false, kwarg: false };

/// Three names read "Jack, Emma and Ada", not "Jack and Emma and Ada".
pub fn _a_list_of_names(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_names = a[0].clone();
    let mut v_said = V::Undef;
    v_said = V::list({ let mut l140: Vec<V> = Vec::new();
    for x141 in rt::iter(&v_names)? {
    let v_name = x141;
    if !rt::truthy(&rt::str(&v_name)) { continue; }
    l140.push(rt::str(&v_name));
    }
l140 });
    if rt::lt(&V::int(rt::len(&v_said)?), &V::Int(3))? {
        return Ok(rt::method(rt::k(K + 65 /*  and  */), "join", &[v_said.clone()], &[])?);
    }
    return Ok(rt::add(&rt::add(&rt::method(rt::k(K + 93 /* ,  */), "join", &[rt::slice(&v_said, &V::None, &V::Int(-1), &V::None)?], &[])?, rt::k(K + 65 /*  and  */))?, &rt::index(&v_said, &V::Int(-1))?)?);
}
static SIG__a_list_of_names: rt::Sig = rt::Sig { name: "_a_list_of_names", params: &["names"], positional: 1, vararg: false, kwarg: false };

/// Whether the chat was told the group exists, even with no name filed for any of them.
///
/// "i have two children" then "what are my children called" is a chat that knows there are two
/// of them: the honest answer is about the name, not "you haven't told me about your children".
pub fn _mentioned_the_group(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_group = a[1].clone();
    let mut v_word = a[2].clone();
    let mut v_held = V::Undef;
    v_held = crate::memory::user(&[v_memory.clone()])?;
    if (rt::contains(rt::k(K + 94), &v_word)? && rt::truthy(&rt::get(&v_held, rt::k(K + 95 /* kids */))?)) {
        return Ok(V::Bool(true));
    }
    if { let mut r142 = false;
    'g142: for x143 in rt::iter(&{ let o144 = rt::get(&v_held, rt::k(K + 7 /* people */))?; if rt::truthy(&o144) { o144 } else { V::list(vec![]) } })? {
    let v_person = x143;
    if rt::truthy(&self::_in_the_group(&[v_person.clone(), v_group.clone()])?) { r142 = true; break 'g142; }
    }
r142 } {
        return Ok(V::Bool(true));
    }
    return Ok(self::_the_group_was_said(&[v_word.clone(), v_memory.clone()])?);
}
static SIG__mentioned_the_group: rt::Sig = rt::Sig { name: "_mentioned_the_group", params: &["memory", "group", "word"], positional: 3, vararg: false, kwarg: false };

/// Whether they have any of a kind of person, answered from the people on file.
///
/// "do i have any brothers or sisters" is a question about the chat's own family, so a search
/// for it is never the answer: the store says who it has been told about, and when the ask names
/// two kinds of person and only one is on file it says which one it has nothing on. The answer
/// is what was said and no more - it does not guess that a missing brother does not exist.
pub fn _whether_they_have(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_low = a[1].clone();
    let mut v_match = V::Undef;
    let mut v_words = V::Undef;
    let mut v_held = V::Undef;
    let mut v_plain = V::Undef;
    let mut v_counts = V::Undef;
    let mut v_found = V::Undef;
    let mut v_said_without_a_name = V::Undef;
    let mut v_empty = V::Undef;
    let mut v_word = V::Undef;
    let mut v_group = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_hinted = V::Undef;
    let mut v_count = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_said = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_who = V::Undef;
    let mut v_name = V::Undef;
    let mut v_names = V::Undef;
    let mut v_line = V::Undef;
    let mut v_none_of_them = V::Undef;
    let mut v_how_many = V::Undef;
    let mut v_said_them = V::Undef;
    let mut v_tail = V::Undef;
    if !rt::isa(&v_low, &[B::str]) {
        return Ok(V::None);
    }
    v_match = rt::method(&rt::g(n::G_HAVE_ANY), "match", &[rt::method(&v_low, "strip", &[rt::k(K + 96 /*  ,.!?;: */).clone()], &[])?], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_words = V::list({ let mut l145: Vec<V> = Vec::new();
    for x146 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 97 /* \\s*(?:,|\\bor\\b|\\band\\b)\\s* */).clone(), rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 98 /* what */).clone()], &[])?)?], &[])?)? {
    let v_word = x146;
    if !rt::truthy(&v_word) { continue; }
    l145.push(v_word.clone());
    }
l145 });
    if !rt::truthy(&v_words) {
        return Ok(V::None);
    }
    v_held = V::list({ let mut l147: Vec<V> = Vec::new();
    for x148 in rt::iter(&crate::memory::others(&[v_memory.clone()])?)? {
    let v_entry = x148;
    if !rt::isa(&v_entry, &[B::dict]) { continue; }
    l147.push(v_entry.clone());
    }
l147 });
    v_plain = V::list({ let mut l149: Vec<V> = Vec::new();
    for x150 in rt::iter(&{ let o151 = rt::get(&crate::memory::user(&[v_memory.clone()])?, rt::k(K + 7 /* people */))?; if rt::truthy(&o151) { o151 } else { V::list(vec![]) } })? {
    let v_word = x150;
    l149.push(rt::lower(&rt::str(&v_word))?);
    }
l149 });
    v_counts = V::dict(rt::Dict::default());
    v_found = V::list(vec![]);
    v_said_without_a_name = V::list(vec![]);
    v_empty = V::list(vec![]);
    'l154: for x153 in rt::iter(&v_words)? {
        v_word = x153;
        v_group = if rt::eq_str(&v_word, "family") { rt::add(&rt::add(&rt::add(&rt::g(n::G_CHILD_RELATIONS), &rt::index(&rt::g(n::G_GROUP_OF), rt::k(K + 92 /* parents */))?)?, &rt::index(&rt::g(n::G_GROUP_OF), rt::k(K + 100 /* siblings */))?)?, &rt::index(&rt::g(n::G_GROUP_OF), rt::k(K + 101 /* grandparents */))?)? } else { { let o155 = rt::get(&rt::g(n::G_GROUP_OF), &v_word)?; if rt::truthy(&o155) { o155 } else { V::tuple(vec![self::_canon_relation(&[v_word.clone()])?]) } } };
        v_mine = V::list({ let mut l156: Vec<V> = Vec::new();
        for x157 in rt::iter(&v_held)? {
        let v_entry = x157;
        if !rt::truthy(&self::_in_the_group(&[rt::get(&v_entry, rt::k(K + 8 /* who */))?, v_group.clone()])?) { continue; }
        l156.push(v_entry.clone());
        }
l156 });
        if rt::truthy(&v_mine) {
            let _ = rt::method(&v_found, "append", &[V::tuple(vec![v_word.clone(), rt::index(&v_mine, &V::Int(0))?])], &[])?;
            continue 'l154;
        }
        v_hinted = V::list({ let mut l158: Vec<V> = Vec::new();
        for x159 in rt::iter(&v_plain)? {
        let v_one = x159;
        if !rt::truthy(&self::_in_the_group(&[v_one.clone(), v_group.clone()])?) { continue; }
        l158.push(self::_canon_relation(&[v_one.clone()])?);
        }
l158 });
        v_count = rt::get(&crate::memory::user(&[v_memory.clone()])?, rt::k(K + 95 /* kids */))?;
        if rt::truthy(&v_hinted) {
            let _ = rt::method(&v_said_without_a_name, "extend", &[v_hinted.clone()], &[])?;
            continue 'l154;
        }
        if (rt::isa(&v_count, &[B::int]) && !rt::isa(&v_count, &[B::bool]) && rt::eq(&v_count, &V::Int(0)) && rt::truthy(&self::_in_the_group(&[rt::k(K + 102 /* child */).clone(), v_group.clone()])?)) {
            let _ = rt::method(&v_said_without_a_name, "append", &[v_word.clone()], &[])?;
            let w160 = v_count.clone();
            rt::set_index(&v_counts, &v_word, w160)?;
            continue 'l154;
        }
        if (rt::isa(&v_count, &[B::int]) && rt::gt(&v_count, &V::Int(0))? && rt::truthy(&self::_in_the_group(&[rt::k(K + 102 /* child */).clone(), v_group.clone()])?)) {
            v_word = if rt::contains(rt::k(K + 103), &v_word)? { v_word.clone() } else { rt::k(K + 102 /* child */).clone() };
            let _ = rt::method(&v_said_without_a_name, "append", &[v_word.clone()], &[])?;
            let w161 = v_count.clone();
            rt::set_index(&v_counts, &v_word, w161)?;
            continue 'l154;
        }
        let _ = rt::method(&v_empty, "append", &[v_word.clone()], &[])?;
    }
    if (!rt::truthy(&v_found) && !rt::truthy(&v_said_without_a_name)) {
        v_asked = self::_a_plural_list(&[v_words.clone()])?;
        return Ok(crate::compose::pick(&[V::list(vec![rt::add(&rt::add(rt::k(K + 104 /* You haven't told me about  */), &self::_a_or_any(&[v_words.clone()])?)?, rt::k(K + 105 /*  yet. */))?, rt::add(&rt::add(rt::k(K + 106 /* Nothing on your  */), &v_asked)?, rt::k(K + 107 /*  yet - tell me and I'll keep it. */))?]), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    v_said = V::list(vec![]);
    v_bare = rt::b(B::list, &[rt::b(B::dict_fromkeys, &[v_said_without_a_name.clone()], &[])?], &[])?;
    'l163: for x162 in rt::iter(&v_found)? {
        let w164 = x162;
        let u164 = rt::unpack(&w164, 2)?;
        v_word = u164[0].clone();
        v_entry = u164[1].clone();
        v_who = rt::strip(&rt::str(&{ let o165 = rt::get(&v_entry, rt::k(K + 8 /* who */))?; if rt::truthy(&o165) { o165 } else { v_word.clone() } }))?;
        v_name = rt::strip(&rt::str(&{ let o166 = rt::get(&v_entry, rt::k(K + 28 /* name */))?; if rt::truthy(&o166) { o166 } else { rt::k(K + 1 /*  */).clone() } }))?;
        v_names = V::list({ let mut l167: Vec<V> = Vec::new();
        for x168 in rt::iter(&{ let o169 = rt::get(&v_entry, rt::k(K + 108 /* names */))?; if rt::truthy(&o169) { o169 } else { V::list(vec![]) } })? {
        let v_one = x168;
        if !rt::truthy(&rt::strip(&rt::str(&v_one))?) { continue; }
        l167.push(rt::str(&v_one));
        }
l167 });
        if (!rt::truthy(&v_name) && rt::gt(&V::int(rt::len(&v_names)?), &V::Int(1))?) {
            let _ = rt::method(&v_said, "append", &[rt::add(&rt::add(&rt::add(rt::k(K + 109 /* your  */), &v_who)?, rt::k(K + 110 /*  are called  */))?, &self::_a_list_of_names(&[v_names.clone()])?)?], &[])?;
        } else {
            if rt::truthy(&v_name) {
                let _ = rt::method(&v_said, "append", &[rt::add(&rt::add(&rt::add(rt::k(K + 109 /* your  */), &v_who)?, rt::k(K + 0 /*   */))?, &self::_called(&[v_name.clone()])?)?], &[])?;
            } else {
                if !rt::contains(&v_bare, &v_who)? {
                    let _ = rt::method(&v_bare, "append", &[v_who.clone()], &[])?;
                }
            }
        }
    }
    v_line = rt::k(K + 1 /*  */).clone();
    if rt::truthy(&v_said) {
        v_line = rt::add(rt::k(K + 111 /* You've mentioned  */), &self::_a_list_of_names(&[v_said.clone()])?)?;
    }
    if rt::truthy(&v_bare) {
        v_none_of_them = V::Bool((rt::truthy(&v_counts) && !rt::truthy(&rt::b(B::any, &[rt::method(&v_counts, "values", &[], &[])?], &[])?)));
        v_how_many = 'n170: {         for x171 in rt::iter(&rt::method(&v_counts, "values", &[], &[])?)? {
        let v_value = x171;
        if !rt::truthy(&v_value) { continue; }
        break 'n170 v_value.clone();
        }
V::Int(0) };
        if rt::truthy(&v_none_of_them) {
            let z172 = rt::add(&rt::add(&rt::add(&if rt::truthy(&v_line) { rt::k(K + 0 /*   */).clone() } else { rt::k(K + 1 /*  */).clone() }, rt::k(K + 112 /* You told me you don't have any  */))?, &self::_a_list_of_words(&[v_bare.clone()])?)?, rt::k(K + 73 /* . */))?;
            rt::iadd(&mut v_line, &z172)?;
        } else {
            if rt::truthy(&v_how_many) {
                v_said_them = rt::add(&rt::add(&rt::str(&v_how_many), rt::k(K + 0 /*   */))?, &rt::index(&v_bare, &V::Int(0))?)?;
            } else {
                v_said_them = self::_a_list_of_words(&[V::list({ let mut l173: Vec<V> = Vec::new();
                for x174 in rt::iter(&v_bare)? {
                let v_word = x174;
                l173.push(self::_with_article(&[v_word.clone()])?);
                }
l173 })])?;
            }
            v_names = if (rt::gt(&V::int(rt::len(&v_bare)?), &V::Int(1))? || rt::gt(&v_how_many, &V::Int(1))?) { rt::k(K + 113 /* their names */).clone() } else { rt::add(&rt::method(&rt::g(n::G_HER_WORD), "get", &[rt::index(&v_bare, &V::Int(0))?, rt::k(K + 114 /* their */).clone()], &[])?, rt::k(K + 115 /*  name */))? };
            let z175 = rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&if rt::truthy(&v_line) { rt::k(K + 0 /*   */).clone() } else { rt::k(K + 1 /*  */).clone() }, rt::k(K + 116 /* You've told me you have  */))?, &v_said_them)?, rt::k(K + 117 /* , but not  */))?, &v_names)?, rt::k(K + 105 /*  yet. */))?;
            rt::iadd(&mut v_line, &z175)?;
        }
    }
    if rt::truthy(&v_empty) {
        v_tail = rt::add(&rt::add(rt::k(K + 118 /* no  */), &self::_a_list_of_words(&[v_empty.clone()])?)?, rt::k(K + 119 /*  that you've told me about */))?;
        if rt::truthy(&v_line) {
            v_line = rt::add(&rt::add(&rt::add(&rt::method(&v_line, "rstrip", &[rt::k(K + 73 /* . */).clone()], &[])?, rt::k(K + 120 /*  - and  */))?, &v_tail)?, rt::k(K + 73 /* . */))?;
        } else {
            v_line = rt::add(&rt::add(rt::k(K + 121 /* You haven't mentioned any  */), &self::_a_list_of_words(&[v_empty.clone()])?)?, rt::k(K + 105 /*  yet. */))?;
        }
    }
    return Ok(if rt::truthy(&rt::method(&v_line, "endswith", &[rt::k(K + 73 /* . */).clone()], &[])?) { v_line.clone() } else { rt::add(&v_line, rt::k(K + 73 /* . */))? });
}
static SIG__whether_they_have: rt::Sig = rt::Sig { name: "_whether_they_have", params: &["memory", "low"], positional: 2, vararg: false, kwarg: false };

/// A list of words for people, read "a sister and a brother".
pub fn _a_list_of_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_said = V::Undef;
    v_said = V::list({ let mut l176: Vec<V> = Vec::new();
    for x177 in rt::iter(&v_words)? {
    let v_word = x177;
    if !rt::truthy(&rt::str(&v_word)) { continue; }
    l176.push(rt::str(&v_word));
    }
l176 });
    if rt::lt(&V::int(rt::len(&v_said)?), &V::Int(2))? {
        return Ok(rt::method(rt::k(K + 1 /*  */), "join", &[v_said.clone()], &[])?);
    }
    if rt::eq(&V::int(rt::len(&v_said)?), &V::Int(2)) {
        return Ok(rt::add(&rt::add(&rt::index(&v_said, &V::Int(0))?, rt::k(K + 65 /*  and  */))?, &rt::index(&v_said, &V::Int(1))?)?);
    }
    return Ok(rt::add(&rt::add(&rt::method(rt::k(K + 93 /* ,  */), "join", &[rt::slice(&v_said, &V::None, &V::Int(-1), &V::None)?], &[])?, rt::k(K + 65 /*  and  */))?, &rt::index(&v_said, &V::Int(-1))?)?);
}
static SIG__a_list_of_words: rt::Sig = rt::Sig { name: "_a_list_of_words", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// Whether a word for people is a plural one: "brothers", "children".
pub fn _more_than_one_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    v_word = rt::lower(&rt::strip(&rt::str(&{ let o178 = v_word.clone(); if rt::truthy(&o178) { o178 } else { rt::k(K + 1 /*  */).clone() } }))?)?;
    return Ok({ let o179 = rt::method(&v_word, "endswith", &[rt::k(K + 13 /* s */).clone()], &[])?; if rt::truthy(&o179) { o179 } else { V::Bool(rt::contains(rt::k(K + 122), &v_word)?) } });
}
static SIG__more_than_one_word: rt::Sig = rt::Sig { name: "_more_than_one_word", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// One kind of person, with the article the word takes: "a brother", "any sisters".
pub fn _with_article(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    v_word = rt::str(&{ let o180 = v_word.clone(); if rt::truthy(&o180) { o180 } else { rt::k(K + 1 /*  */).clone() } });
    return Ok(rt::add(&if rt::truthy(&self::_more_than_one_word(&[v_word.clone()])?) { rt::k(K + 123 /* any  */).clone() } else { rt::k(K + 49 /* a  */).clone() }, &v_word)?);
}
static SIG__with_article: rt::Sig = rt::Sig { name: "_with_article", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// An ask about a kind of person reads "a brother" or "any brothers or sisters".
pub fn _a_or_any(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_first = V::Undef;
    let mut v_rest = V::Undef;
    v_said = V::list({ let mut l181: Vec<V> = Vec::new();
    for x182 in rt::iter(&v_words)? {
    let v_word = x182;
    if !rt::truthy(&rt::str(&v_word)) { continue; }
    l181.push(rt::str(&v_word));
    }
l181 });
    if rt::eq(&V::int(rt::len(&v_said)?), &V::Int(1)) {
        return Ok(self::_with_article(&[rt::index(&v_said, &V::Int(0))?])?);
    }
    v_first = rt::index(&v_said, &V::Int(0))?;
    v_rest = rt::method(rt::k(K + 124 /*  or  */), "join", &[rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?], &[])?;
    return Ok(rt::add(&rt::add(&rt::add(&if rt::truthy(&self::_more_than_one_word(&[v_first.clone()])?) { rt::k(K + 123 /* any  */).clone() } else { rt::k(K + 49 /* a  */).clone() }, &v_first)?, rt::k(K + 124 /*  or  */))?, &v_rest)?);
}
static SIG__a_or_any: rt::Sig = rt::Sig { name: "_a_or_any", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// Two or three kinds of person read "brothers or sisters", not "and".
///
pub fn _a_plural_list(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_said = V::Undef;
    v_said = V::list({ let mut l183: Vec<V> = Vec::new();
    for x184 in rt::iter(&v_words)? {
    let v_word = x184;
    if !rt::truthy(&rt::str(&v_word)) { continue; }
    l183.push(rt::str(&v_word));
    }
l183 });
    if !rt::truthy(&v_said) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if rt::eq(&V::int(rt::len(&v_said)?), &V::Int(1)) {
        return Ok(rt::index(&v_said, &V::Int(0))?);
    }
    if rt::eq(&V::int(rt::len(&v_said)?), &V::Int(2)) {
        return Ok(rt::add(&rt::add(&rt::index(&v_said, &V::Int(0))?, rt::k(K + 124 /*  or  */))?, &rt::index(&v_said, &V::Int(1))?)?);
    }
    return Ok(rt::add(&rt::add(&rt::method(rt::k(K + 93 /* ,  */), "join", &[rt::slice(&v_said, &V::None, &V::Int(-1), &V::None)?], &[])?, rt::k(K + 124 /*  or  */))?, &rt::index(&v_said, &V::Int(-1))?)?);
}
static SIG__a_plural_list: rt::Sig = rt::Sig { name: "_a_plural_list", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// The names a line of theirs gave for a group, as a list: "my kids are tom and ada".
///
/// Only the names they typed are used, taken from the group word, and only when two or three of
/// them are there: one word after "my kids are" is as likely to be a state ("happy", "young") as
/// a name. The last line that gives them wins, because that is the one the chat is on.
pub fn _the_group_names_typed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    let mut v_match = V::Undef;
    let mut v_names = V::Undef;
    v_said = V::list(vec![]);
    'l189: for x185 in rt::iter(&{ let o186 = rt::get(&{ let o188 = v_memory.clone(); if rt::truthy(&o188) { o188 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 33 /* turns */))?; if rt::truthy(&o186) { o186 } else { V::list(vec![]) } })? {
        v_turn = x185;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l189;
        }
        v_line = rt::str(&{ let o190 = rt::get(&v_turn, rt::k(K + 27 /* user */))?; if rt::truthy(&o190) { o190 } else { rt::k(K + 1 /*  */).clone() } });
        v_match = rt::method(&rt::g(n::G_GROUP_NAMES_TYPED), "search", &[v_line.clone()], &[])?;
        if !rt::truthy(&v_match) {
            v_names = self::_the_names_a_pronoun_gave(&[v_line.clone()])?;
            if (rt::truthy(&v_names) && rt::truthy(&rt::get(&{ let o192 = rt::get(&{ let o194 = v_memory.clone(); if rt::truthy(&o194) { o194 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 27 /* user */))?; if rt::truthy(&o192) { o192 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 95 /* kids */))?)) {
                v_said = v_names.clone();
            }
            continue 'l189;
        }
        if !rt::truthy(&self::_in_the_group(&[rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 8 /* who */).clone()], &[])?)?, rt::method(&rt::g(n::G_GROUP_OF), "get", &[v_word.clone(), rt::k(K + 17).clone()], &[])?])?) {
            continue 'l189;
        }
        v_names = V::list({ let mut l195: Vec<V> = Vec::new();
        for x196 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 125 /* ,|\\band\\b|& */).clone(), rt::method(&v_match, "group", &[rt::k(K + 108 /* names */).clone()], &[])?], &[])?)? {
        let v_one = x196;
        if !rt::truthy(&rt::method(&v_one, "strip", &[rt::k(K + 88 /*  ., */).clone()], &[])?) { continue; }
        l195.push(rt::method(&v_one, "strip", &[rt::k(K + 88 /*  ., */).clone()], &[])?);
        }
l195 });
        v_names = V::list({ let mut l197: Vec<V> = Vec::new();
        for x198 in rt::iter(&v_names)? {
        let v_one = x198;
        if !({ let c199_0 = V::Int(2); let c199_1 = V::int(rt::len(&v_one)?); rt::le(&c199_0, &c199_1)? && { let c199_2 = V::Int(14); rt::le(&c199_1, &c199_2)? } } && rt::truthy(&rt::method(&v_one, "isalpha", &[], &[])?) && !rt::contains(&rt::g(crate::memory::facts::n::G_KIN_WORDS), &rt::lower(&v_one)?)?) { continue; }
        l197.push(v_one.clone());
        }
l197 });
        if { let c200_0 = V::Int(2); let c200_1 = V::int(rt::len(&v_names)?); rt::le(&c200_0, &c200_1)? && { let c200_2 = V::Int(3); rt::le(&c200_1, &c200_2)? } } {
            v_said = v_names.clone();
        }
    }
    return Ok(v_said.clone());
}
static SIG__the_group_names_typed: rt::Sig = rt::Sig { name: "_the_group_names_typed", params: &["word", "memory"], positional: 2, vararg: false, kwarg: false };

/// The names a "they are called ..." line gives, as a list, or [].
pub fn _the_names_a_pronoun_gave(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_match = V::Undef;
    v_match = rt::method(&rt::g(n::G_THEY_ARE_NAMED), "search", &[rt::strip(&rt::str(&{ let o201 = v_line.clone(); if rt::truthy(&o201) { o201 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::list(vec![]));
    }
    return Ok(self::_the_names_from(&[rt::method(&v_match, "group", &[rt::k(K + 108 /* names */).clone()], &[])?])?);
}
static SIG__the_names_a_pronoun_gave: rt::Sig = rt::Sig { name: "_the_names_a_pronoun_gave", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// Two or three names out of the words that follow "called", "named" or a comma.
///
/// One word after "my kids are" is as likely to be a state ("happy", "young") as a name, and a
/// word a relative is called ("my boys and my daughter") names no one, so only two or three plain
/// words that are nobody's kin word count. One reader, because every reply that says a name back
/// had its own copy of this test and they did not agree.
pub fn _the_names_from(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_names = V::Undef;
    v_names = V::list({ let mut l202: Vec<V> = Vec::new();
    for x203 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 125 /* ,|\\band\\b|& */).clone(), rt::str(&{ let o204 = v_said.clone(); if rt::truthy(&o204) { o204 } else { rt::k(K + 1 /*  */).clone() } })], &[])?)? {
    let v_one = x203;
    if !rt::truthy(&rt::method(&v_one, "strip", &[rt::k(K + 88 /*  ., */).clone()], &[])?) { continue; }
    l202.push(rt::method(&v_one, "strip", &[rt::k(K + 88 /*  ., */).clone()], &[])?);
    }
l202 });
    v_names = V::list({ let mut l205: Vec<V> = Vec::new();
    for x206 in rt::iter(&v_names)? {
    let v_one = x206;
    if !({ let c207_0 = V::Int(2); let c207_1 = V::int(rt::len(&v_one)?); rt::le(&c207_0, &c207_1)? && { let c207_2 = V::Int(14); rt::le(&c207_1, &c207_2)? } } && rt::truthy(&rt::method(&v_one, "isalpha", &[], &[])?) && !rt::contains(&rt::g(crate::memory::facts::n::G_KIN_WORDS), &rt::lower(&v_one)?)?) { continue; }
    l205.push(v_one.clone());
    }
l205 });
    return Ok(if { let c208_0 = V::Int(2); let c208_1 = V::int(rt::len(&v_names)?); rt::le(&c208_0, &c208_1)? && { let c208_2 = V::Int(3); rt::le(&c208_1, &c208_2)? } } { v_names.clone() } else { V::list(vec![]) });
}
static SIG__the_names_from: rt::Sig = rt::Sig { name: "_the_names_from", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The newest earlier line that named more than one person: (word, names, line).
///
/// "their" and "they" mean more than one person, so the line they point at has to be one that
/// named more than one. The line is read for the names it gave ("..., tom and ben", "called tom
/// and ada") whether or not the store filed them, because the store files a person's own name and
/// drops the people named beside them.
pub fn _the_several_named_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_found = V::Undef;
    let mut v_names = V::Undef;
    let mut v_pair = V::Undef;
    let mut v_word = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_one = V::Undef;
    let mut v_other = V::Undef;
    'l210: for x209 in rt::iter(&rt::b(B::reversed, &[crate::memory::history::the_lines_before(&[v_memory.clone(), rt::default(crate::memory::history::n::G_the_lines_before, 1)])?], &[])?)? {
        v_line = x209;
        if !rt::truthy(&crate::memory::history::is_their_news(&[v_line.clone(), V::Int(3)])?) {
            continue 'l210;
        }
        v_found = rt::method(&rt::g(n::G_SEVERAL_PEOPLE_NAMED), "search", &[v_line.clone()], &[])?;
        v_names = self::_the_names_from(&[self::_the_names_tail(&[v_line.clone()])?])?;
        v_pair = if !rt::truthy(&v_found) { rt::method(&rt::g(n::G_TWO_OF_KIN), "search", &[v_line.clone()], &[])? } else { V::None };
        if (!rt::truthy(&v_found) && !rt::truthy(&v_pair) && !rt::truthy(&v_names)) {
            continue 'l210;
        }
        v_word = rt::lower(&if rt::truthy(&v_found) { { let o212 = rt::method(&v_found, "group", &[rt::k(K + 128 /* counted */).clone()], &[])?; if rt::truthy(&o212) { o212 } else { { let o211 = rt::method(&v_found, "group", &[rt::k(K + 127 /* group */).clone()], &[])?; if rt::truthy(&o211) { o211 } else { rt::method(&v_found, "group", &[rt::k(K + 126 /* bare */).clone()], &[])? } } } } } else { rt::k(K + 1 /*  */).clone() })?;
        v_phrase = if rt::truthy(&v_found) { rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::method(&v_found, "group", &[V::Int(0)], &[])?)?], &[])? } else { rt::k(K + 1 /*  */).clone() };
        if rt::truthy(&v_pair) {
            let p213_0 = rt::lower(&rt::method(&v_pair, "group", &[rt::k(K + 129 /* a */).clone()], &[])?)?;
            let p213_1 = rt::lower(&rt::method(&v_pair, "group", &[rt::k(K + 130 /* b */).clone()], &[])?)?;
            v_one = p213_0;
            v_other = p213_1;
            v_word = rt::add(&rt::add(&v_one, rt::k(K + 65 /*  and  */))?, &v_other)?;
            v_phrase = rt::add(&rt::add(&rt::add(rt::k(K + 109 /* your  */), &v_one)?, rt::k(K + 131 /*  and your  */))?, &v_other)?;
        }
        return Ok(V::tuple(vec![v_word.clone(), v_names.clone(), v_phrase.clone()]));
    }
    return Ok(V::tuple(vec![rt::k(K + 1 /*  */).clone(), V::list(vec![]), rt::k(K + 1 /*  */).clone()]));
}
static SIG__the_several_named_before: rt::Sig = rt::Sig { name: "_the_several_named_before", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The words after "called", "named", a comma or the "are" of a group, where names go.
///
/// "my boys are tom and ben" gave its names with no word to announce them, and the reader that
/// only looked after "called" and a comma said the chat had no names for the boys one line after
/// it had given them.
pub fn _the_names_tail(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_match = V::Undef;
    v_said = rt::str(&{ let o214 = v_line.clone(); if rt::truthy(&o214) { o214 } else { rt::k(K + 1 /*  */).clone() } });
    v_match = rt::b(B::re_search, &[rt::k(K + 132 /* (?:\\bcalled\\b|\\bnamed\\b|,)\\s*(?P<names>[^.!?]{3,60})$ */).clone(), v_said.clone(), V::Int(2)], &[])?;
    if rt::truthy(&v_match) {
        return Ok(rt::method(&v_match, "group", &[rt::k(K + 108 /* names */).clone()], &[])?);
    }
    v_match = rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 11 /* \\b(?: */), &rt::g(n::G_PEOPLE_MANY))?, rt::k(K + 133 /* )\\s+(?:are|were)\\s+(?P<names>[^.!?]{3,60})$ */))?, v_said.clone(), V::Int(2)], &[])?;
    return Ok(if rt::truthy(&v_match) { rt::method(&v_match, "group", &[rt::k(K + 108 /* names */).clone()], &[])? } else { rt::k(K + 1 /*  */).clone() });
}
static SIG__the_names_tail: rt::Sig = rt::Sig { name: "_the_names_tail", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The names of the several people an earlier line named, for a plural pronoun ask.
///
/// "what are their names" leans on the line before it, and the store holds one person from that
/// line and not the people it named: "my sister sarah has two boys, tom and ben" files the sister
/// and drops the boys, so answering from the store said "Your sister is called Sarah." - one
/// person, and the wrong one. The line is the antecedent of "their", so the answer comes from
/// the line, and with the people named and no names given it says exactly that instead of
/// denying the line that is right there.
pub fn _the_names_of_them_all(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_word = V::Undef;
    let mut v_names = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_told = V::Undef;
    let w215 = self::_the_several_named_before(&[v_memory.clone()])?;
    let u215 = rt::unpack(&w215, 3)?;
    v_word = u215[0].clone();
    v_names = u215[1].clone();
    v_phrase = u215[2].clone();
    if rt::truthy(&v_names) {
        return Ok(rt::add(&self::_a_list_of_names(&[V::list({ let mut l216: Vec<V> = Vec::new();
        for x217 in rt::iter(&v_names)? {
        let v_one = x217;
        l216.push(self::_called(&[v_one.clone()])?);
        }
l216 })])?, rt::k(K + 73 /* . */))?);
    }
    if rt::truthy(&v_word) {
        v_told = { let o218 = rt::b(B::re_sub, &[rt::k(K + 134 /* ^(?:my|our|the)\\s+ */).clone(), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["m"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v_m = a[0].clone();
        Ok(rt::k(K + 109 /* your  */).clone())
}) }, v_phrase.clone()], &[("flags", V::Int(2))])?; if rt::truthy(&o218) { o218 } else { v_word.clone() } };
        return Ok(crate::compose::pick(&[V::list(vec![rt::add(&rt::add(rt::k(K + 135 /* You told me about  */), &v_told)?, rt::k(K + 136 /* , but not their names - what are they called? */))?, rt::add(&rt::add(rt::k(K + 137 /* I've got  */), &v_told)?, rt::k(K + 138 /*  from you, but not their names. Tell me and I'll keep them. */))?]), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    return Ok(V::None);
}
static SIG__the_names_of_them_all: rt::Sig = rt::Sig { name: "_the_names_of_them_all", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The names a line of theirs gave for a group, said back: "Tom and Sam, then - your kids".
pub fn _the_names_they_typed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    v_said = self::_the_group_names_typed(&[v_word.clone(), v_memory.clone()])?;
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    return Ok(rt::add(&rt::add(&rt::add(&self::_a_list_of_names(&[V::list({ let mut l219: Vec<V> = Vec::new();
    for x220 in rt::iter(&v_said)? {
    let v_one = x220;
    l219.push(self::_called(&[v_one.clone()])?);
    }
l219 })])?, rt::k(K + 139 /* , then - I'll keep those as your  */))?, &v_word)?, rt::k(K + 140 /* ' names. */))?);
}
static SIG__the_names_they_typed: rt::Sig = rt::Sig { name: "_the_names_they_typed", params: &["word", "memory"], positional: 2, vararg: false, kwarg: false };

/// The names of more than one person they told us about: "Your son is called Jack, and ..."
///
/// A plural ask ("what are my children called", "what are their names", "the names of my kids")
/// is about the people the chat already holds, so it is answered from them and from nowhere
/// else. With the group named and no name on file the honest line is that, never a search for
/// what to call a child; with only a plural pronoun it stays free for whoever can answer it,
/// because "what are their names" can be about people the store was never told about.
pub fn _the_names_of_the_group(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_low = a[1].clone();
    let mut v_ask = V::Undef;
    let mut v_word = V::Undef;
    let mut v_known = V::Undef;
    let mut v_group = V::Undef;
    let mut v_said = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_who = V::Undef;
    let mut v_name = V::Undef;
    let mut v_names = V::Undef;
    let mut v_forgotten = V::Undef;
    let mut v_typed = V::Undef;
    let mut v_grouped = V::Undef;
    let mut v_value = V::Undef;
    let mut v_paired = V::Undef;
    let mut v_at = V::Undef;
    let mut v_held_who = V::Undef;
    let mut v_held_value = V::Undef;
    let mut v_held_paired = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_one = V::Undef;
    if !rt::isa(&v_low, &[B::str]) {
        return Ok(V::None);
    }
    v_ask = rt::method(&rt::g(n::G_GROUP_NAME_ASK), "search", &[v_low.clone()], &[])?;
    if !rt::truthy(&v_ask) {
        return Ok(V::None);
    }
    v_word = rt::lower(&'n221: {     for x222 in rt::iter(rt::k(K + 141))? {
    let v_g = x222;
    if !rt::truthy(&rt::method(&v_ask, "group", &[v_g.clone()], &[])?) { continue; }
    break 'n221 rt::method(&v_ask, "group", &[v_g.clone()], &[])?;
    }
rt::k(K + 1 /*  */).clone() })?;
    v_known = V::list({ let mut l223: Vec<V> = Vec::new();
    for x224 in rt::iter(&crate::memory::others(&[v_memory.clone()])?)? {
    let v_entry = x224;
    if !rt::isa(&v_entry, &[B::dict]) { continue; }
    l223.push(v_entry.clone());
    }
l223 });
    if rt::truthy(&v_word) {
        v_group = rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g(n::G_CHILD_RELATIONS), &rt::index(&rt::g(n::G_GROUP_OF), rt::k(K + 92 /* parents */))?)?, &rt::index(&rt::g(n::G_GROUP_OF), rt::k(K + 100 /* siblings */))?)?, &rt::index(&rt::g(n::G_GROUP_OF), rt::k(K + 101 /* grandparents */))?)?, &rt::index(&rt::g(n::G_GROUP_OF), rt::k(K + 142 /* grandchildren */))?)?, &rt::index(&rt::g(n::G_GROUP_OF), rt::k(K + 143 /* aunts */))?)?, &rt::index(&rt::g(n::G_GROUP_OF), rt::k(K + 144 /* uncles */))?)?, &rt::index(&rt::g(n::G_GROUP_OF), rt::k(K + 145 /* cousins */))?)?;
        if !rt::eq_str(&v_word, "family") {
            v_group = rt::method(&rt::g(n::G_GROUP_OF), "get", &[v_word.clone(), rt::k(K + 17).clone()], &[])?;
        }
        v_known = V::list({ let mut l225: Vec<V> = Vec::new();
        for x226 in rt::iter(&v_known)? {
        let v_entry = x226;
        if !rt::truthy(&self::_in_the_group(&[rt::get(&v_entry, rt::k(K + 8 /* who */))?, v_group.clone()])?) { continue; }
        l225.push(v_entry.clone());
        }
l225 });
        if (!rt::truthy(&v_known) && !rt::truthy(&self::_mentioned_the_group(&[v_memory.clone(), v_group.clone(), v_word.clone()])?)) {
            return Ok(crate::compose::pick(&[V::list(vec![rt::add(&rt::add(rt::k(K + 146 /* You haven't told me about your  */), &v_word)?, rt::k(K + 105 /*  yet. */))?, rt::add(&rt::add(rt::k(K + 147 /* I've got nothing about your  */), &v_word)?, rt::k(K + 107 /*  yet - tell me and I'll keep it. */))?]), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
        }
    } else {
        if rt::lt(&V::int(rt::len(&v_known)?), &V::Int(2))? {
            v_known = V::list({ let mut l227: Vec<V> = Vec::new();
            for x228 in rt::iter(&v_known)? {
            let v_entry = x228;
            if !(rt::truthy(&self::_more_than_one(&[rt::get(&v_entry, rt::k(K + 8 /* who */))?])?) || rt::gt(&V::int(rt::len(&V::list({ let mut l229: Vec<V> = Vec::new();
            for x230 in rt::iter(&{ let o231 = rt::get(&v_entry, rt::k(K + 108 /* names */))?; if rt::truthy(&o231) { o231 } else { V::list(vec![]) } })? {
            let v_one = x230;
            if !rt::truthy(&rt::strip(&rt::str(&v_one))?) { continue; }
            l229.push(v_one.clone());
            }
l229 }))?), &V::Int(1))? || rt::gt(&rt::b(B::int, &[{ let o232 = rt::get(&v_entry, rt::k(K + 148 /* count */))?; if rt::truthy(&o232) { o232 } else { V::Int(1) } }], &[])?, &V::Int(1))?) { continue; }
            l227.push(v_entry.clone());
            }
l227 });
        }
    }
    v_said = V::list(vec![]);
    'l234: for x233 in rt::iter(&rt::slice(&v_known, &V::None, &V::Int(4), &V::None)?)? {
        v_entry = x233;
        v_who = rt::strip(&rt::str(&{ let o235 = rt::get(&v_entry, rt::k(K + 8 /* who */))?; if rt::truthy(&o235) { o235 } else { rt::k(K + 1 /*  */).clone() } }))?;
        v_name = rt::get(&v_entry, rt::k(K + 28 /* name */))?;
        v_names = V::list({ let mut l236: Vec<V> = Vec::new();
        for x237 in rt::iter(&{ let o238 = rt::get(&v_entry, rt::k(K + 108 /* names */))?; if rt::truthy(&o238) { o238 } else { V::list(vec![]) } })? {
        let v_n = x237;
        if !rt::truthy(&rt::strip(&rt::str(&v_n))?) { continue; }
        l236.push(rt::str(&v_n));
        }
l236 });
        if rt::gt(&V::int(rt::len(&v_names)?), &V::Int(1))? {
            let _ = rt::method(&v_said, "append", &[V::tuple(vec![v_who.clone(), self::_a_list_of_names(&[v_names.clone()])?, V::Bool(true)])], &[])?;
        } else {
            if (rt::isa(&v_name, &[B::str]) && rt::truthy(&v_name)) {
                let _ = rt::method(&v_said, "append", &[V::tuple(vec![v_who.clone(), self::_called(&[v_name.clone()])?, V::Bool(false)])], &[])?;
            }
        }
    }
    if !rt::truthy(&v_said) {
        if !rt::truthy(&v_word) {
            v_forgotten = self::_the_names_of_them_all(&[v_memory.clone()])?;
            if rt::truthy(&v_forgotten) {
                return Ok(v_forgotten.clone());
            }
            v_group = 'n239: {             for x240 in rt::iter(&v_known)? {
            let v_entry = x240;
            if !rt::truthy(&self::_more_than_one(&[rt::get(&v_entry, rt::k(K + 8 /* who */))?])?) { continue; }
            break 'n239 rt::strip(&rt::str(&{ let o241 = rt::get(&v_entry, rt::k(K + 8 /* who */))?; if rt::truthy(&o241) { o241 } else { rt::k(K + 1 /*  */).clone() } }))?;
            }
rt::k(K + 1 /*  */).clone() };
            if rt::truthy(&v_group) {
                return Ok(crate::compose::pick(&[V::list(vec![rt::add(&rt::add(rt::k(K + 149 /* You haven't told me a name for your  */), &v_group)?, rt::k(K + 150 /*  yet - what are they called? */))?, rt::add(&rt::add(rt::k(K + 151 /* I've got your  */), &v_group)?, rt::k(K + 152 /*  but no names for them - what are they called? */))?]), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
            }
        }
        if rt::truthy(&self::_the_group_was_said(&[v_word.clone(), v_memory.clone()])?) {
            v_typed = self::_the_names_they_typed(&[v_word.clone(), v_memory.clone()])?;
            if rt::truthy(&v_typed) {
                return Ok(v_typed.clone());
            }
            return Ok(crate::compose::pick(&[V::list(vec![rt::add(&rt::add(rt::k(K + 153 /* What are your  */), &v_word)?, rt::k(K + 154 /*  called? I'll keep their names. */))?, rt::add(&rt::add(rt::k(K + 155 /* Tell me what your  */), &v_word)?, rt::k(K + 156 /*  are called and I'll keep it. */))?]), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
        }
        if !rt::truthy(&v_word) {
            return Ok(V::None);
        }
        return Ok(crate::compose::pick(&[V::list(vec![rt::add(&rt::add(rt::k(K + 149 /* You haven't told me a name for your  */), &v_word)?, rt::k(K + 105 /*  yet. */))?, rt::add(&rt::add(rt::k(K + 157 /* I don't have a name for your  */), &v_word)?, rt::k(K + 105 /*  yet. */))?]), v_memory.clone(), rt::default(crate::compose::n::G_pick, 2)])?);
    }
    v_grouped = V::list(vec![]);
    'l243: for x242 in rt::iter(&v_said)? {
        let w244 = x242;
        let u244 = rt::unpack(&w244, 3)?;
        v_who = u244[0].clone();
        v_value = u244[1].clone();
        v_paired = u244[2].clone();
        let mut else246 = true;
        'l246: for x245 in rt::iter(&rt::b(B::enumerate, &[v_grouped.clone()], &[])?)? {
            let w247 = x245;
            let u247 = rt::unpack(&w247, 2)?;
            v_at = u247[0].clone();
            let w248 = u247[1].clone();
            let u248 = rt::unpack(&w248, 3)?;
            v_held_who = u248[0].clone();
            v_held_value = u248[1].clone();
            v_held_paired = u248[2].clone();
            if (!rt::truthy(&v_paired) && !rt::truthy(&v_held_paired) && rt::eq(&v_held_who, &v_who)) {
                let w249 = V::tuple(vec![v_who.clone(), rt::add(&rt::add(&v_held_value, rt::k(K + 158 /* \u{0} */))?, &v_value)?, v_paired.clone()]);
                rt::set_index(&v_grouped, &v_at, w249)?;
                else246 = false;
                break 'l246;
            }
        }
        if else246 {
            let _ = rt::method(&v_grouped, "append", &[V::tuple(vec![v_who.clone(), v_value.clone(), v_paired.clone()])], &[])?;
        }
    }
    v_parts = V::list(vec![]);
    'l251: for x250 in rt::iter(&v_grouped)? {
        let w252 = x250;
        let u252 = rt::unpack(&w252, 3)?;
        v_who = u252[0].clone();
        v_value = u252[1].clone();
        v_paired = u252[2].clone();
        if rt::truthy(&v_paired) {
            let _ = rt::method(&v_parts, "append", &[rt::add(&rt::add(&rt::add(rt::k(K + 159 /* you told me your  */), &v_who)?, rt::k(K + 110 /*  are called  */))?, &v_value)?], &[])?;
        } else {
            let _ = rt::method(&v_parts, "append", &[rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 109 /* your  */), &v_who)?, &if rt::truthy(&self::_more_than_one(&[v_who.clone()])?) { rt::k(K + 160 /*  are */).clone() } else { rt::k(K + 161 /*  is */).clone() })?, rt::k(K + 162 /*  called  */))?, &self::_a_list_of_names(&[rt::method(&v_value, "split", &[rt::k(K + 158 /* \u{0} */).clone()], &[])?])?)?], &[])?;
        }
    }
    if rt::eq(&V::int(rt::len(&v_parts)?), &V::Int(1)) {
        v_one = rt::index(&v_parts, &V::Int(0))?;
        return Ok(rt::add(&rt::add(&rt::method(&rt::index(&v_one, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_one, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 73 /* . */))?);
    }
    if (rt::eq(&V::int(rt::len(&v_parts)?), &V::Int(2)) && !{ let mut r253 = false;
    'g253: for x254 in rt::iter(&v_said)? {
    let u255 = rt::unpack(&x254, 3)?;
    let v__ = u255[0].clone();
    let v__ = u255[1].clone();
    let v_paired = u255[2].clone();
    if rt::truthy(&v_paired) { r253 = true; break 'g253; }
    }
r253 }) {
        return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::method(&rt::index(&rt::index(&v_parts, &V::Int(0))?, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&rt::index(&v_parts, &V::Int(0))?, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 163 /* , and  */))?, &rt::index(&v_parts, &V::Int(1))?)?, rt::k(K + 73 /* . */))?);
    }
    return Ok(rt::add(&rt::join(rt::k(K + 164 /* .  */), { let mut l256: Vec<V> = Vec::new();
    for x257 in rt::iter(&v_parts)? {
    let v_part = x257;
    l256.push(rt::add(&rt::method(&rt::index(&v_part, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_part, &V::Int(1), &V::None, &V::None)?)?);
    }
l256 })?, rt::k(K + 73 /* . */))?);
}
static SIG__the_names_of_the_group: rt::Sig = rt::Sig { name: "_the_names_of_the_group", params: &["memory", "low"], positional: 2, vararg: false, kwarg: false };

/// The one person the store holds, offered back as a question rather than stated as a fact.
///
/// The sentence agrees with the person: "She is 50", "They are 50", "They turn 61 next april".
/// When the ask's own pronoun is the other one - "how old is she" about the son the store holds -
/// the mismatch is said out loud rather than papered over, because a "she" is not the son and
/// answering as though it were is a fact on a person they did not mean.
pub fn _did_you_mean(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_entry = a[0].clone();
    let mut v_property_ = a[1].clone();
    let mut v_ask_gender = a[2].clone();
    let mut v_who = V::Undef;
    let mut v_gender = V::Undef;
    let mut v_pronoun = V::Undef;
    let mut v_plural = V::Undef;
    let mut v_verb = V::Undef;
    let mut v_fact = V::Undef;
    let mut v_him = V::Undef;
    v_who = rt::str(&{ let o258 = rt::get(&v_entry, rt::k(K + 8 /* who */))?; if rt::truthy(&o258) { o258 } else { rt::k(K + 1 /*  */).clone() } });
    v_gender = self::_gender_of(&[v_who.clone()])?;
    v_pronoun = if rt::eq_str(&v_gender, "she") { rt::k(K + 165 /* She */).clone() } else { if rt::eq_str(&v_gender, "he") { rt::k(K + 166 /* He */).clone() } else { rt::k(K + 167 /* They */).clone() } };
    v_plural = V::Bool(rt::eq_str(&v_pronoun, "They"));
    if rt::eq_str(&v_property_, "name") {
        v_verb = if rt::truthy(&v_plural) { rt::k(K + 168 /* are called  */).clone() } else { rt::k(K + 169 /* is called  */).clone() };
        v_fact = self::_called(&[rt::str(&{ let o259 = rt::get(&v_entry, rt::k(K + 28 /* name */))?; if rt::truthy(&o259) { o259 } else { rt::k(K + 1 /*  */).clone() } })])?;
    } else {
        if rt::truthy(&rt::get(&v_entry, rt::k(K + 33 /* turns */))?) {
            v_verb = if rt::truthy(&v_plural) { rt::k(K + 170 /* turn  */).clone() } else { rt::k(K + 171 /* turns  */).clone() };
            v_fact = rt::add(&rt::add(&rt::str(&{ let o260 = rt::get(&v_entry, rt::k(K + 172 /* age */))?; if rt::truthy(&o260) { o260 } else { rt::k(K + 1 /*  */).clone() } }), rt::k(K + 0 /*   */))?, &rt::str(&rt::index(&v_entry, rt::k(K + 33 /* turns */))?))?;
        } else {
            v_verb = if rt::truthy(&v_plural) { rt::k(K + 173 /* are  */).clone() } else { rt::k(K + 174 /* is  */).clone() };
            v_fact = rt::str(&{ let o261 = rt::get(&v_entry, rt::k(K + 172 /* age */))?; if rt::truthy(&o261) { o261 } else { rt::k(K + 1 /*  */).clone() } });
        }
    }
    if (rt::truthy(&v_ask_gender) && rt::truthy(&v_gender) && !rt::eq(&v_gender, &v_ask_gender)) {
        v_him = if rt::eq_str(&v_gender, "she") { rt::k(K + 175 /* her */).clone() } else { rt::k(K + 176 /* him */).clone() };
        return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 177 /* I've only got your  */), &v_who)?, rt::k(K + 178 /*  down, and  */))?, &rt::lower(&v_pronoun)?)?, rt::k(K + 0 /*   */))?, &v_verb)?, &v_fact)?, rt::k(K + 179 /* . Did you mean  */))?, &v_him)?, rt::k(K + 180 /* ? */))?);
    }
    return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 181 /* Did you mean your  */), &v_who)?, rt::k(K + 182 /* ?  */))?, &v_pronoun)?, rt::k(K + 0 /*   */))?, &v_verb)?, &v_fact)?, rt::k(K + 73 /* . */))?);
}
static SIG__did_you_mean: rt::Sig = rt::Sig { name: "_did_you_mean", params: &["entry", "property_", "ask_gender"], positional: 3, vararg: false, kwarg: false };

/// A fact about someone they mentioned, said back: "Your mum is called Janet."
///
/// The person is the one the ask names ("my mum", "janet"), the one it points at with a pronoun
/// ("how old is she"), or, when it names nobody, the last person the store heard about. Only a
/// fact the store holds is answered: "what's my mum's name" with no name keeps the turn free for
/// whoever can answer it.
pub fn _relation_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_low = a[1].clone();
    let mut v_tasted = V::Undef;
    let mut v_worked = V::Undef;
    let mut v_have_any = V::Undef;
    let mut v_grouped = V::Undef;
    let mut v_wants_name = V::Undef;
    let mut v_wants_age = V::Undef;
    let mut v_by_name = V::Undef;
    let mut v_property_ = V::Undef;
    let mut v_who = V::Undef;
    let mut v_known = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_she = V::Undef;
    let mut v_fits = V::Undef;
    let mut v_has_fact = V::Undef;
    let mut v_held = V::Undef;
    let mut v_offered = V::Undef;
    let mut v_words = V::Undef;
    let mut v_names = V::Undef;
    let mut v_pronoun = V::Undef;
    let mut v_name = V::Undef;
    let mut v_plural = V::Undef;
    let mut v_said = V::Undef;
    let mut v_named_one = V::Undef;
    let mut v_mine = V::Undef;
    v_tasted = self::_their_taste(&[v_memory.clone(), v_low.clone()])?;
    if rt::truthy(&v_tasted) {
        return Ok(v_tasted.clone());
    }
    v_worked = self::_their_job(&[v_memory.clone(), v_low.clone()])?;
    if rt::truthy(&v_worked) {
        return Ok(v_worked.clone());
    }
    v_have_any = self::_whether_they_have(&[v_memory.clone(), v_low.clone()])?;
    if rt::truthy(&v_have_any) {
        return Ok(v_have_any.clone());
    }
    v_grouped = self::_the_names_of_the_group(&[v_memory.clone(), v_low.clone()])?;
    if rt::truthy(&v_grouped) {
        return Ok(v_grouped.clone());
    }
    v_wants_name = V::Bool((rt::truthy(&rt::method(&rt::g(n::G_THEIR_NAME), "search", &[v_low.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NAME_AGAIN), "match", &[v_low.clone()], &[])?)));
    v_wants_age = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_THEIR_AGE), "search", &[v_low.clone()], &[])?));
    v_by_name = rt::k(K + 1 /*  */).clone();
    if !(rt::truthy(&v_wants_name) || rt::truthy(&v_wants_age)) {
        return Ok(V::None);
    }
    v_property_ = if rt::truthy(&v_wants_name) { rt::k(K + 28 /* name */).clone() } else { rt::k(K + 172 /* age */).clone() };
    v_who = self::_named_person(&[v_low.clone(), v_memory.clone()])?;
    if (rt::eq_str(&v_property_, "age") && rt::truthy(&v_who) && !rt::truthy(&rt::method(&v_who, "endswith", &[rt::k(K + 13 /* s */).clone()], &[])?) && rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 19 /* \\b */), &rt::b(B::re_escape, &[v_who.clone()], &[])?)?, rt::k(K + 183 /* s\\b */))?, v_low.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_known = V::None;
    'l263: for x262 in rt::iter(&crate::memory::others(&[v_memory.clone()])?)? {
        v_entry = x262;
        if (rt::truthy(&v_who) && rt::eq(&rt::get(&v_entry, rt::k(K + 8 /* who */))?, &v_who)) {
            v_known = v_entry.clone();
            break 'l263;
        }
        if (!rt::truthy(&v_who) && rt::truthy(&self::_same_name_however_they_wrote_it(&[v_entry.clone(), v_low.clone()])?)) {
            v_known = v_entry.clone();
            v_by_name = { let o264 = rt::get(&v_entry, rt::k(K + 28 /* name */))?; if rt::truthy(&o264) { o264 } else { rt::k(K + 1 /*  */).clone() } };
            v_who = { let o265 = rt::get(&v_entry, rt::k(K + 8 /* who */))?; if rt::truthy(&o265) { o265 } else { rt::k(K + 1 /*  */).clone() } };
            break 'l263;
        }
    }
    if (rt::is_none(&v_known) && !rt::truthy(&v_who) && rt::eq_str(&v_property_, "age") && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 184 /* \\b(?:they|them)\\b */).clone(), v_low.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::is_none(&v_known) && !rt::truthy(&v_who) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 185 /* \\b(?:she|he|her|his|they|them)\\b */).clone(), v_low.clone()], &[])?)) {
        v_she = V::Bool(!rt::is_none(&rt::b(B::re_search, &[rt::k(K + 186 /* \\b(?:she|her)\\b */).clone(), v_low.clone()], &[])?));
        v_fits = if rt::truthy(&v_she) { rt::g(crate::memory::facts::n::G_SHE) } else { rt::g(crate::memory::facts::n::G_HE) };
        'l267: for x266 in rt::iter(&rt::b(B::reversed, &[crate::memory::others(&[v_memory.clone()])?], &[])?)? {
            v_entry = x266;
            v_has_fact = { let o269 = rt::get(&v_entry, &v_property_)?; if rt::truthy(&o269) { o269 } else { { let o268 = V::Bool(rt::eq_str(&v_property_, "age")); if !rt::truthy(&o268) { o268 } else { rt::get(&v_entry, rt::k(K + 187 /* months */))? } } } };
            if (rt::truthy(&v_has_fact) && rt::truthy(&self::_pronoun_fits(&[{ let o270 = rt::get(&v_entry, rt::k(K + 8 /* who */))?; if rt::truthy(&o270) { o270 } else { rt::k(K + 1 /*  */).clone() } }, v_fits.clone()])?)) {
                v_known = v_entry.clone();
                v_who = { let o271 = rt::get(&v_entry, rt::k(K + 8 /* who */))?; if rt::truthy(&o271) { o271 } else { rt::k(K + 1 /*  */).clone() } };
                break 'l267;
            }
        }
    }
    if (rt::is_none(&v_known) && !rt::truthy(&v_who) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 188 /* \\b(?:she|he|her|his)\\b */).clone(), v_low.clone()], &[])?)) {
        v_held = V::list({ let mut l272: Vec<V> = Vec::new();
        for x273 in rt::iter(&crate::memory::others(&[v_memory.clone()])?)? {
        let v_entry = x273;
        if !(rt::isa(&v_entry, &[B::dict]) && (rt::truthy(&rt::get(&v_entry, &v_property_)?) || (rt::eq_str(&v_property_, "age") && rt::truthy(&rt::get(&v_entry, rt::k(K + 187 /* months */))?)))) { continue; }
        l272.push(v_entry.clone());
        }
l272 });
        if rt::eq(&V::int(rt::len(&v_held)?), &V::Int(1)) {
            v_offered = self::_did_you_mean(&[rt::index(&v_held, &V::Int(0))?, v_property_.clone(), self::_ask_gender(&[v_low.clone()])?])?;
            if rt::truthy(&v_offered) {
                return Ok(v_offered.clone());
            }
        }
    }
    if (rt::is_none(&v_known) && rt::truthy(&v_who)) {
        'l275: for x274 in rt::iter(&crate::memory::others(&[v_memory.clone()])?)? {
            v_entry = x274;
            v_words = V::list({ let mut l276: Vec<V> = Vec::new();
            for x277 in rt::iter(&rt::method(&rt::str(&{ let o278 = rt::get(&v_entry, rt::k(K + 8 /* who */))?; if rt::truthy(&o278) { o278 } else { rt::k(K + 1 /*  */).clone() } }), "split", &[rt::k(K + 65 /*  and  */).clone()], &[])?)? {
            let v_w = x277;
            l276.push(rt::strip(&v_w)?);
            }
l276 });
            v_names = { let o279 = rt::get(&v_entry, rt::k(K + 108 /* names */))?; if rt::truthy(&o279) { o279 } else { V::list(vec![]) } };
            v_grouped = self::_relations_of(&[rt::get(&v_entry, rt::k(K + 8 /* who */))?])?;
            if (rt::gt(&V::int(rt::len(&v_names)?), &V::Int(1))? && (rt::contains(&v_words, &v_who)? || rt::contains(&v_grouped, &self::_canon_relation(&[v_who.clone()])?)?)) {
                return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 189 /* You told me your  */), &rt::str(&rt::index(&v_entry, rt::k(K + 8 /* who */))?))?, rt::k(K + 190 /*  are  */))?, &self::_a_list_of_names(&[v_names.clone()])?)?, rt::k(K + 191 /*  - which one is your  */))?, &v_who)?, rt::k(K + 180 /* ? */))?);
            }
        }
    }
    if (rt::is_none(&v_known) && rt::truthy(&v_wants_name) && rt::truthy(&v_who)) {
        return Ok(rt::add(&rt::add(rt::k(K + 149 /* You haven't told me a name for your  */), &v_who)?, rt::k(K + 105 /*  yet. */))?);
    }
    if (!rt::is_none(&v_known) && !rt::truthy(&rt::get(&v_known, &v_property_)?) && rt::eq_str(&v_property_, "age") && rt::truthy(&rt::get(&v_known, rt::k(K + 28 /* name */))?)) {
        v_pronoun = self::_pronoun_for(&[v_who.clone(), v_known.clone()])?;
        return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 66 /* Your  */), &v_who)?, rt::k(K + 192 /*  is called  */))?, &self::_called(&[rt::str(&rt::index(&v_known, rt::k(K + 28 /* name */))?)])?)?, rt::k(K + 193 /* , but you haven't told me how old  */))?, &v_pronoun)?, &if rt::eq_str(&v_pronoun, "they") { rt::k(K + 194 /*  are. */).clone() } else { rt::k(K + 195 /*  is. */).clone() })?);
    }
    if (rt::eq_str(&v_property_, "age") && rt::truthy(&v_known) && rt::truthy(&rt::get(&v_known, rt::k(K + 187 /* months */))?) && !rt::truthy(&rt::get(&v_known, rt::k(K + 172 /* age */))?)) {
        v_pronoun = rt::str(&{ let o280 = rt::get(&v_known, rt::k(K + 53 /* pronoun */))?; if rt::truthy(&o280) { o280 } else { rt::k(K + 1 /*  */).clone() } });
        if rt::truthy(&v_who) {
            v_name = rt::add(rt::k(K + 66 /* Your  */), &v_who)?;
            v_plural = rt::method(&v_who, "endswith", &[rt::k(K + 13 /* s */).clone()], &[])?;
        } else {
            v_name = rt::method(&{ let mut d281 = rt::Dict::default();
rt::dict_put(&mut d281, rt::k(K + 15 /* she */).clone(), rt::k(K + 165 /* She */).clone())?;
rt::dict_put(&mut d281, rt::k(K + 16 /* he */).clone(), rt::k(K + 166 /* He */).clone())?;
V::dict(d281) }, "get", &[v_pronoun.clone(), rt::k(K + 167 /* They */).clone()], &[])?;
            v_plural = V::Bool(rt::contains(rt::k(K + 196), &v_pronoun)?);
        }
        return Ok(rt::add(&rt::add(&rt::add(&v_name, &if rt::truthy(&v_plural) { rt::k(K + 190 /*  are  */).clone() } else { rt::k(K + 83 /*  is  */).clone() })?, &rt::str(&rt::index(&v_known, rt::k(K + 187 /* months */))?))?, rt::k(K + 197 /*  months old. */))?);
    }
    if (rt::is_none(&v_known) || !rt::truthy(&rt::get(&v_known, &v_property_)?)) {
        return Ok(V::None);
    }
    v_said = if rt::eq_str(&v_property_, "name") { self::_called(&[rt::str(&rt::index(&v_known, &v_property_)?)])? } else { rt::str(&rt::index(&v_known, &v_property_)?) };
    if !rt::truthy(&v_who) {
        return Ok(rt::add(&rt::add(&if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 198 /* \\bthey\\b */).clone(), v_low.clone()], &[])?) { rt::k(K + 199 /* Their  */).clone() } else { rt::k(K + 200 /* That's  */).clone() }, &v_said)?, rt::k(K + 73 /* . */))?);
    }
    if (rt::truthy(&rt::get(&v_known, rt::k(K + 28 /* name */))?) && (rt::truthy(&v_by_name) || rt::truthy(&self::_same_name(&[rt::str(&rt::index(&v_known, rt::k(K + 28 /* name */))?), v_low.clone()])?))) {
        v_named_one = self::_called(&[rt::str(&rt::index(&v_known, rt::k(K + 28 /* name */))?)])?;
        return Ok(rt::add(&rt::add(&rt::add(&v_named_one, &if rt::eq_str(&v_property_, "name") { rt::k(K + 192 /*  is called  */).clone() } else { rt::k(K + 83 /*  is  */).clone() })?, &v_said)?, rt::k(K + 73 /* . */))?);
    }
    v_mine = rt::add(&rt::add(&rt::add(rt::k(K + 66 /* Your  */), &v_who)?, rt::k(K + 0 /*   */))?, &if rt::truthy(&self::_more_than_one(&[v_who.clone()])?) { rt::k(K + 173 /* are  */).clone() } else { rt::k(K + 174 /* is  */).clone() })?;
    if rt::eq_str(&v_property_, "name") {
        return Ok(rt::add(&rt::add(&rt::add(&v_mine, rt::k(K + 201 /* called  */))?, &v_said)?, rt::k(K + 73 /* . */))?);
    }
    if rt::truthy(&rt::get(&v_known, rt::k(K + 33 /* turns */))?) {
        return Ok(self::_one_age(&[v_who.clone(), rt::index(&v_known, rt::k(K + 172 /* age */))?, rt::str(&rt::index(&v_known, rt::k(K + 33 /* turns */))?), rt::get(&v_known, rt::k(K + 202 /* to_come */))?, rt::default(n::G__one_age, 4)])?);
    }
    return Ok(rt::add(&rt::add(&v_mine, &v_said)?, rt::k(K + 73 /* . */))?);
}
static SIG__relation_reply: rt::Sig = rt::Sig { name: "_relation_reply", params: &["memory", "low"], positional: 2, vararg: false, kwarg: false };

/// The pronoun a person takes: "she", "he" or "they".
///
/// Most words say it ("mum" is a she, "son" is a he). A role can be held by anybody - a landlord,
/// a tutor, a boss - and the store had them as both, so the first test won and a landlord called
/// Mr Smith was answered as a "she". A title is evidence and wins over the word: Mr is a he.
pub fn _pronoun_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_who = a[0].clone();
    let mut v_known = a[1].clone();
    let mut v_name = V::Undef;
    let mut v_title = V::Undef;
    v_name = rt::str(&{ let o282 = rt::get(&{ let o284 = v_known.clone(); if rt::truthy(&o284) { o284 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 28 /* name */))?; if rt::truthy(&o282) { o282 } else { rt::k(K + 1 /*  */).clone() } });
    v_title = if (rt::contains(&v_name, rt::k(K + 0 /*   */))? || rt::truthy(&v_name)) { rt::lower(&rt::method(&rt::index(&rt::method(&v_name, "split", &[rt::k(K + 0 /*   */).clone()], &[])?, &V::Int(0))?, "strip", &[rt::k(K + 73 /* . */).clone()], &[])?)? } else { rt::k(K + 1 /*  */).clone() };
    if rt::contains(&rt::g(crate::memory::facts::n::G_TITLE_GENDER), &v_title)? {
        return Ok(rt::index(&rt::g(crate::memory::facts::n::G_TITLE_GENDER), &v_title)?);
    }
    if (rt::contains(&rt::g(crate::memory::facts::n::G_SHE), &v_who)? && !rt::contains(&rt::g(crate::memory::facts::n::G_HE), &v_who)?) {
        return Ok(rt::k(K + 15 /* she */).clone());
    }
    if (rt::contains(&rt::g(crate::memory::facts::n::G_HE), &v_who)? && !rt::contains(&rt::g(crate::memory::facts::n::G_SHE), &v_who)?) {
        return Ok(rt::k(K + 16 /* he */).clone());
    }
    return Ok(rt::k(K + 67 /* they */).clone());
}
static SIG__pronoun_for: rt::Sig = rt::Sig { name: "_pronoun_for", params: &["who", "known"], positional: 2, vararg: false, kwarg: false };

/// The group word the person used, in the spelling the answer can say out loud.
///
/// "childrens" is a slip for "children" and the possessive is the same ask ("what are my
/// childrens names"), so the word that matched is the one the answer uses, never their typo.
pub fn _the_group_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_who = a[0].clone();
    let mut v_word = V::Undef;
    v_who = rt::lower(&rt::str(&{ let o285 = v_who.clone(); if rt::truthy(&o285) { o285 } else { rt::k(K + 1 /*  */).clone() } }))?;
    'l287: for x286 in rt::iter(&V::tuple(vec![v_who.clone(), if rt::truthy(&rt::method(&v_who, "endswith", &[rt::k(K + 203 /* es */).clone()], &[])?) { rt::slice(&v_who, &V::None, &V::Int(-2), &V::None)? } else { rt::k(K + 1 /*  */).clone() }, if rt::truthy(&rt::method(&v_who, "endswith", &[rt::k(K + 13 /* s */).clone()], &[])?) { rt::slice(&v_who, &V::None, &V::Int(-1), &V::None)? } else { rt::k(K + 1 /*  */).clone() }, rt::method(&rt::g(n::G_CHILD_OF), "get", &[v_who.clone(), rt::k(K + 1 /*  */).clone()], &[])?, rt::add(&v_who, rt::k(K + 13 /* s */))?]))? {
        v_word = x286;
        if (rt::truthy(&v_word) && rt::contains(&rt::g(n::G_PERSON_GROUP), &v_word)?) {
            return Ok(v_word.clone());
        }
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__the_group_word: rt::Sig = rt::Sig { name: "_the_group_word", params: &["who"], positional: 1, vararg: false, kwarg: false };

/// Whether any of the person's own lines named this group, in any spelling of it.
///
/// A group the store holds nothing for is either one nobody mentioned ("what are my parents
/// called" in a chat that never spoke of them) or one named in a line the readers could not
/// file ("my kids are called tom and sam"). Only the first may be answered "you haven't told
/// me": the second would deny the line before it.
pub fn _the_group_was_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_who = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_word = V::Undef;
    let mut v_forms = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    v_word = self::_the_group_word(&[v_who.clone()])?;
    if !rt::truthy(&v_word) {
        return Ok(V::Bool(false));
    }
    v_forms = rt::set(vec![v_word.clone(), rt::add(&v_word, rt::k(K + 13 /* s */))?, rt::add(&v_word, rt::k(K + 203 /* es */))?, rt::method(&rt::g(n::G_CHILD_OF), "get", &[v_word.clone(), rt::k(K + 1 /*  */).clone()], &[])?])?;
    v_forms = V::set({ let mut t288 = rt::Set::default();
    for x289 in rt::iter(&v_forms)? {
    let v_one = x289;
    if !(rt::truthy(&v_one) && rt::gt(&V::int(rt::len(&v_one)?), &V::Int(2))?) { continue; }
    let y288 = v_one.clone();
    rt::set_put(&mut t288, y288)?;
    }
t288 });
    'l294: for x290 in rt::iter(&{ let o291 = rt::get(&{ let o293 = v_memory.clone(); if rt::truthy(&o293) { o293 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 33 /* turns */))?; if rt::truthy(&o291) { o291 } else { V::list(vec![]) } })? {
        v_turn = x290;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l294;
        }
        v_said = rt::lower(&rt::str(&{ let o295 = rt::get(&v_turn, rt::k(K + 27 /* user */))?; if rt::truthy(&o295) { o295 } else { rt::k(K + 1 /*  */).clone() } }))?;
        if { let mut r296 = false;
        'g296: for x297 in rt::iter(&v_forms)? {
        let v_one = x297;
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 204 /* (?<![a-z]) */), &rt::b(B::re_escape, &[v_one.clone()], &[])?)?, rt::k(K + 205 /* (?![a-z]) */))?, v_said.clone()], &[])?) { r296 = true; break 'g296; }
        }
r296 } {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_group_was_said: rt::Sig = rt::Sig { name: "_the_group_was_said", params: &["who", "memory"], positional: 2, vararg: false, kwarg: false };

/// How old a person they told us about is, said back: "Your son is 7."
///
/// Their ages are filed with the person ("my son is 7", "my mum is 68"), so the ask is about
/// what the chat has been told, not about the world. A form of words the store has no pattern
/// for still reaches this: "how old is the little one" is answered when a child was the last
/// person named, and an honest "you haven't told me" comes back when no age was ever given.
pub fn _ages_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_low = a[1].clone();
    let mut v_text = a[2].clone();
    let mut v_said = V::Undef;
    let mut v_told = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_who_said = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_held = V::Undef;
    let mut v_to_come = V::Undef;
    let mut v_age = V::Undef;
    let mut v_months = V::Undef;
    let mut v_placed = V::Undef;
    let mut v_who = V::Undef;
    let mut v_asked_plural = V::Undef;
    let mut v_group = V::Undef;
    let mut v_word = V::Undef;
    let mut v_members = V::Undef;
    let mut v_children = V::Undef;
    let mut v_ages = V::Undef;
    let mut v_theirs = V::Undef;
    let mut v_pronoun = V::Undef;
    let mut v_when = V::Undef;
    let mut v_he = V::Undef;
    let mut v_pet = V::Undef;
    let mut v_family = V::Undef;
    if !rt::isa(&v_low, &[B::str]) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_continues_an_about_ask(&[v_memory.clone(), v_low.clone()])?) {
        return Ok(V::None);
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G_AGE_ASK), "search", &[v_low.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_AGE_WORD), "search", &[v_low.clone()], &[])?)) {
        v_said = rt::lower(&rt::method(&rt::strip(&rt::str(&{ let o298 = v_text.clone(); if rt::truthy(&o298) { o298 } else { v_low.clone() } }))?, "rstrip", &[rt::k(K + 206 /* ?.! */).clone()], &[])?)?;
        if !(rt::truthy(&self::_just_gave_an_age(&[v_memory.clone()])?) && rt::truthy(&rt::method(&rt::g(n::G_AGE_AGAIN), "match", &[v_said.clone()], &[])?)) {
            return Ok(V::None);
        }
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_AGE_AS_A_CAUSE), "search", &[v_low.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_AGE_ASK), "search", &[v_low.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_AGE_ASK), "search", &[v_low.clone()], &[])?) && !rt::truthy(&self::_age_is_about_a_person(&[v_low.clone(), v_memory.clone()])?)) {
        return Ok(V::None);
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G_AGE_ASK), "search", &[v_low.clone()], &[])?) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 207 /* \\b(?:normal|typical|usual|common|expected)\\b */).clone(), v_low.clone()], &[])?) && { let mut r299 = false;
    'g299: for x300 in rt::iter(&crate::memory::others(&[v_memory.clone()])?)? {
    let v_entry = x300;
    if (rt::isa(&rt::get(&v_entry, rt::k(K + 172 /* age */))?, &[B::int]) || rt::isa(&rt::get(&v_entry, rt::k(K + 187 /* months */))?, &[B::int]) || rt::truthy(&rt::get(&v_entry, rt::k(K + 208 /* ages */))?)) { r299 = true; break 'g299; }
    }
r299 }) {
        return Ok(V::None);
    }
    v_told = V::list(vec![]);
    'l302: for x301 in rt::iter(&crate::memory::others(&[v_memory.clone()])?)? {
        v_entry = x301;
        v_who_said = rt::str(&{ let o303 = rt::get(&v_entry, rt::k(K + 8 /* who */))?; if rt::truthy(&o303) { o303 } else { rt::k(K + 1 /*  */).clone() } });
        v_turns = rt::str(&{ let o304 = rt::get(&v_entry, rt::k(K + 33 /* turns */))?; if rt::truthy(&o304) { o304 } else { rt::k(K + 1 /*  */).clone() } });
        v_held = rt::str(&{ let o305 = rt::get(&v_entry, rt::k(K + 28 /* name */))?; if rt::truthy(&o305) { o305 } else { rt::k(K + 1 /*  */).clone() } });
        v_to_come = rt::get(&v_entry, rt::k(K + 202 /* to_come */))?;
        if rt::isa(&rt::get(&v_entry, rt::k(K + 172 /* age */))?, &[B::int]) {
            let _ = rt::method(&v_told, "append", &[V::tuple(vec![v_who_said.clone(), rt::index(&v_entry, rt::k(K + 172 /* age */))?, v_turns.clone(), if rt::isa(&v_to_come, &[B::int]) { v_to_come.clone() } else { V::None }, v_held.clone()])], &[])?;
        }
        'l308: for x306 in rt::iter(&{ let o307 = rt::get(&v_entry, rt::k(K + 208 /* ages */))?; if rt::truthy(&o307) { o307 } else { V::list(vec![]) } })? {
            v_age = x306;
            if rt::isa(&v_age, &[B::int]) {
                let _ = rt::method(&v_told, "append", &[V::tuple(vec![v_who_said.clone(), v_age.clone(), v_turns.clone(), V::None, rt::k(K + 1 /*  */).clone()])], &[])?;
            }
        }
        v_months = rt::get(&v_entry, rt::k(K + 187 /* months */))?;
        if rt::isa(&v_months, &[B::int]) {
            let _ = rt::method(&v_told, "append", &[V::tuple(vec![v_who_said.clone(), rt::add(&rt::str(&v_months), rt::k(K + 209 /*  months */))?, v_turns.clone(), V::None, v_held.clone()])], &[])?;
        }
    }
    if !rt::truthy(&self::_named_person(&[v_low.clone(), v_memory.clone()])?) {
        v_placed = self::_the_place_word_filed(&[v_memory.clone(), v_low.clone()])?;
        if rt::truthy(&v_placed) {
            return Ok(v_placed.clone());
        }
    }
    v_who = self::_named_person(&[v_low.clone(), v_memory.clone()])?;
    v_asked_plural = { let o310 = V::Bool(rt::truthy(&v_who)); if !rt::truthy(&o310) { o310 } else { { let o309 = rt::method(&v_who, "endswith", &[rt::k(K + 13 /* s */).clone()], &[])?; if rt::truthy(&o309) { o309 } else { V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 19 /* \\b */), &rt::b(B::re_escape, &[v_who.clone()], &[])?)?, rt::k(K + 183 /* s\\b */))?, v_low.clone()], &[])?)) } } } };
    v_group = rt::method(&rt::g(n::G_GROUP_ASK), "search", &[v_low.clone()], &[])?;
    if rt::truthy(&v_group) {
        v_word = rt::lower(&rt::method(&v_group, "group", &[V::Int(1)], &[])?)?;
        v_members = V::list({ let mut l311: Vec<V> = Vec::new();
        for x312 in rt::iter(&v_told)? {
        let v_entry = x312;
        if !(rt::contains(&rt::index(&rt::g(n::G_FAMILY_GROUP), &v_word)?, &rt::index(&rt::split(&rt::index(&v_entry, &V::Int(0))?)?, &V::Int(0))?)? || rt::eq(&rt::index(&rt::split(&rt::index(&v_entry, &V::Int(0))?)?, &V::Int(0))?, &v_word) || rt::contains(&rt::index(&rt::g(n::G_FAMILY_GROUP), &v_word)?, &rt::get(&rt::g(n::G_CHILD_OF), &rt::index(&rt::split(&rt::index(&v_entry, &V::Int(0))?)?, &V::Int(0))?)?)?) { continue; }
        l311.push(v_entry.clone());
        }
l311 });
        if rt::truthy(&v_members) {
            return Ok(self::_ages_sentence(&[v_members.clone()])?);
        }
        if (rt::contains(rt::k(K + 210), &v_word)? && !rt::truthy(&v_told)) {
            return Ok(rt::k(K + 211 /* You haven't told me how old they are. */).clone());
        }
        return Ok(rt::add(&rt::add(rt::k(K + 212 /* You haven't told me how old your  */), &v_word)?, rt::k(K + 194 /*  are. */))?);
    }
    if (!rt::truthy(&v_who) && rt::truthy(&rt::method(&rt::g(n::G_THE_KIDS), "search", &[v_low.clone()], &[])?)) {
        v_children = V::list({ let mut l313: Vec<V> = Vec::new();
        for x314 in rt::iter(&v_told)? {
        let v_entry = x314;
        if !rt::contains(&rt::g(n::G_CHILD), &rt::method(&rt::g(n::G_CHILD_OF), "get", &[rt::index(&v_entry, &V::Int(0))?, rt::method(&rt::index(&v_entry, &V::Int(0))?, "rstrip", &[rt::k(K + 13 /* s */).clone()], &[])?], &[])?)? { continue; }
        l313.push(v_entry.clone());
        }
l313 });
        if rt::truthy(&rt::method(&rt::g(n::G_CHILD_WORD), "search", &[v_low.clone()], &[])?) {
            if !rt::truthy(&v_children) {
                return Ok(rt::k(K + 211 /* You haven't told me how old they are. */).clone());
            }
            return Ok(self::_ages_sentence(&[v_children.clone()])?);
        }
        v_told = { let o315 = v_children.clone(); if rt::truthy(&o315) { o315 } else { v_told.clone() } };
        if (!rt::truthy(&v_told) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 213 /* \\b(?:kids?|children|child|family)\\b */).clone(), v_low.clone()], &[])?)) {
            v_ages = self::_pet_ages(&[v_memory.clone()])?;
            if rt::truthy(&v_ages) {
                return Ok(self::_pet_ages_sentence(&[v_ages.clone()])?);
            }
        }
        if !rt::truthy(&v_told) {
            v_theirs = rt::get(&v_memory, rt::k(K + 214 /* their_age */))?;
            if (rt::isa(&v_theirs, &[B::dict]) && rt::truthy(&rt::get(&v_theirs, rt::k(K + 172 /* age */))?)) {
                return Ok(self::_one_age(&[rt::k(K + 1 /*  */).clone(), rt::index(&v_theirs, rt::k(K + 172 /* age */))?, { let o316 = rt::get(&v_theirs, rt::k(K + 33 /* turns */))?; if rt::truthy(&o316) { o316 } else { rt::k(K + 1 /*  */).clone() } }, V::None, rt::default(n::G__one_age, 4)])?);
            }
            return Ok(rt::k(K + 211 /* You haven't told me how old they are. */).clone());
        }
        return Ok(self::_ages_sentence(&[v_told.clone()])?);
    }
    if (!rt::truthy(&v_who) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 215 /* \\b(?:she|her|hers|he|him|his)\\b */).clone(), v_low.clone()], &[])?)) {
        v_who = self::_person_from_pronoun(&[v_low.clone(), v_memory.clone(), rt::default(n::G__person_from_pronoun, 2)])?;
        if !rt::truthy(&v_who) {
            v_pronoun = if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 186 /* \\b(?:she|her)\\b */).clone(), v_low.clone()], &[])?) { rt::k(K + 15 /* she */).clone() } else { rt::k(K + 16 /* he */).clone() };
            'l318: for x317 in rt::iter(&crate::memory::others(&[v_memory.clone()])?)? {
                v_entry = x317;
                if !rt::eq(&rt::str(&{ let o319 = rt::get(&v_entry, rt::k(K + 53 /* pronoun */))?; if rt::truthy(&o319) { o319 } else { rt::k(K + 1 /*  */).clone() } }), &v_pronoun) {
                    continue 'l318;
                }
                v_age = rt::get(&v_entry, rt::k(K + 172 /* age */))?;
                v_months = rt::get(&v_entry, rt::k(K + 187 /* months */))?;
                if (!rt::isa(&v_age, &[B::int]) && !rt::isa(&v_months, &[B::int])) {
                    continue 'l318;
                }
                if rt::isa(&v_months, &[B::int]) {
                    return Ok(rt::add(&rt::add(&if rt::eq_str(&v_pronoun, "he") { rt::k(K + 216 /* He is  */).clone() } else { rt::k(K + 217 /* She is  */).clone() }, &rt::str(&v_months))?, rt::k(K + 218 /*  months. */))?);
                }
                v_when = rt::str(&{ let o320 = rt::get(&v_entry, rt::k(K + 33 /* turns */))?; if rt::truthy(&o320) { o320 } else { rt::k(K + 1 /*  */).clone() } });
                v_he = V::Bool(rt::eq_str(&v_pronoun, "he"));
                if rt::truthy(&v_when) {
                    return Ok(rt::add(&rt::add(&rt::add(&rt::add(&if rt::truthy(&v_he) { rt::k(K + 219 /* He turns  */).clone() } else { rt::k(K + 220 /* She turns  */).clone() }, &rt::str(&v_age))?, rt::k(K + 0 /*   */))?, &v_when)?, rt::k(K + 73 /* . */))?);
                }
                return Ok(rt::add(&rt::add(&if rt::truthy(&v_he) { rt::k(K + 216 /* He is  */).clone() } else { rt::k(K + 217 /* She is  */).clone() }, &rt::str(&v_age))?, rt::k(K + 73 /* . */))?);
            }
        }
    }
    if !rt::truthy(&v_who) {
        v_pet = self::_pet_age_reply(&[v_memory.clone(), v_low.clone()])?;
        if rt::truthy(&v_pet) {
            return Ok(v_pet.clone());
        }
        return Ok(V::None);
    }
    'l322: for x321 in rt::iter(&v_told)? {
        let w323 = x321;
        let u323 = rt::unpack(&w323, 5)?;
        v_who_said = u323[0].clone();
        v_age = u323[1].clone();
        v_turns = u323[2].clone();
        v_to_come = u323[3].clone();
        v_held = u323[4].clone();
        if (rt::truthy(&v_held) && rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 19 /* \\b */), &rt::b(B::re_escape, &[rt::lower(&v_held)?], &[])?)?, rt::k(K + 19 /* \\b */))?, v_low.clone()], &[])?)) {
            return Ok(self::_one_age(&[v_who.clone(), v_age.clone(), v_turns.clone(), v_to_come.clone(), v_held.clone()])?);
        }
    }
    if rt::truthy(&v_asked_plural) {
        v_word = if rt::truthy(&rt::method(&v_who, "endswith", &[rt::k(K + 13 /* s */).clone()], &[])?) { v_who.clone() } else { rt::add(&v_who, rt::k(K + 13 /* s */))? };
        v_family = V::list({ let mut l324: Vec<V> = Vec::new();
        for x325 in rt::iter(&v_told)? {
        let v_age = x325;
        if !rt::eq(&rt::index(&rt::split(&rt::index(&v_age, &V::Int(0))?)?, &V::Int(0))?, &v_word) { continue; }
        l324.push(v_age.clone());
        }
l324 });
        if rt::gt(&V::int(rt::len(&v_family)?), &V::Int(1))? {
            return Ok(self::_ages_sentence(&[v_family.clone()])?);
        }
    }
    'l327: for x326 in rt::iter(&v_told)? {
        let w328 = x326;
        let u328 = rt::unpack(&w328, 5)?;
        v_who_said = u328[0].clone();
        v_age = u328[1].clone();
        v_turns = u328[2].clone();
        v_to_come = u328[3].clone();
        v_held = u328[4].clone();
        if (rt::eq(&v_who_said, &v_who) || (rt::truthy(&rt::method(&v_who, "endswith", &[rt::k(K + 13 /* s */).clone()], &[])?) && rt::eq(&v_who_said, &rt::slice(&v_who, &V::None, &V::Int(-1), &V::None)?))) {
            return Ok(self::_one_age(&[v_who.clone(), v_age.clone(), v_turns.clone(), v_to_come.clone(), v_held.clone()])?);
        }
    }
    v_family = V::list({ let mut l329: Vec<V> = Vec::new();
    for x330 in rt::iter(&v_told)? {
    let v_one = x330;
    if !rt::contains(&V::tuple(vec![rt::add(&v_who, rt::k(K + 13 /* s */))?, rt::method(&rt::g(n::G__IRREGULAR_PLURAL), "get", &[v_who.clone(), rt::add(&v_who, rt::k(K + 13 /* s */))?], &[])?]), &rt::index(&rt::split(&rt::index(&v_one, &V::Int(0))?)?, &V::Int(0))?)? { continue; }
    l329.push(v_one.clone());
    }
l329 });
    if rt::truthy(&v_family) {
        return Ok(self::_ages_sentence(&[v_family.clone()])?);
    }
    return Ok(rt::add(&rt::add(rt::k(K + 212 /* You haven't told me how old your  */), &v_who)?, &if rt::truthy(&rt::method(&v_who, "endswith", &[rt::k(K + 13 /* s */).clone()], &[])?) { rt::k(K + 194 /*  are. */).clone() } else { rt::k(K + 195 /*  is. */).clone() })?);
}
static SIG__ages_reply: rt::Sig = rt::Sig { name: "_ages_reply", params: &["memory", "low", "text"], positional: 3, vararg: false, kwarg: false };

/// "young", "old" or "" - the end of the family the ask's place word names, and the word.
///
/// The place word has to be the whole of the noun phrase, so an adjective use ("the oldest
/// person in the world", "the little dog") is not somebody's place in their family.
pub fn _the_place_end(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_low = a[0].clone();
    let mut v_asked = V::Undef;
    let mut v_after = V::Undef;
    let mut v_next_word = V::Undef;
    let mut v_word = V::Undef;
    v_asked = rt::method(&rt::g(n::G__A_PLACE_ASK), "search", &[rt::str(&{ let o331 = v_low.clone(); if rt::truthy(&o331) { o331 } else { rt::k(K + 1 /*  */).clone() } })], &[])?;
    if !rt::truthy(&v_asked) {
        return Ok(rt::k(K + 221).clone());
    }
    v_after = rt::slice(&rt::str(&v_low), &rt::method(&v_asked, "end", &[], &[])?, &V::None, &V::None)?;
    v_after = rt::strip(&rt::index(&rt::b(B::re_split, &[rt::k(K + 222 /* [.,;:!?] */).clone(), v_after.clone()], &[("maxsplit", V::Int(1))])?, &V::Int(0))?)?;
    v_next_word = if rt::truthy(&v_after) { rt::lower(&rt::index(&rt::split(&v_after)?, &V::Int(0))?)? } else { rt::k(K + 1 /*  */).clone() };
    if (rt::truthy(&v_next_word) && !rt::contains(&rt::g(n::G__THE_PLACE_STANDS_ALONE), &v_next_word)?) {
        return Ok(rt::k(K + 221).clone());
    }
    v_word = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::method(&v_asked, "group", &[rt::k(K + 8 /* who */).clone()], &[])?)?)?], &[])?;
    return Ok(V::tuple(vec![if rt::contains(&rt::g(n::G__THE_YOUNGER_END), &v_word)? { rt::k(K + 223 /* young */).clone() } else { rt::k(K + 224 /* old */).clone() }, v_word.clone()]));
}
static SIG__the_place_end: rt::Sig = rt::Sig { name: "_the_place_end", params: &["low"], positional: 1, vararg: false, kwarg: false };

/// The ages the chat holds for children of theirs, oldest first as (word, age, turns).
pub fn _the_child_ages_on_file(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_who = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_age = V::Undef;
    v_found = V::list(vec![]);
    'l333: for x332 in rt::iter(&crate::memory::others(&[v_memory.clone()])?)? {
        v_entry = x332;
        if !rt::isa(&v_entry, &[B::dict]) {
            continue 'l333;
        }
        v_who = rt::lower(&rt::str(&{ let o334 = rt::get(&v_entry, rt::k(K + 8 /* who */))?; if rt::truthy(&o334) { o334 } else { rt::k(K + 1 /*  */).clone() } }))?;
        if (!rt::contains(&rt::g(n::G_CHILD), &rt::method(&rt::g(n::G_CHILD_OF), "get", &[v_who.clone(), rt::method(&v_who, "rstrip", &[rt::k(K + 13 /* s */).clone()], &[])?], &[])?)? && !rt::contains(&rt::g(n::G_CHILD), &v_who)?) {
            continue 'l333;
        }
        v_turns = rt::str(&{ let o335 = rt::get(&v_entry, rt::k(K + 33 /* turns */))?; if rt::truthy(&o335) { o335 } else { rt::k(K + 1 /*  */).clone() } });
        if rt::isa(&rt::get(&v_entry, rt::k(K + 172 /* age */))?, &[B::int]) {
            let _ = rt::method(&v_found, "append", &[V::tuple(vec![v_who.clone(), rt::index(&v_entry, rt::k(K + 172 /* age */))?, v_turns.clone()])], &[])?;
        }
        'l338: for x336 in rt::iter(&{ let o337 = rt::get(&v_entry, rt::k(K + 208 /* ages */))?; if rt::truthy(&o337) { o337 } else { V::list(vec![]) } })? {
            v_age = x336;
            if rt::isa(&v_age, &[B::int]) {
                let _ = rt::method(&v_found, "append", &[V::tuple(vec![v_who.clone(), v_age.clone(), v_turns.clone()])], &[])?;
            }
        }
    }
    return Ok(v_found.clone());
}
static SIG__the_child_ages_on_file: rt::Sig = rt::Sig { name: "_the_child_ages_on_file", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// How old the child at the end of the family the ask names is, or "" when that end is empty.
///
/// A child named by their place is the same child however the place is said: "the little one",
/// "the baby" and "the youngest" are one end of the family, "the eldest" and "the oldest" the
/// other. Asked in a word the store has nothing filed under, the answer used to be a shrug - and
/// usually advice about the world, which is a confident answer to a question nobody asked - about
/// a child the chat had been told an age for one line before. So the end the ask names is read
/// against every age on file for a child of theirs, and the youngest or the eldest of them is the
/// answer. With no age at that end, the honest line is that the chat was never told.
pub fn _the_place_word_filed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_low = a[1].clone();
    let mut v_end = V::Undef;
    let mut v_word = V::Undef;
    let mut v_ages = V::Undef;
    let mut v_who = V::Undef;
    let mut v_age = V::Undef;
    let mut v_turns = V::Undef;
    let w339 = self::_the_place_end(&[v_low.clone()])?;
    let u339 = rt::unpack(&w339, 2)?;
    v_end = u339[0].clone();
    v_word = u339[1].clone();
    if !rt::truthy(&v_end) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if !rt::truthy(&v_word) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_ages = self::_the_child_ages_on_file(&[v_memory.clone()])?;
    if !rt::truthy(&v_ages) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    let _ = rt::method(&v_ages, "sort", &[], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["one"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_one = a[0].clone();
    Ok(rt::index(&v_one, &V::Int(1))?)
}) })])?;
    let w340 = if rt::eq_str(&v_end, "young") { rt::index(&v_ages, &V::Int(0))? } else { rt::index(&v_ages, &V::Int(-1))? };
    let u340 = rt::unpack(&w340, 3)?;
    v_who = u340[0].clone();
    v_age = u340[1].clone();
    v_turns = u340[2].clone();
    if rt::contains(&V::list({ let mut l341: Vec<V> = Vec::new();
    for x342 in rt::iter(&rt::slice(&v_ages, &V::None, &V::Int(-1), &V::None)?)? {
    let v_one = x342;
    if !rt::eq_str(&v_end, "old") { continue; }
    l341.push(rt::index(&v_one, &V::Int(1))?);
    }
l341 }), &v_age)? {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(self::_one_age(&[v_word.clone(), v_age.clone(), v_turns.clone(), V::None, rt::default(n::G__one_age, 4)])?);
}
static SIG__the_place_word_filed: rt::Sig = rt::Sig { name: "_the_place_word_filed", params: &["memory", "low"], positional: 2, vararg: false, kwarg: false };

/// The animals the store holds an age for.
pub fn _pet_ages(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    return Ok(V::list({ let mut l343: Vec<V> = Vec::new();
    for x344 in rt::iter(&{ let o345 = rt::get(&crate::memory::user(&[v_memory.clone()])?, rt::k(K + 29 /* pets */))?; if rt::truthy(&o345) { o345 } else { V::list(vec![]) } })? {
    let v_pet = x344;
    if !(rt::isa(&v_pet, &[B::dict]) && rt::isa(&rt::get(&v_pet, rt::k(K + 172 /* age */))?, &[B::int])) { continue; }
    l343.push(v_pet.clone());
    }
l343 }));
}
static SIG__pet_ages: rt::Sig = rt::Sig { name: "_pet_ages", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The age a pronoun answer is about, said with the animal's name, or None.
///
/// A pronoun is never a name. "we rehomed a greyhound in march" / "shes two" / "what age is she
/// again" was answered "She is 2.", which would fit any animal in any chat and gave back only the
/// words the person had just typed. The one rule, for every animal and every way of asking, is:
/// the age the store holds for the animal it has been told about is said with that animal in it
/// ("Your greyhound is 2.").
///
/// The name has to be earned, not guessed. A pronoun in a chat with two animals is the reason the
/// guess goes wrong - a rabbit's "hes one" answered "Max is 4." - so the animal is only named when
/// the age about to be said is the age the store filed for it, and for exactly one animal. When
/// nothing matches, there is no name to give and the pronoun path keeps the line it had, because
/// a pronoun is the right answer when the chat holds nothing to name.
pub fn the_pronoun_said_with_a_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_age = a[1].clone();
    let mut v_aged = V::Undef;
    if !rt::isa(&v_age, &[B::int]) {
        return Ok(V::None);
    }
    v_aged = V::list({ let mut l346: Vec<V> = Vec::new();
    for x347 in rt::iter(&self::_pet_ages(&[v_memory.clone()])?)? {
    let v_pet = x347;
    if !rt::eq(&rt::get(&v_pet, rt::k(K + 172 /* age */))?, &v_age) { continue; }
    l346.push(v_pet.clone());
    }
l346 });
    if !rt::eq(&V::int(rt::len(&v_aged)?), &V::Int(1)) {
        return Ok(V::None);
    }
    return Ok(self::_pet_ages_sentence(&[V::list(vec![rt::index(&v_aged, &V::Int(0))?])])?);
}
static SIG_the_pronoun_said_with_a_name: rt::Sig = rt::Sig { name: "the_pronoun_said_with_a_name", params: &["memory", "age"], positional: 2, vararg: false, kwarg: false };

/// How old an animal they told us about is: "Max is 4.", "Your dog is 5."
///
/// The age is filed with the animal ("my dog is 5", "my dog max is 4"), so the ask is about the
/// chat, not the world. When no age was ever given the store says so about that animal rather
/// than guessing or searching: the person can see from their own dog that the guess is wrong.
pub fn _pet_age_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_low = a[1].clone();
    let mut v_pets = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_animal = V::Undef;
    let mut v_family = V::Undef;
    let mut v_breed = V::Undef;
    let mut v_pet = V::Undef;
    let mut v_name = V::Undef;
    let mut v_aged = V::Undef;
    let mut v_said = V::Undef;
    v_pets = V::list({ let mut l348: Vec<V> = Vec::new();
    for x349 in rt::iter(&{ let o350 = rt::get(&crate::memory::user(&[v_memory.clone()])?, rt::k(K + 29 /* pets */))?; if rt::truthy(&o350) { o350 } else { V::list(vec![]) } })? {
    let v_pet = x349;
    if !rt::isa(&v_pet, &[B::dict]) { continue; }
    l348.push(v_pet.clone());
    }
l348 });
    v_asked = V::list(vec![]);
    v_animal = rt::method(&rt::g(n::G_PET_ASK), "search", &[v_low.clone()], &[])?;
    v_family = if rt::truthy(&v_animal) { self::_animal_family(&[rt::method(&v_animal, "group", &[V::Int(1)], &[])?])? } else { rt::k(K + 1 /*  */).clone() };
    if !rt::truthy(&v_family) {
        v_breed = rt::method(&rt::g(n::G_BREED_ASK), "search", &[v_low.clone()], &[])?;
        if rt::truthy(&v_breed) {
            v_family = self::_animal_family(&[crate::understanding::breeds::the_kind_of(&[rt::index(&rt::split(&rt::method(&v_breed, "group", &[V::Int(0)], &[])?)?, &V::Int(-1))?])?])?;
        }
    }
    if rt::truthy(&v_family) {
        v_asked = V::list({ let mut l351: Vec<V> = Vec::new();
        for x352 in rt::iter(&v_pets)? {
        let v_pet = x352;
        if !rt::eq(&self::_animal_family(&[rt::get(&v_pet, rt::k(K + 225 /* animal */))?])?, &v_family) { continue; }
        l351.push(v_pet.clone());
        }
l351 });
        if !rt::truthy(&v_asked) {
            return Ok(rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 104 /* You haven't told me about  */), &if rt::contains(rt::k(K + 47 /* aeiou */), &rt::slice(&v_family, &V::None, &V::Int(1), &V::None)?)? { rt::k(K + 226 /* an */).clone() } else { rt::k(K + 129 /* a */).clone() })?, rt::k(K + 0 /*   */))?, &v_family)?, rt::k(K + 73 /* . */))?);
        }
    } else {
        'l354: for x353 in rt::iter(&rt::b(B::reversed, &[v_pets.clone()], &[])?)? {
            v_pet = x353;
            v_name = rt::strip(&rt::str(&{ let o355 = rt::get(&v_pet, rt::k(K + 28 /* name */))?; if rt::truthy(&o355) { o355 } else { rt::k(K + 1 /*  */).clone() } }))?;
            if (rt::gt(&V::int(rt::len(&v_name)?), &V::Int(2))? && rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 19 /* \\b */), &rt::b(B::re_escape, &[rt::lower(&v_name)?], &[])?)?, rt::k(K + 19 /* \\b */))?, v_low.clone()], &[])?)) {
                let _ = rt::method(&v_asked, "append", &[v_pet.clone()], &[])?;
            }
        }
    }
    if (!rt::truthy(&v_asked) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 227 /* \\b(?:she|he|it|they|his|her|its|their)\\b */).clone(), v_low.clone()], &[])?)) {
        v_aged = self::_pet_ages(&[v_memory.clone()])?;
        if rt::truthy(&v_aged) {
            v_asked = v_aged.clone();
        }
    }
    if !rt::truthy(&v_asked) {
        return Ok(V::None);
    }
    v_aged = V::list({ let mut l356: Vec<V> = Vec::new();
    for x357 in rt::iter(&v_asked)? {
    let v_pet = x357;
    if !rt::isa(&rt::get(&v_pet, rt::k(K + 172 /* age */))?, &[B::int]) { continue; }
    l356.push(v_pet.clone());
    }
l356 });
    if !rt::truthy(&v_aged) {
        v_family = self::_animal_family(&[rt::get(&rt::index(&v_asked, &V::Int(0))?, rt::k(K + 225 /* animal */))?])?;
        if (rt::gt(&V::int(rt::len(&v_asked)?), &V::Int(1))? || rt::gt(&rt::b(B::int, &[{ let o358 = rt::get(&rt::index(&v_asked, &V::Int(0))?, rt::k(K + 148 /* count */))?; if rt::truthy(&o358) { o358 } else { V::Int(1) } }], &[])?, &V::Int(1))?) {
            return Ok(rt::add(&rt::add(rt::k(K + 212 /* You haven't told me how old your  */), &v_family)?, rt::k(K + 228 /* s are. */))?);
        }
        return Ok(rt::add(&rt::add(rt::k(K + 229 /* You haven't told me how old  */), &self::_pet_named(&[rt::index(&v_asked, &V::Int(0))?])?)?, rt::k(K + 195 /*  is. */))?);
    }
    v_said = self::_pet_ages_sentence(&[v_aged.clone()])?;
    if rt::truthy(&self::_same_as_last(&[v_said.clone(), v_memory.clone()])?) {
        return Ok(rt::add(&rt::add(rt::k(K + 230 /* Still  */), &rt::join(rt::k(K + 65 /*  and  */), { let mut l359: Vec<V> = Vec::new();
        for x360 in rt::iter(&rt::slice(&v_aged, &V::None, &V::Int(4), &V::None)?)? {
        let v_pet = x360;
        l359.push(self::_a_pet_age(&[v_pet.clone()])?);
        }
l359 })?)?, rt::k(K + 73 /* . */))?);
    }
    return Ok(v_said.clone());
}
static SIG__pet_age_reply: rt::Sig = rt::Sig { name: "_pet_age_reply", params: &["memory", "low"], positional: 2, vararg: false, kwarg: false };

/// How to name one animal: by the name they gave it ("Max"), or by what they call it.
pub fn _pet_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_pet = a[0].clone();
    let mut v_name = V::Undef;
    let mut v_animal = V::Undef;
    v_name = rt::strip(&rt::str(&{ let o361 = rt::get(&v_pet, rt::k(K + 28 /* name */))?; if rt::truthy(&o361) { o361 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if rt::truthy(&v_name) {
        return Ok(self::_tidy_name(&[v_name.clone()])?);
    }
    v_animal = rt::strip(&rt::str(&{ let o363 = rt::get(&v_pet, rt::k(K + 231 /* breed */))?; if rt::truthy(&o363) { o363 } else { { let o362 = rt::get(&v_pet, rt::k(K + 225 /* animal */))?; if rt::truthy(&o362) { o362 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    if (rt::truthy(&v_animal) && !rt::truthy(&rt::method(&rt::g(n::G_PLURAL_ANIMAL), "search", &[v_animal.clone()], &[])?)) {
        return Ok(rt::add(rt::k(K + 109 /* your  */), &v_animal)?);
    }
    return Ok(rt::add(rt::k(K + 109 /* your  */), &self::_animal_family(&[v_animal.clone()])?)?);
}
static SIG__pet_named: rt::Sig = rt::Sig { name: "_pet_named", params: &["pet"], positional: 1, vararg: false, kwarg: false };

/// The age as it was given: "5", "4 months old".
pub fn _a_pet_age(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_pet = a[0].clone();
    let mut v_unit = V::Undef;
    v_unit = rt::str(&{ let o364 = rt::get(&v_pet, rt::k(K + 232 /* unit */))?; if rt::truthy(&o364) { o364 } else { rt::k(K + 1 /*  */).clone() } });
    return Ok(rt::add(&rt::str(&rt::index(&v_pet, rt::k(K + 172 /* age */))?), &if rt::truthy(&v_unit) { rt::add(&rt::add(rt::k(K + 0 /*   */), &v_unit)?, rt::k(K + 233 /*  old */))? } else { rt::k(K + 1 /*  */).clone() })?);
}
static SIG__a_pet_age: rt::Sig = rt::Sig { name: "_a_pet_age", params: &["pet"], positional: 1, vararg: false, kwarg: false };

/// Every age the chat was given for these animals, said back as one sentence.
pub fn _pet_ages_sentence(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_pets = a[0].clone();
    let mut v_parts = V::Undef;
    let mut v_pet = V::Undef;
    let mut v_who = V::Undef;
    let mut v_verb = V::Undef;
    let mut v_said = V::Undef;
    let mut v_part = V::Undef;
    v_parts = V::list(vec![]);
    'l366: for x365 in rt::iter(&rt::slice(&v_pets, &V::None, &V::Int(4), &V::None)?)? {
        v_pet = x365;
        v_who = self::_pet_named(&[v_pet.clone()])?;
        v_verb = if (rt::truthy(&rt::method(&v_who, "startswith", &[rt::k(K + 109 /* your  */).clone()], &[])?) && rt::truthy(&rt::method(&v_who, "endswith", &[rt::k(K + 13 /* s */).clone()], &[])?)) { rt::k(K + 190 /*  are  */).clone() } else { rt::k(K + 83 /*  is  */).clone() };
        let _ = rt::method(&v_parts, "append", &[rt::add(&rt::add(&v_who, &v_verb)?, &self::_a_pet_age(&[v_pet.clone()])?)?], &[])?;
    }
    v_said = rt::index(&v_parts, &V::Int(0))?;
    'l368: for x367 in rt::iter(&rt::slice(&v_parts, &V::Int(1), &V::None, &V::None)?)? {
        v_part = x367;
        let z369 = rt::add(rt::k(K + 65 /*  and  */), &v_part)?;
        rt::iadd(&mut v_said, &z369)?;
    }
    return Ok(rt::add(&rt::add(&rt::method(&rt::index(&v_said, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 73 /* . */))?);
}
static SIG__pet_ages_sentence: rt::Sig = rt::Sig { name: "_pet_ages_sentence", params: &["pets"], positional: 1, vararg: false, kwarg: false };

/// One person's age, said back: a birthday still to come is said as one.
///
/// With both numbers on file the answer is both, because either alone is half of it: "Your son is
/// 7, and turns 8 in june." Saying only the birthday leaves them guessing how old he is now, and
/// saying only the age contradicts the birthday they just gave.
///
/// A person with a name of their own is said by the name the person gave ("Ada is 7"): the word
/// in front of them ("your kids") is the group they came in, not who they are.
pub fn _one_age(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_who = a[0].clone();
    let mut v_age = a[1].clone();
    let mut v_turns = a[2].clone();
    let mut v_to_come = a[3].clone();
    let mut v_held = a[4].clone();
    let mut v_name = V::Undef;
    let mut v_plural = V::Undef;
    let mut v_said = V::Undef;
    if rt::truthy(&v_held) {
        v_name = rt::add(&rt::method(&rt::slice(&rt::str(&v_held), &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&rt::str(&v_held), &V::Int(1), &V::None, &V::None)?)?;
    } else {
        if rt::contains(&rt::g(n::G_PRONOUN_PEOPLE), &v_who)? {
            v_name = v_who.clone();
        } else {
            v_name = if rt::truthy(&v_who) { rt::add(rt::k(K + 109 /* your  */), &v_who)? } else { rt::k(K + 67 /* they */).clone() };
        }
    }
    v_plural = { let o372 = V::Bool(!rt::truthy(&v_held)); if !rt::truthy(&o372) { o372 } else { { let o371 = rt::method(&v_who, "endswith", &[rt::k(K + 13 /* s */).clone()], &[])?; if rt::truthy(&o371) { o371 } else { { let o370 = V::Bool(!rt::truthy(&v_who)); if rt::truthy(&o370) { o370 } else { V::Bool(rt::contains(rt::k(K + 234), &v_who)?) } } } } } };
    if (rt::truthy(&v_turns) && rt::isa(&v_to_come, &[B::int]) && !rt::eq(&v_to_come, &v_age)) {
        v_said = rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&v_name, &if rt::truthy(&v_plural) { rt::k(K + 190 /*  are  */).clone() } else { rt::k(K + 83 /*  is  */).clone() })?, &rt::str(&v_age))?, rt::k(K + 235 /* , and turns  */))?, &rt::str(&v_to_come))?, rt::k(K + 0 /*   */))?, &v_turns)?;
    } else {
        if rt::truthy(&v_turns) {
            v_said = rt::add(&rt::add(&rt::add(&rt::add(&v_name, &if rt::truthy(&v_plural) { rt::k(K + 236 /*  turn  */).clone() } else { rt::k(K + 237 /*  turns  */).clone() })?, &rt::str(&v_age))?, rt::k(K + 0 /*   */))?, &v_turns)?;
        } else {
            v_said = rt::add(&rt::add(&v_name, &if rt::truthy(&v_plural) { rt::k(K + 190 /*  are  */).clone() } else { rt::k(K + 83 /*  is  */).clone() })?, &rt::str(&v_age))?;
        }
    }
    return Ok(rt::add(&rt::add(&rt::method(&rt::index(&v_said, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 73 /* . */))?);
}
static SIG__one_age: rt::Sig = rt::Sig { name: "_one_age", params: &["who", "age", "turns", "to_come", "held"], positional: 5, vararg: false, kwarg: false };

/// True when the bot's last reply was an age it said back ("Your son is 7.").
pub fn _just_gave_an_age(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_AGE_SAID), "search", &[rt::strip(&rt::str(&{ let o373 = crate::memory::last_bot(&[v_memory.clone()])?; if rt::truthy(&o373) { o373 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)));
}
static SIG__just_gave_an_age: rt::Sig = rt::Sig { name: "_just_gave_an_age", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The word for the group of them, in the shape the sentence needs ("daughter" ->
/// "daughters").
pub fn _the_many(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_who = a[0].clone();
    let mut v_word = V::Undef;
    v_word = rt::lower(&rt::strip(&rt::str(&{ let o374 = v_who.clone(); if rt::truthy(&o374) { o374 } else { rt::k(K + 1 /*  */).clone() } }))?)?;
    if !rt::truthy(&v_word) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if rt::contains(&rt::g(n::G_MANY_OF_THEM), &v_word)? {
        return Ok(rt::index(&rt::g(n::G_MANY_OF_THEM), &v_word)?);
    }
    if (rt::contains(&rt::g(n::G_ALREADY_MANY), &v_word)? || rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 13 /* s */).clone()], &[])?)) {
        return Ok(v_word.clone());
    }
    if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 238 /* y */).clone()], &[])?) && !rt::contains(rt::k(K + 47 /* aeiou */), &rt::slice(&v_word, &V::Int(-2), &V::Int(-1), &V::None)?)?) {
        return Ok(rt::add(&rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?, rt::k(K + 239 /* ies */))?);
    }
    return Ok(rt::add(&v_word, rt::k(K + 13 /* s */))?);
}
static SIG__the_many: rt::Sig = rt::Sig { name: "_the_many", params: &["who"], positional: 1, vararg: false, kwarg: false };

/// Every age the chat has been given, as one sentence, oldest fact first.
///
/// Ages given for the same word are said once, in the order they were told ("your kids are 4 and
/// 7"): the person said them as one group and the answer is one group too.
pub fn _ages_sentence(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_told = a[0].clone();
    let mut v_groups = V::Undef;
    let mut v_who = V::Undef;
    let mut v_age = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_to_come = V::Undef;
    let mut v_held = V::Undef;
    let mut v_group = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_ages = V::Undef;
    let mut v_name = V::Undef;
    let mut v_said = V::Undef;
    v_groups = V::list(vec![]);
    'l376: for x375 in rt::iter(&rt::slice(&v_told, &V::None, &V::Int(4), &V::None)?)? {
        let w377 = x375;
        let u377 = rt::unpack(&w377, 5)?;
        v_who = u377[0].clone();
        v_age = u377[1].clone();
        v_turns = u377[2].clone();
        v_to_come = u377[3].clone();
        v_held = u377[4].clone();
        let mut else379 = true;
        'l379: for x378 in rt::iter(&v_groups)? {
            v_group = x378;
            if (rt::eq(&rt::index(&v_group, &V::Int(0))?, &v_who) && rt::eq(&rt::index(&v_group, &V::Int(4))?, &v_held) && !rt::truthy(&rt::index(&v_group, &V::Int(2))?) && !rt::truthy(&v_turns)) {
                let _ = rt::method(&rt::index(&v_group, &V::Int(1))?, "append", &[v_age.clone()], &[])?;
                else379 = false;
                break 'l379;
            }
        }
        if else379 {
            let _ = rt::method(&v_groups, "append", &[V::list(vec![v_who.clone(), V::list(vec![v_age.clone()]), v_turns.clone(), v_to_come.clone(), v_held.clone()])], &[])?;
        }
    }
    v_parts = V::list(vec![]);
    'l381: for x380 in rt::iter(&v_groups)? {
        let w382 = x380;
        let u382 = rt::unpack(&w382, 5)?;
        v_who = u382[0].clone();
        v_ages = u382[1].clone();
        v_turns = u382[2].clone();
        v_to_come = u382[3].clone();
        v_held = u382[4].clone();
        if rt::eq(&V::int(rt::len(&v_ages)?), &V::Int(1)) {
            let _ = rt::method(&v_parts, "append", &[rt::method(&self::_one_age(&[v_who.clone(), rt::index(&v_ages, &V::Int(0))?, v_turns.clone(), v_to_come.clone(), v_held.clone()])?, "rstrip", &[rt::k(K + 73 /* . */).clone()], &[])?], &[])?;
            continue 'l381;
        }
        v_name = if rt::truthy(&v_who) { rt::add(rt::k(K + 109 /* your  */), &self::_the_many(&[v_who.clone()])?)? } else { rt::k(K + 67 /* they */).clone() };
        v_said = rt::join(rt::k(K + 93 /* ,  */), { let mut l383: Vec<V> = Vec::new();
        for x384 in rt::iter(&rt::slice(&v_ages, &V::None, &V::Int(-1), &V::None)?)? {
        let v_age = x384;
        l383.push(rt::str(&v_age));
        }
l383 })?;
        let _ = rt::method(&v_parts, "append", &[rt::add(&rt::add(&rt::add(&rt::add(&v_name, rt::k(K + 190 /*  are  */))?, &v_said)?, rt::k(K + 65 /*  and  */))?, &rt::str(&rt::index(&v_ages, &V::Int(-1))?))?], &[])?;
    }
    v_parts = rt::add(&rt::slice(&v_parts, &V::None, &V::Int(1), &V::None)?, &V::list({ let mut l385: Vec<V> = Vec::new();
    for x386 in rt::iter(&rt::slice(&v_parts, &V::Int(1), &V::None, &V::None)?)? {
    let v_part = x386;
    l385.push(if !{ let mut r387 = false;
    'g387: for x388 in rt::iter(&v_groups)? {
    let v_group = x388;
    if (rt::truthy(&rt::index(&v_group, &V::Int(4))?) && rt::truthy(&rt::method(&v_part, "startswith", &[rt::method(&rt::slice(&rt::str(&rt::index(&v_group, &V::Int(4))?), &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?], &[])?)) { r387 = true; break 'g387; }
    }
r387 } { rt::add(&rt::lower(&rt::slice(&v_part, &V::None, &V::Int(1), &V::None)?)?, &rt::slice(&v_part, &V::Int(1), &V::None, &V::None)?)? } else { v_part.clone() });
    }
l385 }))?;
    if rt::eq(&V::int(rt::len(&v_parts)?), &V::Int(1)) {
        return Ok(rt::add(&rt::add(&rt::method(&rt::index(&rt::index(&v_parts, &V::Int(0))?, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&rt::index(&v_parts, &V::Int(0))?, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 73 /* . */))?);
    }
    v_said = rt::add(&rt::add(&rt::method(rt::k(K + 93 /* ,  */), "join", &[rt::slice(&v_parts, &V::None, &V::Int(-1), &V::None)?], &[])?, rt::k(K + 65 /*  and  */))?, &rt::index(&v_parts, &V::Int(-1))?)?;
    return Ok(rt::add(&rt::add(&rt::method(&rt::index(&v_said, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 73 /* . */))?);
}
static SIG__ages_sentence: rt::Sig = rt::Sig { name: "_ages_sentence", params: &["told"], positional: 1, vararg: false, kwarg: false };

/// The gender the line's own pronoun names, or "" when it names none.
pub fn _ask_gender(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_low = a[0].clone();
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 240 /* \\b(?:she|her|hers)\\b */).clone(), rt::str(&{ let o389 = v_low.clone(); if rt::truthy(&o389) { o389 } else { rt::k(K + 1 /*  */).clone() } })], &[])?) {
        return Ok(rt::k(K + 15 /* she */).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 241 /* \\b(?:he|him|his)\\b */).clone(), rt::str(&{ let o390 = v_low.clone(); if rt::truthy(&o390) { o390 } else { rt::k(K + 1 /*  */).clone() } })], &[])?) {
        return Ok(rt::k(K + 16 /* he */).clone());
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__ask_gender: rt::Sig = rt::Sig { name: "_ask_gender", params: &["low"], positional: 1, vararg: false, kwarg: false };

/// A name as it is written back: "biscuit" reads "Biscuit", "mr patel" reads "Mr Patel".
pub fn _called(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_name = a[0].clone();
    let mut v_words = V::Undef;
    if (!rt::isa(&v_name, &[B::str]) || !rt::truthy(&v_name)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_words = rt::split(&rt::method(&v_name, "replace", &[rt::k(K + 73 /* . */).clone(), rt::k(K + 0 /*   */).clone()], &[])?)?;
    if !rt::truthy(&v_words) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? {
        return Ok(rt::join(rt::k(K + 0 /*   */), { let mut l391: Vec<V> = Vec::new();
        for x392 in rt::iter(&v_words)? {
        let v_word = x392;
        l391.push(rt::add(&rt::method(&rt::index(&v_word, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_word, &V::Int(1), &V::None, &V::None)?)?);
        }
l391 })?);
    }
    return Ok(rt::add(&rt::method(&rt::index(&rt::index(&v_words, &V::Int(0))?, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&rt::index(&v_words, &V::Int(0))?, &V::Int(1), &V::None, &V::None)?)?);
}
static SIG__called: rt::Sig = rt::Sig { name: "_called", params: &["name"], positional: 1, vararg: false, kwarg: false };

/// Every line the person has said, oldest first.
///
/// A named thing is looked for in all of them: "do you remember what i said about the cat" is
/// asked after ten turns of other subjects as often as after two, and "you haven't mentioned
/// the cat" about a thing they did say is worse than no answer at all. The short window in
/// `recent` stays for the pronoun asks ("what did i say about it"), where the nearest line
/// really is the subject of the chat.
pub fn _every_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::list(vec![]));
    }
    return Ok(V::list({ let mut l393: Vec<V> = Vec::new();
    for x394 in rt::iter(&{ let o395 = rt::get(&v_memory, rt::k(K + 33 /* turns */))?; if rt::truthy(&o395) { o395 } else { V::list(vec![]) } })? {
    let v_turn = x394;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l393.push(v_turn.clone());
    }
l393 }));
}
static SIG__every_line: rt::Sig = rt::Sig { name: "_every_line", params: &["memory"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pick, rt::import_from(crate::compose::ID, "pick")?);
    rt::gset(n::G_history, rt::import_from(crate::memory::ID, "history")?);
    rt::gset(n::G_extract, rt::import_from(crate::memory::ID, "facts")?);
    rt::gset(n::G_last_bot, rt::import_from(crate::memory::ID, "last_bot")?);
    rt::gset(n::G_others, rt::import_from(crate::memory::ID, "others")?);
    rt::gset(n::G_stem, rt::import_from(crate::memory::ID, "stem")?);
    rt::gset(n::G_user, rt::import_from(crate::memory::ID, "user")?);
    rt::gset(n::G_CHILD, rt::import_from(crate::memory::store_lines::ID, "CHILD")?);
    rt::gset(n::G_CHILD_OF, rt::import_from(crate::memory::store_lines::ID, "CHILD_OF")?);
    rt::gset(n::G_CHILD_RELATIONS, rt::import_from(crate::memory::store_lines::ID, "CHILD_RELATIONS")?);
    rt::gset(n::G_FAMILY_GROUP, rt::import_from(crate::memory::store_lines::ID, "FAMILY_GROUP")?);
    rt::gset(n::G_GROUP_OF, rt::import_from(crate::memory::store_lines::ID, "GROUP_OF")?);
    rt::gset(n::G_HAVE_ANY_WORDS, rt::import_from(crate::memory::store_lines::ID, "HAVE_ANY_WORDS")?);
    rt::gset(n::G_HER_WORD, rt::import_from(crate::memory::store_lines::ID, "HER_WORD")?);
    rt::gset(n::G_PERSON_GROUP, rt::import_from(crate::memory::store_lines::ID, "PERSON_GROUP")?);
    rt::gset(n::G_PET_WORDS, rt::import_from(crate::memory::store_lines::ID, "PET_WORDS")?);
    rt::gset(n::G_PRONOUN_PEOPLE, rt::import_from(crate::memory::store_lines::ID, "PRONOUN_PEOPLE")?);
    rt::gset(n::G_RELATION_ALIKE, rt::import_from(crate::memory::store_lines::ID, "RELATION_ALIKE")?);
    rt::gset(n::G__ABOUT_WHO, rt::import_from(crate::memory::store_lines::ID, "_ABOUT_WHO")?);
    rt::gset(n::G_breeds, rt::import_from(crate::understanding::ID, "breeds")?);
    rt::gset(n::G_normalise, rt::import_from(crate::understanding::normalize::ID, "normalise")?);
    rt::gset(n::G_CHAT_TAIL, rt::pattern(rt::k(K + 242), &V::Int(0))?);
    rt::gset(n::G__folded, rt::def(&SIG__folded, vec![V::Undef, V::None], self::_folded));
    rt::gset(n::G__person_from_pronoun, rt::def(&SIG__person_from_pronoun, vec![V::Undef, V::Undef, rt::k(K + 17).clone()], self::_person_from_pronoun));
    rt::gset(n::G__gender_of, rt::def(&SIG__gender_of, vec![], self::_gender_of));
    rt::gset(n::G__pronoun_fits, rt::def(&SIG__pronoun_fits, vec![], self::_pronoun_fits));
    rt::gset(n::G__newest_first, rt::def(&SIG__newest_first, vec![], self::_newest_first));
    rt::gset(n::G_PERSON_AFTER, rt::pattern(rt::k(K + 243), &V::Int(2))?);
    rt::gset(n::G__named_person, rt::def(&SIG__named_person, vec![V::Undef, V::None], self::_named_person));
    rt::gset(n::G__a_person_in_the_store, rt::def(&SIG__a_person_in_the_store, vec![], self::_a_person_in_the_store));
    rt::gset(n::G_ABOUT_PERSON_ASK, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 244), &rt::g_checked(n::G__ABOUT_WHO, "_ABOUT_WHO")?)?, rt::k(K + 245))?, &rt::g_checked(n::G__ABOUT_WHO, "_ABOUT_WHO")?)?, rt::k(K + 246))?, &rt::g_checked(n::G__ABOUT_WHO, "_ABOUT_WHO")?)?, rt::k(K + 247 /* ) */))?, &V::Int(2))?);
    rt::gset(n::G_ANOTHER_PERSON, rt::pattern(&rt::add(&rt::add(rt::k(K + 248), &rt::method(rt::k(K + 249 /* | */), "join", &[rt::g_checked(crate::memory::facts::n::G_RELATIONS, "RELATIONS")?], &[])?)?, rt::k(K + 250 /* )s?\\s*\\?*$ */))?, &V::Int(2))?);
    rt::gset(n::G__continues_an_about_ask, rt::def(&SIG__continues_an_about_ask, vec![], self::_continues_an_about_ask));
    rt::gset(n::G_AGE_ASK, rt::pattern(rt::k(K + 251), &V::Int(0))?);
    rt::gset(n::G_AGE_RULE_WORD, rt::pattern(rt::k(K + 252), &V::Int(2))?);
    rt::gset(n::G_AGE_YOU_SAY, rt::pattern(rt::k(K + 253), &V::Int(2))?);
    rt::gset(n::G_AGE_COPULA, rt::pattern(rt::k(K + 254 /* ^(?:is|are|was|were|be|am)\\b */), &V::Int(2))?);
    rt::gset(n::G_AGE_ADVERB, rt::pattern(rt::k(K + 255), &V::Int(2))?);
    rt::gset(n::G_AGE_DETERMINER, rt::pattern(rt::k(K + 256 /* ^(?:my|our|your|their|his|her|the|a|an)\\b */), &V::Int(2))?);
    rt::gset(n::G_AGE_PERSON_WORD, rt::pattern(rt::k(K + 257), &V::Int(2))?);
    rt::gset(n::G__a_word_the_store_knows, rt::def(&SIG__a_word_the_store_knows, vec![], self::_a_word_the_store_knows));
    rt::gset(n::G__age_is_about_a_person, rt::def(&SIG__age_is_about_a_person, vec![], self::_age_is_about_a_person));
    rt::gset(n::G_AGE_AGAIN, rt::pattern(&rt::add(&rt::add(rt::k(K + 258), &rt::method(rt::k(K + 249 /* | */), "join", &[rt::add(&rt::g_checked(crate::memory::facts::n::G_KIN_WORDS, "KIN_WORDS")?, &rt::g_checked(crate::memory::facts::n::G_ALONE_PERSON, "ALONE_PERSON")?)?], &[])?)?, rt::k(K + 259 /* |kids?|children)s?\\s*$ */))?, &V::Int(2))?);
    rt::gset(n::G_NAME_AGAIN, rt::pattern(&rt::add(&rt::add(rt::k(K + 260), &rt::method(rt::k(K + 249 /* | */), "join", &[rt::g_checked(crate::memory::facts::n::G_KIN_WORDS, "KIN_WORDS")?], &[])?)?, rt::k(K + 261 /* )(?:'s|s)?\\s+name\\s*\\?*$ */))?, &V::Int(2))?);
    rt::gset(n::G_AGE_SAID, rt::pattern(rt::k(K + 262), &V::Int(2))?);
    rt::gset(n::G_THE_KIDS, rt::pattern(rt::k(K + 263), &V::Int(2))?);
    rt::gset(n::G_CHILD_WORD, rt::pattern(rt::k(K + 264 /* \\b(?:kids?|children|child|family|boys?|girls?)\\b */), &V::Int(2))?);
    rt::gset(n::G__IRREGULAR_PLURAL, rt::k(K + 265).clone());
    rt::gset(n::G_AGE_WORD, rt::pattern(rt::k(K + 266), &V::Int(2))?);
    rt::gset(n::G_AGE_AS_A_CAUSE, rt::pattern(rt::k(K + 267), &V::Int(2))?);
    rt::gset(n::G_GROUP_ASK, rt::pattern(&rt::add(&rt::add(rt::k(K + 268 /* \\b(?:my|the|his|her|their|our|your)\\s+( */), &rt::method(rt::k(K + 249 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_FAMILY_GROUP, "FAMILY_GROUP")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?)?, rt::k(K + 269 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G__tidy_name, rt::def(&SIG__tidy_name, vec![], self::_tidy_name));
    rt::gset(n::G__same_as_last, rt::def(&SIG__same_as_last, vec![], self::_same_as_last));
    rt::gset(n::G__animal_family, rt::def(&SIG__animal_family, vec![], self::_animal_family));
    rt::gset(n::G__a, rt::def(&SIG__a, vec![], self::_a));
    rt::gset(n::G_THEIR_NAME, rt::pattern(rt::k(K + 270), &V::Int(2))?);
    rt::gset(n::G_THEIR_AGE, rt::pattern(rt::k(K + 271), &V::Int(2))?);
    rt::gset(n::G_GROUP_WORDS, rt::method(rt::k(K + 249 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_GROUP_OF, "GROUP_OF")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?);
    rt::gset(n::G_GROUP_NAME_ASK, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 272 /* \\bwhat (?:are|were)\\s+(?:my|our|the)\\s+(?P<a> */), &rt::g_checked(n::G_GROUP_WORDS, "GROUP_WORDS")?)?, rt::k(K + 273 /* )\\s+called\\b|\\bwhat (?:are|were)\\s+(?:my|our|the)\\s+(?P<b> */))?, &rt::g_checked(n::G_GROUP_WORDS, "GROUP_WORDS")?)?, rt::k(K + 274))?, &rt::g_checked(n::G_GROUP_WORDS, "GROUP_WORDS")?)?, rt::k(K + 275 /* )\\b|\\b(?:my|our|the)\\s+(?P<d> */))?, &rt::g_checked(n::G_GROUP_WORDS, "GROUP_WORDS")?)?, rt::k(K + 276))?, &V::Int(2))?);
    rt::gset(n::G_THEIR_TASTE_WHAT, rt::pattern(rt::k(K + 277), &V::Int(2))?);
    rt::gset(n::G_THEIR_TASTE_INTO, rt::pattern(rt::k(K + 278), &V::Int(2))?);
    rt::gset(n::G_THEIR_TASTE_NOT, rt::pattern(rt::k(K + 279), &V::Int(2))?);
    rt::gset(n::G_THEIR_TASTE_NOT_INTO, rt::pattern(rt::k(K + 280), &V::Int(2))?);
    rt::gset(n::G_THEIR_TASTE_A_YES_NO, rt::pattern(rt::k(K + 281), &V::Int(2))?);
    rt::gset(n::G__their_taste, rt::def(&SIG__their_taste, vec![], self::_their_taste));
    rt::gset(n::G__same_thing, rt::def(&SIG__same_thing, vec![], self::_same_thing));
    rt::gset(n::G__PLURAL, rt::b(B::frozenset, &[rt::split(rt::k(K + 282))?], &[])?);
    rt::gset(n::G__plural_person, rt::def(&SIG__plural_person, vec![], self::_plural_person));
    rt::gset(n::G__they_like_sentence, rt::def(&SIG__they_like_sentence, vec![V::Undef, V::Undef, V::Undef, rt::k(K + 1 /*  */).clone()], self::_they_like_sentence));
    rt::gset(n::G_THEIR_JOB, rt::pattern(rt::k(K + 283), &V::Int(2))?);
    rt::gset(n::G__their_job, rt::def(&SIG__their_job, vec![], self::_their_job));
    rt::gset(n::G__kin_forms, rt::def(&SIG__kin_forms, vec![], self::_kin_forms));
    rt::gset(n::G__a_kept_person, rt::def(&SIG__a_kept_person, vec![], self::_a_kept_person));
    rt::gset(n::G__same_name_however_they_wrote_it, rt::def(&SIG__same_name_however_they_wrote_it, vec![], self::_same_name_however_they_wrote_it));
    rt::gset(n::G__same_name, rt::def(&SIG__same_name, vec![], self::_same_name));
    rt::gset(n::G__more_than_one, rt::def(&SIG__more_than_one, vec![], self::_more_than_one));
    rt::gset(n::G__canon_relation, rt::def(&SIG__canon_relation, vec![], self::_canon_relation));
    rt::gset(n::G__relations_of, rt::def(&SIG__relations_of, vec![], self::_relations_of));
    rt::gset(n::G__in_the_group, rt::def(&SIG__in_the_group, vec![], self::_in_the_group));
    rt::gset(n::G__a_list_of_names, rt::def(&SIG__a_list_of_names, vec![], self::_a_list_of_names));
    rt::gset(n::G__mentioned_the_group, rt::def(&SIG__mentioned_the_group, vec![], self::_mentioned_the_group));
    rt::gset(n::G_HAVE_ANY, rt::pattern(&rt::add(&rt::add(rt::k(K + 284), &rt::method(rt::k(K + 249 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_HAVE_ANY_WORDS, "HAVE_ANY_WORDS")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?)?, rt::k(K + 285))?, &V::Int(2))?);
    rt::gset(n::G__whether_they_have, rt::def(&SIG__whether_they_have, vec![], self::_whether_they_have));
    rt::gset(n::G__a_list_of_words, rt::def(&SIG__a_list_of_words, vec![], self::_a_list_of_words));
    rt::gset(n::G__more_than_one_word, rt::def(&SIG__more_than_one_word, vec![], self::_more_than_one_word));
    rt::gset(n::G__with_article, rt::def(&SIG__with_article, vec![], self::_with_article));
    rt::gset(n::G__a_or_any, rt::def(&SIG__a_or_any, vec![], self::_a_or_any));
    rt::gset(n::G__a_plural_list, rt::def(&SIG__a_plural_list, vec![], self::_a_plural_list));
    rt::gset(n::G_GROUP_NAMES_TYPED, rt::pattern(&rt::add(&rt::add(rt::k(K + 286 /* \\bmy (?P<who> */), &rt::method(rt::k(K + 249 /* | */), "join", &[rt::k(K + 287).clone()], &[])?)?, rt::k(K + 288 /* )\\s+(?:are|is)\\s+(?P<names>[^.!?]{3,60}) */))?, &V::Int(2))?);
    rt::gset(n::G__the_group_names_typed, rt::def(&SIG__the_group_names_typed, vec![], self::_the_group_names_typed));
    rt::gset(n::G_THEY_ARE_NAMED, rt::pattern(rt::k(K + 289), &V::Int(2))?);
    rt::gset(n::G__the_names_a_pronoun_gave, rt::def(&SIG__the_names_a_pronoun_gave, vec![], self::_the_names_a_pronoun_gave));
    rt::gset(n::G__the_names_from, rt::def(&SIG__the_names_from, vec![], self::_the_names_from));
    rt::gset(n::G_PEOPLE_MANY, rt::k(K + 290).clone());
    rt::gset(n::G_SEVERAL_PEOPLE_NAMED, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 291), &rt::g_checked(n::G_PEOPLE_MANY, "PEOPLE_MANY")?)?, rt::k(K + 292 /* )\\b|\\b(?:my|our|the|his|her|their)\\s+(?P<group> */))?, &rt::g_checked(n::G_PEOPLE_MANY, "PEOPLE_MANY")?)?, rt::k(K + 293 /* )\\b|\\b(?P<bare> */))?, &rt::g_checked(n::G_PEOPLE_MANY, "PEOPLE_MANY")?)?, rt::k(K + 269 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G_TWO_OF_KIN, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 294 /* \\b(?:my|our|the|a|an)\\s+(?P<a> */), &rt::method(rt::k(K + 249 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(crate::memory::facts::n::G_KIN_WORDS, "KIN_WORDS")?], &[])?], &[])?)?, rt::k(K + 295 /* )\\s+and\\s+(?:my|our|the|a|an)?\\s*(?P<b> */))?, &rt::method(rt::k(K + 249 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(crate::memory::facts::n::G_KIN_WORDS, "KIN_WORDS")?], &[])?], &[])?)?, rt::k(K + 269 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G__the_several_named_before, rt::def(&SIG__the_several_named_before, vec![], self::_the_several_named_before));
    rt::gset(n::G__the_names_tail, rt::def(&SIG__the_names_tail, vec![], self::_the_names_tail));
    rt::gset(n::G__the_names_of_them_all, rt::def(&SIG__the_names_of_them_all, vec![], self::_the_names_of_them_all));
    rt::gset(n::G__the_names_they_typed, rt::def(&SIG__the_names_they_typed, vec![], self::_the_names_they_typed));
    rt::gset(n::G__the_names_of_the_group, rt::def(&SIG__the_names_of_the_group, vec![], self::_the_names_of_the_group));
    rt::gset(n::G__did_you_mean, rt::def(&SIG__did_you_mean, vec![V::Undef, V::Undef, rt::k(K + 1 /*  */).clone()], self::_did_you_mean));
    rt::gset(n::G__relation_reply, rt::def(&SIG__relation_reply, vec![], self::_relation_reply));
    rt::gset(n::G__pronoun_for, rt::def(&SIG__pronoun_for, vec![V::Undef, V::None], self::_pronoun_for));
    rt::gset(n::G__the_group_word, rt::def(&SIG__the_group_word, vec![], self::_the_group_word));
    rt::gset(n::G__the_group_was_said, rt::def(&SIG__the_group_was_said, vec![], self::_the_group_was_said));
    rt::gset(n::G__ages_reply, rt::def(&SIG__ages_reply, vec![V::Undef, V::Undef, rt::k(K + 1 /*  */).clone()], self::_ages_reply));
    rt::gset(n::G__THE_YOUNGER_END, rt::b(B::frozenset, &[rt::k(K + 296).clone()], &[])?);
    rt::gset(n::G__THE_OLDER_END, rt::b(B::frozenset, &[rt::k(K + 297).clone()], &[])?);
    rt::gset(n::G__A_PLACE_ASK, rt::pattern(&rt::add(&rt::add(rt::k(K + 298 /* \\b(?:the|my|our|your)\\s+(?P<who> */), &rt::method(rt::k(K + 249 /* | */), "join", &[rt::b(B::sorted, &[rt::bit_or(&rt::g_checked(n::G__THE_YOUNGER_END, "_THE_YOUNGER_END")?, &rt::g_checked(n::G__THE_OLDER_END, "_THE_OLDER_END")?)?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?)?, rt::k(K + 269 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G__THE_PLACE_STANDS_ALONE, rt::b(B::frozenset, &[rt::k(K + 299).clone()], &[])?);
    rt::gset(n::G__the_place_end, rt::def(&SIG__the_place_end, vec![], self::_the_place_end));
    rt::gset(n::G__the_child_ages_on_file, rt::def(&SIG__the_child_ages_on_file, vec![], self::_the_child_ages_on_file));
    rt::gset(n::G__the_place_word_filed, rt::def(&SIG__the_place_word_filed, vec![], self::_the_place_word_filed));
    rt::gset(n::G_PET_ASK, rt::pattern(&rt::add(&rt::add(rt::k(K + 300 /* \\b(?:my|our|the)\\s+( */), &rt::g_checked(n::G_PET_WORDS, "PET_WORDS")?)?, rt::k(K + 301 /* )s?\\b */))?, &V::Int(2))?);
    rt::gset(n::G_BREED_ASK, rt::pattern(&rt::add(&rt::add(rt::k(K + 302 /* \\b(?:my|our|the)\\s+(?: */), &rt::getattr(&rt::g_checked(crate::understanding::breeds::n::G_BREED_RE, "BREED_RE")?, "pattern")?)?, rt::k(K + 269 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G__PET_WORD, rt::pattern(&rt::add(&rt::add(&rt::add(rt::k(K + 11 /* \\b(?: */), &rt::g_checked(n::G_PET_WORDS, "PET_WORDS")?)?, rt::k(K + 303 /* )s?\\b| */))?, &rt::getattr(&rt::g_checked(crate::understanding::breeds::n::G_BREED_RE, "BREED_RE")?, "pattern")?)?, &V::Int(2))?);
    rt::gset(n::G__pet_ages, rt::def(&SIG__pet_ages, vec![], self::_pet_ages));
    rt::gset(n::G_the_pronoun_said_with_a_name, rt::def(&SIG_the_pronoun_said_with_a_name, vec![], self::the_pronoun_said_with_a_name));
    rt::gset(n::G__pet_age_reply, rt::def(&SIG__pet_age_reply, vec![], self::_pet_age_reply));
    rt::gset(n::G_PLURAL_ANIMAL, rt::pattern(rt::k(K + 26 /* s$ */), &V::Int(2))?);
    rt::gset(n::G__pet_named, rt::def(&SIG__pet_named, vec![], self::_pet_named));
    rt::gset(n::G__a_pet_age, rt::def(&SIG__a_pet_age, vec![], self::_a_pet_age));
    rt::gset(n::G__pet_ages_sentence, rt::def(&SIG__pet_ages_sentence, vec![], self::_pet_ages_sentence));
    rt::gset(n::G__one_age, rt::def(&SIG__one_age, vec![V::Undef, V::Undef, rt::k(K + 1 /*  */).clone(), V::None, rt::k(K + 1 /*  */).clone()], self::_one_age));
    rt::gset(n::G__just_gave_an_age, rt::def(&SIG__just_gave_an_age, vec![], self::_just_gave_an_age));
    rt::gset(n::G_MANY_OF_THEM, rt::k(K + 304).clone());
    rt::gset(n::G_ALREADY_MANY, rt::b(B::frozenset, &[rt::method(&rt::g_checked(n::G_MANY_OF_THEM, "MANY_OF_THEM")?, "values", &[], &[])?], &[])?);
    rt::gset(n::G__the_many, rt::def(&SIG__the_many, vec![], self::_the_many));
    rt::gset(n::G__ages_sentence, rt::def(&SIG__ages_sentence, vec![], self::_ages_sentence));
    rt::gset(n::G__ask_gender, rt::def(&SIG__ask_gender, vec![], self::_ask_gender));
    rt::gset(n::G__called, rt::def(&SIG__called, vec![], self::_called));
    rt::gset(n::G__every_line, rt::def(&SIG__every_line, vec![], self::_every_line));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
