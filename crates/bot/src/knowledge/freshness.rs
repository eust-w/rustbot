//! Generated from `bot/knowledge/freshness.py` by tools/py2rs.py.
//!
//! Freshness: has that food been out too long to eat.
//!
//! "How long can cooked rice sit out", "is it ok to eat food left out overnight" and "i left the
//! pizza out overnight" are one question, and the answer depends on the food, so this is one table
//! keyed on the food the line names: rice is the strictest, cooked meat, fish, gravy and anything
//! with egg or mayonnaise next, milk and cream after that, and bread, cake, butter, hard cheese, jam
//! and fruit come to no harm because they were never a food-poisoning risk.
//!
//! It lives here rather than in cooking.py because that file is past the size the world accepts for
//! an upload, so no change to it can be submitted. Ripeness ("is this fruit ripe", "how do i ripen a
//! mango") is a different question and belongs with shelf life in keeping.py.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 182;
const K: u32 = 25953;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 15596;
    pub const G_entry: u32 = 15597;
    pub const G_ANSWERS: u32 = 15598;
    pub const G_LEFT_OUT_KEEP: u32 = 15599;
    pub const G_LEFT_OUT_SOFT_CHEESE: u32 = 15600;
    pub const G_LEFT_OUT_DAIRY: u32 = 15601;
    pub const G_LEFT_OUT_BOTTLE: u32 = 15602;
    pub const G_LEFT_OUT_RICE: u32 = 15603;
    pub const G_LEFT_OUT_MEAT: u32 = 15604;
    pub const G_LEFT_OUT_EGG: u32 = 15605;
    pub const G_EGG_COOKED: u32 = 15606;
    pub const G_LEFT_OUT_ASK: u32 = 15607;
    pub const G_STILL_OK_ASK: u32 = 15608;
    pub const G_LEFT_OUT_PHRASE: u32 = 15609;
    pub const G_OUT_OF_THE_FRIDGE: u32 = 15610;
    pub const G_soak_but_not_left_out: u32 = 15611;
    pub const G__FREEZER_WORD: u32 = 15612;
    pub const G__OUT_OF_THE_FREEZER: u32 = 15613;
    pub const G_soak_but_not_left_out_or_in_the_freezer: u32 = 15614;
    pub const G__LEAVING_VERB: u32 = 15615;
    pub const G__LEAVING_OUT: u32 = 15616;
    pub const G_LEFT_OUT_FOODS: u32 = 15617;
    pub const G__asks_if_it_is_still_all_right: u32 = 15618;
    pub const G__the_line_it_leans_on: u32 = 15619;
    pub const G_says_a_food_was_left_out: u32 = 15620;
    pub const G__leaving_out: u32 = 15621;
    pub const G__COUNT_WORDS: u32 = 15622;
    pub const G__SPAN: u32 = 15623;
    pub const G__hours_out: u32 = 15624;
    pub const G__names_any: u32 = 15625;
    pub const G__agree: u32 = 15626;
    pub const G__how_long: u32 = 15627;
    pub const G__CHICKEN_OUT: u32 = 15628;
    pub const G__LEFTOVER_WORD: u32 = 15629;
    pub const G__LEFT_OUT_WORD: u32 = 15630;
    pub const G__OUT_OF_PLACE_WORD: u32 = 15631;
    pub const G_COOKING_RESULT: u32 = 15632;
    pub const G__SAID_OUT: u32 = 15633;
    pub const G__TAKING_OUT: u32 = 15634;
    pub const G__SPENT_ON_THE_SIDE: u32 = 15635;
    pub const G__A_BIRD: u32 = 15636;
    pub const G_BURNT_WORK: u32 = 15637;
    pub const G_BURNT_VESSEL: u32 = 15638;
    pub const G__left_out: u32 = 15639;
    pub const G__left_out_card: u32 = 15640;
    pub const G_the_still_ok_follow_up: u32 = 15641;
    pub const G__the_left_out_follow_up: u32 = 15642;
    pub const G_SAYS_BIN: u32 = 15643;
    pub const G_HOW_IT_IS_KEEPING: u32 = 15644;
    pub const G_WHAT_TO_DO_WITH_IT: u32 = 15645;
    pub const G__the_food_it_just_said_to_bin: u32 = 15646;
    pub const G__the_follow_up: u32 = 15647;
    pub const G__in_the_car: u32 = 15648;
    pub const G__marinate: u32 = 15649;
    pub const G__A_FAULT_IN_THE_FOOD: u32 = 15650;
    pub const G__A_COOLING_SUBJECT: u32 = 15651;
    pub const G__GADGETS: u32 = 15652;
    pub const G__a_gadget_in_the_talk: u32 = 15653;
    pub const G__cool_before_fridge: u32 = 15654;
    pub const G_PAST_IT_PRODUCE: u32 = 15655;
    pub const G_PAST_IT_STATE: u32 = 15656;
    pub const G_PAST_IT_ASK: u32 = 15657;
    pub const G_PAST_IT_BIN: u32 = 15658;
    pub const G_PAST_IT_KINDS: u32 = 15659;
    pub const G_PAST_IT_GENERAL: u32 = 15660;
    pub const G__STATE_WORD: u32 = 15661;
    pub const G__NOT_WANTING_TO_EAT: u32 = 15662;
    pub const G__HOW_TO_MAKE_IT_SO: u32 = 15663;
    pub const G__says_the_state: u32 = 15664;
    pub const G__past_its_best: u32 = 15665;
    pub const G__A_PERIOD_OF_TIME: u32 = 15666;
    pub const G__COLD_MACHINE: u32 = 15667;
    pub const G__IN_THE_DISH: u32 = 15668;
    pub const G_the_cold_machine_and_not_the_dish: u32 = 15669;
    pub const G_a_cooling_question_not_a_keeping_one: u32 = 15670;
    pub const G__DRY_LOAF: u32 = 15671;
    pub const G__BREAD_SPOILT: u32 = 15672;
    pub const G__HOW_TO_KEEP_IT_FRESH: u32 = 15673;
    pub const G__not_just_a_hard_loaf: u32 = 15674;
    pub const G__not_how_to_keep_it_fresh: u32 = 15675;
    pub const G_ENTRIES: u32 = 15676;
}


