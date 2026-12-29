//! Generated from `bot/knowledge/kitchen_prep.py` by tools/py2rs.py.
//!
//! Kitchen prep: the small things you do before the cooking, not the cooking.
//!
//! The answers lane owns this domain. It holds two kinds of row, both about a step that happens
//! before anything goes in the pan or the oven.
//!
//! The room-temperature table: "room temperature" is two questions, how warm a bedroom should be and
//! what to do with a steak before cooking it. Neither cooking's tables nor sleep's could hold the
//! kitchen half without moving the rarity of a word a dozen other lines are weighed against -
//! "should I rest a steak" went to a different answer the moment it did - so the row lives in a table
//! of its own, keyed by the cut and the instruction.
//!
//! The step table: "do i need to sift flour", "do i have to peel the potatoes", "should i prick the
//! jacket potatoes", "do i need to score the pork skin". The person already knows what they are
//! cooking and is asking whether one step matters, and the answer is yes or no in the first words
//! with the one consequence that decides it. These lines were answered by a row that shared a word
//! with them and not the question: the vegetarian card for sifting flour, the coat card for a jacket
//! potato, the side dishes table for peeling, the red-meat limit for patting a steak dry. The step is
//! the question; the food only picks which sentence inside the answer.
//!
//! Only the steps with no card of their own are here. The cooking entries already answer resting
//! meat, soaking pulses, rinsing rice, washing mushrooms, pricking sausages, deseeding chillies,
//! greasing a tin, salting pasta water and marinating, and each row here stands down for exactly
//! those foods.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 209;
const K: u32 = 33775;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 17491;
    pub const G_last_user: u32 = 17492;
    pub const G_entry: u32 = 17493;
    pub const G_ANSWERS: u32 = 17494;
    pub const G__MEAT_ROWS: u32 = 17495;
    pub const G__SIFT: u32 = 17496;
    pub const G__PEEL: u32 = 17497;
    pub const G__PRICK: u32 = 17498;
    pub const G__SCORE: u32 = 17499;
    pub const G__BLANCH: u32 = 17500;
    pub const G__PARBOIL: u32 = 17501;
    pub const G__RINSE: u32 = 17502;
    pub const G__PAT: u32 = 17503;
    pub const G__TRIM: u32 = 17504;
    pub const G__ASK: u32 = 17505;
    pub const G__SCORE_ASK: u32 = 17506;
    pub const G__FOOD: u32 = 17507;
    pub const G__NOT_FOOD: u32 = 17508;
    pub const G__said: u32 = 17509;
    pub const G__asks_whether_the_step_is_needed: u32 = 17510;
    pub const G__how_or_whether: u32 = 17511;
    pub const G__patting_it_dry: u32 = 17512;
    pub const G__BLANCHABLE: u32 = 17513;
    pub const G__FREEZING: u32 = 17514;
    pub const G__a_step_the_turn_before: u32 = 17515;
    pub const G__a_freezing_question: u32 = 17516;
    pub const G__blanching_or_freezing: u32 = 17517;
    pub const G__says: u32 = 17518;
    pub const G__sift_reply: u32 = 17519;
    pub const G__peel_reply: u32 = 17520;
    pub const G__prick_reply: u32 = 17521;
    pub const G__score_reply: u32 = 17522;
    pub const G__blanch_reply: u32 = 17523;
    pub const G__parboil_reply: u32 = 17524;
    pub const G__rinse_reply: u32 = 17525;
    pub const G__pat_dry_reply: u32 = 17526;
    pub const G__trim_reply: u32 = 17527;
    pub const G__STEPS: u32 = 17528;
    pub const G__STEP_VERBS: u32 = 17529;
    pub const G__STEP_ROWS: u32 = 17530;
    pub const G_ENTRIES: u32 = 17531;
}


