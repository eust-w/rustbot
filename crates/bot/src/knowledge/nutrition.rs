//! Generated from `bot/knowledge/nutrition.py` by tools/py2rs.py.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 231;
const K: u32 = 39747;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 19468;
    pub const G_pets: u32 = 19469;
    pub const G_COOKING_VERBS: u32 = 19470;
    pub const G_DAY_WORDS: u32 = 19471;
    pub const G_PACK_DATE: u32 = 19472;
    pub const G_a_food_is_being_kept: u32 = 19473;
    pub const G__raw_entry: u32 = 19474;
    pub const G_food_has_gone_off: u32 = 19475;
    pub const G_not_a_count_for_the_box_or_the_dish: u32 = 19476;
    pub const G_not_a_present: u32 = 19477;
    pub const G_ANSWERS: u32 = 19478;
    pub const G__frozen_and_tinned_reply: u32 = 19479;
    pub const G_entry: u32 = 19480;
    pub const G__PACK_DATE: u32 = 19481;
    pub const G__NOT_A_PERSON_OR_PET: u32 = 19482;
    pub const G__A_DOSE: u32 = 19483;
    pub const G_not_a_dose: u32 = 19484;
    pub const G__A_STATEMENT_ABOUT_ME: u32 = 19485;
    pub const G__DISLIKE: u32 = 19486;
    pub const G__ME_ASKING: u32 = 19487;
    pub const G__A_CHILD: u32 = 19488;
    pub const G__FUSSY: u32 = 19489;
    pub const G__A_GROWN_UP: u32 = 19490;
    pub const G__VEG_FIVE_A_DAY: u32 = 19491;
    pub const G__VEG_A_CHILD: u32 = 19492;
    pub const G__VEG_A_GROWN_UP: u32 = 19493;
    pub const G__a_word_in: u32 = 19494;
    pub const G__VEG_WHO_IS_IT: u32 = 19495;
    pub const G__SOMEONE_ELSE: u32 = 19496;
    pub const G__CHILD_AGE: u32 = 19497;
    pub const G__AGE_WORDS: u32 = 19498;
    pub const G__a_child_in: u32 = 19499;
    pub const G__who_in_line: u32 = 19500;
    pub const G__who_this_is_about: u32 = 19501;
    pub const G__veg_reply: u32 = 19502;
    pub const G__EAT_BETTER: u32 = 19503;
    pub const G__A_DAY: u32 = 19504;
    pub const G__A_DAY_WORDS: u32 = 19505;
    pub const G__A_DAY_TEEN: u32 = 19506;
    pub const G__A_DAY_WOMAN: u32 = 19507;
    pub const G__CEREAL_BOWLS: u32 = 19508;
    pub const G__CEREAL_SHORT: u32 = 19509;
    pub const G_PORRIDGE_VERDICT: u32 = 19510;
    pub const G__the_bowl_named: u32 = 19511;
    pub const G__cereal_verdict: u32 = 19512;
    pub const G__a_day: u32 = 19513;
    pub const G__PREGNANT: u32 = 19514;
    pub const G__pregnancy_vitamins: u32 = 19515;
    pub const G_MORE_OF: u32 = 19516;
    pub const G__MORE_OF_ASK: u32 = 19517;
    pub const G__more_of: u32 = 19518;
    pub const G__low_iron: u32 = 19519;
    pub const G_NUTRIENT_ROLE: u32 = 19520;
    pub const G__ROLE_ASK: u32 = 19521;
    pub const G__nutrient_role: u32 = 19522;
    pub const G__PLANT_MILKS: u32 = 19523;
    pub const G__THE_MILK_RANKING: u32 = 19524;
    pub const G__MILK_AND_THE_PLANET: u32 = 19525;
    pub const G__THE_PLANET: u32 = 19526;
    pub const G__MILK_FOR_A_CHILD: u32 = 19527;
    pub const G__COW_MILK_REPLY: u32 = 19528;
    pub const G__THE_FRIDGE_CHECK: u32 = 19529;
    pub const G__A_BARE_OK_ASK: u32 = 19530;
    pub const G__a_bare_word: u32 = 19531;
    pub const G__NOURISHING: u32 = 19532;
    pub const G__WHICH_MILK: u32 = 19533;
    pub const G__a_plant_milk: u32 = 19534;
    pub const G__coffee_or_tea: u32 = 19535;
    pub const G__not_a_keeping_question: u32 = 19536;
    pub const G__wholegrain: u32 = 19537;
    pub const G__A_THERMOMETER: u32 = 19538;
    pub const G_not_a_cooking_question: u32 = 19539;
    pub const G__SWEET_DRINKS: u32 = 19540;
    pub const G__sugary_drink_reply: u32 = 19541;
    pub const G_ENTRIES: u32 = 19542;
    pub const G_HEALTH_WORDS: u32 = 19543;
    pub const G_HEALTH_AVOID: u32 = 19544;
    pub const G_FOOD_HEALTH: u32 = 19545;
    pub const G__GOING_OFF: u32 = 19546;
    pub const G__A_STATE_NOT_SPOILAGE: u32 = 19547;
    pub const G__A_VERDICT_ASK: u32 = 19548;
    pub const G__EDIBILITY_ASK: u32 = 19549;
    pub const G__not_a_verdict_on_what_is_going_off: u32 = 19550;
    pub const G__food_id: u32 = 19551;
    pub const G__food_names: u32 = 19552;
    pub const G__food_line: u32 = 19553;
    pub const G__food_avoid: u32 = 19554;
    pub const G__NAMED_TAKEAWAY: u32 = 19555;
    pub const G__not_a_named_takeaway: u32 = 19556;
}


/// Fresh against frozen, asked as health, as money, as a smoothie, or of fruit.
pub fn _frozen_and_tinned_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_smoothie = V::Undef;
    let mut v_price = V::Undef;
    let mut v_fruit = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&rt::str(&{ let o4 = rt::get(&{ let o6 = v_understood.clone(); if rt::truthy(&o6) { o6 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o4) { o4 } else { { let o1 = rt::get(&{ let o3 = v_understood.clone(); if rt::truthy(&o3) { o3 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 1 /*  */).clone() } } } }))?)?, rt::k(K + 0 /*   */))?;
    v_smoothie = V::Bool({ let mut r7 = false;
    'g7: for x8 in rt::iter(rt::k(K + 4))? {
    let v_word = x8;
    if rt::contains(&v_said, &v_word)? { r7 = true; break 'g7; }
    }
r7 });
    v_price = V::Bool({ let mut r9 = false;
    'g9: for x10 in rt::iter(rt::k(K + 5))? {
    let v_word = x10;
    if rt::contains(&v_said, &v_word)? { r9 = true; break 'g9; }
    }
r9 });
    v_fruit = V::Bool(({ let mut r13 = false;
    'g13: for x14 in rt::iter(rt::k(K + 7))? {
    let v_word = x14;
    if rt::contains(&v_said, &v_word)? { r13 = true; break 'g13; }
    }
r13 } && { let mut r15 = false;
    'g15: for x16 in rt::iter(rt::k(K + 6))? {
    let v_word = x16;
    if rt::contains(&v_said, &v_word)? { r15 = true; break 'g15; }
    }
r15 }));
    if rt::truthy(&v_smoothie) {
        return Ok(rt::k(K + 8).clone());
    }
    if rt::truthy(&v_price) {
        return Ok(rt::k(K + 9).clone());
    }
    if rt::truthy(&v_fruit) {
        return Ok(rt::k(K + 10).clone());
    }
    return Ok(rt::k(K + 11).clone());
}
static SIG__frozen_and_tinned_reply: rt::Sig = rt::Sig { name: "_frozen_and_tinned_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A nutrition entry. Every one of them passes on a children's or a pet line.
///
/// A child's portions and a dog's food are different answers, and both are asked in the same
/// words ("how much should I feed my son", "can my dog eat grapes"), so the guard sits here
/// rather than in forty separate `avoid` lists. `keep` names the guard words an entry answers
/// anyway: "how do I get my kids to eat veg" is a question for exactly that entry.
///
/// The pack date is the second guard, for the same reason: "is it ok to eat bread past the date"
/// is a question about whether the loaf is still edible, and the fibre row answered it with "two
/// slices is about 6g of fibre". What is in a food is not what has happened to it, so every row
/// here stands down on the words that mean the day printed on the pack (`PACK_DATE`) and on the
/// line that says the food has gone off at all (`food_has_gone_off`): "is my chicken still ok to
/// eat" was answered with what is in a chicken.
pub fn entry(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_id = a[0].clone();
    let mut v_key = a[1].clone();
    let mut v_reply = a[2].clone();
    let mut v_avoid = a[3].clone();
    let mut v_bias = a[4].clone();
    let mut v_ask = a[5].clone();
    let mut v_slips = a[6].clone();
    let mut v_keep = a[7].clone();
    let mut v_guard = a[8].clone();
    let mut v_inner = V::Undef;
    let mut v_guard_words = V::Undef;
    if rt::is_none(&v_guard) {
        v_guard = { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["read"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v_read = a[0].clone();
        Ok(V::Bool(!rt::truthy(&crate::knowledge::lookup::food_has_gone_off(&[v_read.clone()])?)))
}) };
    } else {
        v_inner = v_guard.clone();
        v_guard = { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["read"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_inner = v_inner.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v_read = a[0].clone();
        Ok({ let o17 = rt::call(&v_inner.clone(), &[v_read.clone()], &[])?; if !rt::truthy(&o17) { o17 } else { V::Bool(!rt::truthy(&crate::knowledge::lookup::food_has_gone_off(&[v_read.clone()])?)) } })
}) };
    }
    v_guard_words = V::tuple({ let mut l18: Vec<V> = Vec::new();
    for x19 in rt::iter(&rt::add(&rt::add(&rt::g(n::G__NOT_A_PERSON_OR_PET), &rt::g(n::G__A_STATEMENT_ABOUT_ME))?, &rt::g(n::G__PACK_DATE))?)? {
    let v_word = x19;
    if !!rt::contains(&v_keep, &v_word)? { continue; }
    l18.push(v_word.clone());
    }
l18 });
    v_avoid = rt::add(&rt::b(B::tuple, &[v_avoid.clone()], &[])?, &v_guard_words)?;
    return Ok(crate::knowledge::lookup::entry(&[v_id.clone(), v_key.clone(), v_reply.clone(), v_avoid.clone(), v_bias.clone(), v_ask.clone(), v_slips.clone(), V::Bool(false), V::Bool(false), v_guard.clone(), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
}
static SIG_entry: rt::Sig = rt::Sig { name: "entry", params: &["id", "key", "reply", "avoid", "bias", "ask", "slips", "keep", "guard"], positional: 9, vararg: false, kwarg: false };

/// True unless the line times a dose rather than a session or a meal.
///
/// Public because the same shape reaches other timing rows: the subject of "before or after what"
/// is the session, the dose or the journey, and a row answers only its own subject.
pub fn not_a_dose(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o21 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o21) { o21 } else { { let o20 = rt::get(&v_understood, rt::k(K + 12 /* plain */))?; if rt::truthy(&o20) { o20 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__A_DOSE), "search", &[v_said.clone()], &[])?)));
}
static SIG_not_a_dose: rt::Sig = rt::Sig { name: "not_a_dose", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whole words only: " my boy " would otherwise be found inside " my boyfriend ", and a
/// partner would be answered as a child.
pub fn _a_word_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_word = V::Undef;
    'l23: for x22 in rt::iter(&v_words)? {
        v_word = x22;
        if (rt::truthy(&rt::method(&v_word, "startswith", &[rt::k(K + 0 /*   */).clone()], &[])?) && rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 0 /*   */).clone()], &[])?)) {
            if rt::contains(&v_line, &v_word)? {
                return Ok(V::Bool(true));
            }
        } else {
            if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 13 /* \\b */), &rt::b(B::re_escape, &[rt::strip(&v_word)?], &[])?)?, rt::k(K + 13 /* \\b */))?, v_line.clone()], &[])?) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_word_in: rt::Sig = rt::Sig { name: "_a_word_in", params: &["line", "words"], positional: 2, vararg: false, kwarg: false };