/// True unless the line is a soak that also does not say the food was left out.
pub fn soak_but_not_left_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o4 = rt::get(&{ let o6 = v_understood.clone(); if rt::truthy(&o6) { o6 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o4) { o4 } else { { let o1 = rt::get(&{ let o3 = v_understood.clone(); if rt::truthy(&o3) { o3 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* text */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 3 /* \\bsoak */).clone(), v_said.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r7 = false;
    'g7: for x8 in rt::iter(&rt::g(n::G_OUT_OF_THE_FRIDGE))? {
    let v_phrase = x8;
    if rt::contains(&v_said, &v_phrase)? { r7 = true; break 'g7; }
    }
r7 }));
}
static SIG_soak_but_not_left_out: rt::Sig = rt::Sig { name: "soak_but_not_left_out", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True unless the line is a soak with nothing out, or the food is still in the freezer.
pub fn soak_but_not_left_out_or_in_the_freezer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    if !rt::truthy(&self::soak_but_not_left_out(&[v_understood.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_said = rt::lower(&rt::str(&{ let o12 = rt::get(&{ let o14 = v_understood.clone(); if rt::truthy(&o14) { o14 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o12) { o12 } else { { let o9 = rt::get(&{ let o11 = v_understood.clone(); if rt::truthy(&o11) { o11 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* text */))?; if rt::truthy(&o9) { o9 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    if (rt::truthy(&rt::method(&rt::g(n::G__FREEZER_WORD), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__OUT_OF_THE_FREEZER), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG_soak_but_not_left_out_or_in_the_freezer: rt::Sig = rt::Sig { name: "soak_but_not_left_out_or_in_the_freezer", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks whether the thing in hand can still be used.
pub fn _asks_if_it_is_still_all_right(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool({ let mut r15 = false;
    'g15: for x16 in rt::iter(&rt::g(n::G_STILL_OK_ASK))? {
    let v_phrase = x16;
    if rt::contains(&v_text, &v_phrase)? { r15 = true; break 'g15; }
    }
r15 }));
}
static SIG__asks_if_it_is_still_all_right: rt::Sig = rt::Sig { name: "_asks_if_it_is_still_all_right", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The line, with the leaving line before it in front when the line asks about that food.
///
/// "i left the chicken out for a few hours" then "can i still cook it" is one question asked
/// twice: the leaving, the food and the hours are all in the first line, and the second only
/// says what the person wants to know. The reply reads the leaving off the first line, because
/// the food-safety rule is the answer to the second one - a recipe is not. Three things have to
/// hold, so an ordinary follow-up is never answered by this row: the line asks whether it is
/// still all right, the line before it was itself a leaving line, and both are about the same
/// food ("i left the chicken out overnight" then "can i still cook the mince" is not).
pub fn _the_line_it_leans_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_text = a[2].clone();
    let mut v_earlier = V::Undef;
    let mut v_leans = V::Undef;
    let mut v_named = V::Undef;
    if rt::truthy(&self::_leaving_out(&[v_text.clone()])?) {
        return Ok(V::tuple(vec![v_text.clone(), V::Bool(false)]));
    }
    if !rt::truthy(&self::_asks_if_it_is_still_all_right(&[v_text.clone()])?) {
        return Ok(V::tuple(vec![v_text.clone(), V::Bool(false)]));
    }
    v_earlier = rt::k(K + 0 /*  */).clone();
    v_leans = if rt::isa(&v_reading, &[B::dict]) { rt::get(&v_reading, rt::k(K + 4 /* leans_on */))? } else { V::None };
    if rt::isa(&v_leans, &[B::dict]) {
        v_earlier = rt::lower(&rt::str(&{ let o17 = rt::get(&v_leans, rt::k(K + 1 /* text */))?; if rt::truthy(&o17) { o17 } else { rt::k(K + 0 /*  */).clone() } }))?;
    }
    if !rt::truthy(&v_earlier) {
        let r18: Result<(), rt::Exc> = 't18: {
            let _ = rt::tr!('t18, rt::import_from(crate::memory::ID, "last_user"));
            v_earlier = rt::tr!('t18, rt::lower(&rt::str(&{ let o19 = rt::tr!('t18, crate::memory::last_user(&[v_memory.clone(), V::Int(1)])); if rt::truthy(&o19) { o19 } else { rt::k(K + 0 /*  */).clone() } })));
            Ok(())
        };
        if let Err(e18) = r18 {
            {
                v_earlier = rt::k(K + 0 /*  */).clone();
            }
        }
    }
    v_earlier = rt::add(&rt::add(rt::k(K + 5 /*   */), &v_earlier)?, rt::k(K + 5 /*   */))?;
    if !rt::truthy(&rt::strip(&v_earlier)?) {
        return Ok(V::tuple(vec![v_text.clone(), V::Bool(false)]));
    }
    if !(rt::truthy(&self::_names_any(&[v_earlier.clone(), rt::g(n::G_LEFT_OUT_FOODS)])?) && rt::truthy(&self::_leaving_out(&[v_earlier.clone()])?)) {
        return Ok(V::tuple(vec![v_text.clone(), V::Bool(false)]));
    }
    v_named = self::_names_any(&[v_text.clone(), rt::g(n::G_LEFT_OUT_FOODS)])?;
    if (rt::truthy(&v_named) && !rt::meets(&rt::b(B::set, &[v_named.clone()], &[])?, &rt::b(B::set, &[self::_names_any(&[v_earlier.clone(), rt::g(n::G_LEFT_OUT_FOODS)])?], &[])?)?) {
        return Ok(V::tuple(vec![v_text.clone(), V::Bool(false)]));
    }
    return Ok(V::tuple(vec![rt::add(&v_earlier, &v_text)?, V::Bool(true)]));
}
static SIG__the_line_it_leans_on: rt::Sig = rt::Sig { name: "_the_line_it_leans_on", params: &["memory", "reading", "text"], positional: 3, vararg: false, kwarg: false };

/// True when the line says a food was left out on the side, and so is a food-safety line.
///
/// The dish follow-ups read any line after a meal as being about the meal, and a person typing
/// "i left the mince out all night" three turns into a cooking talk got "Mince and tomatoes make
/// a ragu" - a recipe for food the bot had just told them to bin. The leaving is the subject of
/// this module, so it is asked here rather than spelled out again in bot/modules/answers.py.
pub fn says_a_food_was_left_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(self::_leaving_out(&[rt::add(&rt::add(rt::k(K + 5 /*   */), &rt::lower(&rt::str(&{ let o20 = v_text.clone(); if rt::truthy(&o20) { o20 } else { rt::k(K + 0 /*  */).clone() } }))?)?, rt::k(K + 5 /*   */))?])?);
}
static SIG_says_a_food_was_left_out: rt::Sig = rt::Sig { name: "says_a_food_was_left_out", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Does the line say a food was left out, rather than that a dish came out a certain way?
pub fn _leaving_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    if { let mut r21 = false;
    'g21: for x22 in rt::iter(&rt::g(n::G_LEFT_OUT_PHRASE))? {
    let v_phrase = x22;
    if rt::contains(&v_text, &v_phrase)? { r21 = true; break 'g21; }
    }
r21 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__LEAVING_OUT), "search", &[v_text.clone()], &[])?)));
}
static SIG__leaving_out: rt::Sig = rt::Sig { name: "_leaving_out", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The hours the line says the food was out, or None if it does not say.
pub fn _hours_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_count = V::Undef;
    v_found = rt::method(&rt::g(n::G__SPAN), "search", &[v_text.clone()], &[])?;
    if rt::truthy(&v_found) {
        v_count = rt::get(&rt::g(n::G__COUNT_WORDS), &rt::method(&v_found, "group", &[V::Int(1)], &[])?)?;
        if rt::is_none(&v_count) {
            let r23: Result<(), rt::Exc> = 't23: {
                v_count = rt::tr!('t23, rt::b(B::float, &[rt::tr!('t23, rt::method(&v_found, "group", &[V::Int(1)], &[]))], &[]));
                Ok(())
            };
            if let Err(e23) = r23 {
                if e23.is(&[rt::Kind::TypeError, rt::Kind::ValueError]) {
                    return Ok(V::None);
                } else
                {
                return Err(e23);
                }
            }
        }
        return Ok(if rt::truthy(&rt::method(&rt::method(&v_found, "group", &[V::Int(2)], &[])?, "startswith", &[rt::k(K + 6 /* min */).clone()], &[])?) { rt::div(&v_count, &V::Float(60.0))? } else { v_count.clone() });
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 7).clone(), v_text.clone()], &[])?) {
        return Ok(V::Float(8.0));
    }
    return Ok(V::None);
}
static SIG__hours_out: rt::Sig = rt::Sig { name: "_hours_out", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _names_any(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = a[1].clone();
    return Ok(V::list({ let mut l24: Vec<V> = Vec::new();
    for x25 in rt::iter(&v_words)? {
    let v_word = x25;
    if !rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 8 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 8 /* \\b */))?, v_text.clone()], &[])?) { continue; }
    l24.push(v_word.clone());
    }
l24 }));
}
static SIG__names_any: rt::Sig = rt::Sig { name: "_names_any", params: &["text", "words"], positional: 2, vararg: false, kwarg: false };