/// The line's own words, as the reading hands them over.
pub fn _said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_reading = V::Undef;
    let mut v_text = V::Undef;
    v_reading = { let o2 = v_understood.clone(); if rt::truthy(&o2) { o2 } else { V::dict(rt::Dict::default()) } };
    v_text = { let o3 = rt::get(&v_reading, rt::k(K + 1 /* clean */))?; if rt::truthy(&o3) { o3 } else { rt::get(&v_reading, rt::k(K + 0 /* text */))? } };
    if !rt::truthy(&v_text) {
        v_text = rt::join(rt::k(K + 2 /*   */), { let mut l4: Vec<V> = Vec::new();
        for x5 in rt::iter(&{ let o6 = rt::get(&v_reading, rt::k(K + 4 /* words */))?; if rt::truthy(&o6) { o6 } else { rt::k(K + 3).clone() } })? {
        let v_word = x5;
        l4.push(rt::str(&v_word));
        }
l4 })?;
    }
    return Ok(rt::add(&rt::add(rt::k(K + 2 /*   */), &rt::lower(&rt::str(&v_text))?)?, rt::k(K + 2 /*   */))?);
}
static SIG__said: rt::Sig = rt::Sig { name: "_said", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The row's guard: a food, an ask about the step, and nothing that is not food.
pub fn _asks_whether_the_step_is_needed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = self::_said(&[v_understood.clone()])?;
    if rt::truthy(&rt::method(&rt::g(n::G__NOT_FOOD), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G__FOOD), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r7 = false;
    'g7: for x8 in rt::iter(rt::k(K + 5))? {
    let v_word = x8;
    if rt::contains(&v_said, &v_word)? { r7 = true; break 'g7; }
    }
r7 }));
}
static SIG__asks_whether_the_step_is_needed: rt::Sig = rt::Sig { name: "_asks_whether_the_step_is_needed", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Scoring has no other card for meat, and a bare "how do i score pork skin" is the same
/// question asked as a method: this row's own reply answers it too.
pub fn _how_or_whether(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    if rt::truthy(&self::_asks_whether_the_step_is_needed(&[v_understood.clone()])?) {
        return Ok(V::Bool(true));
    }
    v_said = self::_said(&[v_understood.clone()])?;
    if (rt::truthy(&rt::method(&rt::g(n::G__NOT_FOOD), "search", &[v_said.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G__FOOD), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r9 = false;
    'g9: for x10 in rt::iter(rt::k(K + 6))? {
    let v_phrase = x10;
    if rt::contains(&v_said, &v_phrase)? { r9 = true; break 'g9; }
    }
r9 }));
}
static SIG__how_or_whether: rt::Sig = rt::Sig { name: "_how_or_whether", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Pat dry is two words with the thing in the middle: "should i pat the steak dry".
pub fn _patting_it_dry(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok({ let o11 = self::_asks_whether_the_step_is_needed(&[v_understood.clone()])?; if !rt::truthy(&o11) { o11 } else { V::Bool(rt::contains(&self::_said(&[v_understood.clone()])?, rt::k(K + 7 /*  dry */))?) } });
}
static SIG__patting_it_dry: rt::Sig = rt::Sig { name: "_patting_it_dry", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the turn before was a step about food, so a bare "and if im freezing them" has
/// both the food and the step to lean on. The subject of a follow-up is the turn before it.
pub fn _a_step_the_turn_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_earlier = V::Undef;
    v_earlier = if !rt::is_none(&v_memory) { crate::memory::last_user(&[v_memory.clone(), V::Int(1)])? } else { rt::k(K + 8 /*  */).clone() };
    v_earlier = rt::add(&rt::add(rt::k(K + 2 /*   */), &rt::lower(&rt::method(rt::k(K + 2 /*   */), "join", &[rt::split(&rt::str(&{ let o12 = v_earlier.clone(); if rt::truthy(&o12) { o12 } else { rt::k(K + 8 /*  */).clone() } }))?], &[])?)?)?, rt::k(K + 2 /*   */))?;
    if (!rt::truthy(&rt::strip(&v_earlier)?) || rt::truthy(&rt::method(&rt::g(n::G__NOT_FOOD), "search", &[v_earlier.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G__FOOD), "search", &[v_earlier.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r13 = false;
    'g13: for x14 in rt::iter(&rt::g(n::G__STEP_VERBS))? {
    let v_forms = x14;
    if rt::truthy(&rt::call(&rt::g(n::G__says), &{ let mut i15: Vec<V> = Vec::new();
i15.push(v_earlier.clone());
i15.extend(rt::collect(&v_forms)?); i15 }, &[])?) { r13 = true; break 'g13; }
    }
r13 }));
}
static SIG__a_step_the_turn_before: rt::Sig = rt::Sig { name: "_a_step_the_turn_before", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// A question about the freezer: the word for it, and it is not about something else.
pub fn _a_freezing_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = self::_said(&[v_understood.clone()])?;
    if (rt::truthy(&rt::method(&rt::g(n::G__NOT_FOOD), "search", &[v_said.clone()], &[])?) || !rt::truthy(&rt::call(&rt::g(n::G__says), &{ let mut i16: Vec<V> = Vec::new();
i16.push(v_said.clone());
i16.extend(rt::collect(&rt::g(n::G__FREEZING))?); i16 }, &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_says(&[v_said.clone(), V::tuple(vec![rt::k(K + 9 /* potato */).clone(), rt::k(K + 10 /* potatoes */).clone(), rt::k(K + 11 /* chips */).clone(), rt::k(K + 12 /* chip */).clone(), rt::k(K + 13 /* fries */).clone()])])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__BLANCHABLE), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((!rt::truthy(&rt::method(&rt::g(n::G__FOOD), "search", &[v_said.clone()], &[])?) && { let mut r19 = false;
    'g19: for x20 in rt::iter(rt::k(K + 14))? {
    let v_phrase = x20;
    if rt::contains(&v_said, &v_phrase)? { r19 = true; break 'g19; }
    }
r19 })));
}
static SIG__a_freezing_question: rt::Sig = rt::Sig { name: "_a_freezing_question", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The blanch row's guard: whether to blanch, or what to do about the freezer, which is the
/// same step asked about keeping instead of eating.
pub fn _blanching_or_freezing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok({ let o21 = self::_asks_whether_the_step_is_needed(&[v_understood.clone()])?; if rt::truthy(&o21) { o21 } else { self::_a_freezing_question(&[v_understood.clone()])? } });
}
static SIG__blanching_or_freezing: rt::Sig = rt::Sig { name: "_blanching_or_freezing", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _says(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_words = a[1].clone();
    return Ok(V::Bool({ let mut r22 = false;
    'g22: for x23 in rt::iter(&v_words)? {
    let v_word = x23;
    if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 15 /* \\b */), &v_word)?, rt::k(K + 15 /* \\b */))?, v_said.clone()], &[])?) { r22 = true; break 'g22; }
    }
r22 }));
}
static SIG__says: rt::Sig = rt::Sig { name: "_says", params: &["said"], positional: 1, vararg: true, kwarg: false };