/// A child the line names: a son or a 4 year old, but not a 40 year old husband.
pub fn _a_child_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_word = V::Undef;
    let mut v_match = V::Undef;
    'l25: for x24 in rt::iter(&rt::g(n::G__A_CHILD))? {
        v_word = x24;
        if rt::contains(&rt::g(n::G__AGE_WORDS), &v_word)? {
            continue 'l25;
        }
        if rt::truthy(&self::_a_word_in(&[v_line.clone(), V::tuple(vec![v_word.clone()])])?) {
            return Ok(V::Bool(true));
        }
    }
    'l27: for x26 in rt::iter(&rt::method(&rt::g(n::G__CHILD_AGE), "finditer", &[v_line.clone()], &[])?)? {
        v_match = x26;
        if rt::lt(&rt::b(B::int, &[rt::method(&v_match, "group", &[V::Int(1)], &[])?], &[])?, &V::Int(18))? {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_child_in: rt::Sig = rt::Sig { name: "_a_child_in", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// Who a line says the refusal is about: "me", "grown-up", "child", or None.
///
/// The order is the whole job. The speaker first, because "i wont eat them" is a person asking
/// about their own plate. Then an adult the line names, but only when the line has not named a
/// child in the same breath. Only then a child, and "fussy"/"picky" count as a child only
/// because an adult was not named: "my husband is a fussy eater" is a grown-up.
pub fn _who_in_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_a_child = V::Undef;
    if rt::truthy(&self::_a_word_in(&[v_line.clone(), rt::g(n::G__ME_ASKING)])?) {
        return Ok(rt::k(K + 14 /* me */).clone());
    }
    v_a_child = self::_a_child_in(&[v_line.clone()])?;
    if (rt::truthy(&self::_a_word_in(&[v_line.clone(), rt::g(n::G__A_GROWN_UP)])?) && !rt::truthy(&v_a_child)) {
        return Ok(rt::k(K + 15 /* grown-up */).clone());
    }
    if (rt::truthy(&v_a_child) || rt::truthy(&self::_a_word_in(&[v_line.clone(), rt::g(n::G__FUSSY)])?)) {
        return Ok(rt::k(K + 16 /* child */).clone());
    }
    return Ok(V::None);
}
static SIG__who_in_line: rt::Sig = rt::Sig { name: "_who_in_line", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// Who the refusal is about, reading back through the conversation when the line says nobody.
///
/// "i want to like them" and "what can i do" name no person at all, so they were answered as a
/// child on the strength of the word "veg"; the person was in the turn before, and that is where
/// they are read from: "i wont eat vegetables" / "i want to like them" is the speaker, and
/// "my husband is a fussy eater" / "he wont touch veg" is the husband. A pronoun for somebody
/// else stops the read-back, because then the line is about them and the earlier speaker is the
/// wrong answer. With nothing to go on the answer is None and the caller asks rather than
/// assuming a child.
pub fn _who_this_is_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_who = V::Undef;
    let mut v_somebody_else = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_said_now = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_text = V::Undef;
    v_line = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&rt::str(&{ let o28 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o28) { o28 } else { rt::k(K + 1 /*  */).clone() } }))?)?, rt::k(K + 0 /*   */))?;
    v_who = self::_who_in_line(&[v_line.clone()])?;
    if rt::truthy(&v_who) {
        return Ok(v_who.clone());
    }
    v_somebody_else = self::_a_word_in(&[v_line.clone(), rt::g(n::G__SOMEONE_ELSE)])?;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 17 /* turns */))? } else { V::None };
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(V::None);
    }
    v_said_now = rt::strip(&v_line)?;
    'l30: for x29 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_turn = x29;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l30;
        }
        v_text = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&rt::strip(&rt::str(&{ let o31 = rt::get(&v_turn, rt::k(K + 18 /* user */))?; if rt::truthy(&o31) { o31 } else { rt::k(K + 1 /*  */).clone() } }))?)?)?, rt::k(K + 0 /*   */))?;
        if (!rt::truthy(&rt::strip(&v_text)?) || rt::eq(&rt::strip(&v_text)?, &v_said_now)) {
            continue 'l30;
        }
        v_who = self::_who_in_line(&[v_text.clone()])?;
        if (rt::eq_str(&v_who, "me") && rt::truthy(&v_somebody_else)) {
            return Ok(V::None);
        }
        if rt::truthy(&v_who) {
            return Ok(v_who.clone());
        }
    }
    return Ok(V::None);
}
static SIG__who_this_is_about: rt::Sig = rt::Sig { name: "_who_this_is_about", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Five a day for the person asking, and a different answer for the person they name: the
/// adult advice (add a handful to what you cook) is not what helps a child who refuses the
/// stuff, and a grown-up who refuses it is not a child either.
///
/// The person is read from the line first and from the conversation after it, and a line that
/// says a pronoun and nothing anywhere else gets asked who it is: a child is named ("my son",
/// "my 4 year old") and an adult is named, so "he" on its own is nobody to guess at.
pub fn _veg_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_who = V::Undef;
    v_who = self::_who_this_is_about(&[v_memory.clone(), v_understood.clone()])?;
    if rt::eq_str(&v_who, "me") {
        return Ok(rt::g(n::G__VEG_FIVE_A_DAY));
    }
    if rt::eq_str(&v_who, "grown-up") {
        return Ok(rt::g(n::G__VEG_A_GROWN_UP));
    }
    if rt::eq_str(&v_who, "child") {
        return Ok(rt::g(n::G__VEG_A_CHILD));
    }
    return Ok(rt::g(n::G__VEG_WHO_IS_IT));
}
static SIG__veg_reply: rt::Sig = rt::Sig { name: "_veg_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Every bowl the line names, in the order the words appear in it.
pub fn _the_bowl_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_found = V::Undef;
    let mut v_names = V::Undef;
    let mut v_verdict = V::Undef;
    let mut v_spots = V::Undef;
    let mut v_seen = V::Undef;
    let mut v_bowls = V::Undef;
    let mut v_at = V::Undef;
    let mut v_name = V::Undef;
    v_line = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o33 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o33) { o33 } else { { let o32 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o32) { o32 } else { rt::k(K + 1 /*  */).clone() } } } }))?)?], &[])?)?, rt::k(K + 0 /*   */))?;
    v_found = V::list(vec![]);
    'l35: for x34 in rt::iter(&rt::g(n::G__CEREAL_BOWLS))? {
        let w36 = x34;
        let u36 = rt::unpack(&w36, 2)?;
        v_names = u36[0].clone();
        v_verdict = u36[1].clone();
        v_spots = V::list({ let mut l37: Vec<V> = Vec::new();
        for x38 in rt::iter(&v_names)? {
        let v_name = x38;
        if !rt::contains(&v_line, &rt::add(rt::k(K + 0 /*   */), &v_name)?)? { continue; }
        l37.push(rt::method(&v_line, "find", &[rt::add(rt::k(K + 0 /*   */), &v_name)?], &[])?);
        }
l37 });
        if rt::truthy(&v_spots) {
            let _ = rt::method(&v_found, "append", &[V::list(vec![rt::b(B::min, &[v_spots.clone()], &[])?, rt::index(&v_names, &V::Int(0))?, v_verdict.clone()])], &[])?;
        }
    }
    v_spots = V::list({ let mut l39: Vec<V> = Vec::new();
    for x40 in rt::iter(rt::k(K + 19))? {
    let v_word = x40;
    if !rt::contains(&v_line, &rt::add(rt::k(K + 0 /*   */), &v_word)?)? { continue; }
    l39.push(rt::method(&v_line, "find", &[rt::add(rt::k(K + 0 /*   */), &v_word)?], &[])?);
    }
l39 });
    if rt::truthy(&v_spots) {
        let _ = rt::method(&v_found, "append", &[V::list(vec![rt::b(B::min, &[v_spots.clone()], &[])?, rt::k(K + 20 /* porridge */).clone(), rt::g(n::G_PORRIDGE_VERDICT)])], &[])?;
    }
    let _ = rt::method(&v_found, "sort", &[], &[])?;
    let p41_0 = rt::b(B::set, &[], &[])?;
    let p41_1 = V::list(vec![]);
    v_seen = p41_0;
    v_bowls = p41_1;
    'l43: for x42 in rt::iter(&v_found)? {
        let w44 = x42;
        let u44 = rt::unpack(&w44, 3)?;
        v_at = u44[0].clone();
        v_name = u44[1].clone();
        v_verdict = u44[2].clone();
        if rt::contains(&v_seen, &v_name)? {
            continue 'l43;
        }
        let _ = rt::method(&v_seen, "add", &[v_name.clone()], &[])?;
        let _ = rt::method(&v_bowls, "append", &[V::tuple(vec![v_at.clone(), v_name.clone(), v_verdict.clone()])], &[])?;
    }
    return Ok(v_bowls.clone());
}
static SIG__the_bowl_named: rt::Sig = rt::Sig { name: "_the_bowl_named", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The verdict on the bowl the person named, and the comparison only when they named two.
pub fn _cereal_verdict(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_named = V::Undef;
    let mut v_first = V::Undef;
    let mut v_second = V::Undef;
    v_named = self::_the_bowl_named(&[v_understood.clone()])?;
    if !rt::truthy(&v_named) {
        return Ok(rt::g(n::G_PORRIDGE_VERDICT));
    }
    if rt::eq(&V::int(rt::len(&v_named)?), &V::Int(1)) {
        return Ok(rt::index(&rt::index(&v_named, &V::Int(0))?, &V::Int(2))?);
    }
    let p45_0 = rt::index(&v_named, &V::Int(0))?;
    let p45_1 = rt::index(&v_named, &V::Int(1))?;
    v_first = p45_0;
    v_second = p45_1;
    if rt::eq(&rt::set(vec![rt::index(&v_first, &V::Int(1))?, rt::index(&v_second, &V::Int(1))?])?, &rt::const_set(rt::k(K + 21), false)) {
        return Ok(rt::k(K + 22).clone());
    }
    if rt::eq(&rt::set(vec![rt::index(&v_first, &V::Int(1))?, rt::index(&v_second, &V::Int(1))?])?, &rt::const_set(rt::k(K + 23), false)) {
        return Ok(rt::k(K + 24).clone());
    }
    return Ok(rt::add(&rt::add(&rt::method(&rt::g(n::G__CEREAL_SHORT), "get", &[rt::index(&v_first, &V::Int(1))?, rt::add(&rt::index(&rt::method(&rt::index(&v_first, &V::Int(2))?, "split", &[rt::k(K + 25 /* . */).clone()], &[])?, &V::Int(0))?, rt::k(K + 25 /* . */))?], &[])?, rt::k(K + 0 /*   */))?, &rt::method(&rt::g(n::G__CEREAL_SHORT), "get", &[rt::index(&v_second, &V::Int(1))?, rt::add(&rt::index(&rt::method(&rt::index(&v_second, &V::Int(2))?, "split", &[rt::k(K + 25 /* . */).clone()], &[])?, &V::Int(0))?, rt::k(K + 25 /* . */))?], &[])?)?);
}
static SIG__cereal_verdict: rt::Sig = rt::Sig { name: "_cereal_verdict", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The daily figure for the nutrient the line names: the woman's number or the teenager's
/// where it differs, the adult's otherwise.
///
/// A teenager is a person whose numbers are different rather than a child, which is why this one
/// entry carries two replies instead of handing the line to the children's guard, and the iron
/// figure is the one that also turns on the sex of the person asking.
pub fn _a_day(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_name = V::Undef;
    let mut v_word = V::Undef;
    let mut v_nutrient = V::Undef;
    let mut v_figures = V::Undef;
    v_clean = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&{ let o49 = rt::get(&{ let o51 = v_understood.clone(); if rt::truthy(&o51) { o51 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o49) { o49 } else { { let o46 = rt::get(&{ let o48 = v_understood.clone(); if rt::truthy(&o48) { o48 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o46) { o46 } else { rt::k(K + 1 /*  */).clone() } } } })?)?, rt::k(K + 0 /*   */))?;
    v_name = V::None;
    'l53: for x52 in rt::iter(&rt::g(n::G__A_DAY_WORDS))? {
        let w54 = x52;
        let u54 = rt::unpack(&w54, 2)?;
        v_word = u54[0].clone();
        v_nutrient = u54[1].clone();
        if rt::contains(&v_clean, &v_word)? {
            v_name = v_nutrient.clone();
            break 'l53;
        }
    }
    if !rt::truthy(&v_name) {
        return Ok(V::None);
    }
    let _ = rt::import_from(crate::knowledge::cooking::ID, "FOOD_NUTRIENTS")?;
    let _ = rt::import_from(crate::knowledge::cooking::ID, "_nutrient_food")?;
    if !rt::is_none(&crate::knowledge::cooking::_nutrient_food(&[v_clean.clone(), rt::g(crate::knowledge::cooking::n::G_FOOD_NUTRIENTS)])?) {
        return Ok(V::None);
    }
    v_figures = rt::index(&rt::g(n::G__A_DAY), &v_name)?;
    if ({ let mut r55 = false;
    'g55: for x56 in rt::iter(&rt::g(n::G__A_DAY_TEEN))? {
    let v_word = x56;
    if rt::contains(&v_clean, &v_word)? { r55 = true; break 'g55; }
    }
r55 } && rt::contains(&v_figures, rt::k(K + 26 /* teen */))?) {
        return Ok(rt::index(&v_figures, rt::k(K + 26 /* teen */))?);
    }
    if ({ let mut r57 = false;
    'g57: for x58 in rt::iter(&rt::g(n::G__A_DAY_WOMAN))? {
    let v_word = x58;
    if rt::contains(&v_clean, &v_word)? { r57 = true; break 'g57; }
    }
r57 } && rt::contains(&v_figures, rt::k(K + 27 /* woman */))?) {
        return Ok(rt::index(&v_figures, rt::k(K + 27 /* woman */))?);
    }
    return Ok(rt::index(&v_figures, rt::k(K + 28 /* adult */))?);
}
static SIG__a_day: rt::Sig = rt::Sig { name: "_a_day", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The supplement answer for a pregnancy, which is not the adult figure.
///
/// A pregnant person is the one group whose numbers are not the adult table: folic acid is
/// double for the first 12 weeks, vitamin D is wanted all year rather than in winter, and an
/// iron supplement is not something to start on a guess. The nutrition guard would otherwise
/// send every one of these lines to the conversation lane as a statement about the speaker.
pub fn _pregnancy_vitamins(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    v_line = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&{ let o59 = rt::get(&{ let o61 = v_understood.clone(); if rt::truthy(&o61) { o61 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o59) { o59 } else { rt::k(K + 1 /*  */).clone() } })?)?, rt::k(K + 0 /*   */))?;
    if { let mut r62 = false;
    'g62: for x63 in rt::iter(rt::k(K + 29))? {
    let v_word = x63;
    if rt::contains(&v_line, &v_word)? { r62 = true; break 'g62; }
    }
r62 } {
        return Ok(rt::k(K + 30).clone());
    }
    if { let mut r64 = false;
    'g64: for x65 in rt::iter(rt::k(K + 31))? {
    let v_word = x65;
    if rt::contains(&v_line, &v_word)? { r64 = true; break 'g64; }
    }
r64 } {
        return Ok(rt::k(K + 32).clone());
    }
    if { let mut r66 = false;
    'g66: for x67 in rt::iter(rt::k(K + 33))? {
    let v_word = x67;
    if rt::contains(&v_line, &v_word)? { r66 = true; break 'g66; }
    }
r66 } {
        return Ok(rt::k(K + 34).clone());
    }
    if rt::contains(&v_line, rt::k(K + 35 /* iron */))? {
        return Ok(rt::k(K + 36).clone());
    }
    if rt::contains(&v_line, rt::k(K + 37 /* calcium */))? {
        return Ok(rt::k(K + 38).clone());
    }
    if (rt::contains(&v_line, rt::k(K + 39 /* b12 */))? || rt::contains(&v_line, rt::k(K + 40 /* vegan */))?) {
        return Ok(rt::k(K + 41).clone());
    }
    return Ok(rt::k(K + 42).clone());
}
static SIG__pregnancy_vitamins: rt::Sig = rt::Sig { name: "_pregnancy_vitamins", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Where to get more of the nutrient this line names, or None when it names none.
pub fn _more_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_words = V::Undef;
    let mut v_text = V::Undef;
    v_line = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&rt::str(&{ let o71 = rt::get(&{ let o73 = v_understood.clone(); if rt::truthy(&o73) { o73 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o71) { o71 } else { { let o68 = rt::get(&{ let o70 = v_understood.clone(); if rt::truthy(&o70) { o70 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o68) { o68 } else { rt::k(K + 1 /*  */).clone() } } } }))?)?, rt::k(K + 0 /*   */))?;
    let _ = rt::import_from(crate::knowledge::cooking::ID, "FOOD_NUTRIENTS")?;
    let _ = rt::import_from(crate::knowledge::cooking::ID, "_nutrient_food")?;
    if !rt::is_none(&crate::knowledge::cooking::_nutrient_food(&[v_line.clone(), rt::g(crate::knowledge::cooking::n::G_FOOD_NUTRIENTS)])?) {
        return Ok(V::None);
    }
    'l75: for x74 in rt::iter(&rt::g(n::G_MORE_OF))? {
        let w76 = x74;
        let u76 = rt::unpack(&w76, 2)?;
        v_words = u76[0].clone();
        v_text = u76[1].clone();
        if { let mut r77 = false;
        'g77: for x78 in rt::iter(&v_words)? {
        let v_word = x78;
        if (rt::contains(&v_line, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_word)?, rt::k(K + 0 /*   */))?)? || rt::truthy(&rt::method(&rt::strip(&v_line)?, "startswith", &[rt::add(&v_word, rt::k(K + 0 /*   */))?], &[])?)) { r77 = true; break 'g77; }
        }
r77 } {
            return Ok(v_text.clone());
        }
    }
    return Ok(V::None);
}
static SIG__more_of: rt::Sig = rt::Sig { name: "_more_of", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A person who thinks their iron is low wants a blood test before a shopping list.
pub fn _low_iron(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    return Ok(rt::k(K + 43).clone());
}
static SIG__low_iron: rt::Sig = rt::Sig { name: "_low_iron", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// What the nutrient this line names does, or None when it names none.
pub fn _nutrient_role(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_words = V::Undef;
    let mut v_text = V::Undef;
    v_line = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&rt::str(&{ let o82 = rt::get(&{ let o84 = v_understood.clone(); if rt::truthy(&o84) { o84 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o82) { o82 } else { { let o79 = rt::get(&{ let o81 = v_understood.clone(); if rt::truthy(&o81) { o81 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o79) { o79 } else { rt::k(K + 1 /*  */).clone() } } } }))?)?, rt::k(K + 0 /*   */))?;
    let _ = rt::import_from(crate::knowledge::cooking::ID, "FOOD_NUTRIENTS")?;
    let _ = rt::import_from(crate::knowledge::cooking::ID, "_nutrient_food")?;
    if !rt::is_none(&crate::knowledge::cooking::_nutrient_food(&[v_line.clone(), rt::g(crate::knowledge::cooking::n::G_FOOD_NUTRIENTS)])?) {
        return Ok(V::None);
    }
    'l86: for x85 in rt::iter(&rt::g(n::G_NUTRIENT_ROLE))? {
        let w87 = x85;
        let u87 = rt::unpack(&w87, 2)?;
        v_words = u87[0].clone();
        v_text = u87[1].clone();
        if { let mut r88 = false;
        'g88: for x89 in rt::iter(&v_words)? {
        let v_word = x89;
        if (rt::contains(&v_line, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_word)?, rt::k(K + 0 /*   */))?)? || rt::truthy(&rt::method(&rt::strip(&v_line)?, "startswith", &[rt::add(&v_word, rt::k(K + 0 /*   */))?], &[])?)) { r88 = true; break 'g88; }
        }
r88 } {
            return Ok(v_text.clone());
        }
    }
    return Ok(V::None);
}
static SIG__nutrient_role: rt::Sig = rt::Sig { name: "_nutrient_role", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when one of `words` is said on its own, at either end of the line as well as inside.
///
/// `" ok "` alone missed the commonest way this is asked: "is milk ok" ends with the word, and
/// an "ok" at the very front is the same filler ("ok is milk fine"). Matching the ends is what
/// keeps that line's fridge check; without it the row answered the bare "is milk ok" with the
/// paragraph about milk being good for you, which does not answer it.
pub fn _a_bare_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_word = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::strip(&v_said)?)?, rt::k(K + 0 /*   */))?;
    'l91: for x90 in rt::iter(&v_words)? {
        v_word = x90;
        if (rt::contains(&v_said, &{ let mut s92 = String::new(); s92.push_str(" "); rt::push_str(&mut s92, &v_word); s92.push_str(" "); V::from(s92) })? || rt::truthy(&rt::method(&v_said, "startswith", &[{ let mut s93 = String::new(); s93.push_str(" "); rt::push_str(&mut s93, &v_word); s93.push_str(" "); V::from(s93) }], &[])?) || rt::eq(&rt::method(&v_said, "rstrip", &[], &[])?, &{ let mut s94 = String::new(); s94.push_str(" "); rt::push_str(&mut s94, &v_word); V::from(s94) })) {
            return Ok(V::Bool(true));
        }
        if rt::truthy(&rt::method(&rt::method(&v_said, "rstrip", &[], &[])?, "endswith", &[{ let mut s95 = String::new(); s95.push_str(" "); rt::push_str(&mut s95, &v_word); V::from(s95) }], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_bare_word: rt::Sig = rt::Sig { name: "_a_bare_word", params: &["said", "words"], positional: 2, vararg: false, kwarg: false };

/// The carton the line named, or the ranking when it asks which milk to take.
pub fn _a_plant_milk(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_named = V::Undef;
    let mut v_words = V::Undef;
    let mut v_said_about_it = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_name = V::Undef;
    let mut v_text = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&{ let o97 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o97) { o97 } else { { let o96 = rt::get(&v_understood, rt::k(K + 44 /* norm_text */))?; if rt::truthy(&o96) { o96 } else { rt::k(K + 1 /*  */).clone() } } } })?)?, rt::k(K + 0 /*   */))?;
    if { let mut r98 = false;
    'g98: for x99 in rt::iter(&rt::g(n::G__MILK_FOR_A_CHILD))? {
    let v_word = x99;
    if rt::contains(&v_said, &rt::add(rt::k(K + 0 /*   */), &v_word)?)? { r98 = true; break 'g98; }
    }
r98 } {
        return Ok(V::None);
    }
    if { let mut r100 = false;
    'g100: for x101 in rt::iter(&rt::g(n::G__THE_PLANET))? {
    let v_word = x101;
    if (rt::contains(&v_said, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_word)?, rt::k(K + 0 /*   */))?)? || rt::truthy(&rt::method(&rt::method(&v_said, "rstrip", &[], &[])?, "endswith", &[rt::add(rt::k(K + 0 /*   */), &v_word)?], &[])?) || rt::contains(&v_said, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_word)?, rt::k(K + 45 /* s  */))?)?) { r100 = true; break 'g100; }
    }
