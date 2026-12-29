//! Generated from `bot/knowledge/still_ok.py` by tools/py2rs.py.
//!
//! Gone off: "is this still ok to eat", about the thing in your hand.
//!
//! The one food question where guessing is worst, and one people ask every week: a pack of chicken
//! two days past its date, mince that smells a bit, a bit of blue on the cheddar. `cooking.py`
//! answers what to do with a food and its `KEEPS` table answers how long it keeps; neither answers
//! "is this one still all right", which wants the test and the verdict.
//!
//! The entries here are data, not a new mechanism: keys, `avoid`, `ask` and the shared food words
//! come from `bot.knowledge.lookup` and `bot.knowledge.cooking`, so there is one matcher and one set
//! of food words in the bot.
//!
//! Three gates keep a row off the lines that belong to somebody else, and every one of them is a
//! wrong answer rather than a dull one if it is missing:
//!
//! - `DIET_WORDS` - "is cheese bad for you", "is it ok to eat 2 eggs a day": a spoilage test there
//!   reads as a diet answer, and the diet answer already exists.
//! - `RAW_WORDS` - "is it safe to eat raw pork" asks how to cook it. A spoilage test reads as
//!   permission to eat it raw, which is the worst possible reply.
//! - keeping and cooking words - "how long does mince keep", "is it ok to reheat chicken": those
//!   have their own answers, and a yes-or-no test given instead loses the number they asked for.
//!
//! A line that is not one of these questions passes, so the row fires only when the line names the
//! food *and* asks the spoilage question with one of `OFF_ASKS`.
//!
//! Eggs and cheese are not here: main already tests a suspect egg in a glass of water and already
//! says to cut the mould off hard cheese, so those lines have their answer. Only the five foods
//! that get a hedge or a nutrition speech are in this table.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 268;
const K: u32 = 48076;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 21520;
    pub const G_PET_LINE_WORDS: u32 = 21521;
    pub const G_PACK_DATE: u32 = 21522;
    pub const G_entry: u32 = 21523;
    pub const G_ANSWERS: u32 = 21524;
    pub const G__RAW_VEG_GROUPS: u32 = 21525;
    pub const G__RAW_VEG_PLURAL_S: u32 = 21526;
    pub const G__RAW_VEGETABLE_NAMES: u32 = 21527;
    pub const G__RAW_VEG_ONE: u32 = 21528;
    pub const G__RAW_VEGETABLE_NOT: u32 = 21529;
    pub const G__raw_vegetable: u32 = 21530;
    pub const G_OFF_ASKS: u32 = 21531;
    pub const G_OFF_THE_THING: u32 = 21532;
    pub const G_OFF_WORDS: u32 = 21533;
    pub const G_SPOILAGE_BIAS: u32 = 21534;
    pub const G_EXTRA_FOODS: u32 = 21535;
    pub const G__names_no_food: u32 = 21536;
    pub const G_DIET_WORDS: u32 = 21537;
    pub const G_RAW_WORDS: u32 = 21538;
    pub const G_UNDERCOOKED_PINK: u32 = 21539;
    pub const G__NOT_THIS: u32 = 21540;
    pub const G_UNRIPE_WORDS: u32 = 21541;
    pub const G_UNRIPE_NOT: u32 = 21542;
    pub const G_POISONING_WORDS: u32 = 21543;
    pub const G_POISONING_NOT: u32 = 21544;
    pub const G_MINCE_WORDS: u32 = 21545;
    pub const G_MINCE_KEEPING_WORDS: u32 = 21546;
    pub const G__A_FAULT_IN_THE_DISH: u32 = 21547;
    pub const G__not_a_fault_in_the_dish: u32 = 21548;
    pub const G_MINCE_VERDICT_WORDS: u32 = 21549;
    pub const G__mince_keeping_is_its_own_row: u32 = 21550;
    pub const G__KEEPING_IN_THE_LINE: u32 = 21551;
    pub const G__PAST_KEEPING: u32 = 21552;
    pub const G__COOKING_ASK: u32 = 21553;
    pub const G__not_a_recipe_now: u32 = 21554;
    pub const G__COUNT_WORDS: u32 = 21555;
    pub const G__DAYS_AGO: u32 = 21556;
    pub const G__DAYS_SAID: u32 = 21557;
    pub const G__how_many_days_ago: u32 = 21558;
    pub const G__ENDS_ON_AN_ASK: u32 = 21559;
    pub const G__VERDICT_ASKS: u32 = 21560;
    pub const G__the_verdict_on_the_days: u32 = 21561;
    pub const G__LEFTOVERS_RULE: u32 = 21562;
    pub const G__the_leftovers_answer: u32 = 21563;
    pub const G__MONEY_IN_THE_LINE: u32 = 21564;
    pub const G__not_about_money: u32 = 21565;
    pub const G_ENTRIES: u32 = 21566;
    pub const G__ROOM_ODOUR: u32 = 21567;
    pub const G__item: u32 = 21568;
    pub const G__SHELLFISH: u32 = 21569;
    pub const G__R_MONTHS: u32 = 21570;
    pub const G__LEAFY_GREENS: u32 = 21571;
    pub const G__LEAFY_SIGNS: u32 = 21572;
    pub const G__LEAFY_SHOWS: u32 = 21573;
    pub const G__the_leaf_shows_a_colour: u32 = 21574;
    pub const G__CABBAGES: u32 = 21575;
    pub const G__CABBAGE_SIGNS: u32 = 21576;
}