/// Eggs are plural and a pizza is not, and the reply says which.
pub fn _agree(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_many = V::Undef;
    v_many = { let o26 = rt::method(&v_thing, "endswith", &[rt::k(K + 10 /* s */).clone()], &[])?; if !rt::truthy(&o26) { o26 } else { V::Bool(!rt::truthy(&rt::method(&v_thing, "endswith", &[rt::k(K + 9 /* ss */).clone()], &[])?)) } };
    return Ok({ let mut d27 = rt::Dict::default();
rt::dict_put(&mut d27, rt::k(K + 11 /* be */).clone(), if rt::truthy(&v_many) { rt::k(K + 12 /* are */).clone() } else { rt::k(K + 13 /* is */).clone() })?;
rt::dict_put(&mut d27, rt::k(K + 14 /* were */).clone(), if rt::truthy(&v_many) { rt::k(K + 14 /* were */).clone() } else { rt::k(K + 15 /* was */).clone() })?;
rt::dict_put(&mut d27, rt::k(K + 16 /* them */).clone(), if rt::truthy(&v_many) { rt::k(K + 16 /* them */).clone() } else { rt::k(K + 17 /* it */).clone() })?;
rt::dict_put(&mut d27, rt::k(K + 18 /* they */).clone(), if rt::truthy(&v_many) { rt::k(K + 18 /* they */).clone() } else { rt::k(K + 17 /* it */).clone() })?;
rt::dict_put(&mut d27, rt::k(K + 19 /* look */).clone(), if rt::truthy(&v_many) { rt::k(K + 19 /* look */).clone() } else { rt::k(K + 20 /* looks */).clone() })?;
rt::dict_put(&mut d27, rt::k(K + 21 /* smell */).clone(), if rt::truthy(&v_many) { rt::k(K + 21 /* smell */).clone() } else { rt::k(K + 22 /* smells */).clone() })?;
V::dict(d27) });
}
static SIG__agree: rt::Sig = rt::Sig { name: "_agree", params: &["thing"], positional: 1, vararg: false, kwarg: false };

/// "How long can it sit out" wants the rule, not a verdict on food nobody said was out.
///
/// The same table, told as a limit rather than as a bin notice: a person asking before it
/// happens must not be told to throw away a dish they are still cooking.
pub fn _how_long(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_soft = a[1].clone();
    let mut v_kept = a[2].clone();
    let mut v_meat = a[3].clone();
    let mut v_rice = a[4].clone();
    let mut v_dairy = a[5].clone();
    let mut v_word = V::Undef;
    let mut v_verb = V::Undef;
    if rt::truthy(&v_soft) {
        return Ok(rt::k(K + 23).clone());
    }
    if rt::truthy(&v_rice) {
        return Ok(rt::k(K + 24).clone());
    }
    if rt::truthy(&v_meat) {
        return Ok(rt::k(K + 25).clone());
    }
    if rt::truthy(&v_dairy) {
        return Ok(rt::k(K + 26).clone());
    }
    if rt::truthy(&v_kept) {
        v_word = rt::index(&v_kept, &V::Int(0))?;
        v_verb = self::_agree(&[v_word.clone()])?;
        return Ok(rt::method(rt::k(K + 27), "format", &[], &[("thing", rt::method(&v_word, "capitalize", &[], &[])?), ("be", rt::index(&v_verb, rt::k(K + 11 /* be */))?), ("them", rt::index(&v_verb, rt::k(K + 16 /* them */))?)])?);
    }
    return Ok(rt::k(K + 28).clone());
}
static SIG__how_long: rt::Sig = rt::Sig { name: "_how_long", params: &["text", "soft", "kept", "meat", "rice", "dairy"], positional: 6, vararg: false, kwarg: false };