pub fn _sift_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = self::_said(&[v_understood.clone()])?;
    if rt::truthy(&self::_says(&[v_said.clone(), V::tuple(vec![rt::k(K + 16 /* icing sugar */).clone(), rt::k(K + 17 /* powdered sugar */).clone(), rt::k(K + 18 /* icing */).clone()])])?) {
        return Ok(rt::k(K + 19).clone());
    }
    if rt::truthy(&self::_says(&[v_said.clone(), V::tuple(vec![rt::k(K + 20 /* cocoa */).clone()])])?) {
        return Ok(rt::k(K + 21).clone());
    }
    return Ok(rt::k(K + 22).clone());
}
static SIG__sift_reply: rt::Sig = rt::Sig { name: "_sift_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _peel_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = self::_said(&[v_understood.clone()])?;
    if rt::truthy(&self::_says(&[v_said.clone(), V::tuple(vec![rt::k(K + 23 /* mash */).clone(), rt::k(K + 24 /* mashed */).clone()])])?) {
        return Ok(rt::k(K + 25).clone());
    }
    if rt::truthy(&self::_says(&[v_said.clone(), V::tuple(vec![rt::k(K + 26 /* roast */).clone(), rt::k(K + 27 /* roasting */).clone(), rt::k(K + 28 /* roastie */).clone(), rt::k(K + 29 /* roasties */).clone(), rt::k(K + 30 /* oven */).clone()])])?) {
        return Ok(rt::k(K + 31).clone());
    }
    if rt::truthy(&self::_says(&[v_said.clone(), V::tuple(vec![rt::k(K + 32 /* boil */).clone(), rt::k(K + 33 /* boiling */).clone(), rt::k(K + 34 /* boiled */).clone(), rt::k(K + 35 /* salad */).clone(), rt::k(K + 35 /* salad */).clone()])])?) {
        return Ok(rt::k(K + 36).clone());
    }
    if rt::truthy(&self::_says(&[v_said.clone(), V::tuple(vec![rt::k(K + 37 /* butternut */).clone(), rt::k(K + 38 /* squash */).clone(), rt::k(K + 39 /* pumpkin */).clone()])])?) {
        return Ok(rt::k(K + 40).clone());
    }
    if rt::truthy(&self::_says(&[v_said.clone(), V::tuple(vec![rt::k(K + 41 /* beetroot */).clone()])])?) {
        return Ok(rt::k(K + 42).clone());
    }
    if rt::truthy(&self::_says(&[v_said.clone(), V::tuple(vec![rt::k(K + 43 /* sweet potato */).clone(), rt::k(K + 44 /* sweet potatoes */).clone()])])?) {
        return Ok(rt::k(K + 45).clone());
    }
    if rt::truthy(&self::_says(&[v_said.clone(), V::tuple(vec![rt::k(K + 46 /* cucumber */).clone(), rt::k(K + 47 /* cucumbers */).clone()])])?) {
        return Ok(rt::k(K + 48).clone());
    }
    if rt::truthy(&self::_says(&[v_said.clone(), V::tuple(vec![rt::k(K + 49 /* carrot */).clone(), rt::k(K + 50 /* carrots */).clone(), rt::k(K + 51 /* parsnip */).clone(), rt::k(K + 52 /* parsnips */).clone(), rt::k(K + 53 /* swede */).clone(), rt::k(K + 54 /* turnip */).clone()])])?) {
        return Ok(rt::k(K + 55).clone());
    }
    if rt::truthy(&self::_says(&[v_said.clone(), V::tuple(vec![rt::k(K + 56 /* tomato */).clone(), rt::k(K + 57 /* tomatoes */).clone()])])?) {
        return Ok(rt::k(K + 58).clone());
    }
    return Ok(rt::k(K + 59).clone());
}
static SIG__peel_reply: rt::Sig = rt::Sig { name: "_peel_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _prick_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = self::_said(&[v_understood.clone()])?;
    if rt::truthy(&self::_says(&[v_said.clone(), V::tuple(vec![rt::k(K + 9 /* potato */).clone(), rt::k(K + 10 /* potatoes */).clone(), rt::k(K + 60 /* jacket */).clone(), rt::k(K + 61 /* jackets */).clone(), rt::k(K + 62 /* spud */).clone(), rt::k(K + 63 /* spuds */).clone()])])?) {
        return Ok(rt::k(K + 64).clone());
    }
    return Ok(rt::k(K + 65).clone());
}
static SIG__prick_reply: rt::Sig = rt::Sig { name: "_prick_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _score_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = self::_said(&[v_understood.clone()])?;
    if rt::truthy(&self::_says(&[v_said.clone(), V::tuple(vec![rt::k(K + 66 /* pork */).clone(), rt::k(K + 67 /* crackling */).clone(), rt::k(K + 68 /* belly */).clone(), rt::k(K + 69 /* shoulder */).clone()])])?) {
        return Ok(rt::k(K + 70).clone());
    }
    if rt::truthy(&self::_says(&[v_said.clone(), V::tuple(vec![rt::k(K + 71 /* bread */).clone(), rt::k(K + 72 /* dough */).clone(), rt::k(K + 73 /* loaf */).clone(), rt::k(K + 74 /* sourdough */).clone()])])?) {
        return Ok(rt::k(K + 75).clone());
    }
    if rt::truthy(&self::_says(&[v_said.clone(), V::tuple(vec![rt::k(K + 76 /* sausage */).clone(), rt::k(K + 77 /* sausages */).clone(), rt::k(K + 78 /* chipolata */).clone(), rt::k(K + 79 /* chipolatas */).clone(), rt::k(K + 80 /* black pudding */).clone()])])?) {
        return Ok(rt::k(K + 81).clone());
    }
    if rt::truthy(&self::_says(&[v_said.clone(), V::tuple(vec![rt::k(K + 82 /* fish */).clone(), rt::k(K + 83 /* salmon */).clone(), rt::k(K + 84 /* cod */).clone(), rt::k(K + 85 /* bass */).clone(), rt::k(K + 86 /* trout */).clone(), rt::k(K + 87 /* skin */).clone()])])?) {
        return Ok(rt::k(K + 88).clone());
    }
    return Ok(rt::k(K + 89).clone());
}
static SIG__score_reply: rt::Sig = rt::Sig { name: "_score_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _blanch_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = self::_said(&[v_understood.clone()])?;
    if rt::truthy(&rt::call(&rt::g(n::G__says), &{ let mut i24: Vec<V> = Vec::new();
i24.push(v_said.clone());
i24.extend(rt::collect(&rt::g(n::G__FREEZING))?); i24 }, &[])?) {
        if rt::truthy(&self::_says(&[v_said.clone(), V::tuple(vec![rt::k(K + 9 /* potato */).clone(), rt::k(K + 10 /* potatoes */).clone(), rt::k(K + 11 /* chips */).clone(), rt::k(K + 12 /* chip */).clone(), rt::k(K + 13 /* fries */).clone()])])?) {
            return Ok(V::None);
        }
        if !(rt::truthy(&rt::method(&rt::g(n::G__BLANCHABLE), "search", &[v_said.clone()], &[])?) || rt::truthy(&self::_a_step_the_turn_before(&[v_memory.clone()])?)) {
            return Ok(V::None);
        }
        return Ok(rt::k(K + 90).clone());
    }
    if rt::truthy(&self::_says(&[v_said.clone(), V::tuple(vec![rt::k(K + 91 /* almond */).clone(), rt::k(K + 92 /* almonds */).clone(), rt::k(K + 93 /* nut */).clone(), rt::k(K + 94 /* nuts */).clone(), rt::k(K + 95 /* hazelnut */).clone(), rt::k(K + 96 /* hazelnuts */).clone(), rt::k(K + 97 /* walnut */).clone(), rt::k(K + 98 /* walnuts */).clone(), rt::k(K + 99 /* pistachio */).clone(), rt::k(K + 100 /* pistachios */).clone()])])?) {
        return Ok(rt::k(K + 101).clone());
    }
    if rt::truthy(&self::_says(&[v_said.clone(), V::tuple(vec![rt::k(K + 9 /* potato */).clone(), rt::k(K + 10 /* potatoes */).clone(), rt::k(K + 11 /* chips */).clone(), rt::k(K + 12 /* chip */).clone(), rt::k(K + 13 /* fries */).clone()])])?) {
        return Ok(rt::k(K + 102).clone());
    }
    if rt::truthy(&self::_says(&[v_said.clone(), V::tuple(vec![rt::k(K + 56 /* tomato */).clone(), rt::k(K + 57 /* tomatoes */).clone()])])?) {
        return Ok(rt::k(K + 103).clone());
    }
    return Ok(rt::k(K + 104).clone());
}
static SIG__blanch_reply: rt::Sig = rt::Sig { name: "_blanch_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _parboil_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    return Ok(rt::k(K + 105).clone());
}
static SIG__parboil_reply: rt::Sig = rt::Sig { name: "_parboil_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _rinse_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = self::_said(&[v_understood.clone()])?;
    if rt::truthy(&self::_says(&[v_said.clone(), V::tuple(vec![rt::k(K + 106 /* quinoa */).clone()])])?) {
        return Ok(rt::k(K + 107).clone());
    }
    if rt::truthy(&self::_says(&[v_said.clone(), V::tuple(vec![rt::k(K + 108 /* barley */).clone(), rt::k(K + 109 /* pearl barley */).clone(), rt::k(K + 110 /* bulgur */).clone(), rt::k(K + 111 /* couscous */).clone(), rt::k(K + 112 /* lentil */).clone(), rt::k(K + 113 /* lentils */).clone()])])?) {
        return Ok(rt::k(K + 114).clone());
    }
    return Ok(rt::k(K + 115).clone());
}
static SIG__rinse_reply: rt::Sig = rt::Sig { name: "_rinse_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _pat_dry_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    return Ok(rt::k(K + 116).clone());
}
static SIG__pat_dry_reply: rt::Sig = rt::Sig { name: "_pat_dry_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _trim_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = self::_said(&[v_understood.clone()])?;
    if rt::truthy(&self::_says(&[v_said.clone(), V::tuple(vec![rt::k(K + 117 /* steak */).clone(), rt::k(K + 118 /* beef */).clone(), rt::k(K + 66 /* pork */).clone(), rt::k(K + 119 /* lamb */).clone(), rt::k(K + 120 /* chicken */).clone(), rt::k(K + 121 /* meat */).clone(), rt::k(K + 122 /* joint */).clone(), rt::k(K + 123 /* gammon */).clone()])])?) {
        return Ok(rt::k(K + 124).clone());
    }
    if rt::truthy(&self::_says(&[v_said.clone(), V::tuple(vec![rt::k(K + 125 /* asparagus */).clone()])])?) {
        return Ok(rt::k(K + 126).clone());
    }
    if rt::truthy(&self::_says(&[v_said.clone(), V::tuple(vec![rt::k(K + 127 /* leek */).clone(), rt::k(K + 128 /* leeks */).clone()])])?) {
        return Ok(rt::k(K + 129).clone());
    }
    if rt::truthy(&self::_says(&[v_said.clone(), V::tuple(vec![rt::k(K + 130 /* celery */).clone()])])?) {
        return Ok(rt::k(K + 131).clone());
    }
    return Ok(rt::k(K + 132).clone());
}
static SIG__trim_reply: rt::Sig = rt::Sig { name: "_trim_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_last_user, rt::import_from(crate::memory::ID, "last_user")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 133).clone());
    rt::gset(n::G__MEAT_ROWS, V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 134 /* meat-room-temperature */).clone(), rt::k(K + 135).clone(), rt::k(K + 136).clone(), rt::k(K + 137).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]));
    rt::gset(n::G__SIFT, rt::k(K + 138).clone());
    rt::gset(n::G__PEEL, rt::k(K + 139).clone());
    rt::gset(n::G__PRICK, rt::k(K + 140).clone());
    rt::gset(n::G__SCORE, rt::k(K + 141).clone());
    rt::gset(n::G__BLANCH, rt::k(K + 142).clone());
    rt::gset(n::G__PARBOIL, rt::k(K + 143).clone());
    rt::gset(n::G__RINSE, rt::k(K + 144).clone());
    rt::gset(n::G__PAT, rt::k(K + 145).clone());
    rt::gset(n::G__TRIM, rt::k(K + 146).clone());
    rt::gset(n::G__ASK, rt::k(K + 147).clone());
    rt::gset(n::G__SCORE_ASK, rt::add(&rt::g_checked(n::G__ASK, "_ASK")?, rt::k(K + 148))?);
    rt::gset(n::G__FOOD, rt::pattern(rt::k(K + 149), &V::Int(0))?);
    rt::gset(n::G__NOT_FOOD, rt::pattern(rt::k(K + 150), &V::Int(0))?);
    rt::gset(n::G__said, rt::def(&SIG__said, vec![], self::_said));
    rt::gset(n::G__asks_whether_the_step_is_needed, rt::def(&SIG__asks_whether_the_step_is_needed, vec![], self::_asks_whether_the_step_is_needed));
    rt::gset(n::G__how_or_whether, rt::def(&SIG__how_or_whether, vec![], self::_how_or_whether));
    rt::gset(n::G__patting_it_dry, rt::def(&SIG__patting_it_dry, vec![], self::_patting_it_dry));
    rt::gset(n::G__BLANCHABLE, rt::pattern(rt::k(K + 151), &V::Int(0))?);
    rt::gset(n::G__FREEZING, rt::k(K + 152).clone());
    rt::gset(n::G__a_step_the_turn_before, rt::def(&SIG__a_step_the_turn_before, vec![], self::_a_step_the_turn_before));
    rt::gset(n::G__a_freezing_question, rt::def(&SIG__a_freezing_question, vec![], self::_a_freezing_question));
    rt::gset(n::G__blanching_or_freezing, rt::def(&SIG__blanching_or_freezing, vec![], self::_blanching_or_freezing));
    rt::gset(n::G__says, rt::def(&SIG__says, vec![], self::_says));
    rt::gset(n::G__sift_reply, rt::def(&SIG__sift_reply, vec![], self::_sift_reply));
    rt::gset(n::G__peel_reply, rt::def(&SIG__peel_reply, vec![], self::_peel_reply));
    rt::gset(n::G__prick_reply, rt::def(&SIG__prick_reply, vec![], self::_prick_reply));
    rt::gset(n::G__score_reply, rt::def(&SIG__score_reply, vec![], self::_score_reply));
    rt::gset(n::G__blanch_reply, rt::def(&SIG__blanch_reply, vec![], self::_blanch_reply));
    rt::gset(n::G__parboil_reply, rt::def(&SIG__parboil_reply, vec![], self::_parboil_reply));
    rt::gset(n::G__rinse_reply, rt::def(&SIG__rinse_reply, vec![], self::_rinse_reply));
    rt::gset(n::G__pat_dry_reply, rt::def(&SIG__pat_dry_reply, vec![], self::_pat_dry_reply));
    rt::gset(n::G__trim_reply, rt::def(&SIG__trim_reply, vec![], self::_trim_reply));
    rt::gset(n::G__STEPS, V::tuple(vec![V::tuple(vec![rt::k(K + 153 /* sift */).clone(), rt::g_checked(n::G__SIFT, "_SIFT")?, rt::g(n::G__sift_reply), rt::k(K + 3).clone(), V::None, V::Int(1)]), V::tuple(vec![rt::k(K + 154 /* peel */).clone(), rt::g_checked(n::G__PEEL, "_PEEL")?, rt::g(n::G__peel_reply), rt::k(K + 155).clone(), V::None, V::Int(3)]), V::tuple(vec![rt::k(K + 156 /* prick */).clone(), rt::g_checked(n::G__PRICK, "_PRICK")?, rt::g(n::G__prick_reply), rt::k(K + 157).clone(), V::None, V::Int(1)]), V::tuple(vec![rt::k(K + 158 /* score */).clone(), rt::g_checked(n::G__SCORE, "_SCORE")?, rt::g(n::G__score_reply), rt::k(K + 159).clone(), rt::g(n::G__how_or_whether), V::Int(3), rt::g_checked(n::G__SCORE_ASK, "_SCORE_ASK")?]), V::tuple(vec![rt::k(K + 160 /* rinse */).clone(), rt::g_checked(n::G__RINSE, "_RINSE")?, rt::g(n::G__rinse_reply), rt::k(K + 161).clone(), V::None, V::Int(1)]), V::tuple(vec![rt::k(K + 162 /* blanch */).clone(), rt::add(&rt::g_checked(n::G__BLANCH, "_BLANCH")?, &rt::g_checked(n::G__FREEZING, "_FREEZING")?)?, rt::g(n::G__blanch_reply), rt::k(K + 3).clone(), rt::g(n::G__blanching_or_freezing), V::Int(2)]), V::tuple(vec![rt::k(K + 163 /* parboil */).clone(), rt::g_checked(n::G__PARBOIL, "_PARBOIL")?, rt::g(n::G__parboil_reply), rt::k(K + 3).clone(), V::None, V::Int(1)]), V::tuple(vec![rt::k(K + 164 /* pat-dry */).clone(), rt::g_checked(n::G__PAT, "_PAT")?, rt::g(n::G__pat_dry_reply), rt::k(K + 3).clone(), rt::g(n::G__patting_it_dry), V::Int(2)]), V::tuple(vec![rt::k(K + 165 /* trim */).clone(), rt::g_checked(n::G__TRIM, "_TRIM")?, rt::g(n::G__trim_reply), rt::k(K + 3).clone(), V::None, V::Int(1)])]));
    rt::gset(n::G__STEP_VERBS, V::tuple({ let mut l25: Vec<V> = Vec::new();
    for x26 in rt::iter(&rt::g_checked(n::G__STEPS, "_STEPS")?)? {
    let v_row = x26;
    l25.push(rt::index(&v_row, &V::Int(1))?);
    }
l25 }));
    rt::gset(n::G__STEP_ROWS, V::list({ let mut l27: Vec<V> = Vec::new();
    for x28 in rt::iter(&V::list({ let mut l29: Vec<V> = Vec::new();
    for x30 in rt::iter(&rt::g_checked(n::G__STEPS, "_STEPS")?)? {
    let v_row = x30;
    l29.push(if rt::eq(&V::int(rt::len(&v_row)?), &V::Int(6)) { rt::add(&v_row, rt::k(K + 166))? } else { v_row.clone() });
    }
l29 }))? {
    let u31 = rt::unpack(&x28, 7)?;
    let v__id = u31[0].clone();
    let v__forms = u31[1].clone();
    let v__reply = u31[2].clone();
    let v__avoid = u31[3].clone();
    let v__guard = u31[4].clone();
    let v__bias = u31[5].clone();
    let v__ask = u31[6].clone();
    l27.push(crate::knowledge::lookup::entry(&[rt::add(rt::k(K + 167 /* prep- */), &v__id)?, V::tuple(vec![v__forms.clone(), { let o32 = v__ask.clone(); if rt::truthy(&o32) { o32 } else { rt::g_checked(n::G__ASK, "_ASK")? } }]), v__reply.clone(), v__avoid.clone(), v__bias.clone(), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), if rt::is_none(&v__guard) { rt::g(n::G__asks_whether_the_step_is_needed) } else { v__guard.clone() }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    }
l27 }));
    rt::gset(n::G_ENTRIES, rt::add(&rt::g_checked(n::G__MEAT_ROWS, "_MEAT_ROWS")?, &rt::g_checked(n::G__STEP_ROWS, "_STEP_ROWS")?)?);
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