/// The verdict for the vegetable the line names, in the group it belongs to.
///
/// A raw vegetable question is answered by which vegetable it is, not by which way it was asked:
/// "can i eat raw potato" and "raw broccoli" are the same shape and want opposite answers, so the
/// reply is chosen from the table above and only the name comes from the line.
pub fn _raw_vegetable(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_understood = V::Undef;
    let mut v_text = V::Undef;
    let mut v_name = V::Undef;
    let mut v__ = V::Undef;
    let mut v_template = V::Undef;
    let mut v_plural = V::Undef;
    v_understood = if rt::isa(&v_reading, &[B::dict]) { v_reading.clone() } else { V::dict(rt::Dict::default()) };
    v_text = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::method(&rt::str(&{ let o2 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o2) { o2 } else { rt::k(K + 1 /*  */).clone() } }), "replace", &[rt::k(K + 3 /* 's */).clone(), rt::k(K + 0 /*   */).clone()], &[])?)?, rt::k(K + 0 /*   */))?;
    'l4: for x3 in rt::iter(&rt::g(n::G__RAW_VEGETABLE_NAMES))? {
        v_name = x3;
        if !rt::contains(&v_text, &rt::rem(rt::k(K + 4 /*  %s  */), &v_name)?)? {
            continue 'l4;
        }
        let w5 = rt::index(&rt::g(n::G__RAW_VEG_ONE), &v_name)?;
        let u5 = rt::unpack(&w5, 2)?;
        v__ = u5[0].clone();
        v_template = u5[1].clone();
        v_plural = { let o6 = rt::method(&v_name, "endswith", &[rt::k(K + 5 /* s */).clone()], &[])?; if !rt::truthy(&o6) { o6 } else { V::Bool(!rt::contains(&rt::g(n::G__RAW_VEG_PLURAL_S), &v_name)?) } };
        return Ok(rt::rem(&v_template, &{ let mut d7 = rt::Dict::default();
rt::dict_put(&mut d7, rt::k(K + 6 /* one */).clone(), v_name.clone())?;
rt::dict_put(&mut d7, rt::k(K + 7 /* Cap */).clone(), rt::add(&rt::method(&rt::slice(&v_name, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_name, &V::Int(1), &V::None, &V::None)?)?)?;
rt::dict_put(&mut d7, rt::k(K + 8 /* them */).clone(), if rt::truthy(&v_plural) { rt::k(K + 8 /* them */).clone() } else { rt::k(K + 9 /* it */).clone() })?;
rt::dict_put(&mut d7, rt::k(K + 10 /* they */).clone(), if rt::truthy(&v_plural) { rt::k(K + 10 /* they */).clone() } else { rt::k(K + 9 /* it */).clone() })?;
rt::dict_put(&mut d7, rt::k(K + 11 /* are */).clone(), if rt::truthy(&v_plural) { rt::k(K + 11 /* are */).clone() } else { rt::k(K + 12 /* is */).clone() })?;
V::dict(d7) })?);
    }
    return Ok(V::None);
}
static SIG__raw_vegetable: rt::Sig = rt::Sig { name: "_raw_vegetable", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// True when the line names no food, so the unnamed spoilage row is the one to answer.
///
/// "smells off can i still cook it" has nothing to look up, so the questions below are the whole
/// question. "my milk smells a bit off, should i still use it" names the milk, and the milk card
/// says more about it than any general rule can; without this test the general row took that
/// line and gave back a rule about rice and hard cheese.
///
/// The pantry table is read here rather than imported at the top of the file, because it is
/// built from this module's own tables and the import would go round in a circle.
pub fn _names_no_food(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_text = V::Undef;
    let mut v_known = V::Undef;
    let _ = rt::import_from(crate::knowledge::ID, "meals")?;
    v_understood = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_words = V::set({ let mut t9 = rt::Set::default();
    for x10 in rt::iter(&{ let o11 = rt::get(&v_understood, rt::k(K + 14 /* words */))?; if rt::truthy(&o11) { o11 } else { rt::k(K + 13).clone() } })? {
    let v_word = x10;
    let y9 = rt::lower(&rt::str(&v_word))?;
    rt::set_put(&mut t9, y9)?;
    }
t9 });
    v_text = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&rt::str(&{ let o12 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o12) { o12 } else { rt::k(K + 1 /*  */).clone() } }))?)?, rt::k(K + 0 /*   */))?;
    v_known = rt::bit_or(&rt::bit_or(&rt::g(crate::knowledge::meals::n::G_IN_A_DISH), &rt::b(B::set, &[rt::g(crate::knowledge::meals::n::G_INGREDIENTS)], &[])?)?, &rt::b(B::set, &[rt::g(n::G_EXTRA_FOODS)], &[])?)?;
    if { let mut r13 = false;
    'g13: for x14 in rt::iter(&v_words)? {
    let v_word = x14;
    if rt::contains(&v_known, &v_word)? { r13 = true; break 'g13; }
    }
r13 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!{ let mut r15 = false;
    'g15: for x16 in rt::iter(&v_known)? {
    let v_name = x16;
    if (rt::contains(&v_known, &v_name)? && rt::contains(&v_text, &rt::rem(rt::k(K + 4 /*  %s  */), &v_name)?)?) { r15 = true; break 'g15; }
    }
r15 }));
}
static SIG__names_no_food: rt::Sig = rt::Sig { name: "_names_no_food", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the line is a fault in the food, which the fix cards answer.
pub fn _not_a_fault_in_the_dish(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o17 = rt::get(&{ let o19 = v_understood.clone(); if rt::truthy(&o19) { o19 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o17) { o17 } else { rt::k(K + 1 /*  */).clone() } }))?;
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__A_FAULT_IN_THE_DISH), "search", &[v_said.clone()], &[])?)));
}
static SIG__not_a_fault_in_the_dish: rt::Sig = rt::Sig { name: "_not_a_fault_in_the_dish", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the line is a keeping question about mince, which has a row of its own.
pub fn _mince_keeping_is_its_own_row(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o26 = rt::get(&{ let o28 = v_understood.clone(); if rt::truthy(&o28) { o28 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 15 /* text */))?; if rt::truthy(&o26) { o26 } else { { let o23 = rt::get(&{ let o25 = v_understood.clone(); if rt::truthy(&o25) { o25 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o23) { o23 } else { rt::method(rt::k(K + 0 /*   */), "join", &[{ let o20 = rt::get(&{ let o22 = v_understood.clone(); if rt::truthy(&o22) { o22 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 14 /* words */))?; if rt::truthy(&o20) { o20 } else { rt::k(K + 13).clone() } }], &[])? } } } }))?;
    v_said = rt::rem(rt::k(K + 4 /*  %s  */), &rt::strip(&rt::b(B::re_sub, &[rt::k(K + 16 /* [^a-z0-9']+ */).clone(), rt::k(K + 0 /*   */).clone(), v_said.clone()], &[])?)?)?;
    if !{ let mut r29 = false;
    'g29: for x30 in rt::iter(&rt::g(n::G_MINCE_WORDS))? {
    let v_word = x30;
    if rt::contains(&v_said, &rt::rem(rt::k(K + 4 /*  %s  */), &v_word)?)? { r29 = true; break 'g29; }
    }
r29 } {
        return Ok(V::Bool(true));
    }
    if { let mut r31 = false;
    'g31: for x32 in rt::iter(&rt::g(n::G_MINCE_VERDICT_WORDS))? {
    let v_word = x32;
    if rt::contains(&v_said, &rt::rem(rt::k(K + 4 /*  %s  */), &v_word)?)? { r31 = true; break 'g31; }
    }
r31 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!{ let mut r33 = false;
    'g33: for x34 in rt::iter(&rt::g(n::G_MINCE_KEEPING_WORDS))? {
    let v_word = x34;
    if rt::contains(&v_said, &rt::rem(rt::k(K + 4 /*  %s  */), &v_word)?)? { r33 = true; break 'g33; }
    }
r33 }));
}
static SIG__mince_keeping_is_its_own_row: rt::Sig = rt::Sig { name: "_mince_keeping_is_its_own_row", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False for "what can i make with the leftover curry", true for "is the curry still ok".
pub fn _not_a_recipe_now(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o35 = rt::get(&{ let o37 = v_understood.clone(); if rt::truthy(&o37) { o37 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o35) { o35 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if { let mut r38 = false;
    'g38: for x39 in rt::iter(&rt::g(n::G__COOKING_ASK))? {
    let v_word = x39;
    if rt::contains(&v_text, &v_word)? { r38 = true; break 'g38; }
    }
r38 } {
        return Ok(V::Bool(false));
    }
    if { let mut r40 = false;
    'g40: for x41 in rt::iter(&rt::g(n::G__KEEPING_IN_THE_LINE))? {
    let v_word = x41;
    if rt::contains(&v_text, &v_word)? { r40 = true; break 'g40; }
    }
r40 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r42 = false;
    'g42: for x43 in rt::iter(&rt::g(n::G__PAST_KEEPING))? {
    let v_word = x43;
    if rt::contains(&v_text, &v_word)? { r42 = true; break 'g42; }
    }
r42 }));
}
static SIG__not_a_recipe_now: rt::Sig = rt::Sig { name: "_not_a_recipe_now", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The day count the line gives for the dish, or None when the line gives none.
pub fn _how_many_days_ago(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_said = V::Undef;
    let mut v_number = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_days = V::Undef;
    v_match = rt::method(&rt::g(n::G__DAYS_AGO), "search", &[v_text.clone()], &[])?;
    if rt::truthy(&v_match) {
        v_said = 'n44: {         for x45 in rt::iter(&rt::method(&v_match, "groups", &[], &[])?)? {
        let v_part = x45;
        if !rt::truthy(&v_part) { continue; }
        break 'n44 v_part.clone();
        }
rt::exhausted()? };
        v_number = rt::get(&rt::g(n::G__COUNT_WORDS), &rt::lower(&v_said)?)?;
        return Ok(if rt::is_none(&v_number) { rt::b(B::int, &[v_said.clone()], &[])? } else { v_number.clone() });
    }
    'l47: for x46 in rt::iter(&rt::g(n::G__DAYS_SAID))? {
        let w48 = x46;
        let u48 = rt::unpack(&w48, 2)?;
        v_phrase = u48[0].clone();
        v_days = u48[1].clone();
        if rt::contains(&v_text, &v_phrase)? {
            return Ok(v_days.clone());
        }
    }
    return Ok(V::None);
}
static SIG__how_many_days_ago: rt::Sig = rt::Sig { name: "_how_many_days_ago", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _the_verdict_on_the_days(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_days = a[0].clone();
    if rt::is_none(&v_days) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if rt::le(&v_days, &V::Int(0))? {
        return Ok(rt::k(K + 17 /* Yes - it is from today or last night, so it is fine. */).clone());
    }
    if rt::eq(&v_days, &V::Int(1)) {
        return Ok(rt::k(K + 18 /* Yes - a day in the fridge is nothing, so it is fine. */).clone());
    }
    if rt::le(&v_days, &V::Int(3))? {
        return Ok(rt::rem(rt::k(K + 19), &v_days)?);
    }
    if rt::eq(&v_days, &V::Int(4)) {
        return Ok(rt::k(K + 20).clone());
    }
    return Ok(rt::rem(rt::k(K + 21), &v_days)?);
}
static SIG__the_verdict_on_the_days: rt::Sig = rt::Sig { name: "_the_verdict_on_the_days", params: &["days"], positional: 1, vararg: false, kwarg: false };

/// The keeping rule, opened by the verdict on the days this line gives.
///
/// A verdict is an answer to a question, so it is only given to one: "i made a curry last night"
/// is news about the pot rather than a question about it, and a "Yes - a day in the fridge is
/// nothing" in front of the rule would be answering something nobody asked.
pub fn _the_leftovers_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_verdict = V::Undef;
    let _ = rt::import_from(crate::knowledge::lookup::ID, "the_line")?;
    v_reading = if rt::isa(&v_reading, &[B::dict]) { v_reading.clone() } else { V::dict(rt::Dict::default()) };
    v_said = rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o50 = rt::get(&v_reading, rt::k(K + 2 /* clean */))?; if rt::truthy(&o50) { o50 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    v_asked = V::Bool(({ let mut r51 = false;
    'g51: for x52 in rt::iter(&rt::g(n::G__VERDICT_ASKS))? {
    let v_word = x52;
    if rt::contains(&v_said, &v_word)? { r51 = true; break 'g51; }
    }
r51 } || rt::contains(&rt::str(&{ let o53 = rt::get(&v_reading, rt::k(K + 15 /* text */))?; if rt::truthy(&o53) { o53 } else { rt::k(K + 1 /*  */).clone() } }), rt::k(K + 22 /* ? */))? || rt::truthy(&rt::method(&rt::g(n::G__ENDS_ON_AN_ASK), "search", &[v_said.clone()], &[])?)));
    if !rt::truthy(&v_asked) {
        return Ok(rt::g(n::G__LEFTOVERS_RULE));
    }
    v_verdict = self::_the_verdict_on_the_days(&[self::_how_many_days_ago(&[crate::knowledge::lookup::the_line(&[v_reading.clone()])?])?])?;
    if !rt::truthy(&v_verdict) {
        return Ok(rt::g(n::G__LEFTOVERS_RULE));
    }
    if rt::truthy(&rt::method(&v_verdict, "startswith", &[rt::k(K + 23 /* No */).clone()], &[])?) {
        return Ok(rt::add(&v_verdict, rt::k(K + 24))?);
    }
    return Ok(rt::add(&rt::add(&v_verdict, rt::k(K + 0 /*   */))?, &rt::g(n::G__LEFTOVERS_RULE))?);
}
static SIG__the_leftovers_answer: rt::Sig = rt::Sig { name: "_the_leftovers_answer", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// Whether the sum in the line is something to keep rather than something to eat.
pub fn _not_about_money(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_said = rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l54: Vec<V> = Vec::new();
    for x55 in { let mut l56: Vec<V> = Vec::new();
    for x57 in rt::iter(rt::k(K + 25))? {
    let v_key = x57;
    l56.push(rt::get(&v_understood, &v_key)?);
    }
l56 }.into_iter() {
    let v_value = x55;
    if !rt::isa(&v_value, &[B::str]) { continue; }
    l54.push(rt::str(&v_value));
    }
l54 })?)?;
    return Ok(V::Bool(rt::is_none(&rt::method(&rt::g(n::G__MONEY_IN_THE_LINE), "search", &[v_said.clone()], &[])?)));
}
static SIG__not_about_money: rt::Sig = rt::Sig { name: "_not_about_money", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The line names a colour, a slime or a smell on the leaf, not just that it went limp.
pub fn _the_leaf_shows_a_colour(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__LEAFY_SHOWS), "search", &[{ let o59 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o59) { o59 } else { { let o58 = rt::get(&v_understood, rt::k(K + 15 /* text */))?; if rt::truthy(&o58) { o58 } else { rt::k(K + 1 /*  */).clone() } } } }], &[])?)));
}
static SIG__the_leaf_shows_a_colour: rt::Sig = rt::Sig { name: "_the_leaf_shows_a_colour", params: &["understood"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_PET_LINE_WORDS, rt::import_from(crate::knowledge::cooking::ID, "PET_LINE_WORDS")?);
    rt::gset(n::G_PACK_DATE, rt::import_from(crate::knowledge::lookup::ID, "PACK_DATE")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 26).clone());
    rt::gset(n::G__RAW_VEG_GROUPS, rt::k(K + 27).clone());
    rt::gset(n::G__RAW_VEG_PLURAL_S, rt::b(B::frozenset, &[rt::k(K + 28).clone()], &[])?);
    rt::gset(n::G__RAW_VEGETABLE_NAMES, rt::b(B::tuple, &[rt::b(B::sorted, &[rt::generator({ let mut l60: Vec<V> = Vec::new();
    for x61 in rt::iter(&rt::g_checked(n::G__RAW_VEG_GROUPS, "_RAW_VEG_GROUPS")?)? {
    let u62 = rt::unpack(&x61, 3)?;
    let v__ = u62[0].clone();
    let v_names = u62[1].clone();
    let v__ = u62[2].clone();
    for x63 in rt::iter(&v_names)? {
    let v_name = x63;
    l60.push(v_name.clone());
    }
    }
l60 })], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?);
    rt::gset(n::G__RAW_VEG_ONE, rt::b(B::dict, &[rt::generator({ let mut l64: Vec<V> = Vec::new();
    for x65 in rt::iter(&rt::g_checked(n::G__RAW_VEG_GROUPS, "_RAW_VEG_GROUPS")?)? {
    let u66 = rt::unpack(&x65, 3)?;
    let v_group = u66[0].clone();
    let v_names = u66[1].clone();
    let v_text = u66[2].clone();
    for x67 in rt::iter(&v_names)? {
    let v_name = x67;
    l64.push(V::tuple(vec![v_name.clone(), V::tuple(vec![v_group.clone(), v_text.clone()])]));
    }
    }
l64 })], &[])?);
    rt::gset(n::G__RAW_VEGETABLE_NOT, rt::k(K + 29).clone());
    rt::gset(n::G__raw_vegetable, rt::def(&SIG__raw_vegetable, vec![V::Undef, V::None], self::_raw_vegetable));
    rt::gset(n::G_OFF_ASKS, rt::k(K + 30).clone());
    rt::gset(n::G_OFF_THE_THING, rt::k(K + 31).clone());
    rt::gset(n::G_OFF_WORDS, rt::add(&rt::g_checked(n::G_PACK_DATE, "PACK_DATE")?, rt::k(K + 32))?);
    rt::gset(n::G_SPOILAGE_BIAS, V::Int(3));
    rt::gset(n::G_EXTRA_FOODS, rt::k(K + 33).clone());
    rt::gset(n::G__names_no_food, rt::def(&SIG__names_no_food, vec![], self::_names_no_food));
    rt::gset(n::G_DIET_WORDS, rt::k(K + 34).clone());
    rt::gset(n::G_RAW_WORDS, rt::k(K + 35).clone());
    rt::gset(n::G_UNDERCOOKED_PINK, rt::add(&rt::g_checked(n::G_RAW_WORDS, "RAW_WORDS")?, rt::k(K + 36))?);
    rt::gset(n::G__NOT_THIS, rt::k(K + 37).clone());
    rt::gset(n::G_UNRIPE_WORDS, rt::k(K + 38).clone());
    rt::gset(n::G_UNRIPE_NOT, rt::k(K + 39).clone());
    rt::gset(n::G_POISONING_WORDS, rt::k(K + 40).clone());
    rt::gset(n::G_POISONING_NOT, rt::k(K + 41).clone());
    rt::gset(n::G_MINCE_WORDS, rt::k(K + 42).clone());
    rt::gset(n::G_MINCE_KEEPING_WORDS, rt::k(K + 43).clone());
    rt::gset(n::G__A_FAULT_IN_THE_DISH, rt::pattern(rt::k(K + 44), &V::Int(0))?);
    rt::gset(n::G__not_a_fault_in_the_dish, rt::def(&SIG__not_a_fault_in_the_dish, vec![], self::_not_a_fault_in_the_dish));
    rt::gset(n::G_MINCE_VERDICT_WORDS, rt::k(K + 45).clone());
    rt::gset(n::G__mince_keeping_is_its_own_row, rt::def(&SIG__mince_keeping_is_its_own_row, vec![], self::_mince_keeping_is_its_own_row));
    rt::gset(n::G__KEEPING_IN_THE_LINE, rt::k(K + 46).clone());
    rt::gset(n::G__PAST_KEEPING, rt::k(K + 47).clone());
    rt::gset(n::G__COOKING_ASK, rt::k(K + 48).clone());
    rt::gset(n::G__not_a_recipe_now, rt::def(&SIG__not_a_recipe_now, vec![], self::_not_a_recipe_now));
    rt::gset(n::G__COUNT_WORDS, rt::k(K + 49).clone());
    rt::gset(n::G__DAYS_AGO, rt::pattern(rt::k(K + 50), &V::Int(2))?);
    rt::gset(n::G__DAYS_SAID, rt::k(K + 51).clone());
    rt::gset(n::G__how_many_days_ago, rt::def(&SIG__how_many_days_ago, vec![], self::_how_many_days_ago));
    rt::gset(n::G__ENDS_ON_AN_ASK, rt::pattern(rt::k(K + 52 /* \\b(?:ok|okay|alright|all right|safe|edible)\\s*[.!]*$ */), &V::Int(2))?);
    rt::gset(n::G__VERDICT_ASKS, rt::k(K + 53).clone());
    rt::gset(n::G__the_verdict_on_the_days, rt::def(&SIG__the_verdict_on_the_days, vec![], self::_the_verdict_on_the_days));
    rt::gset(n::G__LEFTOVERS_RULE, rt::k(K + 54).clone());
    rt::gset(n::G__the_leftovers_answer, rt::def(&SIG__the_leftovers_answer, vec![], self::_the_leftovers_answer));
    rt::gset(n::G__MONEY_IN_THE_LINE, rt::pattern(rt::k(K + 55), &V::Int(0))?);
    rt::gset(n::G__not_about_money, rt::def(&SIG__not_about_money, vec![], self::_not_about_money));
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_ENTRIES, V::tuple(vec![crate::knowledge::lookup::entry(&[rt::k(K + 56 /* chicken-food-poisoning */).clone(), V::tuple(vec![rt::k(K + 57).clone(), rt::g_checked(n::G_POISONING_WORDS, "POISONING_WORDS")?]), rt::k(K + 58).clone(), rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_POISONING_NOT, "POISONING_NOT")?, &rt::g_checked(n::G_DIET_WORDS, "DIET_WORDS")?)?, &rt::g_checked(n::G__NOT_THIS, "_NOT_THIS")?)?, &rt::g_checked(n::G_OFF_THE_THING, "OFF_THE_THING")?)?, &rt::g_checked(n::G_RAW_WORDS, "RAW_WORDS")?)?, rt::k(K + 59))?, V::Int(6), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 60 /* plant-leaves-poisonous */).clone(), rt::k(K + 61).clone(), rt::k(K + 62).clone(), rt::k(K + 63).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 64 /* still-chicken */).clone(), V::tuple(vec![rt::k(K + 65 /* chicken */).clone(), rt::g_checked(n::G_OFF_WORDS, "OFF_WORDS")?]), rt::k(K + 66).clone(), rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_DIET_WORDS, "DIET_WORDS")?, &rt::g_checked(n::G_UNDERCOOKED_PINK, "UNDERCOOKED_PINK")?)?, &rt::g_checked(n::G__NOT_THIS, "_NOT_THIS")?)?, &rt::g_checked(n::G_PET_LINE_WORDS, "PET_LINE_WORDS")?)?, &rt::g_checked(n::G_OFF_THE_THING, "OFF_THE_THING")?)?, rt::g_checked(n::G_SPOILAGE_BIAS, "SPOILAGE_BIAS")?, rt::g_checked(n::G_OFF_ASKS, "OFF_ASKS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 67 /* still-meat */).clone(), V::tuple(vec![rt::k(K + 68).clone(), rt::g_checked(n::G_OFF_WORDS, "OFF_WORDS")?]), rt::k(K + 69).clone(), rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_DIET_WORDS, "DIET_WORDS")?, &rt::g_checked(n::G_UNDERCOOKED_PINK, "UNDERCOOKED_PINK")?)?, &rt::g_checked(n::G__NOT_THIS, "_NOT_THIS")?)?, &rt::g_checked(n::G_PET_LINE_WORDS, "PET_LINE_WORDS")?)?, &rt::g_checked(n::G_OFF_THE_THING, "OFF_THE_THING")?)?, rt::g_checked(n::G_SPOILAGE_BIAS, "SPOILAGE_BIAS")?, rt::g_checked(n::G_OFF_ASKS, "OFF_ASKS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__mince_keeping_is_its_own_row), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 70 /* still-fish */).clone(), V::tuple(vec![rt::k(K + 71).clone(), rt::g_checked(n::G_OFF_WORDS, "OFF_WORDS")?]), rt::k(K + 72).clone(), rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_DIET_WORDS, "DIET_WORDS")?, &rt::g_checked(n::G_RAW_WORDS, "RAW_WORDS")?)?, &rt::g_checked(n::G__NOT_THIS, "_NOT_THIS")?)?, &rt::g_checked(n::G_PET_LINE_WORDS, "PET_LINE_WORDS")?)?, &rt::g_checked(n::G_OFF_THE_THING, "OFF_THE_THING")?)?, rt::k(K + 73))?, rt::add(&rt::g_checked(n::G_SPOILAGE_BIAS, "SPOILAGE_BIAS")?, &V::Int(1))?, rt::g_checked(n::G_OFF_ASKS, "OFF_ASKS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 74 /* still-ham */).clone(), V::tuple(vec![rt::k(K + 75).clone(), rt::g_checked(n::G_OFF_WORDS, "OFF_WORDS")?]), rt::k(K + 76).clone(), rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_DIET_WORDS, "DIET_WORDS")?, &rt::g_checked(n::G_RAW_WORDS, "RAW_WORDS")?)?, &rt::g_checked(n::G__NOT_THIS, "_NOT_THIS")?)?, &rt::g_checked(n::G_PET_LINE_WORDS, "PET_LINE_WORDS")?)?, &rt::g_checked(n::G_OFF_THE_THING, "OFF_THE_THING")?)?, rt::g_checked(n::G_SPOILAGE_BIAS, "SPOILAGE_BIAS")?, rt::g_checked(n::G_OFF_ASKS, "OFF_ASKS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 77 /* still-yogurt */).clone(), V::tuple(vec![rt::k(K + 78).clone(), rt::g_checked(n::G_OFF_WORDS, "OFF_WORDS")?]), rt::k(K + 79).clone(), rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_DIET_WORDS, "DIET_WORDS")?, &rt::g_checked(n::G__NOT_THIS, "_NOT_THIS")?)?, &rt::g_checked(n::G_PET_LINE_WORDS, "PET_LINE_WORDS")?)?, &rt::g_checked(n::G_OFF_THE_THING, "OFF_THE_THING")?)?, rt::k(K + 80))?, rt::g_checked(n::G_SPOILAGE_BIAS, "SPOILAGE_BIAS")?, rt::g_checked(n::G_OFF_ASKS, "OFF_ASKS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 81 /* still-date-rule */).clone(), rt::k(K + 82).clone(), rt::k(K + 83).clone(), rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_DIET_WORDS, "DIET_WORDS")?, &rt::g_checked(n::G__NOT_THIS, "_NOT_THIS")?)?, &rt::g_checked(n::G_PET_LINE_WORDS, "PET_LINE_WORDS")?)?, &rt::g_checked(n::G_OFF_THE_THING, "OFF_THE_THING")?)?, rt::k(K + 84))?, V::Int(-3), rt::g_checked(n::G_OFF_ASKS, "OFF_ASKS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 85 /* still-unnamed */).clone(), rt::k(K + 86).clone(), rt::k(K + 87).clone(), rt::add(rt::k(K + 88), &rt::g_checked(n::G_PET_LINE_WORDS, "PET_LINE_WORDS")?)?, V::Int(2), rt::g_checked(n::G_OFF_ASKS, "OFF_ASKS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__names_no_food), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 89 /* still-unripe */).clone(), V::tuple(vec![rt::g_checked(n::G_UNRIPE_WORDS, "UNRIPE_WORDS")?, rt::add(&rt::g_checked(n::G_OFF_WORDS, "OFF_WORDS")?, rt::k(K + 90))?]), rt::k(K + 91).clone(), rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_DIET_WORDS, "DIET_WORDS")?, &rt::g_checked(n::G__NOT_THIS, "_NOT_THIS")?)?, &rt::g_checked(n::G_PET_LINE_WORDS, "PET_LINE_WORDS")?)?, &rt::g_checked(n::G_OFF_THE_THING, "OFF_THE_THING")?)?, &rt::g_checked(n::G_UNRIPE_NOT, "UNRIPE_NOT")?)?, V::Int(3), rt::add(&rt::g_checked(n::G_OFF_ASKS, "OFF_ASKS")?, rt::k(K + 92))?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 93 /* raw-vegetable */).clone(), V::tuple(vec![rt::b(B::tuple, &[rt::g_checked(n::G__RAW_VEGETABLE_NAMES, "_RAW_VEGETABLE_NAMES")?], &[])?, rt::k(K + 94).clone()]), rt::g(n::G__raw_vegetable), rt::g_checked(n::G__RAW_VEGETABLE_NOT, "_RAW_VEGETABLE_NOT")?, V::Int(4), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 95 /* eggs-food-poisoning */).clone(), V::tuple(vec![rt::k(K + 96).clone(), rt::g_checked(n::G_POISONING_WORDS, "POISONING_WORDS")?]), rt::k(K + 97).clone(), rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_POISONING_NOT, "POISONING_NOT")?, &rt::g_checked(n::G_DIET_WORDS, "DIET_WORDS")?)?, &rt::g_checked(n::G__NOT_THIS, "_NOT_THIS")?)?, &rt::g_checked(n::G_OFF_THE_THING, "OFF_THE_THING")?)?, &rt::g_checked(n::G_RAW_WORDS, "RAW_WORDS")?)?, rt::k(K + 98))?, V::Int(4), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 99 /* rice-food-poisoning */).clone(), V::tuple(vec![rt::k(K + 100).clone(), rt::g_checked(n::G_POISONING_WORDS, "POISONING_WORDS")?]), rt::k(K + 101).clone(), rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&V::tuple({ let mut l68: Vec<V> = Vec::new();
    for x69 in rt::iter(&rt::g_checked(n::G_POISONING_NOT, "POISONING_NOT")?)? {
    let v_w = x69;
    if !!rt::eq_str(&v_w, "rice") { continue; }
    l68.push(v_w.clone());
    }
l68 }), &rt::g_checked(n::G_DIET_WORDS, "DIET_WORDS")?)?, &rt::g_checked(n::G__NOT_THIS, "_NOT_THIS")?)?, &rt::g_checked(n::G_OFF_THE_THING, "OFF_THE_THING")?)?, &rt::g_checked(n::G_RAW_WORDS, "RAW_WORDS")?)?, rt::k(K + 103))?, V::Int(4), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 104 /* raw-sprouts */).clone(), rt::k(K + 105).clone(), rt::k(K + 106).clone(), rt::k(K + 107).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 108 /* fly-on-food */).clone(), rt::k(K + 109).clone(), rt::k(K + 110).clone(), rt::k(K + 111).clone(), V::Int(4), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 112 /* past-it-in-the-fridge */).clone(), rt::k(K + 113).clone(), rt::k(K + 114).clone(), rt::k(K + 115).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_about_money), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 116 /* still-leftovers */).clone(), rt::k(K + 117).clone(), rt::g(n::G__the_leftovers_answer), rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_DIET_WORDS, "DIET_WORDS")?, &rt::g_checked(n::G_UNDERCOOKED_PINK, "UNDERCOOKED_PINK")?)?, rt::k(K + 118))?, rt::k(K + 119))?, V::Int(2), rt::k(K + 120).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok({ let o70 = self::_not_a_recipe_now(&[v_understood.clone()])?; if !rt::truthy(&o70) { o70 } else { self::_not_a_fault_in_the_dish(&[v_understood.clone()])? } })
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 121 /* five-second-rule */).clone(), rt::k(K + 122).clone(), rt::k(K + 123).clone(), rt::k(K + 124).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G__ROOM_ODOUR, rt::k(K + 125).clone());
    'l72: for x71 in rt::iter(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?)? {
        rt::gset(n::G__item, x71);
        let w73 = rt::add(&rt::getattr(&rt::g_checked(n::G__item, "_item")?, "avoid")?, &rt::g_checked(n::G__ROOM_ODOUR, "_ROOM_ODOUR")?)?;
        rt::setattr(&rt::g_checked(n::G__item, "_item")?, "avoid", w73)?;
    }
    rt::gset(n::G__SHELLFISH, rt::k(K + 126).clone());
    rt::gset(n::G__R_MONTHS, rt::k(K + 127).clone());
    rt::gset(n::G_ENTRIES, rt::add(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, &V::tuple(vec![crate::knowledge::lookup::entry(&[rt::k(K + 128 /* shellfish-r-rule */).clone(), V::tuple(vec![rt::g_checked(n::G__SHELLFISH, "_SHELLFISH")?, rt::g_checked(n::G__R_MONTHS, "_R_MONTHS")?]), rt::k(K + 129).clone(), rt::k(K + 130).clone(), V::Int(4), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]))?);
    rt::gset(n::G__LEAFY_GREENS, rt::k(K + 131).clone());
    rt::gset(n::G__LEAFY_SIGNS, rt::k(K + 132).clone());
    rt::gset(n::G__LEAFY_SHOWS, rt::pattern(rt::k(K + 133), &V::Int(2))?);
    rt::gset(n::G__the_leaf_shows_a_colour, rt::def(&SIG__the_leaf_shows_a_colour, vec![], self::_the_leaf_shows_a_colour));
    rt::gset(n::G__CABBAGES, rt::k(K + 134).clone());
    rt::gset(n::G__CABBAGE_SIGNS, rt::k(K + 135).clone());
    rt::gset(n::G_ENTRIES, rt::add(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, &V::tuple(vec![crate::knowledge::lookup::entry(&[rt::k(K + 136 /* leafy-greens-yellow */).clone(), V::tuple(vec![rt::g_checked(n::G__LEAFY_GREENS, "_LEAFY_GREENS")?, rt::g_checked(n::G__LEAFY_SIGNS, "_LEAFY_SIGNS")?]), rt::k(K + 137).clone(), rt::k(K + 138).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_leaf_shows_a_colour), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 139 /* cabbage-yellow-outer-leaves */).clone(), V::tuple(vec![rt::g_checked(n::G__CABBAGES, "_CABBAGES")?, rt::g_checked(n::G__CABBAGE_SIGNS, "_CABBAGE_SIGNS")?]), rt::k(K + 140).clone(), rt::k(K + 141).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]))?);
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    init_2()?;
    Ok(())
}