/// What happens to a food that spent the night on the side depends on the food.
///
/// A follow-up that asks whether the food in hand can still be used ("can i still cook it") is
/// the same question as the line before it, which is where the food and the hours are, so the
/// verdict is said again as an answer about time rather than the whole card over again.
pub fn _left_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_borrowed = V::Undef;
    let mut v_reply = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 5 /*   */), &rt::lower(&{ let o28 = rt::get(&v_reading, rt::k(K + 2 /* clean */))?; if rt::truthy(&o28) { o28 } else { rt::k(K + 0 /*  */).clone() } })?)?, rt::k(K + 5 /*   */))?;
    let w29 = self::_the_line_it_leans_on(&[v_memory.clone(), v_reading.clone(), v_text.clone()])?;
    let u29 = rt::unpack(&w29, 2)?;
    v_text = u29[0].clone();
    v_borrowed = u29[1].clone();
    v_reply = self::_left_out_card(&[v_text.clone()])?;
    return Ok(if (rt::truthy(&v_borrowed) && rt::truthy(&v_reply)) { self::_the_follow_up(&[v_text.clone(), v_reply.clone()])? } else { v_reply.clone() });
}
static SIG__left_out: rt::Sig = rt::Sig { name: "_left_out", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// The left-out card for a line that names the leaving and the food.
pub fn _left_out_card(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_hours = V::Undef;
    let mut v_short = V::Undef;
    let mut v_soft = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_meat = V::Undef;
    let mut v_rice = V::Undef;
    let mut v_dairy = V::Undef;
    let mut v_egg = V::Undef;
    let mut v_cooked_egg = V::Undef;
    let mut v_sitting = V::Undef;
    let mut v_word = V::Undef;
    let mut v_verb = V::Undef;
    let mut v_bottle = V::Undef;
    if (rt::truthy(&rt::method(&rt::g(n::G__CHICKEN_OUT), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__LEFT_OUT_WORD), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__TAKING_OUT), "search", &[v_text.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__A_BIRD), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__SPENT_ON_THE_SIDE), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_leaving_out(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&self::_names_any(&[v_text.clone(), rt::g(n::G_COOKING_RESULT)])?) && rt::is_none(&self::_hours_out(&[v_text.clone()])?) && !rt::truthy(&rt::method(&rt::g(n::G__SAID_OUT), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__LEFTOVER_WORD), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__OUT_OF_PLACE_WORD), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_hours = self::_hours_out(&[v_text.clone()])?;
    v_short = V::Bool((!rt::is_none(&v_hours) && rt::le(&v_hours, &V::Int(2))?));
    v_soft = self::_names_any(&[v_text.clone(), rt::g(n::G_LEFT_OUT_SOFT_CHEESE)])?;
    v_kept = self::_names_any(&[v_text.clone(), rt::g(n::G_LEFT_OUT_KEEP)])?;
    v_meat = self::_names_any(&[v_text.clone(), rt::g(n::G_LEFT_OUT_MEAT)])?;
    v_rice = self::_names_any(&[v_text.clone(), rt::g(n::G_LEFT_OUT_RICE)])?;
    v_dairy = self::_names_any(&[v_text.clone(), rt::g(n::G_LEFT_OUT_DAIRY)])?;
    v_egg = self::_names_any(&[v_text.clone(), rt::g(n::G_LEFT_OUT_EGG)])?;
    v_cooked_egg = V::Bool((rt::truthy(&v_egg) && rt::truthy(&self::_names_any(&[v_text.clone(), rt::g(n::G_EGG_COOKED)])?)));
    if (rt::truthy(&self::_names_any(&[v_text.clone(), rt::g(n::G_BURNT_WORK)])?) && rt::truthy(&self::_names_any(&[v_text.clone(), rt::g(n::G_BURNT_VESSEL)])?)) {
        return Ok(V::None);
    }
    v_sitting = V::Bool({ let mut r30 = false;
    'g30: for x31 in rt::iter(rt::k(K + 29))? {
    let v_word = x31;
    if rt::contains(&v_text, &v_word)? { r30 = true; break 'g30; }
    }
r30 });
    if (rt::contains(&v_text, rt::k(K + 30 /* how long */))? && rt::truthy(&v_sitting) && !rt::truthy(&v_cooked_egg)) {
        return Ok(self::_how_long(&[v_text.clone(), v_soft.clone(), v_kept.clone(), v_meat.clone(), v_rice.clone(), v_dairy.clone()])?);
    }
    if (rt::truthy(&v_cooked_egg) && !rt::truthy(&v_meat)) {
        v_meat = V::list(vec![rt::k(K + 31 /* egg */).clone()]);
    }
    if (rt::truthy(&v_egg) && !rt::truthy(&v_cooked_egg) && !rt::truthy(&v_short)) {
        return Ok(rt::k(K + 32).clone());
    }
    if rt::truthy(&v_soft) {
        if rt::truthy(&v_short) {
            return Ok(rt::k(K + 33).clone());
        }
        return Ok(rt::k(K + 34).clone());
    }
    if (rt::truthy(&v_kept) && !(rt::truthy(&v_meat) || rt::truthy(&v_rice) || rt::truthy(&self::_names_any(&[v_text.clone(), rt::g(n::G_LEFT_OUT_DAIRY)])?))) {
        v_word = rt::index(&v_kept, &V::Int(0))?;
        v_verb = self::_agree(&[v_word.clone()])?;
        return Ok(rt::method(rt::k(K + 35), "format", &[], &[("thing", rt::method(&v_word, "capitalize", &[], &[])?), ("be", rt::index(&v_verb, rt::k(K + 11 /* be */))?), ("them", rt::index(&v_verb, rt::k(K + 16 /* them */))?)])?);
    }
    v_bottle = self::_names_any(&[v_text.clone(), rt::g(n::G_LEFT_OUT_BOTTLE)])?;
    if rt::truthy(&v_bottle) {
        if (!rt::is_none(&v_hours) && rt::ge(&v_hours, &V::Int(3))?) {
            return Ok(rt::k(K + 36).clone());
        }
        return Ok(rt::k(K + 37).clone());
    }
    if rt::truthy(&self::_names_any(&[v_text.clone(), rt::g(n::G_LEFT_OUT_DAIRY)])?) {
        if rt::truthy(&v_short) {
            return Ok(rt::k(K + 38).clone());
        }
        return Ok(rt::k(K + 39).clone());
    }
    if rt::truthy(&v_rice) {
        if rt::truthy(&v_short) {
            return Ok(rt::k(K + 40).clone());
        }
        return Ok(rt::k(K + 41).clone());
    }
    if rt::truthy(&v_meat) {
        v_word = rt::index(&v_meat, &V::Int(0))?;
        v_verb = self::_agree(&[v_word.clone()])?;
        if rt::truthy(&v_short) {
            return Ok(rt::method(rt::k(K + 42), "format", &[], &[("thing", rt::method(&v_word, "capitalize", &[], &[])?), ("be", rt::index(&v_verb, rt::k(K + 11 /* be */))?), ("them", rt::index(&v_verb, rt::k(K + 16 /* them */))?)])?);
        }
        return Ok(rt::method(rt::k(K + 43), "format", &[], &[("thing", rt::method(&v_word, "capitalize", &[], &[])?), ("be", rt::index(&v_verb, rt::k(K + 11 /* be */))?), ("they", rt::index(&v_verb, rt::k(K + 18 /* they */))?), ("look", rt::index(&v_verb, rt::k(K + 19 /* look */))?), ("smell", rt::index(&v_verb, rt::k(K + 21 /* smell */))?)])?);
    }
    if rt::truthy(&v_short) {
        return Ok(rt::k(K + 44).clone());
    }
    return Ok(rt::k(K + 45).clone());
}
static SIG__left_out_card: rt::Sig = rt::Sig { name: "_left_out_card", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The verdict for "can i still cook it" after a line that had food left out on the side.
///
/// Returned as the turn's answer, before the dish follow-ups, because the line names no food of
/// its own: the leaving, the food and the hours are all in the line before it. Nothing else can
/// see that - the lookup reads the line alone, the dish follow-ups read it against the meal the
/// talk was on - so on main a person asked to confirm the verdict got a recipe for the very food
/// the bot had told them to bin. None when the two lines do not make that pair.
pub fn the_still_ok_follow_up(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_here = V::Undef;
    let mut v_verdict = V::Undef;
    v_here = rt::add(&rt::add(rt::k(K + 5 /*   */), &rt::lower(&rt::str(&{ let o32 = v_text.clone(); if rt::truthy(&o32) { o32 } else { rt::k(K + 0 /*  */).clone() } }))?)?, rt::k(K + 5 /*   */))?;
    if (rt::truthy(&self::_leaving_out(&[v_here.clone()])?) || rt::truthy(&self::_asks_if_it_is_still_all_right(&[v_here.clone()])?)) {
        v_verdict = self::_the_left_out_follow_up(&[v_here.clone(), v_memory.clone()])?;
        if rt::truthy(&v_verdict) {
            return Ok(v_verdict.clone());
        }
    }
    return Ok(self::_the_food_it_just_said_to_bin(&[v_here.clone(), v_memory.clone()])?);
}
static SIG_the_still_ok_follow_up: rt::Sig = rt::Sig { name: "the_still_ok_follow_up", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The verdict for a line asking whether a food that sat out can still be cooked.
pub fn _the_left_out_follow_up(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_here = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_earlier = V::Undef;
    let mut v_named = V::Undef;
    let mut v_card = V::Undef;
    v_earlier = rt::k(K + 0 /*  */).clone();
    let r33: Result<(), rt::Exc> = 't33: {
        let _ = rt::tr!('t33, rt::import_from(crate::memory::ID, "last_user"));
        v_earlier = rt::tr!('t33, rt::add(&rt::tr!('t33, rt::add(rt::k(K + 5 /*   */), &rt::tr!('t33, rt::lower(&rt::str(&{ let o34 = rt::tr!('t33, crate::memory::last_user(&[v_memory.clone(), V::Int(1)])); if rt::truthy(&o34) { o34 } else { rt::k(K + 0 /*  */).clone() } }))))), rt::k(K + 5 /*   */)));
        Ok(())
    };
    if let Err(e33) = r33 {
        {
            return Ok(V::None);
        }
    }
    if !(rt::truthy(&self::_names_any(&[v_earlier.clone(), rt::g(n::G_LEFT_OUT_FOODS)])?) && rt::truthy(&self::_leaving_out(&[v_earlier.clone()])?)) {
        return Ok(V::None);
    }
    v_named = self::_names_any(&[v_here.clone(), rt::g(n::G_LEFT_OUT_FOODS)])?;
    if (rt::truthy(&v_named) && !rt::meets(&rt::b(B::set, &[v_named.clone()], &[])?, &rt::b(B::set, &[self::_names_any(&[v_earlier.clone(), rt::g(n::G_LEFT_OUT_FOODS)])?], &[])?)?) {
        return Ok(V::None);
    }
    v_card = self::_left_out_card(&[rt::add(&v_earlier, &v_here)?])?;
    if !rt::truthy(&v_card) {
        return Ok(V::None);
    }
    return Ok(self::_the_follow_up(&[rt::add(&v_earlier, &v_here)?, v_card.clone()])?);
}
static SIG__the_left_out_follow_up: rt::Sig = rt::Sig { name: "_the_left_out_follow_up", params: &["here", "memory"], positional: 2, vararg: false, kwarg: false };