r100 } {
        return Ok(rt::g(n::G__MILK_AND_THE_PLANET));
    }
    v_named = V::list(vec![]);
    'l103: for x102 in rt::iter(&rt::g(n::G__PLANT_MILKS))? {
        let w104 = x102;
        let u104 = rt::unpack(&w104, 2)?;
        v_words = u104[0].clone();
        v_said_about_it = u104[1].clone();
        if { let mut r105 = false;
        'g105: for x106 in rt::iter(&v_words)? {
        let v_word = x106;
        if (rt::contains(&v_said, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_word)?, rt::k(K + 0 /*   */))?)? || rt::truthy(&rt::method(&rt::method(&v_said, "rstrip", &[], &[])?, "endswith", &[rt::add(rt::k(K + 0 /*   */), &v_word)?], &[])?) || rt::contains(&v_said, &rt::add(&rt::add(rt::k(K + 0 /*   */), &v_word)?, rt::k(K + 45 /* s  */))?)?) { r105 = true; break 'g105; }
        }
r105 } {
            let _ = rt::method(&v_named, "append", &[V::tuple(vec![rt::index(&v_words, &V::Int(0))?, v_said_about_it.clone()])], &[])?;
        }
    }
    v_kept = V::list(vec![]);
    'l108: for x107 in rt::iter(&v_named)? {
        let w109 = x107;
        let u109 = rt::unpack(&w109, 2)?;
        v_name = u109[0].clone();
        v_text = u109[1].clone();
        if !{ let mut r110 = false;
        'g110: for x111 in rt::iter(&v_named)? {
        let u112 = rt::unpack(&x111, 2)?;
        let v_other = u112[0].clone();
        let v__ = u112[1].clone();
        if (!rt::eq(&v_name, &v_other) && rt::contains(&v_other, &v_name)?) { r110 = true; break 'g110; }
        }
r110 } {
            let _ = rt::method(&v_kept, "append", &[V::tuple(vec![v_name.clone(), v_text.clone()])], &[])?;
        }
    }
    if rt::eq(&V::int(rt::len(&v_kept)?), &V::Int(1)) {
        return Ok(rt::index(&rt::index(&v_kept, &V::Int(0))?, &V::Int(1))?);
    }
    if rt::gt(&V::int(rt::len(&v_kept)?), &V::Int(1))? {
        return Ok(rt::add(&rt::add(&rt::join(rt::k(K + 0 /*   */), { let mut l113: Vec<V> = Vec::new();
        for x114 in rt::iter(&rt::slice(&v_kept, &V::None, &V::Int(2), &V::None)?)? {
        let u115 = rt::unpack(&x114, 2)?;
        let v__ = u115[0].clone();
        let v_text = u115[1].clone();
        l113.push(v_text.clone());
        }
l113 })?, rt::k(K + 0 /*   */))?, rt::k(K + 46))?);
    }
    if { let mut r116 = false;
    'g116: for x117 in rt::iter(&rt::g(n::G__WHICH_MILK))? {
    let v_word = x117;
    if rt::contains(&v_said, &v_word)? { r116 = true; break 'g116; }
    }
r116 } {
        return Ok(rt::g(n::G__THE_MILK_RANKING));
    }
    if (rt::truthy(&self::_a_bare_word(&[v_said.clone(), rt::g(n::G__A_BARE_OK_ASK)])?) && !{ let mut r118 = false;
    'g118: for x119 in rt::iter(&rt::g(n::G__NOURISHING))? {
    let v_word = x119;
    if rt::contains(&v_said, &v_word)? { r118 = true; break 'g118; }
    }
r118 }) {
        return Ok(rt::add(&rt::add(&rt::g(n::G__COW_MILK_REPLY), rt::k(K + 0 /*   */))?, &rt::g(n::G__THE_FRIDGE_CHECK))?);
    }
    return Ok(rt::g(n::G__COW_MILK_REPLY));
}
static SIG__a_plant_milk: rt::Sig = rt::Sig { name: "_a_plant_milk", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A verdict on the drink the line named. "is tea good for you" was the coffee answer, word
/// for word, because one row covers both drinks and the reply opened "Coffee is not the
/// villain it was" - a sentence about the wrong cup.
pub fn _coffee_or_tea(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_tea = V::Undef;
    let mut v_coffee = V::Undef;
    v_line = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&{ let o120 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o120) { o120 } else { rt::k(K + 1 /*  */).clone() } })?)?, rt::k(K + 0 /*   */))?;
    v_tea = V::Bool((rt::contains(&v_line, rt::k(K + 48 /*  tea */))? || rt::contains(&v_line, rt::k(K + 47 /* teas  */))?));
    v_coffee = V::Bool((rt::contains(&v_line, rt::k(K + 50 /* coffee */))? || rt::contains(&v_line, rt::k(K + 51 /* espresso */))? || rt::contains(&v_line, rt::k(K + 49 /* latte */))?));
    if (rt::truthy(&v_tea) && !rt::truthy(&v_coffee)) {
        return Ok(rt::k(K + 52).clone());
    }
    return Ok(rt::k(K + 53).clone());
}
static SIG__coffee_or_tea: rt::Sig = rt::Sig { name: "_coffee_or_tea", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Whether the line is a which-is-better question rather than a keeping one.
pub fn _not_a_keeping_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool(!rt::truthy(&crate::knowledge::lookup::a_food_is_being_kept(&[v_understood.clone()])?)));
}
static SIG__not_a_keeping_question: rt::Sig = rt::Sig { name: "_not_a_keeping_question", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The wholemeal swap for the grain the line names: rice, or pasta.
pub fn _wholegrain(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_pasta = V::Undef;
    let mut v_rice = V::Undef;
    let mut v_head = V::Undef;
    let mut v_rest = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::join(rt::k(K + 0 /*   */), { let mut l121: Vec<V> = Vec::new();
    for x122 in rt::iter(&{ let o123 = rt::get(&v_understood, rt::k(K + 54 /* words */))?; if rt::truthy(&o123) { o123 } else { V::list(vec![]) } })? {
    let v_word = x122;
    l121.push(rt::lower(&rt::str(&v_word))?);
    }
l121 })?)?, rt::k(K + 0 /*   */))?;
    v_pasta = V::Bool({ let mut r124 = false;
    'g124: for x125 in rt::iter(rt::k(K + 55))? {
    let v_word = x125;
    if rt::contains(&v_said, &v_word)? { r124 = true; break 'g124; }
    }
r124 });
    v_rice = V::Bool(rt::contains(&v_said, rt::k(K + 56 /*  rice */))?);
    v_head = if (rt::truthy(&v_pasta) && !rt::truthy(&v_rice)) { rt::k(K + 57).clone() } else { rt::k(K + 58).clone() };
    v_rest = rt::k(K + 59).clone();
    if (rt::truthy(&v_pasta) && !rt::truthy(&v_rice)) {
        v_rest = rt::k(K + 60).clone();
        return Ok(rt::add(&rt::add(&v_head, rt::k(K + 61 /* , and it has a slower rise in blood sugar too.  */))?, &v_rest)?);
    }
    return Ok(rt::add(&rt::add(&v_head, rt::k(K + 62))?, &v_rest)?);
}
static SIG__wholegrain: rt::Sig = rt::Sig { name: "_wholegrain", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line is about a food rather than about how it is cooked.
///
/// False as soon as the line says how hot, how long, or how it is done - "what temperature should
/// i cook pork at", "what gas mark for a leg of lamb", "when is the turkey done", "what temp for a
/// medium rare steak" - whatever the food is called and however the question is worded. True for
/// the questions the allowance answers: "is red meat bad for you", "how much red meat should i
/// eat", "how often can i eat steak".
pub fn not_a_cooking_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clean = V::Undef;
    let mut v_said = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_clean = { let o126 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o126) { o126 } else { rt::k(K + 1 /*  */).clone() } };
    if !rt::isa(&v_clean, &[B::str]) {
        v_clean = rt::join(rt::k(K + 0 /*   */), { let mut l127: Vec<V> = Vec::new();
        for x128 in rt::iter(&v_clean)? {
        let v_part = x128;
        l127.push(rt::str(&v_part));
        }
l127 })?;
    }
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::rem(rt::k(K + 63 /* %s %s */), &V::tuple(vec![{ let o129 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o129) { o129 } else { rt::k(K + 1 /*  */).clone() } }, v_clean.clone()]))?)?)?], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G_COOKING_VERBS), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__A_THERMOMETER), "search", &[v_said.clone()], &[])?)));
}
static SIG_not_a_cooking_question: rt::Sig = rt::Sig { name: "not_a_cooking_question", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _sugary_drink_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_named = V::Undef;
    let mut v_word = V::Undef;
    let mut v_tail = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&{ let o131 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o131) { o131 } else { { let o130 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o130) { o130 } else { rt::k(K + 1 /*  */).clone() } } } })?)?, rt::k(K + 0 /*   */))?;
    v_named = rt::k(K + 1 /*  */).clone();
    'l133: for x132 in rt::iter(&rt::g(n::G__SWEET_DRINKS))? {
        v_word = x132;
        if rt::contains(&v_text, &rt::rem(rt::k(K + 64 /*  %s  */), &v_word)?)? {
            v_named = v_word.clone();
            break 'l133;
        }
    }
    v_tail = rt::k(K + 65).clone();
    if rt::truthy(&v_named) {
        return Ok(rt::rem(rt::k(K + 66), &V::tuple(vec![v_named.clone(), v_tail.clone()]))?);
    }
    return Ok(rt::add(rt::k(K + 67), &v_tail)?);
}
static SIG__sugary_drink_reply: rt::Sig = rt::Sig { name: "_sugary_drink_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// False when the food the line is about is going off: that is a keeping question.
///
/// A guard says whether the row may answer, so this says no to exactly that case and yes to
/// every other.
pub fn _not_a_verdict_on_what_is_going_off(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clean = V::Undef;
    let mut v_leans = V::Undef;
    let mut v_past = V::Undef;
    v_understood = { let o135 = v_understood.clone(); if rt::truthy(&o135) { o135 } else { V::dict(rt::Dict::default()) } };
    v_clean = rt::lower(&rt::str(&{ let o136 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o136) { o136 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if rt::truthy(&rt::method(&rt::g(n::G__GOING_OFF), "search", &[v_clean.clone()], &[])?) {
        if (rt::truthy(&rt::method(&rt::g(n::G__A_STATE_NOT_SPOILAGE), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__A_VERDICT_ASK), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__EDIBILITY_ASK), "search", &[v_clean.clone()], &[])?)) {
            return Ok(V::Bool(true));
        }
        return Ok(V::Bool(false));
    }
    v_leans = rt::get(&v_understood, rt::k(K + 68 /* leans_on */))?;
    if rt::isa(&v_leans, &[B::dict]) {
        v_past = rt::lower(&rt::str(&{ let o137 = rt::get(&v_leans, rt::k(K + 2 /* text */))?; if rt::truthy(&o137) { o137 } else { rt::k(K + 1 /*  */).clone() } }))?;
        if (rt::truthy(&rt::method(&rt::g(n::G__GOING_OFF), "search", &[v_past.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__EDIBILITY_ASK), "search", &[v_clean.clone()], &[])?)) {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(true));
}
static SIG__not_a_verdict_on_what_is_going_off: rt::Sig = rt::Sig { name: "_not_a_verdict_on_what_is_going_off", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False for a line whose only fast food is a takeaway, which the takeaway card answers.
pub fn _not_a_named_takeaway(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::lower(&rt::str(&{ let o138 = rt::get(&{ let o140 = v_understood.clone(); if rt::truthy(&o140) { o140 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o138) { o138 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if !rt::truthy(&rt::method(&rt::g(n::G__NAMED_TAKEAWAY), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 69 /* \\bjunk\\b */).clone(), v_clean.clone()], &[])?)));
}
static SIG__not_a_named_takeaway: rt::Sig = rt::Sig { name: "_not_a_named_takeaway", params: &["understood"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pets, rt::import_from(crate::knowledge::ID, "pets")?);
    rt::gset(n::G_COOKING_VERBS, rt::import_from(crate::knowledge::cooking::ID, "COOKING_VERBS")?);
    rt::gset(n::G_DAY_WORDS, rt::import_from(crate::knowledge::lookup::ID, "DAY_WORDS")?);
    rt::gset(n::G_PACK_DATE, rt::import_from(crate::knowledge::lookup::ID, "PACK_DATE")?);
    rt::gset(n::G_a_food_is_being_kept, rt::import_from(crate::knowledge::lookup::ID, "a_food_is_being_kept")?);
    rt::gset(n::G__raw_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_food_has_gone_off, rt::import_from(crate::knowledge::lookup::ID, "food_has_gone_off")?);
    rt::gset(n::G_not_a_count_for_the_box_or_the_dish, rt::import_from(crate::knowledge::lookup::ID, "not_a_count_for_the_box_or_the_dish")?);
    rt::gset(n::G_not_a_present, rt::import_from(crate::knowledge::shopping::ID, "not_a_present")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 70).clone());
    rt::gset(n::G__frozen_and_tinned_reply, rt::def(&SIG__frozen_and_tinned_reply, vec![], self::_frozen_and_tinned_reply));
    rt::gset(n::G_entry, rt::def(&SIG_entry, vec![V::Undef, V::Undef, V::Undef, rt::k(K + 71).clone(), V::Int(0), rt::k(K + 71).clone(), rt::k(K + 71).clone(), rt::k(K + 71).clone(), V::None], self::entry));
    rt::gset(n::G__PACK_DATE, rt::g_checked(n::G_PACK_DATE, "PACK_DATE")?);
    rt::gset(n::G__NOT_A_PERSON_OR_PET, rt::k(K + 72).clone());
    rt::gset(n::G__A_DOSE, rt::pattern(rt::k(K + 73), &V::Int(0))?);
    rt::gset(n::G_not_a_dose, rt::def(&SIG_not_a_dose, vec![], self::not_a_dose));
    rt::gset(n::G__A_STATEMENT_ABOUT_ME, rt::k(K + 74).clone());
    rt::gset(n::G__DISLIKE, rt::k(K + 75).clone());
    rt::gset(n::G__ME_ASKING, rt::k(K + 76).clone());
    rt::gset(n::G__A_CHILD, rt::k(K + 77).clone());
    rt::gset(n::G__FUSSY, rt::k(K + 78).clone());
    rt::gset(n::G__A_GROWN_UP, rt::k(K + 79).clone());
    rt::gset(n::G__VEG_FIVE_A_DAY, rt::k(K + 80).clone());
    rt::gset(n::G__VEG_A_CHILD, rt::k(K + 81).clone());
    rt::gset(n::G__VEG_A_GROWN_UP, rt::k(K + 82).clone());
    rt::gset(n::G__a_word_in, rt::def(&SIG__a_word_in, vec![], self::_a_word_in));
    rt::gset(n::G__VEG_WHO_IS_IT, rt::k(K + 83).clone());
    rt::gset(n::G__SOMEONE_ELSE, rt::k(K + 84).clone());
    rt::gset(n::G__CHILD_AGE, rt::pattern(rt::k(K + 85 /* \\b(\\d{1,3})\\s*(?:year|yr)s?[\\s-]*old\\b */), &V::Int(0))?);
    rt::gset(n::G__AGE_WORDS, rt::k(K + 86).clone());
    rt::gset(n::G__a_child_in, rt::def(&SIG__a_child_in, vec![], self::_a_child_in));
    rt::gset(n::G__who_in_line, rt::def(&SIG__who_in_line, vec![], self::_who_in_line));
    rt::gset(n::G__who_this_is_about, rt::def(&SIG__who_this_is_about, vec![], self::_who_this_is_about));
    rt::gset(n::G__veg_reply, rt::def(&SIG__veg_reply, vec![], self::_veg_reply));
    rt::gset(n::G__EAT_BETTER, rt::k(K + 87).clone());
    rt::gset(n::G__A_DAY, rt::k(K + 88).clone());
    rt::gset(n::G__A_DAY_WORDS, rt::k(K + 89).clone());
    rt::gset(n::G__A_DAY_TEEN, rt::k(K + 90).clone());
    rt::gset(n::G__A_DAY_WOMAN, rt::k(K + 91).clone());
    rt::gset(n::G__CEREAL_BOWLS, rt::k(K + 92).clone());
    rt::gset(n::G__CEREAL_SHORT, rt::k(K + 93).clone());
    rt::gset(n::G_PORRIDGE_VERDICT, rt::k(K + 94).clone());
    rt::gset(n::G__the_bowl_named, rt::def(&SIG__the_bowl_named, vec![], self::_the_bowl_named));
    rt::gset(n::G__cereal_verdict, rt::def(&SIG__cereal_verdict, vec![], self::_cereal_verdict));
    rt::gset(n::G__a_day, rt::def(&SIG__a_day, vec![], self::_a_day));
    rt::gset(n::G__PREGNANT, rt::k(K + 95).clone());
    rt::gset(n::G__pregnancy_vitamins, rt::def(&SIG__pregnancy_vitamins, vec![], self::_pregnancy_vitamins));
    rt::gset(n::G_MORE_OF, rt::k(K + 96).clone());
    rt::gset(n::G__MORE_OF_ASK, rt::k(K + 97).clone());
    rt::gset(n::G__more_of, rt::def(&SIG__more_of, vec![], self::_more_of));
    rt::gset(n::G__low_iron, rt::def(&SIG__low_iron, vec![], self::_low_iron));
    rt::gset(n::G_NUTRIENT_ROLE, rt::k(K + 98).clone());
    rt::gset(n::G__ROLE_ASK, rt::k(K + 99).clone());
    rt::gset(n::G__nutrient_role, rt::def(&SIG__nutrient_role, vec![], self::_nutrient_role));
    rt::gset(n::G__PLANT_MILKS, rt::k(K + 100).clone());
    rt::gset(n::G__THE_MILK_RANKING, rt::k(K + 101).clone());
    rt::gset(n::G__MILK_AND_THE_PLANET, rt::k(K + 102).clone());
    rt::gset(n::G__THE_PLANET, rt::k(K + 103).clone());
    rt::gset(n::G__MILK_FOR_A_CHILD, rt::k(K + 104).clone());
    rt::gset(n::G__COW_MILK_REPLY, rt::k(K + 105).clone());
    rt::gset(n::G__THE_FRIDGE_CHECK, rt::k(K + 106).clone());
    rt::gset(n::G__A_BARE_OK_ASK, rt::k(K + 107).clone());
    rt::gset(n::G__a_bare_word, rt::def(&SIG__a_bare_word, vec![], self::_a_bare_word));
    rt::gset(n::G__NOURISHING, rt::k(K + 108).clone());
    rt::gset(n::G__WHICH_MILK, rt::k(K + 109).clone());
    rt::gset(n::G__a_plant_milk, rt::def(&SIG__a_plant_milk, vec![], self::_a_plant_milk));
    rt::gset(n::G__coffee_or_tea, rt::def(&SIG__coffee_or_tea, vec![], self::_coffee_or_tea));
    rt::gset(n::G__not_a_keeping_question, rt::def(&SIG__not_a_keeping_question, vec![], self::_not_a_keeping_question));
    rt::gset(n::G__wholegrain, rt::def(&SIG__wholegrain, vec![], self::_wholegrain));
    rt::gset(n::G__A_THERMOMETER, rt::pattern(rt::k(K + 110), &V::Int(0))?);
    rt::gset(n::G_not_a_cooking_question, rt::def(&SIG_not_a_cooking_question, vec![], self::not_a_cooking_question));
    rt::gset(n::G__SWEET_DRINKS, rt::k(K + 111).clone());
    rt::gset(n::G__sugary_drink_reply, rt::def(&SIG__sugary_drink_reply, vec![], self::_sugary_drink_reply));
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_ENTRIES, V::list({ let mut i141: Vec<V> = Vec::new();
i141.push(self::entry(&[rt::k(K + 112 /* sugar-in-coke */).clone(), rt::k(K + 113).clone(), rt::k(K + 114).clone(), rt::default(n::G_entry, 3), V::Int(0), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?);
i141.push(self::entry(&[rt::k(K + 115 /* sugar-in-juice */).clone(), rt::k(K + 116).clone(), rt::k(K + 117).clone(), rt::k(K + 118).clone(), V::Int(0), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?);
i141.push(self::entry(&[rt::k(K + 119 /* a-sugary-drink */).clone(), rt::k(K + 120).clone(), rt::g(n::G__sugary_drink_reply), rt::k(K + 121).clone(), V::Int(0), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?);
i141.push(self::entry(&[rt::k(K + 122 /* sparkling-water */).clone(), rt::k(K + 123).clone(), rt::k(K + 124).clone(), rt::k(K + 125).clone(), V::Int(0), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?);
i141.push(self::entry(&[rt::k(K + 126 /* chewing-gum-sweet */).clone(), rt::k(K + 127).clone(), rt::k(K + 128).clone(), rt::k(K + 129).clone(), V::Int(0), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?);
i141.push(self::entry(&[rt::k(K + 130 /* belly-fat */).clone(), rt::k(K + 131).clone(), rt::k(K + 132).clone(), rt::default(n::G_entry, 3), V::Int(0), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?);
i141.push(self::entry(&[rt::k(K + 133 /* sugar-craving */).clone(), rt::k(K + 134).clone(), rt::k(K + 135).clone(), rt::k(K + 136).clone(), V::Int(1), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?);
i141.push(self::entry(&[rt::k(K + 137 /* sugar-swaps */).clone(), rt::k(K + 138).clone(), rt::k(K + 139).clone(), rt::default(n::G_entry, 3), V::Int(0), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::k(K + 140).clone(), V::None])?);
i141.push(self::entry(&[rt::k(K + 141 /* sugar-plain */).clone(), rt::k(K + 142).clone(), rt::k(K + 143).clone(), rt::k(K + 144).clone(), V::Int(0), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?);
i141.push(self::entry(&[rt::k(K + 145 /* snacking-night */).clone(), rt::k(K + 146).clone(), rt::k(K + 147).clone(), rt::k(K + 148).clone(), V::Int(1), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?);
i141.push(self::entry(&[rt::k(K + 149 /* eat-more-veg */).clone(), rt::k(K + 150).clone(), rt::g(n::G__veg_reply), rt::add(rt::k(K + 151), &rt::g_checked(n::G__DISLIKE, "_DISLIKE")?)?, V::Int(0), rt::k(K + 152).clone(), rt::default(n::G_entry, 6), rt::k(K + 153).clone(), V::None])?);
i141.push(self::entry(&[rt::k(K + 154 /* balanced-meal */).clone(), rt::k(K + 155).clone(), rt::k(K + 156).clone(), rt::k(K + 157).clone(), V::Int(1), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?);
i141.push(self::entry(&[rt::k(K + 158 /* eat-better-no-cooking */).clone(), V::tuple(vec![rt::g_checked(n::G__EAT_BETTER, "_EAT_BETTER")?, rt::k(K + 159).clone()]), rt::k(K + 160).clone(), rt::k(K + 161).clone(), V::Int(2), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?);
i141.push(self::entry(&[rt::k(K + 162 /* carbs-are-bad */).clone(), rt::k(K + 163).clone(), rt::k(K + 164).clone(), rt::default(n::G_entry, 3), V::Int(0), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?);
i141.push(self::entry(&[rt::k(K + 165 /* pasta-fattening */).clone(), rt::k(K + 166).clone(), rt::k(K + 167).clone(), rt::default(n::G_entry, 3), V::Int(1), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?);
i141.push(self::entry(&[rt::k(K + 168 /* rice-or-pasta */).clone(), rt::k(K + 169).clone(), rt::k(K + 170).clone(), rt::k(K + 171).clone(), V::Int(1), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), rt::g(n::G__not_a_keeping_question)])?);
i141.push(self::entry(&[rt::k(K + 172 /* brown-rice */).clone(), rt::k(K + 173).clone(), rt::g(n::G__wholegrain), rt::k(K + 174).clone(), V::Int(1), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?);
i141.push(self::entry(&[rt::k(K + 175 /* frozen-and-tinned */).clone(), rt::k(K + 176).clone(), rt::g(n::G__frozen_and_tinned_reply), rt::k(K + 177).clone(), V::Int(2), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?);
i141.push(self::entry(&[rt::k(K + 178 /* eggs-cholesterol */).clone(), rt::k(K + 179).clone(), rt::k(K + 180).clone(), rt::k(K + 181).clone(), V::Int(1), rt::k(K + 182).clone(), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), rt::g(crate::knowledge::lookup::n::G_not_a_count_for_the_box_or_the_dish)])?);
i141.push(self::entry(&[rt::k(K + 183 /* red-meat */).clone(), rt::k(K + 184).clone(), rt::k(K + 185).clone(), rt::k(K + 186).clone(), V::Int(0), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), rt::g(n::G_not_a_cooking_question)])?);
i141.push(self::entry(&[rt::k(K + 187 /* fruit-sugar */).clone(), rt::k(K + 188).clone(), rt::k(K + 189).clone(), rt::default(n::G_entry, 3), V::Int(0), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?);
i141.push(self::entry(&[rt::k(K + 190 /* fried-food */).clone(), rt::k(K + 191).clone(), rt::k(K + 192).clone(), rt::default(n::G_entry, 3), V::Int(0), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?);
i141.push(self::entry(&[rt::k(K + 193 /* food-label */).clone(), rt::k(K + 194).clone(), rt::k(K + 195).clone(), rt::k(K + 196).clone(), V::Int(0), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?);
i141.push(self::entry(&[rt::k(K + 197 /* salt-too-much */).clone(), rt::k(K + 198).clone(), rt::k(K + 199).clone(), rt::default(n::G_entry, 3), V::Int(0), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?);
i141.push(self::entry(&[rt::k(K + 200 /* fibre */).clone(), rt::k(K + 201).clone(), rt::k(K + 202).clone(), rt::default(n::G_entry, 3), V::Int(0), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::k(K + 203).clone(), V::None])?);
i141.push(self::entry(&[rt::k(K + 204 /* more-protein */).clone(), rt::k(K + 205).clone(), rt::k(K + 206).clone(), rt::k(K + 207).clone(), V::Int(0), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?);
i141.push(self::entry(&[rt::k(K + 208 /* more-of-a-nutrient */).clone(), V::tuple(vec![V::tuple({ let mut l142: Vec<V> = Vec::new();
    for x143 in rt::iter(&rt::g_checked(n::G_MORE_OF, "MORE_OF")?)? {
    let u144 = rt::unpack(&x143, 2)?;
    let v_words = u144[0].clone();
    let v__text = u144[1].clone();
    for x145 in rt::iter(&v_words)? {
    let v_word = x145;
    l142.push(v_word.clone());
    }
    }
l142 }), rt::g_checked(n::G__MORE_OF_ASK, "_MORE_OF_ASK")?]), rt::g(n::G__more_of), rt::k(K + 209).clone(), V::Int(1), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?);
i141.push(self::entry(&[rt::k(K + 210 /* low-iron */).clone(), rt::k(K + 211).clone(), rt::g(n::G__low_iron), rt::k(K + 212).clone(), V::Int(1), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?);
i141.push(self::entry(&[rt::k(K + 213 /* vitamins */).clone(), rt::k(K + 214).clone(), rt::k(K + 215).clone(), rt::default(n::G_entry, 3), V::Int(0), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?);
i141.push(self::entry(&[rt::k(K + 216 /* nutrient-a-day */).clone(), rt::k(K + 217).clone(), rt::g(n::G__a_day), rt::k(K + 218).clone(), V::Int(2), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?);
i141.push(self::entry(&[rt::k(K + 219 /* nutrient-role */).clone(), V::tuple(vec![V::tuple({ let mut l146: Vec<V> = Vec::new();
    for x147 in rt::iter(&rt::g_checked(n::G_NUTRIENT_ROLE, "NUTRIENT_ROLE")?)? {
    let u148 = rt::unpack(&x147, 2)?;
    let v_words = u148[0].clone();
    let v__text = u148[1].clone();
    for x149 in rt::iter(&v_words)? {
    let v_word = x149;
    l146.push(v_word.clone());
    }
    }
l146 }), rt::g_checked(n::G__ROLE_ASK, "_ROLE_ASK")?]), rt::g(n::G__nutrient_role), rt::k(K + 220).clone(), V::Int(1), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?);
i141.push(self::entry(&[rt::k(K + 221 /* pregnancy-nutrients */).clone(), V::tuple(vec![rt::g_checked(n::G__PREGNANT, "_PREGNANT")?, rt::k(K + 222).clone()]), rt::g(n::G__pregnancy_vitamins), rt::k(K + 223).clone(), V::Int(2), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::add(&rt::g_checked(n::G__PREGNANT, "_PREGNANT")?, rt::k(K + 224))?, V::None])?);
i141.push(self::entry(&[rt::k(K + 225 /* healthy-weight */).clone(), rt::k(K + 226).clone(), rt::k(K + 227).clone(), rt::add(&rt::g_checked(crate::knowledge::pets::n::G_ANIMAL_NOUNS, "ANIMAL_NOUNS")?, rt::k(K + 228))?, V::Int(1), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?);
i141.push(self::entry(&[rt::k(K + 229 /* count-calories */).clone(), rt::k(K + 230).clone(), rt::k(K + 231).clone(), rt::default(n::G_entry, 3), V::Int(2), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?);
i141.push(self::entry(&[rt::k(K + 232 /* before-or-after-food */).clone(), rt::k(K + 233).clone(), rt::k(K + 234).clone(), rt::k(K + 235).clone(), V::Int(2), rt::k(K + 236).clone(), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), rt::g(n::G_not_a_dose)])?);
i141.push(self::entry(&[rt::k(K + 237 /* emotional-eating */).clone(), rt::k(K + 238).clone(), rt::k(K + 239).clone(), rt::default(n::G_entry, 3), V::Int(0), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?);
i141.push(self::entry(&[rt::k(K + 240 /* food-guilt */).clone(), rt::k(K + 241).clone(), rt::k(K + 242).clone(), rt::k(K + 243).clone(), V::Int(0), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?);
i141.push(self::entry(&[rt::k(K + 244 /* carbs-at-night */).clone(), rt::k(K + 245).clone(), rt::k(K + 246).clone(), rt::default(n::G_entry, 3), V::Int(0), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?);
i141.push(self::entry(&[rt::k(K + 247 /* fasting */).clone(), rt::k(K + 248).clone(), rt::k(K + 249).clone(), rt::k(K + 250).clone(), V::Int(0), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?);
i141.push(self::entry(&[rt::k(K + 251 /* cheese-bad */).clone(), rt::k(K + 252).clone(), rt::k(K + 253).clone(), rt::k(K + 254).clone(), V::Int(0), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?);
i141.push(self::entry(&[rt::k(K + 255 /* spices-are-fine */).clone(), rt::k(K + 256).clone(), rt::k(K + 257).clone(), rt::k(K + 258).clone(), V::Int(0), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?);
i141.push(self::entry(&[rt::k(K + 259 /* tomato-nutrition */).clone(), rt::k(K + 260).clone(), rt::k(K + 261).clone(), rt::k(K + 262).clone(), V::Int(0), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?);
i141.push(self::entry(&[rt::k(K + 263 /* sushi */).clone(), rt::k(K + 264).clone(), rt::k(K + 265).clone(), rt::default(n::G_entry, 3), V::Int(0), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?);
i141.push(self::entry(&[rt::k(K + 266 /* wholemeal-bread */).clone(), rt::k(K + 267).clone(), rt::k(K + 268).clone(), rt::k(K + 269).clone(), V::Int(1), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?);
i141.push(self::entry(&[rt::k(K + 270 /* butter-margarine */).clone(), rt::k(K + 271).clone(), rt::k(K + 272).clone(), rt::default(n::G_entry, 3), V::Int(0), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?);
i141.push(self::entry(&[rt::k(K + 273 /* porridge-vs-cereal */).clone(), rt::k(K + 274).clone(), rt::g(n::G__cereal_verdict), rt::k(K + 275).clone(), V::Int(1), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?);
i141.push(self::entry(&[rt::k(K + 276 /* cereal-portion */).clone(), rt::k(K + 277).clone(), rt::k(K + 278).clone(), rt::k(K + 279).clone(), V::Int(2), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?);
i141.push(self::entry(&[rt::k(K + 280 /* sweeteners */).clone(), rt::k(K + 281).clone(), rt::k(K + 282).clone(), rt::default(n::G_entry, 3), V::Int(1), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?);
i141.push(self::entry(&[rt::k(K + 283 /* honey-vs-sugar */).clone(), rt::k(K + 284).clone(), rt::k(K + 285).clone(), rt::k(K + 286).clone(), V::Int(0), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?);
i141.push(self::entry(&[rt::k(K + 287 /* cooking-oil */).clone(), rt::k(K + 288).clone(), rt::k(K + 289).clone(), rt::k(K + 290).clone(), V::Int(0), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?);
i141.push(self::entry(&[rt::k(K + 291 /* baked-potato */).clone(), rt::k(K + 292).clone(), rt::k(K + 293).clone(), rt::k(K + 294).clone(), V::Int(0), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?);
i141.push(self::entry(&[rt::k(K + 295 /* roast-potato-nutrition */).clone(), rt::k(K + 296).clone(), rt::k(K + 297).clone(), rt::k(K + 298).clone(), V::Int(0), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?);
i141.push(self::entry(&[rt::k(K + 299 /* skip-a-meal */).clone(), rt::k(K + 300).clone(), rt::k(K + 301).clone(), rt::k(K + 302).clone(), V::Int(1), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?);
i141.push(self::entry(&[rt::k(K + 303 /* milk-choice */).clone(), rt::k(K + 304).clone(), rt::g(n::G__a_plant_milk), rt::add(rt::k(K + 305), &rt::g_checked(n::G_DAY_WORDS, "DAY_WORDS")?)?, V::Int(1), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?);
i141.push(self::entry(&[rt::k(K + 306 /* eat-after-run */).clone(), rt::k(K + 307).clone(), rt::k(K + 308).clone(), rt::default(n::G_entry, 3), V::Int(1), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?);
i141.push(self::entry(&[rt::k(K + 309 /* breakfast-important */).clone(), rt::k(K + 310).clone(), rt::k(K + 311).clone(), rt::default(n::G_entry, 3), V::Int(2), rt::k(K + 312).clone(), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?);
i141.push(self::entry(&[rt::k(K + 313 /* coffee-good */).clone(), rt::k(K + 314).clone(), rt::g(n::G__coffee_or_tea), rt::k(K + 315).clone(), V::Int(0), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?);
i141.push(self::entry(&[rt::k(K + 316 /* alcohol-units */).clone(), rt::k(K + 317).clone(), rt::k(K + 318).clone(), rt::k(K + 319).clone(), V::Int(1), rt::k(K + 320).clone(), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), rt::g(crate::knowledge::shopping::n::G_not_a_present)])?);
i141.push(self::entry(&[rt::k(K + 321 /* alcohol-while-breastfeeding */).clone(), rt::k(K + 322).clone(), rt::k(K + 323).clone(), rt::k(K + 324).clone(), V::Int(3), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::k(K + 325).clone(), V::None])?);
i141.push(self::entry(&[rt::k(K + 326 /* food-while-breastfeeding */).clone(), rt::k(K + 327).clone(), rt::k(K + 328).clone(), rt::k(K + 329).clone(), V::Int(2), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::k(K + 330).clone(), V::None])?);
i141.push(self::entry(&[rt::k(K + 331 /* alcohol-in-pregnancy */).clone(), rt::k(K + 332).clone(), rt::k(K + 333).clone(), rt::k(K + 334).clone(), V::Int(0), rt::k(K + 335).clone(), rt::default(n::G_entry, 6), rt::k(K + 336).clone(), V::None])?);
i141.push(self::entry(&[rt::k(K + 337 /* caffeine-before-bed */).clone(), rt::k(K + 338).clone(), rt::k(K + 339).clone(), rt::default(n::G_entry, 3), V::Int(0), rt::k(K + 340).clone(), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?);
i141.push(self::entry(&[rt::k(K + 341 /* water-habit */).clone(), rt::k(K + 342).clone(), rt::k(K + 343).clone(), rt::k(K + 344).clone(), V::Int(0), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::k(K + 345).clone(), V::None])?);
i141.push(self::entry(&[rt::k(K + 346 /* eat-slowly */).clone(), rt::k(K + 347).clone(), rt::k(K + 348).clone(), rt::k(K + 349).clone(), V::Int(0), rt::k(K + 350).clone(), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?);
i141.push(self::entry(&[rt::k(K + 351 /* meal-filling */).clone(), rt::k(K + 352).clone(), rt::k(K + 353).clone(), rt::k(K + 354).clone(), V::Int(2), rt::k(K + 355).clone(), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?);
i141.push(self::entry(&[rt::k(K + 356 /* light-dinner */).clone(), rt::k(K + 357).clone(), rt::k(K + 358).clone(), rt::k(K + 359).clone(), V::Int(0), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?);
i141.push(self::entry(&[rt::k(K + 360 /* weigh-weekly */).clone(), rt::k(K + 361).clone(), rt::k(K + 362).clone(), rt::default(n::G_entry, 3), V::Int(0), rt::k(K + 363).clone(), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?); i141 }));
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G_HEALTH_WORDS, rt::k(K + 364).clone());
    rt::gset(n::G_HEALTH_AVOID, rt::k(K + 365).clone());
    rt::gset(n::G_FOOD_HEALTH, rt::k(K + 366).clone());
    rt::gset(n::G__GOING_OFF, rt::pattern(rt::k(K + 367), &V::Int(0))?);
    rt::gset(n::G__A_STATE_NOT_SPOILAGE, rt::pattern(rt::k(K + 368), &V::Int(0))?);
    rt::gset(n::G__A_VERDICT_ASK, rt::pattern(rt::k(K + 369), &V::Int(0))?);
    rt::gset(n::G__EDIBILITY_ASK, rt::pattern(rt::k(K + 370), &V::Int(0))?);
    rt::gset(n::G__not_a_verdict_on_what_is_going_off, rt::def(&SIG__not_a_verdict_on_what_is_going_off, vec![], self::_not_a_verdict_on_what_is_going_off));
    'l151: for x150 in rt::iter(&rt::g_checked(n::G_FOOD_HEALTH, "FOOD_HEALTH")?)? {
        let w152 = x150;
        let u152 = rt::unpack(&w152, 4)?;
        rt::gset(n::G__food_id, u152[0].clone());
        rt::gset(n::G__food_names, u152[1].clone());
        rt::gset(n::G__food_line, u152[2].clone());
        rt::gset(n::G__food_avoid, u152[3].clone());
        let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[self::entry(&[rt::g_checked(n::G__food_id, "_food_id")?, V::tuple(vec![rt::g_checked(n::G__food_names, "_food_names")?, rt::g_checked(n::G_HEALTH_WORDS, "HEALTH_WORDS")?]), rt::g_checked(n::G__food_line, "_food_line")?, rt::add(&rt::g_checked(n::G_HEALTH_AVOID, "HEALTH_AVOID")?, &rt::g_checked(n::G__food_avoid, "_food_avoid")?)?, V::Int(1), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), rt::g(n::G__not_a_verdict_on_what_is_going_off)])?], &[])?;
    }
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[self::entry(&[rt::k(K + 371 /* tuna-a-week */).clone(), rt::k(K + 372).clone(), rt::k(K + 373).clone(), rt::k(K + 374).clone(), V::Int(2), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[self::entry(&[rt::k(K + 375 /* olive-oil-healthy */).clone(), rt::k(K + 376).clone(), rt::k(K + 377).clone(), rt::add(&rt::g_checked(n::G_HEALTH_AVOID, "HEALTH_AVOID")?, rt::k(K + 378))?, V::Int(1), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[self::entry(&[rt::k(K + 379 /* rice-cakes */).clone(), rt::k(K + 380).clone(), rt::k(K + 381).clone(), rt::k(K + 382).clone(), V::Int(2), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[self::entry(&[rt::k(K + 383 /* unit-of-alcohol */).clone(), rt::k(K + 384).clone(), rt::k(K + 385).clone(), rt::default(n::G_entry, 3), V::Int(0), rt::k(K + 386).clone(), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[self::entry(&[rt::k(K + 387 /* glycaemic-index */).clone(), rt::k(K + 388).clone(), rt::k(K + 389).clone(), rt::default(n::G_entry, 3), V::Int(0), rt::k(K + 390).clone(), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[self::entry(&[rt::k(K + 391 /* ultra-processed-food */).clone(), rt::k(K + 392).clone(), rt::k(K + 393).clone(), rt::default(n::G_entry, 3), V::Int(0), rt::k(K + 394).clone(), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[self::entry(&[rt::k(K + 395 /* food-miles */).clone(), rt::k(K + 396).clone(), rt::k(K + 397).clone(), rt::default(n::G_entry, 3), V::Int(0), rt::k(K + 398).clone(), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?], &[])?;
    rt::gset(n::G__NAMED_TAKEAWAY, rt::pattern(rt::k(K + 399 /* \\b(?:takeaway|takeaways|take out|takeout|fast food)\\b */), &V::Int(0))?);
    rt::gset(n::G__not_a_named_takeaway, rt::def(&SIG__not_a_named_takeaway, vec![], self::_not_a_named_takeaway));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[self::entry(&[rt::k(K + 400 /* junk-food */).clone(), rt::k(K + 401).clone(), rt::k(K + 402).clone(), rt::k(K + 403).clone(), V::Int(1), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), rt::g(n::G__not_a_named_takeaway)])?], &[])?;
    Ok(())
}

fn init_3() -> R<()> {
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[self::entry(&[rt::k(K + 404 /* breaking-a-fast */).clone(), rt::k(K + 405).clone(), rt::k(K + 406).clone(), rt::k(K + 407).clone(), V::Int(1), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), rt::default(n::G_entry, 7), V::None])?], &[])?;
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    init_2()?;
    init_3()?;
    Ok(())
}