/// What to do with a food the answer before this line told the person to bin.
///
/// Only that pair: the line has to ask what to do with the thing, and the answer before it has
/// to be a bin verdict - the food is read off the line before that, because the line asking the
/// question does not name it. A line naming a food of its own is a different question.
pub fn _the_food_it_just_said_to_bin(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_here = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_earlier = V::Undef;
    let mut v_food = V::Undef;
    let mut v_named = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_agree = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G_WHAT_TO_DO_WITH_IT), "search", &[v_here.clone()], &[])?) {
        return Ok(V::None);
    }
    let r35: Result<(), rt::Exc> = 't35: {
        let _ = rt::tr!('t35, rt::import_from(crate::memory::ID, "last_bot"));
        let _ = rt::tr!('t35, rt::import_from(crate::memory::ID, "last_user"));
        v_said = rt::tr!('t35, rt::add(&rt::tr!('t35, rt::add(rt::k(K + 5 /*   */), &rt::tr!('t35, rt::lower(&rt::str(&{ let o36 = rt::tr!('t35, crate::memory::last_bot(&[v_memory.clone()])); if rt::truthy(&o36) { o36 } else { rt::k(K + 0 /*  */).clone() } }))))), rt::k(K + 5 /*   */)));
        v_earlier = rt::tr!('t35, rt::add(&rt::tr!('t35, rt::add(rt::k(K + 5 /*   */), &rt::tr!('t35, rt::lower(&rt::str(&{ let o37 = rt::tr!('t35, crate::memory::last_user(&[v_memory.clone(), V::Int(1)])); if rt::truthy(&o37) { o37 } else { rt::k(K + 0 /*  */).clone() } }))))), rt::k(K + 5 /*   */)));
        Ok(())
    };
    if let Err(e35) = r35 {
        {
            return Ok(V::None);
        }
    }
    if !{ let mut r38 = false;
    'g38: for x39 in rt::iter(&rt::g(n::G_SAYS_BIN))? {
    let v_words = x39;
    if rt::contains(&rt::index(&rt::method(&v_said, "split", &[rt::k(K + 46 /* .  */).clone()], &[])?, &V::Int(0))?, &v_words)? { r38 = true; break 'g38; }
    }
r38 } {
        return Ok(V::None);
    }
    if !(rt::truthy(&self::_asks_if_it_is_still_all_right(&[v_earlier.clone()])?) || rt::truthy(&self::_leaving_out(&[v_earlier.clone()])?) || { let mut r40 = false;
    'g40: for x41 in rt::iter(&rt::g(n::G_HOW_IT_IS_KEEPING))? {
    let v_words = x41;
    if rt::contains(&v_earlier, &v_words)? { r40 = true; break 'g40; }
    }
r40 }) {
        return Ok(V::None);
    }
    v_food = self::_names_any(&[v_earlier.clone(), rt::g(n::G_LEFT_OUT_FOODS)])?;
    if !rt::truthy(&v_food) {
        return Ok(V::None);
    }
    v_named = self::_names_any(&[v_here.clone(), rt::g(n::G_LEFT_OUT_FOODS)])?;
    if (rt::truthy(&v_named) && !rt::meets(&rt::b(B::set, &[v_named.clone()], &[])?, &rt::b(B::set, &[v_food.clone()], &[])?)?) {
        return Ok(V::None);
    }
    v_thing = rt::index(&v_food, &V::Int(0))?;
    v_agree = self::_agree(&[v_thing.clone()])?;
    return Ok(rt::method(rt::k(K + 47), "format", &[], &[("thing", v_thing.clone()), ("look", rt::index(&v_agree, rt::k(K + 19 /* look */))?), ("smell", rt::index(&v_agree, rt::k(K + 21 /* smell */))?), ("be", rt::index(&v_agree, rt::k(K + 11 /* be */))?), ("they", rt::index(&v_agree, rt::k(K + 18 /* they */))?), ("them", rt::index(&v_agree, rt::k(K + 16 /* them */))?)])?);
}
static SIG__the_food_it_just_said_to_bin: rt::Sig = rt::Sig { name: "_the_food_it_just_said_to_bin", params: &["here", "memory"], positional: 2, vararg: false, kwarg: false };

/// The verdict as the answer to "can I still cook it", instead of the card over again.
///
/// Cooking does not undo the time on the side: heat kills the bacteria that grew while it sat
/// out, but not the toxins some of them have already left behind, so it can still make a person
/// ill. That is the answer to the follow-up, said about the rule rather than about the food. The
/// safe things - bread, cake, butter, hard cheese - keep the card, which is the right answer for
/// them, and so does a food this function cannot place.
pub fn _the_follow_up(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_reply = a[1].clone();
    let mut v_first = V::Undef;
    let mut v_hours = V::Undef;
    v_first = rt::lower(&rt::index(&rt::method(&v_reply, "split", &[rt::k(K + 46 /* .  */).clone()], &[])?, &V::Int(0))?)?;
    if (!rt::contains(&v_first, rt::k(K + 48 /* bin */))? || rt::truthy(&self::_names_any(&[v_text.clone(), rt::g(n::G_LEFT_OUT_BOTTLE)])?)) {
        return Ok(v_reply.clone());
    }
    v_hours = self::_hours_out(&[v_text.clone()])?;
    if (!rt::is_none(&v_hours) && rt::le(&v_hours, &V::Int(2))?) {
        return Ok(rt::k(K + 49).clone());
    }
    return Ok(rt::k(K + 50).clone());
}
static SIG__the_follow_up: rt::Sig = rt::Sig { name: "_the_follow_up", params: &["text", "reply"], positional: 2, vararg: false, kwarg: false };

/// A food carried in a warm car: the same two hours, less on a hot day.
///
/// The milk that sat on the back seat on the way home from the shop is the ordinary case, and it
/// is fine - the fridge is what it needs once it is in. It is the whole afternoon in the sun that
/// ends it, and that is the one thing the reply has to say, because it is the part a person
/// cannot work out from "two hours out of the fridge". The reply names the food it read, so a
/// line about sausages is not answered about milk.
pub fn _in_the_car(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_words = V::Undef;
    let mut v_found = V::Undef;
    let mut v_hot = V::Undef;
    let mut v_where = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 5 /*   */), &rt::lower(&{ let o42 = rt::get(&v_reading, rt::k(K + 2 /* clean */))?; if rt::truthy(&o42) { o42 } else { rt::k(K + 0 /*  */).clone() } })?)?, rt::k(K + 5 /*   */))?;
    v_thing = V::None;
    'l44: for x43 in rt::iter(&V::tuple(vec![rt::g(n::G_LEFT_OUT_BOTTLE), rt::g(n::G_LEFT_OUT_DAIRY), rt::g(n::G_LEFT_OUT_MEAT), rt::g(n::G_LEFT_OUT_KEEP)]))? {
        v_words = x43;
        v_found = self::_names_any(&[v_text.clone(), v_words.clone()])?;
        if rt::truthy(&v_found) {
            v_thing = rt::index(&v_found, &V::Int(0))?;
            break 'l44;
        }
    }
    v_hot = V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 51).clone(), v_text.clone()], &[])?));
    if rt::is_none(&v_thing) {
        v_thing = rt::k(K + 52 /* food */).clone();
    }
    if rt::truthy(&v_hot) {
        return Ok(rt::method(rt::k(K + 53), "format", &[], &[("Thing", rt::method(&v_thing, "capitalize", &[], &[])?), ("thing", v_thing.clone())])?);
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 54 /* \\b(car|cars|boot|back seat|van|drive)\\b */).clone(), v_text.clone()], &[])?) {
        v_where = rt::k(K + 55).clone();
    } else {
        v_where = rt::k(K + 56).clone();
    }
    return Ok(rt::method(&rt::add(&v_where, rt::k(K + 57))?, "format", &[], &[("thing", v_thing.clone())])?);
}
static SIG__in_the_car: rt::Sig = rt::Sig { name: "_in_the_car", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// A marinade is meat in the fridge, not meat left on the side.
///
/// "I want to marinate chicken overnight" carried the words chicken and overnight and was
/// answered with the bin notice for chicken that sat out, which is the opposite of the question:
/// a marinade is meant to sit, and it sits in the fridge.
pub fn _marinate(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_meat = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 5 /*   */), &rt::lower(&{ let o45 = rt::get(&v_reading, rt::k(K + 2 /* clean */))?; if rt::truthy(&o45) { o45 } else { rt::k(K + 0 /*  */).clone() } })?)?, rt::k(K + 5 /*   */))?;
    v_meat = self::_names_any(&[v_text.clone(), rt::k(K + 58).clone()])?;
    if rt::truthy(&v_meat) {
        return Ok(rt::method(rt::k(K + 59), "format", &[], &[("thing", rt::index(&v_meat, &V::Int(0))?)])?);
    }
    return Ok(rt::k(K + 60).clone());
}
static SIG__marinate: rt::Sig = rt::Sig { name: "_marinate", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// True when a gadget is what the conversation is about, not the food in the line.
pub fn _a_gadget_in_the_talk(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_recent = V::Undef;
    if { let mut r46 = false;
    'g46: for x47 in rt::iter(&rt::g(n::G__GADGETS))? {
    let v_word = x47;
    if rt::contains(&rt::lower(&rt::str(&{ let o48 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o48) { o48 } else { rt::k(K + 0 /*  */).clone() } }))?, &v_word)? { r46 = true; break 'g46; }
    }
r46 } {
        return Ok(V::Bool(true));
    }
    v_turns = { let o49 = rt::get(&{ let o51 = v_memory.clone(); if rt::truthy(&o51) { o51 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 62 /* turns */))?; if rt::truthy(&o49) { o49 } else { rt::k(K + 61).clone() } };
    v_recent = V::list({ let mut l52: Vec<V> = Vec::new();
    for x53 in rt::iter(&rt::slice(&v_turns, &V::Int(-3), &V::None, &V::None)?)? {
    let v_one = x53;
    if !rt::isa(&v_one, &[B::dict]) { continue; }
    l52.push(rt::lower(&rt::str(&{ let o54 = rt::get(&v_one, rt::k(K + 63 /* user */))?; if rt::truthy(&o54) { o54 } else { rt::k(K + 0 /*  */).clone() } }))?);
    }
l52 });
    return Ok(V::Bool({ let mut r55 = false;
    'g55: for x56 in rt::iter(&v_recent)? {
    let v_line = x56;
    for x57 in rt::iter(&rt::g(n::G__GADGETS))? {
    let v_word = x57;
    if rt::contains(&v_line, &v_word)? { r55 = true; break 'g55; }
    }
    }
r55 }));
}
static SIG__a_gadget_in_the_talk: rt::Sig = rt::Sig { name: "_a_gadget_in_the_talk", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// How to get something hot into the fridge, said for the thing in the person's hand.
///
/// A pot of stew, a tub of leftovers and a bottle of warm milk cool at different speeds and are
/// eaten on different clocks, so the reply follows the object: an ask for the quick way gets the
/// sink of cold water first, cooked rice has its own hour and its own reason, milk is stood in a
/// jug of water, and a plate or a tub is spread shallow.
pub fn _cool_before_fridge(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    let mut v_said = V::Undef;
    let mut v_quick = V::Undef;
    v_words = rt::b(B::set, &[], &[])?;
    'l60: for x58 in rt::iter(&{ let o59 = rt::get(&v_understood, rt::k(K + 64 /* words */))?; if rt::truthy(&o59) { o59 } else { rt::k(K + 61).clone() } })? {
        v_word = x58;
        if rt::isa(&v_word, &[B::str]) {
            let _ = rt::method(&v_words, "add", &[rt::lower(&v_word)?], &[])?;
        }
    }
    v_said = rt::lower(&rt::str(&{ let o61 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o61) { o61 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if !rt::meets(&v_words, &rt::g(n::G__A_COOLING_SUBJECT))? {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_FAULT_IN_THE_FOOD), "search", &[rt::lower(&rt::str(&{ let o62 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o62) { o62 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::b(B::re_search, &[rt::k(K + 65).clone(), v_said.clone()], &[])?) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 66).clone(), v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_a_gadget_in_the_talk(&[v_memory.clone(), v_understood.clone()])?) {
        return Ok(V::None);
    }
    v_quick = rt::bit_and(&v_words, &rt::const_set(rt::k(K + 67), true))?;
    if rt::contains(&v_words, rt::k(K + 68 /* rice */))? {
        return Ok(rt::k(K + 69).clone());
    }
    if rt::meets(&v_words, &rt::const_set(rt::k(K + 70), true))? {
        return Ok(rt::k(K + 71).clone());
    }
    if rt::meets(&v_words, &rt::const_set(rt::k(K + 72), true))? {
        return Ok(rt::k(K + 73).clone());
    }
    if rt::truthy(&v_quick) {
        return Ok(rt::k(K + 74).clone());
    }
    if rt::meets(&v_words, &rt::const_set(rt::k(K + 75), true))? {
        return Ok(rt::k(K + 76).clone());
    }
    return Ok(rt::k(K + 77).clone());
}
static SIG__cool_before_fridge: rt::Sig = rt::Sig { name: "_cool_before_fridge", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line says what state the food is in, not only what state it is.
pub fn _says_the_state(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o66 = rt::get(&{ let o68 = v_understood.clone(); if rt::truthy(&o68) { o68 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o66) { o66 } else { { let o63 = rt::get(&{ let o65 = v_understood.clone(); if rt::truthy(&o65) { o65 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* text */))?; if rt::truthy(&o63) { o63 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    if rt::truthy(&rt::method(&rt::g(n::G__NOT_WANTING_TO_EAT), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__HOW_TO_MAKE_IT_SO), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__STATE_WORD), "search", &[v_said.clone()], &[])?)));
}
static SIG__says_the_state: rt::Sig = rt::Sig { name: "_says_the_state", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The verdict on food that has gone a bit past its best, said about the food in hand.
pub fn _past_its_best(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_named = V::Undef;
    let mut v_names = V::Undef;
    let mut v_said = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 5 /*   */), &rt::lower(&rt::str(&{ let o72 = rt::get(&{ let o74 = v_understood.clone(); if rt::truthy(&o74) { o74 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o72) { o72 } else { { let o69 = rt::get(&{ let o71 = v_understood.clone(); if rt::truthy(&o71) { o71 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* text */))?; if rt::truthy(&o69) { o69 } else { rt::k(K + 0 /*  */).clone() } } } }))?)?, rt::k(K + 5 /*   */))?;
    v_named = self::_names_any(&[v_text.clone(), rt::g(n::G_PAST_IT_PRODUCE)])?;
    if !rt::truthy(&v_named) {
        return Ok(V::None);
    }
    if { let mut r75 = false;
    'g75: for x76 in rt::iter(&rt::g(n::G_PAST_IT_BIN))? {
    let v_word = x76;
    if rt::contains(&v_text, &v_word)? { r75 = true; break 'g75; }
    }
r75 } {
        return Ok(rt::k(K + 78).clone());
    }
    'l78: for x77 in rt::iter(&rt::g(n::G_PAST_IT_KINDS))? {
        let w79 = x77;
        let u79 = rt::unpack(&w79, 2)?;
        v_names = u79[0].clone();
        v_said = u79[1].clone();
        if { let mut r80 = false;
        'g80: for x81 in rt::iter(&v_names)? {
        let v_word = x81;
        if rt::contains(&v_text, &v_word)? { r80 = true; break 'g80; }
        }
r80 } {
            return Ok(v_said.clone());
        }
    }
    return Ok(rt::g(n::G_PAST_IT_GENERAL));
}
static SIG__past_its_best: rt::Sig = rt::Sig { name: "_past_its_best", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// False when the line is the fridge or freezer being slow rather than a dish to cool.
pub fn the_cold_machine_and_not_the_dish(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::join(rt::k(K + 5 /*   */), { let mut l82: Vec<V> = Vec::new();
    for x83 in rt::iter(&{ let o84 = rt::get(&{ let o86 = v_understood.clone(); if rt::truthy(&o86) { o86 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 64 /* words */))?; if rt::truthy(&o84) { o84 } else { rt::k(K + 61).clone() } })? {
    let v_word = x83;
    l82.push(rt::lower(&rt::str(&v_word))?);
    }
l82 })?;
    if !rt::truthy(&v_said) {
        v_said = rt::lower(&rt::str(&{ let o90 = rt::get(&{ let o92 = v_understood.clone(); if rt::truthy(&o92) { o92 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o90) { o90 } else { { let o87 = rt::get(&{ let o89 = v_understood.clone(); if rt::truthy(&o89) { o89 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* text */))?; if rt::truthy(&o87) { o87 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    }
    return Ok(V::Bool(!(rt::truthy(&rt::method(&rt::g(n::G__COLD_MACHINE), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__IN_THE_DISH), "search", &[v_said.clone()], &[])?))));
}
static SIG_the_cold_machine_and_not_the_dish: rt::Sig = rt::Sig { name: "the_cold_machine_and_not_the_dish", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True unless the line says how long the dish has been in the fridge already.
pub fn a_cooling_question_not_a_keeping_one(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::join(rt::k(K + 5 /*   */), { let mut l93: Vec<V> = Vec::new();
    for x94 in rt::iter(&{ let o95 = rt::get(&{ let o97 = v_understood.clone(); if rt::truthy(&o97) { o97 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 64 /* words */))?; if rt::truthy(&o95) { o95 } else { rt::k(K + 61).clone() } })? {
    let v_word = x94;
    l93.push(rt::lower(&rt::str(&v_word))?);
    }
l93 })?;
    if !rt::truthy(&v_said) {
        v_said = rt::lower(&rt::str(&{ let o98 = rt::get(&{ let o100 = v_understood.clone(); if rt::truthy(&o100) { o100 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* text */))?; if rt::truthy(&o98) { o98 } else { rt::k(K + 0 /*  */).clone() } }))?;
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__A_PERIOD_OF_TIME), "search", &[v_said.clone()], &[])?)));
}
static SIG_a_cooling_question_not_a_keeping_one: rt::Sig = rt::Sig { name: "a_cooling_question_not_a_keeping_one", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False for a loaf that is dry or hard and says nothing about being spoilt.
pub fn _not_just_a_hard_loaf(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o104 = rt::get(&{ let o106 = v_understood.clone(); if rt::truthy(&o106) { o106 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o104) { o104 } else { { let o101 = rt::get(&{ let o103 = v_understood.clone(); if rt::truthy(&o103) { o103 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* text */))?; if rt::truthy(&o101) { o101 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    if !rt::truthy(&rt::method(&rt::g(n::G__DRY_LOAF), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__BREAD_SPOILT), "search", &[v_said.clone()], &[])?)));
}
static SIG__not_just_a_hard_loaf: rt::Sig = rt::Sig { name: "_not_just_a_hard_loaf", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the line asks how to stop a loaf going stale, not what to do with a stale one.
pub fn _not_how_to_keep_it_fresh(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o110 = rt::get(&{ let o112 = v_understood.clone(); if rt::truthy(&o112) { o112 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o110) { o110 } else { { let o107 = rt::get(&{ let o109 = v_understood.clone(); if rt::truthy(&o109) { o109 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* text */))?; if rt::truthy(&o107) { o107 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__HOW_TO_KEEP_IT_FRESH), "search", &[v_said.clone()], &[])?)));
}
static SIG__not_how_to_keep_it_fresh: rt::Sig = rt::Sig { name: "_not_how_to_keep_it_fresh", params: &["understood"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 79).clone());
    rt::gset(n::G_LEFT_OUT_KEEP, rt::k(K + 80).clone());
    rt::gset(n::G_LEFT_OUT_SOFT_CHEESE, rt::k(K + 81).clone());
    rt::gset(n::G_LEFT_OUT_DAIRY, rt::k(K + 82).clone());
    rt::gset(n::G_LEFT_OUT_BOTTLE, rt::k(K + 83).clone());
    rt::gset(n::G_LEFT_OUT_RICE, rt::k(K + 84).clone());
    rt::gset(n::G_LEFT_OUT_MEAT, rt::k(K + 85).clone());
    rt::gset(n::G_LEFT_OUT_EGG, rt::k(K + 86).clone());
    rt::gset(n::G_EGG_COOKED, rt::k(K + 87).clone());
    rt::gset(n::G_LEFT_OUT_ASK, rt::k(K + 88).clone());
    rt::gset(n::G_STILL_OK_ASK, rt::k(K + 89).clone());
    rt::gset(n::G_LEFT_OUT_PHRASE, V::tuple({ let mut l113: Vec<V> = Vec::new();
    for x114 in rt::iter(&rt::g_checked(n::G_LEFT_OUT_ASK, "LEFT_OUT_ASK")?)? {
    let v_phrase = x114;
    if !!rt::contains(rt::k(K + 90), &v_phrase)? { continue; }
    l113.push(v_phrase.clone());
    }
l113 }));
    rt::gset(n::G_OUT_OF_THE_FRIDGE, rt::k(K + 91).clone());
    rt::gset(n::G_soak_but_not_left_out, rt::def(&SIG_soak_but_not_left_out, vec![], self::soak_but_not_left_out));
    rt::gset(n::G__FREEZER_WORD, rt::pattern(rt::k(K + 92 /* \\bfreez(?:e|es|er|ers|ing|ed)?\\b|\\bfrozen\\b */), &V::Int(2))?);
    rt::gset(n::G__OUT_OF_THE_FREEZER, rt::pattern(rt::k(K + 93), &V::Int(2))?);
    rt::gset(n::G_soak_but_not_left_out_or_in_the_freezer, rt::def(&SIG_soak_but_not_left_out_or_in_the_freezer, vec![], self::soak_but_not_left_out_or_in_the_freezer));
    rt::gset(n::G__LEAVING_VERB, rt::k(K + 94 /* leave|leaves|leaving|left|forget|forgets|forgot|forgotten */).clone());
    rt::gset(n::G__LEAVING_OUT, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 95 /* (?:\\b(?: */), &rt::g_checked(n::G__LEAVING_VERB, "_LEAVING_VERB")?)?, rt::k(K + 96))?, &rt::g_checked(n::G__LEAVING_VERB, "_LEAVING_VERB")?)?, rt::k(K + 97))?, &V::Int(0))?);
    rt::gset(n::G_LEFT_OUT_FOODS, rt::b(B::tuple, &[rt::b(B::sorted, &[rt::bit_or(&rt::bit_or(&rt::bit_or(&rt::bit_or(&rt::bit_or(&rt::bit_or(&rt::bit_or(&rt::b(B::set, &[rt::g_checked(n::G_LEFT_OUT_MEAT, "LEFT_OUT_MEAT")?], &[])?, &rt::b(B::set, &[rt::g_checked(n::G_LEFT_OUT_RICE, "LEFT_OUT_RICE")?], &[])?)?, &rt::b(B::set, &[rt::g_checked(n::G_LEFT_OUT_DAIRY, "LEFT_OUT_DAIRY")?], &[])?)?, &rt::b(B::set, &[rt::g_checked(n::G_LEFT_OUT_KEEP, "LEFT_OUT_KEEP")?], &[])?)?, &rt::b(B::set, &[rt::g_checked(n::G_LEFT_OUT_SOFT_CHEESE, "LEFT_OUT_SOFT_CHEESE")?], &[])?)?, &rt::b(B::set, &[rt::g_checked(n::G_LEFT_OUT_EGG, "LEFT_OUT_EGG")?], &[])?)?, &rt::b(B::set, &[rt::g_checked(n::G_LEFT_OUT_BOTTLE, "LEFT_OUT_BOTTLE")?], &[])?)?, &rt::const_set(rt::k(K + 98), true))?], &[])?], &[])?);
    rt::gset(n::G__asks_if_it_is_still_all_right, rt::def(&SIG__asks_if_it_is_still_all_right, vec![], self::_asks_if_it_is_still_all_right));
    rt::gset(n::G__the_line_it_leans_on, rt::def(&SIG__the_line_it_leans_on, vec![], self::_the_line_it_leans_on));
    rt::gset(n::G_says_a_food_was_left_out, rt::def(&SIG_says_a_food_was_left_out, vec![], self::says_a_food_was_left_out));
    rt::gset(n::G__leaving_out, rt::def(&SIG__leaving_out, vec![], self::_leaving_out));
    rt::gset(n::G__COUNT_WORDS, rt::k(K + 99).clone());
    rt::gset(n::G__SPAN, rt::pattern(rt::k(K + 100), &V::Int(0))?);
    rt::gset(n::G__hours_out, rt::def(&SIG__hours_out, vec![], self::_hours_out));
    rt::gset(n::G__names_any, rt::def(&SIG__names_any, vec![], self::_names_any));
    rt::gset(n::G__agree, rt::def(&SIG__agree, vec![], self::_agree));
    rt::gset(n::G__how_long, rt::def(&SIG__how_long, vec![], self::_how_long));
    rt::gset(n::G__CHICKEN_OUT, rt::pattern(rt::k(K + 101 /* \\bchicken(?:s|ed|ing)?\\s+out\\b */), &V::Int(0))?);
    rt::gset(n::G__LEFTOVER_WORD, rt::pattern(rt::k(K + 102 /* \\b(?:left ?over|leftovers?|spare)\\b */), &V::Int(0))?);
    rt::gset(n::G__LEFT_OUT_WORD, rt::pattern(rt::k(K + 103), &V::Int(0))?);
    rt::gset(n::G__OUT_OF_PLACE_WORD, rt::pattern(rt::k(K + 104), &V::Int(0))?);
    rt::gset(n::G_COOKING_RESULT, rt::k(K + 105).clone());
    rt::gset(n::G__SAID_OUT, rt::pattern(rt::k(K + 106), &V::Int(2))?);
    rt::gset(n::G__TAKING_OUT, rt::pattern(rt::k(K + 107), &V::Int(0))?);
    rt::gset(n::G__SPENT_ON_THE_SIDE, rt::pattern(rt::k(K + 108), &V::Int(0))?);
    rt::gset(n::G__A_BIRD, rt::pattern(rt::k(K + 109 /* \\b(?:chicken|chickens|poultry)\\b */), &V::Int(0))?);
    rt::gset(n::G_BURNT_WORK, rt::k(K + 110).clone());
    rt::gset(n::G_BURNT_VESSEL, rt::k(K + 111).clone());
    rt::gset(n::G__left_out, rt::def(&SIG__left_out, vec![], self::_left_out));
    rt::gset(n::G__left_out_card, rt::def(&SIG__left_out_card, vec![], self::_left_out_card));
    rt::gset(n::G_the_still_ok_follow_up, rt::def(&SIG_the_still_ok_follow_up, vec![], self::the_still_ok_follow_up));
    rt::gset(n::G__the_left_out_follow_up, rt::def(&SIG__the_left_out_follow_up, vec![], self::_the_left_out_follow_up));
    rt::gset(n::G_SAYS_BIN, rt::k(K + 112).clone());
    rt::gset(n::G_HOW_IT_IS_KEEPING, rt::k(K + 113).clone());
    rt::gset(n::G_WHAT_TO_DO_WITH_IT, rt::pattern(rt::k(K + 114), &V::Int(2))?);
    rt::gset(n::G__the_food_it_just_said_to_bin, rt::def(&SIG__the_food_it_just_said_to_bin, vec![], self::_the_food_it_just_said_to_bin));
    rt::gset(n::G__the_follow_up, rt::def(&SIG__the_follow_up, vec![], self::_the_follow_up));
    rt::gset(n::G__in_the_car, rt::def(&SIG__in_the_car, vec![], self::_in_the_car));
    rt::gset(n::G__marinate, rt::def(&SIG__marinate, vec![], self::_marinate));
    rt::gset(n::G__A_FAULT_IN_THE_FOOD, rt::pattern(rt::k(K + 115), &V::Int(0))?);
    rt::gset(n::G__A_COOLING_SUBJECT, rt::b(B::frozenset, &[rt::k(K + 116).clone()], &[])?);
    rt::gset(n::G__GADGETS, rt::k(K + 117).clone());
    rt::gset(n::G__a_gadget_in_the_talk, rt::def(&SIG__a_gadget_in_the_talk, vec![], self::_a_gadget_in_the_talk));
    rt::gset(n::G__cool_before_fridge, rt::def(&SIG__cool_before_fridge, vec![], self::_cool_before_fridge));
    rt::gset(n::G_PAST_IT_PRODUCE, rt::k(K + 118).clone());
    rt::gset(n::G_PAST_IT_STATE, rt::k(K + 119).clone());
    rt::gset(n::G_PAST_IT_ASK, rt::k(K + 120).clone());
    rt::gset(n::G_PAST_IT_BIN, rt::k(K + 121).clone());
    rt::gset(n::G_PAST_IT_KINDS, rt::k(K + 122).clone());
    rt::gset(n::G_PAST_IT_GENERAL, rt::k(K + 123).clone());
    rt::gset(n::G__STATE_WORD, rt::pattern(&rt::add(&rt::add(rt::k(K + 124 /* \\b(?: */), &rt::join(rt::k(K + 125 /* | */), { let mut l115: Vec<V> = Vec::new();
    for x116 in rt::iter(&rt::b(B::sorted, &[rt::g_checked(n::G_PAST_IT_STATE, "PAST_IT_STATE")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
    let v_word = x116;
    l115.push(rt::b(B::re_escape, &[v_word.clone()], &[])?);
    }
l115 })?)?, rt::k(K + 126 /* )\\b */))?, &V::Int(0))?);
    rt::gset(n::G__NOT_WANTING_TO_EAT, rt::pattern(rt::k(K + 127), &V::Int(0))?);
    rt::gset(n::G__HOW_TO_MAKE_IT_SO, rt::pattern(rt::k(K + 128), &V::Int(0))?);
    rt::gset(n::G__says_the_state, rt::def(&SIG__says_the_state, vec![], self::_says_the_state));
    rt::gset(n::G__past_its_best, rt::def(&SIG__past_its_best, vec![], self::_past_its_best));
    rt::gset(n::G__A_PERIOD_OF_TIME, rt::pattern(rt::k(K + 129), &V::Int(0))?);
    rt::gset(n::G__COLD_MACHINE, rt::pattern(rt::k(K + 130), &V::Int(0))?);
    rt::gset(n::G__IN_THE_DISH, rt::pattern(rt::k(K + 131), &V::Int(0))?);
    rt::gset(n::G_the_cold_machine_and_not_the_dish, rt::def(&SIG_the_cold_machine_and_not_the_dish, vec![], self::the_cold_machine_and_not_the_dish));
    rt::gset(n::G_a_cooling_question_not_a_keeping_one, rt::def(&SIG_a_cooling_question_not_a_keeping_one, vec![], self::a_cooling_question_not_a_keeping_one));
    rt::gset(n::G__DRY_LOAF, rt::pattern(rt::k(K + 132), &V::Int(0))?);
    rt::gset(n::G__BREAD_SPOILT, rt::pattern(rt::k(K + 133), &V::Int(0))?);
    rt::gset(n::G__HOW_TO_KEEP_IT_FRESH, rt::pattern(rt::k(K + 134), &V::Int(0))?);
    rt::gset(n::G__not_just_a_hard_loaf, rt::def(&SIG__not_just_a_hard_loaf, vec![], self::_not_just_a_hard_loaf));
    rt::gset(n::G__not_how_to_keep_it_fresh, rt::def(&SIG__not_how_to_keep_it_fresh, vec![], self::_not_how_to_keep_it_fresh));
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_ENTRIES, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 135 /* cool-before-fridge */).clone(), rt::k(K + 136).clone(), rt::g(n::G__cool_before_fridge), rt::k(K + 137).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok({ let o117 = self::a_cooling_question_not_a_keeping_one(&[v_understood.clone()])?; if !rt::truthy(&o117) { o117 } else { self::the_cold_machine_and_not_the_dish(&[v_understood.clone()])? } })
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 138 /* food-left-out */).clone(), V::tuple(vec![rt::k(K + 139).clone(), rt::g_checked(n::G_LEFT_OUT_ASK, "LEFT_OUT_ASK")?]), rt::g(n::G__left_out), rt::k(K + 140).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G_soak_but_not_left_out_or_in_the_freezer), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 141 /* food-in-the-car */).clone(), rt::k(K + 142).clone(), rt::g(n::G__in_the_car), rt::k(K + 143).clone(), V::Int(3), rt::k(K + 144).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok(V::Bool(!{ let mut r118 = false;
    'g118: for x119 in rt::iter(rt::k(K + 145))? {
    let v_word = x119;
    if rt::contains(&rt::split(&rt::lower(&{ let o120 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o120) { o120 } else { rt::k(K + 0 /*  */).clone() } })?)?, &v_word)? { r118 = true; break 'g118; }
    }
r118 }))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 146 /* marinate-the-meat */).clone(), rt::k(K + 147).clone(), rt::g(n::G__marinate), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(8), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 148 /* fridge-order */).clone(), rt::k(K + 149).clone(), rt::k(K + 150).clone(), rt::k(K + 151).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 152 /* past-its-best */).clone(), V::tuple(vec![rt::g_checked(n::G_PAST_IT_PRODUCE, "PAST_IT_PRODUCE")?, rt::g_checked(n::G_PAST_IT_STATE, "PAST_IT_STATE")?, rt::g_checked(n::G_PAST_IT_ASK, "PAST_IT_ASK")?]), rt::g(n::G__past_its_best), rt::k(K + 153).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__says_the_state), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    init_1()?;
    Ok(())
}
