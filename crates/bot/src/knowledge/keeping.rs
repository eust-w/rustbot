//! Generated from `bot/knowledge/keeping.py` by tools/py2rs.py.
//!
//! Shelf life: the store cupboard, the salad drawer and the salad.
//!
//! "What can I do with celery" and "how long does celery keep" are the same food and two different
//! questions. `bot/knowledge/cooking.py` answers the first (one dish per ingredient) and its `KEEPS`
//! table answers the second for the fresh things in the fridge; this domain is the same kind of
//! table for the foods that table does not name yet. It is a table, not a mechanism: the key words,
//! the stand-downs and the `entry` shape are imported from `cooking.py`, so there is one set of
//! keeping words in the bot and a row here is data.
//!
//! The rule for a row is the one the table has: reply is concrete, leads with the answer, and gives
//! the number (how long, how cold, how soon). A line that is not a shelf-life question passes, which
//! here means the row names the food and a keeping word - "is celery healthy" is a nutrition
//! question with a different answer, so those words take the line away from the table.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 203;
const K: u32 = 33276;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 17317;
    pub const G_COOKED_WORDS: u32 = 17318;
    pub const G_COOKING_WORDS: u32 = 17319;
    pub const G_KEEP_WORDS: u32 = 17320;
    pub const G_USE_UP_WORDS: u32 = 17321;
    pub const G_KEEP_QUALITY_WORDS: u32 = 17322;
    pub const G_DISH_ASK: u32 = 17323;
    pub const G_PACK_DATE: u32 = 17324;
    pub const G_entry: u32 = 17325;
    pub const G_ANSWERS: u32 = 17326;
    pub const G_KEEP_NOT_KEEPING: u32 = 17327;
    pub const G_OATS_BAG: u32 = 17328;
    pub const G_OATS_COOKED: u32 = 17329;
    pub const G__oats_kept: u32 = 17330;
    pub const G_ROWS: u32 = 17331;
    pub const G_PROBLEM_ONLY: u32 = 17332;
    pub const G_LONG_WORDS: u32 = 17333;
    pub const G_KEEPING_KEY: u32 = 17334;
    pub const G_COOK_LINE_WORDS: u32 = 17335;
    pub const G_FOLLOW_UP_WORDS: u32 = 17336;
    pub const G_FLOP_WORDS: u32 = 17337;
    pub const G__MUSH_VERDICT: u32 = 17338;
    pub const G__MUSH_FIX: u32 = 17339;
    pub const G__EATING_WORDS: u32 = 17340;
    pub const G__slimy_mushrooms: u32 = 17341;
    pub const G_FIX_FIRST: u32 = 17342;
    pub const G_KEEP_NOT_MEDICINE: u32 = 17343;
    pub const G_KEEP_NOT_SLEEP: u32 = 17344;
    pub const G_DISH_WORDS: u32 = 17345;
    pub const G_GROWING_WORDS: u32 = 17346;
    pub const G_FEEDING_WORDS: u32 = 17347;
    pub const G__STAND_DOWN: u32 = 17348;
    pub const G_CALENDAR_DATE: u32 = 17349;
    pub const G_DATING_DATE: u32 = 17350;
    pub const G_ROW_STAND_DOWN: u32 = 17351;
    pub const G_ROW_COOK_FORMS: u32 = 17352;
    pub const G_COOKED_IN_THE_ROW: u32 = 17353;
    pub const G_COOKED_VEG_NAMES: u32 = 17354;
    pub const G_COOKED_VEG_COOK_WORDS: u32 = 17355;
    pub const G_COOKED_VEG_REPLY: u32 = 17356;
    pub const G_KEEP_TECHNIQUE: u32 = 17357;
    pub const G_COOKED_VEG_STAND_DOWN: u32 = 17358;
    pub const G__DAY_AFTER: u32 = 17359;
    pub const G__DAY_AFTER_FOODS: u32 = 17360;
    pub const G__DAY_AFTER_AVOID: u32 = 17361;
    pub const G_FREEZE_WORDS: u32 = 17362;
    pub const G_FREEZE_SWEETS: u32 = 17363;
    pub const G_FREEZE_SWEET_NAMES: u32 = 17364;
    pub const G_FREEZE_SWEET_AVOID: u32 = 17365;
    pub const G__freeze_a_sweet: u32 = 17366;
    pub const G__DAY_AFTER_ENTRY: u32 = 17367;
    pub const G_PASTA_SAUCE_WORDS: u32 = 17368;
    pub const G_SAUCE_KEEPING_WORDS: u32 = 17369;
    pub const G__pasta_sauce_keep: u32 = 17370;
    pub const G_DATES_OWN: u32 = 17371;
    pub const G_YOGHURT: u32 = 17372;
    pub const G_DATE_ASK: u32 = 17373;
    pub const G_DATE_ROWS: u32 = 17374;
    pub const G_STORECUPBOARD_KEEP: u32 = 17375;
    pub const G_SC_KEEP_ASKS: u32 = 17376;
    pub const G__LAST_TIME: u32 = 17377;
    pub const G__CLEANING_WITH_IT: u32 = 17378;
    pub const G_SC_KEEP_AVOID: u32 = 17379;
    pub const G__storecupboard_keep: u32 = 17380;
    pub const G_SC_KEEP_NAMES: u32 = 17381;
    pub const G_DATED_STAND_DOWN: u32 = 17382;
    pub const G__kept_a_while: u32 = 17383;
    pub const G__dated_row: u32 = 17384;
    pub const G_ENTRIES: u32 = 17385;
    pub const G_CUT_WORDS: u32 = 17386;
    pub const G_CUT_OUT_FOR: u32 = 17387;
    pub const G__cut_out_for_is_an_aptitude: u32 = 17388;
    pub const G_WHEN_WORDS: u32 = 17389;
    pub const G_THAW_WORDS: u32 = 17390;
    pub const G_REFREEZE_WORDS: u32 = 17391;
    pub const G_TIMES_A_THAW: u32 = 17392;
    pub const G_ASKS_HOW_LONG: u32 = 17393;
    pub const G__a_thaw_that_is_a_job: u32 = 17394;
    pub const G_COLD_NOT: u32 = 17395;
    pub const G_COLD_REPLIES: u32 = 17396;
    pub const G_CHEESE_NAMES: u32 = 17397;
    pub const G_STORE_ASKS: u32 = 17398;
    pub const G_MOULD_WORDS: u32 = 17399;
    pub const G_SOFT_CHEESES: u32 = 17400;
    pub const G_BLUE_CHEESES: u32 = 17401;
    pub const G__cheese_mould: u32 = 17402;
    pub const G_UNDER_RIPE: u32 = 17403;
    pub const G_RIPEN_WORDS: u32 = 17404;
    pub const G_RIPEN_TABLE: u32 = 17405;
    pub const G_KEEP_ASKS: u32 = 17406;
    pub const G_RIPEN_ASKS: u32 = 17407;
    pub const G_TELL_ASKS: u32 = 17408;
    pub const G_RIPEN_ASIDE: u32 = 17409;
    pub const G__ripen_lead: u32 = 17410;
    pub const G__ripens: u32 = 17411;
    pub const G_UNRIPE_STATED: u32 = 17412;
    pub const G__RIPEN_ASIDE_KEEPING: u32 = 17413;
    pub const G__STAND_DOWN_HARD: u32 = 17414;
    pub const G__ripen_haystack: u32 = 17415;
    pub const G__ripen_row_for: u32 = 17416;
    pub const G__ripen_from_the_chat: u32 = 17417;
    pub const G__NOT_A_FRUIT: u32 = 17418;
    pub const G__CRUNCH_FOODS: u32 = 17419;
    pub const G__CRUNCH_STATE: u32 = 17420;
    pub const G__CRUNCH_OWN: u32 = 17421;
    pub const G__CRUNCH_VERDICT: u32 = 17422;
    pub const G__CRUNCH_FIX: u32 = 17423;
    pub const G__CRUNCH_KEEP: u32 = 17424;
    pub const G__YOGHURT_WHEY: u32 = 17425;
    pub const G__YOGHURT_FIX: u32 = 17426;
    pub const G__SALT_CLUMPS: u32 = 17427;
    pub const G__FLOUR_LUMPS: u32 = 17428;
    pub const G__FLOUR_MITES: u32 = 17429;
    pub const G__said_anything: u32 = 17430;
    pub const G__CRUNCH_SAFE: u32 = 17431;
    pub const G__crunch_reply: u32 = 17432;
    pub const G__yoghurt_reply: u32 = 17433;
    pub const G__flour_reply: u32 = 17434;
    pub const G__STATE_NOT_FOOD: u32 = 17435;
    pub const G_OFF_BERRIES: u32 = 17436;
    pub const G_OFF_LEAVES: u32 = 17437;
    pub const G_OFF_SOFT: u32 = 17438;
    pub const G_OFF_CITRUS: u32 = 17439;
    pub const G_OFF_FIRM: u32 = 17440;
    pub const G_OFF_ANY: u32 = 17441;
    pub const G_OFF_WORDS: u32 = 17442;
    pub const G_OFF_AVOID: u32 = 17443;
    pub const G_OFF_NAMES: u32 = 17444;
    pub const G__produce_is_named: u32 = 17445;
    pub const G__OFF_GROUP_WORDS: u32 = 17446;
    pub const G__off_one: u32 = 17447;
    pub const G__produce_gone_off: u32 = 17448;
}


/// The bowl for "how long does porridge keep", the bag for "how long do oats last".
pub fn _oats_kept(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l1: Vec<V> = Vec::new();
    for x2 in rt::iter(rt::k(K + 1))? {
    let v_key = x2;
    l1.push(rt::str(&{ let o3 = rt::get(&{ let o5 = v_understood.clone(); if rt::truthy(&o5) { o5 } else { V::dict(rt::Dict::default()) } }, &v_key)?; if rt::truthy(&o3) { o3 } else { rt::k(K + 2 /*  */).clone() } }));
    }
l1 })?)?;
    if (rt::contains(&v_said, rt::k(K + 3 /* cooked */))? || rt::contains(&v_said, rt::k(K + 4 /* made */))? || (rt::contains(&v_said, rt::k(K + 5 /* porridge */))? && !rt::contains(&v_said, rt::k(K + 6 /* oats */))?)) {
        return Ok(rt::g(n::G_OATS_COOKED));
    }
    return Ok(rt::g(n::G_OATS_BAG));
}
static SIG__oats_kept: rt::Sig = rt::Sig { name: "_oats_kept", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _slimy_mushrooms(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l6: Vec<V> = Vec::new();
    for x7 in rt::iter(rt::k(K + 7))? {
    let v_k = x7;
    l6.push(rt::str(&{ let o8 = rt::get(&{ let o10 = v_understood.clone(); if rt::truthy(&o10) { o10 } else { V::dict(rt::Dict::default()) } }, &v_k)?; if rt::truthy(&o8) { o8 } else { rt::k(K + 2 /*  */).clone() } }));
    }
l6 })?)?;
    if { let mut r11 = false;
    'g11: for x12 in rt::iter(&rt::g(n::G__EATING_WORDS))? {
    let v_word = x12;
    if rt::contains(&v_said, &v_word)? { r11 = true; break 'g11; }
    }
r11 } {
        return Ok(rt::add(&rt::add(&rt::g(n::G__MUSH_VERDICT), rt::k(K + 0 /*   */))?, &rt::g(n::G__MUSH_FIX))?);
    }
    return Ok(rt::add(&rt::add(&rt::g(n::G__MUSH_FIX), rt::k(K + 0 /*   */))?, &rt::g(n::G__MUSH_VERDICT))?);
}
static SIG__slimy_mushrooms: rt::Sig = rt::Sig { name: "_slimy_mushrooms", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The freezer answer for the sweet or the milk the line names.
pub fn _freeze_a_sweet(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_best = V::Undef;
    let mut v_names = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_name = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&rt::str(&{ let o16 = rt::get(&{ let o18 = v_understood.clone(); if rt::truthy(&o18) { o18 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* clean */))?; if rt::truthy(&o16) { o16 } else { { let o13 = rt::get(&{ let o15 = v_understood.clone(); if rt::truthy(&o15) { o15 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* text */))?; if rt::truthy(&o13) { o13 } else { rt::k(K + 2 /*  */).clone() } } } }))?)?, rt::k(K + 0 /*   */))?;
    v_best = V::None;
    'l20: for x19 in rt::iter(&rt::g(n::G_FREEZE_SWEETS))? {
        let w21 = x19;
        let u21 = rt::unpack(&w21, 2)?;
        v_names = u21[0].clone();
        v_reply = u21[1].clone();
        'l23: for x22 in rt::iter(&v_names)? {
            v_name = x22;
            if (rt::contains(&v_said, &rt::rem(rt::k(K + 10 /*  %s  */), &v_name)?)? || rt::truthy(&rt::method(&v_said, "startswith", &[rt::add(&v_name, rt::k(K + 0 /*   */))?], &[])?)) {
                if (rt::is_none(&v_best) || rt::gt(&V::int(rt::len(&v_name)?), &rt::index(&v_best, &V::Int(0))?)?) {
                    v_best = V::tuple(vec![V::int(rt::len(&v_name)?), v_reply.clone()]);
                }
                break 'l23;
            }
        }
    }
    return Ok(if rt::truthy(&v_best) { rt::index(&v_best, &V::Int(1))? } else { V::None });
}
static SIG__freeze_a_sweet: rt::Sig = rt::Sig { name: "_freeze_a_sweet", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Three sauces, three lengths: a bought jar, a chilled carton, and a batch you made.
///
/// A jar is the one people ask about most, so it leads; the batch and the freezer follow in the
/// same breath, because the same person usually wants both.
pub fn _pasta_sauce_keep(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    v_line = rt::add(&rt::add(rt::k(K + 0 /*   */), &{ let o24 = rt::get(&v_understood, rt::k(K + 9 /* clean */))?; if rt::truthy(&o24) { o24 } else { rt::k(K + 2 /*  */).clone() } })?, rt::k(K + 0 /*   */))?;
    if { let mut r25 = false;
    'g25: for x26 in rt::iter(rt::k(K + 11))? {
    let v_word = x26;
    if rt::contains(&v_line, &v_word)? { r25 = true; break 'g25; }
    }
r25 } {
        return Ok(rt::k(K + 12).clone());
    }
    if { let mut r27 = false;
    'g27: for x28 in rt::iter(rt::k(K + 13))? {
    let v_word = x28;
    if rt::contains(&v_line, &v_word)? { r27 = true; break 'g27; }
    }
r27 } {
        return Ok(rt::k(K + 14).clone());
    }
    if { let mut r29 = false;
    'g29: for x30 in rt::iter(rt::k(K + 15))? {
    let v_word = x30;
    if rt::contains(&v_line, &v_word)? { r29 = true; break 'g29; }
    }
r29 } {
        return Ok(rt::k(K + 16).clone());
    }
    return Ok(rt::k(K + 17).clone());
}
static SIG__pasta_sauce_keep: rt::Sig = rt::Sig { name: "_pasta_sauce_keep", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The keeping answer for the cupboard food the line names.
pub fn _storecupboard_keep(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_frozen = V::Undef;
    let mut v_best = V::Undef;
    let mut v_row = V::Undef;
    let mut v_names = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_name = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 0 /*   */), &rt::lower(&rt::str(&{ let o34 = rt::get(&{ let o36 = v_understood.clone(); if rt::truthy(&o36) { o36 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* clean */))?; if rt::truthy(&o34) { o34 } else { { let o31 = rt::get(&{ let o33 = v_understood.clone(); if rt::truthy(&o33) { o33 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* text */))?; if rt::truthy(&o31) { o31 } else { rt::k(K + 2 /*  */).clone() } } } }))?)?, rt::k(K + 0 /*   */))?;
    v_frozen = V::Bool({ let mut r37 = false;
    'g37: for x38 in rt::iter(rt::k(K + 18))? {
    let v_word = x38;
    if rt::contains(&v_said, &v_word)? { r37 = true; break 'g37; }
    }
r37 });
    v_best = V::None;
    'l40: for x39 in rt::iter(&rt::g(n::G_STORECUPBOARD_KEEP))? {
        v_row = x39;
        let p41_0 = rt::index(&v_row, &V::Int(0))?;
        let p41_1 = rt::index(&v_row, &V::Int(1))?;
        v_names = p41_0;
        v_reply = p41_1;
        if (rt::truthy(&v_frozen) && rt::gt(&V::int(rt::len(&v_row)?), &V::Int(2))?) {
            v_reply = rt::index(&v_row, &V::Int(2))?;
        }
        'l43: for x42 in rt::iter(&v_names)? {
            v_name = x42;
            if (rt::contains(&v_said, &rt::rem(rt::k(K + 10 /*  %s  */), &v_name)?)? || rt::truthy(&rt::method(&v_said, "startswith", &[rt::add(&v_name, rt::k(K + 0 /*   */))?], &[])?)) {
                if (rt::is_none(&v_best) || rt::gt(&V::int(rt::len(&v_name)?), &rt::index(&v_best, &V::Int(0))?)?) {
                    v_best = V::tuple(vec![V::int(rt::len(&v_name)?), v_reply.clone()]);
                }
                break 'l43;
            }
        }
    }
    if rt::truthy(&v_best) {
        return Ok(rt::index(&v_best, &V::Int(1))?);
    }
    return Ok(rt::k(K + 19).clone());
}
static SIG__storecupboard_keep: rt::Sig = rt::Sig { name: "_storecupboard_keep", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line says the thing has already been kept somewhere for a length of time.
///
/// "is it ok to eat rice thats been in the fridge 3 days" reached this row on "rice" and "ok to
/// eat", which is the date on the pack. The date is for the unopened pack; a thing that has been
/// in the fridge three days is the cooked-rice rule, said by the keeping row for that food.
pub fn _kept_a_while(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::get(&v_reading, rt::k(K + 20 /* kept */))?)));
}
static SIG__kept_a_while: rt::Sig = rt::Sig { name: "_kept_a_while", params: &["reading"], positional: 1, vararg: false, kwarg: false };

pub fn _dated_row(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_row = a[0].clone();
    let mut v_names = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_asks = V::Undef;
    let p44_0 = rt::index(&v_row, &V::Int(0))?;
    let p44_1 = rt::index(&v_row, &V::Int(1))?;
    v_names = p44_0;
    v_reply = p44_1;
    v_asks = rt::add(&rt::g(n::G_DATE_ASK), &rt::b(B::tuple, &[if rt::gt(&V::int(rt::len(&v_row)?), &V::Int(2))? { rt::index(&v_row, &V::Int(2))? } else { rt::k(K + 21).clone() }], &[])?)?;
    return Ok(crate::knowledge::lookup::entry(&[rt::rem(rt::k(K + 22 /* keep-%s-dated */), &rt::index(&v_names, &V::Int(0))?)?, V::tuple(vec![v_names.clone(), v_asks.clone()]), v_reply.clone(), rt::method(&rt::g(n::G_DATED_STAND_DOWN), "get", &[rt::index(&v_names, &V::Int(0))?, rt::k(K + 21).clone()], &[])?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["reading"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    Ok(V::Bool(!rt::truthy(&self::_kept_a_while(&[v_reading.clone()])?)))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
}
static SIG__dated_row: rt::Sig = rt::Sig { name: "_dated_row", params: &["row"], positional: 1, vararg: false, kwarg: false };

/// True when "cut out" is about being suited to a job, so the cold-chain row stands down.
pub fn _cut_out_for_is_an_aptitude(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::str(&{ let o48 = rt::get(&{ let o50 = v_understood.clone(); if rt::truthy(&o50) { o50 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* clean */))?; if rt::truthy(&o48) { o48 } else { { let o45 = rt::get(&{ let o47 = v_understood.clone(); if rt::truthy(&o47) { o47 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 23 /* norm_text */))?; if rt::truthy(&o45) { o45 } else { rt::k(K + 2 /*  */).clone() } } } });
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_CUT_OUT_FOR), "search", &[v_said.clone()], &[])?)));
}
static SIG__cut_out_for_is_an_aptitude: rt::Sig = rt::Sig { name: "_cut_out_for_is_an_aptitude", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks how long thawing something takes, so the food-state card stands down.
pub fn _a_thaw_that_is_a_job(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::str(&{ let o54 = rt::get(&{ let o56 = v_understood.clone(); if rt::truthy(&o56) { o56 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* clean */))?; if rt::truthy(&o54) { o54 } else { { let o51 = rt::get(&{ let o53 = v_understood.clone(); if rt::truthy(&o53) { o53 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 23 /* norm_text */))?; if rt::truthy(&o51) { o51 } else { rt::k(K + 2 /*  */).clone() } } } });
    if !rt::truthy(&rt::method(&rt::g(n::G_TIMES_A_THAW), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_ASKS_HOW_LONG), "search", &[v_said.clone()], &[])?)));
}
static SIG__a_thaw_that_is_a_job: rt::Sig = rt::Sig { name: "_a_thaw_that_is_a_job", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The mould verdict for the cheese the line names, and the general one when it names none.
pub fn _cheese_mould(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    let mut v_name = V::Undef;
    v_said = { let o57 = rt::get(&{ let o59 = v_reading.clone(); if rt::truthy(&o59) { o59 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* clean */))?; if rt::truthy(&o57) { o57 } else { rt::k(K + 2 /*  */).clone() } };
    v_words = rt::rem(rt::k(K + 10 /*  %s  */), &rt::lower(&v_said)?)?;
    'l61: for x60 in rt::iter(&rt::g(n::G_BLUE_CHEESES))? {
        v_name = x60;
        if rt::contains(&v_words, &v_name)? {
            return Ok(rt::rem(rt::k(K + 24), &v_name)?);
        }
    }
    'l63: for x62 in rt::iter(&rt::g(n::G_SOFT_CHEESES))? {
        v_name = x62;
        if rt::contains(&v_words, &v_name)? {
            return Ok(rt::rem(rt::k(K + 25), &v_name)?);
        }
    }
    return Ok(rt::k(K + 26).clone());
}
static SIG__cheese_mould: rt::Sig = rt::Sig { name: "_cheese_mould", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// Which sentence of the row the line is asking for.
pub fn _ripen_lead(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    if { let mut r64 = false;
    'g64: for x65 in rt::iter(&rt::g(n::G_TELL_ASKS))? {
    let v_word = x65;
    if rt::contains(&v_text, &v_word)? { r64 = true; break 'g64; }
    }
r64 } {
        return Ok(rt::k(K + 27 /* test */).clone());
    }
    if { let mut r66 = false;
    'g66: for x67 in rt::iter(&rt::g(n::G_RIPEN_ASKS))? {
    let v_word = x67;
    if rt::contains(&v_text, &v_word)? { r66 = true; break 'g66; }
    }
r66 } {
        return Ok(rt::k(K + 28 /* trick */).clone());
    }
    if { let mut r68 = false;
    'g68: for x69 in rt::iter(&rt::g(n::G_KEEP_ASKS))? {
    let v_word = x69;
    if rt::contains(&v_text, &v_word)? { r68 = true; break 'g68; }
    }
r68 } {
        return Ok(rt::k(K + 29 /* keep */).clone());
    }
    return Ok(rt::k(K + 27 /* test */).clone());
}
static SIG__ripen_lead: rt::Sig = rt::Sig { name: "_ripen_lead", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _ripens(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_test = a[0].clone();
    let mut v_trick = a[1].clone();
    let mut v_keep = a[2].clone();
    let mut v_reply = V::Undef;
    v_reply = { static SIG: rt::Sig = rt::Sig { name: "reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; let v_keep = v_keep.clone(); let v_test = v_test.clone(); let v_trick = v_trick.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_read = V::Undef;
    let mut v_text = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_leans = V::Undef;
    v_read = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_text = rt::lower(&rt::str(&{ let o72 = rt::get(&v_read, rt::k(K + 9 /* clean */))?; if rt::truthy(&o72) { o72 } else { { let o71 = rt::get(&v_read, rt::k(K + 8 /* text */))?; if rt::truthy(&o71) { o71 } else { rt::k(K + 2 /*  */).clone() } } } }))?;
    v_lead = self::_ripen_lead(&[v_text.clone()])?;
    v_leans = rt::get(&v_read, rt::k(K + 30 /* leans_on */))?;
    if (rt::eq_str(&v_lead, "test") && !{ let mut r73 = false;
    'g73: for x74 in rt::iter(&rt::g(n::G_TELL_ASKS))? {
    let v_word = x74;
    if rt::contains(&v_text, &v_word)? { r73 = true; break 'g73; }
    }
r73 }) {
        if rt::isa(&v_leans, &[B::list, B::tuple]) {
            v_leans = rt::join(rt::k(K + 0 /*   */), { let mut l75: Vec<V> = Vec::new();
            for x76 in rt::iter(&v_leans)? {
            let v_word = x76;
            l75.push(rt::str(&v_word));
            }
l75 })?;
        }
        if rt::truthy(&v_leans) {
            v_lead = self::_ripen_lead(&[rt::add(&rt::add(&v_text, rt::k(K + 0 /*   */))?, &rt::lower(&rt::str(&v_leans))?)?])?;
        }
    }
    if rt::eq_str(&v_lead, "keep") {
        return Ok(v_keep.clone());
    }
    if rt::eq_str(&v_lead, "trick") {
        return Ok(rt::add(&rt::add(&v_trick, rt::k(K + 0 /*   */))?, &v_test)?);
    }
    return Ok(rt::add(&rt::add(&v_test, rt::k(K + 0 /*   */))?, &v_trick)?);
}) };
    return Ok(v_reply.clone());
}
static SIG__ripens: rt::Sig = rt::Sig { name: "_ripens", params: &["test", "trick", "keep"], positional: 3, vararg: false, kwarg: false };

/// The current line with the line it leans on and the last few turns behind it.
pub fn _ripen_haystack(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_read = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_leans = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    v_read = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_parts = V::list(vec![rt::str(&{ let o79 = rt::get(&v_read, rt::k(K + 9 /* clean */))?; if rt::truthy(&o79) { o79 } else { { let o78 = rt::get(&v_read, rt::k(K + 8 /* text */))?; if rt::truthy(&o78) { o78 } else { rt::k(K + 2 /*  */).clone() } } } })]);
    v_leans = rt::get(&v_read, rt::k(K + 30 /* leans_on */))?;
    if rt::isa(&v_leans, &[B::dict]) {
        let _ = rt::method(&v_parts, "append", &[rt::str(&{ let o80 = rt::get(&v_leans, rt::k(K + 8 /* text */))?; if rt::truthy(&o80) { o80 } else { rt::k(K + 2 /*  */).clone() } })], &[])?;
    } else {
        if rt::isa(&v_leans, &[B::list, B::tuple]) {
            let _ = rt::method(&v_parts, "append", &[rt::join(rt::k(K + 0 /*   */), { let mut l81: Vec<V> = Vec::new();
            for x82 in rt::iter(&v_leans)? {
            let v_word = x82;
            l81.push(rt::str(&v_word));
            }
l81 })?], &[])?;
        }
    }
    v_turns = rt::get(&{ let o84 = v_memory.clone(); if rt::truthy(&o84) { o84 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 31 /* turns */))?;
    if (rt::isa(&v_turns, &[B::list]) && rt::truthy(&v_turns) && rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict])) {
        'l86: for x85 in rt::iter(&rt::slice(&v_turns, &V::Int(-3), &V::None, &V::None)?)? {
            v_turn = x85;
            v_said = rt::get(&v_turn, rt::k(K + 32 /* user */))?;
            if rt::isa(&v_said, &[B::str]) {
                let _ = rt::method(&v_parts, "append", &[v_said.clone()], &[])?;
            }
        }
    }
    return Ok(rt::lower(&rt::method(rt::k(K + 0 /*   */), "join", &[v_parts.clone()], &[])?)?);
}
static SIG__ripen_haystack: rt::Sig = rt::Sig { name: "_ripen_haystack", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

/// The table row whose fruit the text names, or None.
pub fn _ripen_row_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_row = V::Undef;
    let mut v_names = V::Undef;
    let mut v_name = V::Undef;
    'l88: for x87 in rt::iter(&rt::g(n::G_RIPEN_TABLE))? {
        v_row = x87;
        v_names = rt::index(&v_row, &V::Int(0))?;
        'l90: for x89 in rt::iter(&v_names)? {
            v_name = x89;
            if rt::truthy(&rt::b(B::re_search, &[rt::rem(rt::k(K + 33 /* \\b%s\\b */), &rt::b(B::re_escape, &[v_name.clone()], &[])?)?, v_text.clone()], &[])?) {
                return Ok(v_row.clone());
            }
        }
    }
    return Ok(V::None);
}
static SIG__ripen_row_for: rt::Sig = rt::Sig { name: "_ripen_row_for", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// "will they ripen" and "how long until they are ready": the fruit was named a line ago.
pub fn _ripen_from_the_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_row = V::Undef;
    v_row = self::_ripen_row_for(&[self::_ripen_haystack(&[v_understood.clone(), v_memory.clone()])?])?;
    if !rt::is_none(&v_row) {
        return Ok(rt::add(&rt::add(&rt::index(&v_row, &V::Int(2))?, rt::k(K + 0 /*   */))?, &rt::index(&v_row, &V::Int(1))?)?);
    }
    return Ok(rt::k(K + 34).clone());
}
static SIG__ripen_from_the_chat: rt::Sig = rt::Sig { name: "_ripen_from_the_chat", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _said_anything(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::join(rt::k(K + 0 /*   */), { let mut l91: Vec<V> = Vec::new();
    for x92 in rt::iter(rt::k(K + 7))? {
    let v_k = x92;
    l91.push(rt::str(&{ let o93 = rt::get(&{ let o95 = v_understood.clone(); if rt::truthy(&o95) { o95 } else { V::dict(rt::Dict::default()) } }, &v_k)?; if rt::truthy(&o93) { o93 } else { rt::k(K + 2 /*  */).clone() } }));
    }
l91 })?)?;
    return Ok(V::Bool({ let mut r96 = false;
    'g96: for x97 in rt::iter(&v_words)? {
    let v_word = x97;
    if rt::contains(&v_said, &v_word)? { r96 = true; break 'g96; }
    }
r96 }));
}
static SIG__said_anything: rt::Sig = rt::Sig { name: "_said_anything", params: &["understood", "words"], positional: 2, vararg: false, kwarg: false };

pub fn _crunch_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    if rt::truthy(&self::_said_anything(&[v_understood.clone(), rt::g(n::G__CRUNCH_SAFE)])?) {
        return Ok(rt::add(&rt::add(&rt::g(n::G__CRUNCH_VERDICT), rt::k(K + 0 /*   */))?, &rt::g(n::G__CRUNCH_FIX))?);
    }
    return Ok(rt::add(&rt::add(&rt::g(n::G__CRUNCH_FIX), rt::k(K + 0 /*   */))?, &rt::g(n::G__CRUNCH_VERDICT))?);
}
static SIG__crunch_reply: rt::Sig = rt::Sig { name: "_crunch_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _yoghurt_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    if rt::truthy(&self::_said_anything(&[v_understood.clone(), rt::k(K + 35).clone()])?) {
        return Ok(rt::add(&rt::add(&rt::g(n::G__YOGHURT_FIX), rt::k(K + 0 /*   */))?, &rt::g(n::G__YOGHURT_WHEY))?);
    }
    return Ok(rt::g(n::G__YOGHURT_WHEY));
}
static SIG__yoghurt_reply: rt::Sig = rt::Sig { name: "_yoghurt_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _flour_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    if rt::truthy(&self::_said_anything(&[v_understood.clone(), rt::k(K + 36).clone()])?) {
        return Ok(rt::g(n::G__FLOUR_MITES));
    }
    return Ok(rt::g(n::G__FLOUR_LUMPS));
}
static SIG__flour_reply: rt::Sig = rt::Sig { name: "_flour_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line names the fruit, the vegetable or the punnet that has turned.
///
/// A mould word alone is another row's line: "the shop sold me mouldy bread" is the refund and
/// "there is mould in the bathroom" is the cleaning row, and neither names produce. Cooked words
/// stand this row down in the `avoid` list rather than here, so the number of things this has to
/// know stays small.
pub fn _produce_is_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_low = V::Undef;
    v_low = rt::rem(rt::k(K + 10 /*  %s  */), &rt::method(rt::k(K + 0 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o101 = rt::get(&{ let o103 = v_understood.clone(); if rt::truthy(&o103) { o103 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* clean */))?; if rt::truthy(&o101) { o101 } else { { let o98 = rt::get(&{ let o100 = v_understood.clone(); if rt::truthy(&o100) { o100 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 8 /* text */))?; if rt::truthy(&o98) { o98 } else { rt::k(K + 2 /*  */).clone() } } } }))?)?], &[])?)?;
    return Ok(V::Bool({ let mut r104 = false;
    'g104: for x105 in rt::iter(&rt::g(n::G_OFF_NAMES))? {
    let v_name = x105;
    if rt::contains(&v_low, &rt::rem(rt::k(K + 10 /*  %s  */), &v_name)?)? { r104 = true; break 'g104; }
    }
r104 }));
}
static SIG__produce_is_named: rt::Sig = rt::Sig { name: "_produce_is_named", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The singular of a produce name, for the sentence that names it.
pub fn _off_one(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_name = a[0].clone();
    let mut v_ending = V::Undef;
    if rt::truthy(&rt::method(&v_name, "endswith", &[rt::k(K + 37 /* ies */).clone()], &[])?) {
        return Ok(rt::add(&rt::slice(&v_name, &V::None, &V::Int(-3), &V::None)?, rt::k(K + 38 /* y */))?);
    }
    'l107: for x106 in rt::iter(rt::k(K + 39))? {
        v_ending = x106;
        if rt::truthy(&rt::method(&v_name, "endswith", &[v_ending.clone()], &[])?) {
            return Ok(rt::slice(&v_name, &V::None, &V::Int(-2), &V::None)?);
        }
    }
    if rt::contains(rt::k(K + 40), &v_name)? {
        return Ok(rt::k(K + 41 /* leaf */).clone());
    }
    if (rt::truthy(&rt::method(&v_name, "endswith", &[rt::k(K + 42 /* s */).clone()], &[])?) && !rt::truthy(&rt::method(&v_name, "endswith", &[rt::k(K + 43 /* ss */).clone()], &[])?)) {
        return Ok(rt::slice(&v_name, &V::None, &V::Int(-1), &V::None)?);
    }
    return Ok(v_name.clone());
}
static SIG__off_one: rt::Sig = rt::Sig { name: "_off_one", params: &["name"], positional: 1, vararg: false, kwarg: false };

/// The mould verdict for the produce the line names, in the kitchen rather than the garden.
pub fn _produce_gone_off(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_berries = V::Undef;
    let mut v_leaves = V::Undef;
    let mut v_citrus = V::Undef;
    let mut v_soft = V::Undef;
    let mut v_firm = V::Undef;
    v_said = rt::rem(rt::k(K + 10 /*  %s  */), &rt::lower(&{ let o108 = rt::get(&{ let o110 = v_reading.clone(); if rt::truthy(&o110) { o110 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 9 /* clean */))?; if rt::truthy(&o108) { o108 } else { rt::k(K + 2 /*  */).clone() } })?)?;
    v_thing = { static SIG: rt::Sig = rt::Sig { name: "thing", params: &["group", "categories"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![V::Undef, V::Bool(false)]; let v_said = v_said.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_group = a[0].clone();
    let mut v_categories = a[1].clone();
    let mut v_hit = V::Undef;
    let mut v_name = V::Undef;
    v_hit = V::None;
    'l112: for x111 in rt::iter(&rt::b(B::sorted, &[v_group.clone()], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
        v_name = x111;
        if (rt::contains(&v_said, &rt::rem(rt::k(K + 10 /*  %s  */), &v_name)?)? || rt::truthy(&rt::method(&rt::strip(&v_said)?, "startswith", &[rt::add(&v_name, rt::k(K + 0 /*   */))?], &[])?)) {
            if rt::contains(&rt::g(n::G__OFF_GROUP_WORDS), &v_name)? {
                return Ok(if rt::truthy(&v_categories) { v_name.clone() } else { V::None });
            }
            v_hit = v_name.clone();
            break 'l112;
        }
    }
    return Ok(v_hit.clone());
}) };
    v_phrase = { static SIG: rt::Sig = rt::Sig { name: "phrase", params: &["name"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_name = a[0].clone();
    let mut v_one = V::Undef;
    if rt::is_none(&v_name) {
        return Ok(rt::k(K + 44).clone());
    }
    v_one = self::_off_one(&[v_name.clone()])?;
    return Ok(V::tuple(vec![rt::add(rt::k(K + 45 /* the  */), &v_name)?, V::Bool(!rt::eq(&v_one, &v_name))]));
}) };
    v_berries = rt::call(&v_phrase.clone(), &[rt::call(&v_thing.clone(), &[rt::g(n::G_OFF_BERRIES)], &[])?], &[])?;
    v_leaves = rt::call(&v_phrase.clone(), &[rt::call(&v_thing.clone(), &[rt::g(n::G_OFF_LEAVES)], &[("categories", V::Bool(true))])?], &[])?;
    v_citrus = rt::call(&v_phrase.clone(), &[rt::call(&v_thing.clone(), &[rt::g(n::G_OFF_CITRUS)], &[])?], &[])?;
    v_soft = rt::call(&v_phrase.clone(), &[rt::call(&v_thing.clone(), &[rt::g(n::G_OFF_SOFT)], &[])?], &[])?;
    v_firm = rt::call(&v_phrase.clone(), &[rt::call(&v_thing.clone(), &[rt::g(n::G_OFF_FIRM)], &[])?], &[])?;
    if rt::truthy(&rt::index(&v_berries, &V::Int(0))?) {
        return Ok(rt::rem(rt::k(K + 46), &self::_off_one(&[rt::slice(&rt::index(&v_berries, &V::Int(0))?, &V::Int(4), &V::None, &V::None)?])?)?);
    }
    if rt::truthy(&rt::index(&v_leaves, &V::Int(0))?) {
        return Ok(rt::k(K + 47).clone());
    }
    if rt::truthy(&rt::index(&v_citrus, &V::Int(0))?) {
        return Ok(rt::rem(rt::k(K + 48), &rt::index(&v_citrus, &V::Int(0))?)?);
    }
    if rt::truthy(&rt::index(&v_soft, &V::Int(0))?) {
        return Ok(rt::rem(rt::k(K + 49), &V::tuple(vec![rt::index(&v_soft, &V::Int(0))?, if rt::truthy(&rt::index(&v_soft, &V::Int(1))?) { rt::k(K + 50 /* They are */).clone() } else { rt::k(K + 51 /* It is */).clone() }, if rt::truthy(&rt::index(&v_soft, &V::Int(1))?) { rt::k(K + 52 /* them */).clone() } else { rt::k(K + 53 /* it */).clone() }]))?);
    }
    if rt::truthy(&rt::index(&v_firm, &V::Int(0))?) {
        return Ok(rt::rem(rt::k(K + 54), &rt::index(&v_firm, &V::Int(0))?)?);
    }
    return Ok(rt::k(K + 55).clone());
}
static SIG__produce_gone_off: rt::Sig = rt::Sig { name: "_produce_gone_off", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_COOKED_WORDS, rt::import_from(crate::knowledge::cooking::ID, "COOKED_WORDS")?);
    rt::gset(n::G_COOKING_WORDS, rt::import_from(crate::knowledge::cooking::ID, "COOKING_WORDS")?);
    rt::gset(n::G_KEEP_WORDS, rt::import_from(crate::knowledge::cooking::ID, "KEEP_WORDS")?);
    rt::gset(n::G_USE_UP_WORDS, rt::import_from(crate::knowledge::cooking::ID, "USE_UP_WORDS")?);
    rt::gset(n::G_KEEP_QUALITY_WORDS, rt::import_from(crate::knowledge::dishes::ID, "KEEP_QUALITY_WORDS")?);
    rt::gset(n::G_DISH_ASK, rt::import_from(crate::knowledge::lookup::ID, "DISH_ASK")?);
    rt::gset(n::G_PACK_DATE, rt::import_from(crate::knowledge::lookup::ID, "PACK_DATE")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 56).clone());
    rt::gset(n::G_KEEP_NOT_KEEPING, rt::k(K + 57).clone());
    rt::gset(n::G_OATS_BAG, rt::k(K + 58).clone());
    rt::gset(n::G_OATS_COOKED, rt::k(K + 59).clone());
    rt::gset(n::G__oats_kept, rt::def(&SIG__oats_kept, vec![], self::_oats_kept));
    rt::gset(n::G_ROWS, V::tuple({ let mut i113: Vec<V> = Vec::new();
i113.push(rt::k(K + 60).clone());
i113.push(rt::k(K + 61).clone());
i113.push(rt::k(K + 62).clone());
i113.push(rt::k(K + 63).clone());
i113.push(rt::k(K + 64).clone());
i113.push(rt::k(K + 65).clone());
i113.push(rt::k(K + 66).clone());
i113.push(rt::k(K + 67).clone());
i113.push(rt::k(K + 68).clone());
i113.push(rt::k(K + 69).clone());
i113.push(rt::k(K + 70).clone());
i113.push(rt::k(K + 71).clone());
i113.push(V::tuple(vec![rt::k(K + 72).clone(), rt::g(n::G__oats_kept)]));
i113.push(rt::k(K + 73).clone());
i113.push(rt::k(K + 74).clone());
i113.push(rt::k(K + 75).clone());
i113.push(rt::k(K + 76).clone());
i113.push(rt::k(K + 77).clone());
i113.push(rt::k(K + 78).clone());
i113.push(rt::k(K + 79).clone());
i113.push(rt::k(K + 80).clone());
i113.push(rt::k(K + 81).clone());
i113.push(rt::k(K + 82).clone());
i113.push(rt::k(K + 83).clone());
i113.push(rt::k(K + 84).clone()); i113 }));
    rt::gset(n::G_PROBLEM_ONLY, rt::k(K + 85).clone());
    rt::gset(n::G_LONG_WORDS, rt::k(K + 86).clone());
    rt::gset(n::G_KEEPING_KEY, V::tuple({ let mut l114: Vec<V> = Vec::new();
    for x115 in rt::iter(&rt::add(&rt::g_checked(n::G_KEEP_WORDS, "KEEP_WORDS")?, &rt::g_checked(n::G_LONG_WORDS, "LONG_WORDS")?)?)? {
    let v_word = x115;
    if !!rt::contains(&rt::g_checked(n::G_PROBLEM_ONLY, "PROBLEM_ONLY")?, &v_word)? { continue; }
    l114.push(v_word.clone());
    }
l114 }));
    rt::gset(n::G_COOK_LINE_WORDS, rt::k(K + 87).clone());
    rt::gset(n::G_FOLLOW_UP_WORDS, rt::k(K + 88).clone());
    rt::gset(n::G_FLOP_WORDS, rt::k(K + 89).clone());
    rt::gset(n::G__MUSH_VERDICT, rt::k(K + 90).clone());
    rt::gset(n::G__MUSH_FIX, rt::k(K + 91).clone());
    rt::gset(n::G__EATING_WORDS, rt::k(K + 92).clone());
    rt::gset(n::G__slimy_mushrooms, rt::def(&SIG__slimy_mushrooms, vec![], self::_slimy_mushrooms));
    rt::gset(n::G_FIX_FIRST, rt::k(K + 93).clone());
    rt::gset(n::G_KEEP_NOT_MEDICINE, rt::k(K + 94).clone());
    rt::gset(n::G_KEEP_NOT_SLEEP, rt::k(K + 95).clone());
    rt::gset(n::G_DISH_WORDS, rt::k(K + 96).clone());
    rt::gset(n::G_GROWING_WORDS, rt::k(K + 97).clone());
    rt::gset(n::G_FEEDING_WORDS, rt::k(K + 98).clone());
    rt::gset(n::G__STAND_DOWN, rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::b(B::tuple, &[rt::g_checked(n::G_COOKED_WORDS, "COOKED_WORDS")?], &[])?, &rt::g_checked(n::G_USE_UP_WORDS, "USE_UP_WORDS")?)?, &rt::g_checked(n::G_COOKING_WORDS, "COOKING_WORDS")?)?, &rt::g_checked(n::G_COOK_LINE_WORDS, "COOK_LINE_WORDS")?)?, &rt::g_checked(n::G_KEEP_NOT_KEEPING, "KEEP_NOT_KEEPING")?)?, &rt::g_checked(n::G_FOLLOW_UP_WORDS, "FOLLOW_UP_WORDS")?)?, &rt::g_checked(n::G_KEEP_NOT_SLEEP, "KEEP_NOT_SLEEP")?)?, &rt::g_checked(n::G_KEEP_NOT_MEDICINE, "KEEP_NOT_MEDICINE")?)?, &rt::g_checked(n::G_KEEP_QUALITY_WORDS, "KEEP_QUALITY_WORDS")?)?, &rt::g_checked(n::G_GROWING_WORDS, "GROWING_WORDS")?)?, &rt::g_checked(n::G_DISH_WORDS, "DISH_WORDS")?)?, &rt::g_checked(n::G_FEEDING_WORDS, "FEEDING_WORDS")?)?);
    rt::gset(n::G_CALENDAR_DATE, rt::add(&rt::g_checked(n::G_PACK_DATE, "PACK_DATE")?, rt::k(K + 99))?);
    rt::gset(n::G_DATING_DATE, rt::k(K + 100).clone());
    rt::gset(n::G_ROW_STAND_DOWN, { let mut d116 = rt::Dict::default();
rt::dict_put(&mut d116, rt::k(K + 101 /* smoked salmon */).clone(), rt::k(K + 102).clone())?;
rt::dict_put(&mut d116, rt::k(K + 103 /* fruit */).clone(), rt::k(K + 104).clone())?;
rt::dict_put(&mut d116, rt::k(K + 105 /* pasta */).clone(), rt::k(K + 106).clone())?;
rt::dict_put(&mut d116, rt::k(K + 6 /* oats */).clone(), rt::k(K + 107).clone())?;
rt::dict_put(&mut d116, rt::k(K + 108 /* overnight oats */).clone(), rt::k(K + 109).clone())?;
rt::dict_put(&mut d116, rt::k(K + 110 /* dried fruit */).clone(), rt::add(&rt::g_checked(n::G_CALENDAR_DATE, "CALENDAR_DATE")?, &rt::g_checked(n::G_DATING_DATE, "DATING_DATE")?)?)?;
rt::dict_put(&mut d116, rt::k(K + 111 /* houmous */).clone(), rt::k(K + 112).clone())?;
rt::dict_put(&mut d116, rt::k(K + 5 /* porridge */).clone(), rt::k(K + 113).clone())?;
rt::dict_put(&mut d116, rt::k(K + 114 /* oil */).clone(), rt::k(K + 115).clone())?;
V::dict(d116) });
    rt::gset(n::G_ROW_COOK_FORMS, rt::k(K + 116).clone());
    rt::gset(n::G_COOKED_IN_THE_ROW, rt::b(B::tuple, &[rt::g_checked(n::G_ROW_COOK_FORMS, "ROW_COOK_FORMS")?], &[])?);
    rt::gset(n::G_COOKED_VEG_NAMES, rt::k(K + 117).clone());
    rt::gset(n::G_COOKED_VEG_COOK_WORDS, rt::k(K + 118).clone());
    rt::gset(n::G_COOKED_VEG_REPLY, rt::k(K + 119).clone());
    rt::gset(n::G_KEEP_TECHNIQUE, rt::k(K + 120).clone());
    rt::gset(n::G_COOKED_VEG_STAND_DOWN, V::tuple({ let mut l117: Vec<V> = Vec::new();
    for x118 in rt::iter(&rt::g_checked(n::G__STAND_DOWN, "_STAND_DOWN")?)? {
    let v_word = x118;
    if !(!rt::contains(&rt::g_checked(n::G_COOKED_WORDS, "COOKED_WORDS")?, &v_word)? && !rt::contains(&rt::g_checked(n::G_COOK_LINE_WORDS, "COOK_LINE_WORDS")?, &v_word)? && !rt::contains(&rt::g_checked(n::G_COOKING_WORDS, "COOKING_WORDS")?, &v_word)?) { continue; }
    l117.push(v_word.clone());
    }
l117 }));
    rt::gset(n::G__DAY_AFTER, rt::k(K + 121).clone());
    rt::gset(n::G__DAY_AFTER_FOODS, rt::k(K + 122).clone());
    rt::gset(n::G__DAY_AFTER_AVOID, rt::k(K + 123).clone());
    rt::gset(n::G_FREEZE_WORDS, rt::k(K + 124).clone());
    rt::gset(n::G_FREEZE_SWEETS, rt::k(K + 125).clone());
    rt::gset(n::G_FREEZE_SWEET_NAMES, V::tuple({ let mut l119: Vec<V> = Vec::new();
    for x120 in rt::iter(&rt::g_checked(n::G_FREEZE_SWEETS, "FREEZE_SWEETS")?)? {
    let u121 = rt::unpack(&x120, 2)?;
    let v_names = u121[0].clone();
    let v__ = u121[1].clone();
    for x122 in rt::iter(&v_names)? {
    let v_name = x122;
    l119.push(v_name.clone());
    }
    }
l119 }));
    rt::gset(n::G_FREEZE_SWEET_AVOID, rt::k(K + 126).clone());
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G__freeze_a_sweet, rt::def(&SIG__freeze_a_sweet, vec![], self::_freeze_a_sweet));
    rt::gset(n::G__DAY_AFTER_ENTRY, crate::knowledge::lookup::entry(&[rt::k(K + 127 /* keep-the-day-after */).clone(), V::tuple(vec![rt::g_checked(n::G__DAY_AFTER_FOODS, "_DAY_AFTER_FOODS")?, rt::g_checked(n::G__DAY_AFTER, "_DAY_AFTER")?]), rt::k(K + 128).clone(), rt::g_checked(n::G__DAY_AFTER_AVOID, "_DAY_AFTER_AVOID")?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    rt::gset(n::G_PASTA_SAUCE_WORDS, rt::k(K + 129).clone());
    rt::gset(n::G_SAUCE_KEEPING_WORDS, rt::k(K + 130).clone());
    rt::gset(n::G__pasta_sauce_keep, rt::def(&SIG__pasta_sauce_keep, vec![], self::_pasta_sauce_keep));
    rt::gset(n::G_DATES_OWN, crate::knowledge::lookup::entry(&[rt::k(K + 131 /* keep-dates-own */).clone(), rt::k(K + 132).clone(), rt::k(K + 133).clone(), rt::k(K + 134).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    rt::gset(n::G_YOGHURT, crate::knowledge::lookup::entry(&[rt::k(K + 135 /* keep-yoghurt */).clone(), V::tuple(vec![rt::k(K + 136).clone(), rt::g_checked(n::G_KEEPING_KEY, "KEEPING_KEY")?]), rt::k(K + 137).clone(), rt::k(K + 138).clone(), V::Int(2), rt::g_checked(n::G_KEEPING_KEY, "KEEPING_KEY")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    rt::gset(n::G_DATE_ASK, rt::k(K + 139).clone());
    rt::gset(n::G_DATE_ROWS, rt::k(K + 140).clone());
    rt::gset(n::G_STORECUPBOARD_KEEP, rt::k(K + 141).clone());
    rt::gset(n::G_SC_KEEP_ASKS, rt::k(K + 142).clone());
    rt::gset(n::G__LAST_TIME, rt::k(K + 143).clone());
    rt::gset(n::G__CLEANING_WITH_IT, rt::k(K + 144).clone());
    rt::gset(n::G_SC_KEEP_AVOID, rt::add(&rt::add(&rt::g_checked(n::G__LAST_TIME, "_LAST_TIME")?, &rt::g_checked(n::G__CLEANING_WITH_IT, "_CLEANING_WITH_IT")?)?, rt::k(K + 145))?);
    rt::gset(n::G__storecupboard_keep, rt::def(&SIG__storecupboard_keep, vec![], self::_storecupboard_keep));
    rt::gset(n::G_SC_KEEP_NAMES, V::tuple({ let mut l123: Vec<V> = Vec::new();
    for x124 in rt::iter(&rt::g_checked(n::G_STORECUPBOARD_KEEP, "STORECUPBOARD_KEEP")?)? {
    let v_row = x124;
    for x125 in rt::iter(&rt::index(&v_row, &V::Int(0))?)? {
    let v_name = x125;
    l123.push(v_name.clone());
    }
    }
l123 }));
    rt::gset(n::G_DATED_STAND_DOWN, rt::k(K + 146).clone());
    rt::gset(n::G__kept_a_while, rt::def(&SIG__kept_a_while, vec![], self::_kept_a_while));
    rt::gset(n::G__dated_row, rt::def(&SIG__dated_row, vec![], self::_dated_row));
    rt::gset(n::G_ENTRIES, rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&V::list(vec![rt::g_checked(n::G__DAY_AFTER_ENTRY, "_DAY_AFTER_ENTRY")?, rt::g_checked(n::G_DATES_OWN, "DATES_OWN")?, rt::g_checked(n::G_YOGHURT, "YOGHURT")?]), &V::list({ let mut l126: Vec<V> = Vec::new();
    for x127 in rt::iter(&rt::g_checked(n::G_DATE_ROWS, "DATE_ROWS")?)? {
    let v_row = x127;
    l126.push(self::_dated_row(&[v_row.clone()])?);
    }
l126 }))?, &V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 147 /* keep-cooked-veg */).clone(), V::tuple(vec![rt::g_checked(n::G_COOKED_VEG_NAMES, "COOKED_VEG_NAMES")?, rt::g_checked(n::G_KEEPING_KEY, "KEEPING_KEY")?]), rt::g_checked(n::G_COOKED_VEG_REPLY, "COOKED_VEG_REPLY")?, rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_COOKED_VEG_STAND_DOWN, "COOKED_VEG_STAND_DOWN")?, &rt::g_checked(n::G_COOKED_VEG_COOK_WORDS, "COOKED_VEG_COOK_WORDS")?)?, &rt::g_checked(n::G_USE_UP_WORDS, "USE_UP_WORDS")?)?, &rt::g_checked(n::G_FLOP_WORDS, "FLOP_WORDS")?)?, &rt::g_checked(n::G_KEEP_TECHNIQUE, "KEEP_TECHNIQUE")?)?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]))?, &V::list({ let mut l128: Vec<V> = Vec::new();
    for x129 in rt::iter(&rt::g_checked(n::G_ROWS, "ROWS")?)? {
    let u130 = rt::unpack(&x129, 2)?;
    let v_names = u130[0].clone();
    let v_reply = u130[1].clone();
    l128.push(crate::knowledge::lookup::entry(&[rt::rem(rt::k(K + 148 /* keep-%s */), &rt::index(&v_names, &V::Int(0))?)?, V::tuple(vec![v_names.clone(), rt::g_checked(n::G_KEEPING_KEY, "KEEPING_KEY")?]), v_reply.clone(), rt::add(&rt::add(&rt::add(&rt::add(&V::tuple({ let mut l131: Vec<V> = Vec::new();
    for x132 in rt::iter(&rt::g_checked(n::G__STAND_DOWN, "_STAND_DOWN")?)? {
    let v_word = x132;
    if !!(rt::contains(&rt::g_checked(n::G_COOKED_IN_THE_ROW, "COOKED_IN_THE_ROW")?, &rt::index(&v_names, &V::Int(0))?)? && (rt::contains(&rt::g_checked(n::G_COOKED_WORDS, "COOKED_WORDS")?, &v_word)? || rt::contains(&rt::g_checked(n::G_COOK_LINE_WORDS, "COOK_LINE_WORDS")?, &v_word)?)) { continue; }
    l131.push(v_word.clone());
    }
l131 }), &rt::method(&rt::g_checked(n::G_ROW_COOK_FORMS, "ROW_COOK_FORMS")?, "get", &[rt::index(&v_names, &V::Int(0))?, rt::k(K + 21).clone()], &[])?)?, &rt::g_checked(n::G_FLOP_WORDS, "FLOP_WORDS")?)?, &rt::g_checked(n::G_KEEP_TECHNIQUE, "KEEP_TECHNIQUE")?)?, &rt::method(&rt::g_checked(n::G_ROW_STAND_DOWN, "ROW_STAND_DOWN")?, "get", &[rt::index(&v_names, &V::Int(0))?, rt::k(K + 21).clone()], &[])?)?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    }
l128 }))?, &V::list({ let mut l133: Vec<V> = Vec::new();
    for x134 in rt::iter(&rt::g_checked(n::G_ROWS, "ROWS")?)? {
    let u135 = rt::unpack(&x134, 2)?;
    let v_names = u135[0].clone();
    let v__reply = u135[1].clone();
    if !rt::contains(&rt::g_checked(n::G_FIX_FIRST, "FIX_FIRST")?, &rt::index(&v_names, &V::Int(0))?)? { continue; }
    l133.push(crate::knowledge::lookup::entry(&[rt::rem(rt::k(K + 149 /* keep-%s-limp */), &rt::index(&v_names, &V::Int(0))?)?, V::tuple(vec![v_names.clone(), rt::g_checked(n::G_FLOP_WORDS, "FLOP_WORDS")?]), rt::index(&rt::g_checked(n::G_FIX_FIRST, "FIX_FIRST")?, &rt::index(&v_names, &V::Int(0))?)?, rt::g_checked(n::G__STAND_DOWN, "_STAND_DOWN")?, V::Int(2), rt::g_checked(n::G_FLOP_WORDS, "FLOP_WORDS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    }
l133 }))?, &V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 150 /* keep-mushroom-slimy */).clone(), rt::k(K + 151).clone(), rt::g(n::G__slimy_mushrooms), rt::k(K + 152).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 153 /* guacamole-browns */).clone(), rt::k(K + 154).clone(), rt::k(K + 155).clone(), rt::k(K + 156).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]))?);
    rt::gset(n::G_CUT_WORDS, rt::k(K + 157).clone());
    rt::gset(n::G_CUT_OUT_FOR, rt::pattern(rt::k(K + 158 /* \\bcut out (?:for|to)\\b */), &V::Int(2))?);
    rt::gset(n::G__cut_out_for_is_an_aptitude, rt::def(&SIG__cut_out_for_is_an_aptitude, vec![], self::_cut_out_for_is_an_aptitude));
    rt::gset(n::G_WHEN_WORDS, rt::k(K + 159).clone());
    rt::gset(n::G_THAW_WORDS, rt::k(K + 160).clone());
    rt::gset(n::G_REFREEZE_WORDS, rt::k(K + 161).clone());
    rt::gset(n::G_TIMES_A_THAW, rt::pattern(rt::k(K + 162 /* \\b(?:defrost|thaw)\\w*\\b */), &V::Int(2))?);
    rt::gset(n::G_ASKS_HOW_LONG, rt::pattern(rt::k(K + 163 /* \\bhow (?:long|many (?:hours|minutes|days)|soon)\\b */), &V::Int(2))?);
    rt::gset(n::G__a_thaw_that_is_a_job, rt::def(&SIG__a_thaw_that_is_a_job, vec![], self::_a_thaw_that_is_a_job));
    rt::gset(n::G_COLD_NOT, rt::k(K + 164).clone());
    rt::gset(n::G_COLD_REPLIES, rt::k(K + 165).clone());
    rt::gset(n::G_CHEESE_NAMES, rt::k(K + 166).clone());
    rt::gset(n::G_STORE_ASKS, rt::k(K + 167).clone());
    rt::gset(n::G_MOULD_WORDS, rt::k(K + 168).clone());
    rt::gset(n::G_SOFT_CHEESES, rt::k(K + 169).clone());
    rt::gset(n::G_BLUE_CHEESES, rt::k(K + 170).clone());
    rt::gset(n::G__cheese_mould, rt::def(&SIG__cheese_mould, vec![], self::_cheese_mould));
    Ok(())
}

fn init_2() -> R<()> {
    let mut y136 = rt::g_checked(n::G_ENTRIES, "ENTRIES")?;
    let z136 = V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 171 /* cold-cut */).clone(), V::tuple(vec![rt::g_checked(n::G_CUT_WORDS, "CUT_WORDS")?, rt::g_checked(n::G_WHEN_WORDS, "WHEN_WORDS")?]), rt::index(&rt::g_checked(n::G_COLD_REPLIES, "COLD_REPLIES")?, rt::k(K + 172 /* cut */))?, rt::g_checked(n::G_COLD_NOT, "COLD_NOT")?, V::Int(2), rt::g_checked(n::G_CUT_WORDS, "CUT_WORDS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok(V::Bool(!rt::truthy(&self::_cut_out_for_is_an_aptitude(&[v_understood.clone()])?)))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 173 /* cold-thawed */).clone(), V::tuple(vec![rt::g_checked(n::G_THAW_WORDS, "THAW_WORDS")?, rt::add(&rt::g_checked(n::G_WHEN_WORDS, "WHEN_WORDS")?, rt::k(K + 174))?]), rt::index(&rt::g_checked(n::G_COLD_REPLIES, "COLD_REPLIES")?, rt::k(K + 175 /* thawed */))?, rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_COLD_NOT, "COLD_NOT")?, rt::k(K + 176))?, &rt::g_checked(n::G_REFREEZE_WORDS, "REFREEZE_WORDS")?)?, rt::k(K + 177))?, V::Int(5), rt::g_checked(n::G_THAW_WORDS, "THAW_WORDS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok(V::Bool(!rt::truthy(&self::_a_thaw_that_is_a_job(&[v_understood.clone()])?)))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 178 /* soggy-from-the-freezer */).clone(), rt::k(K + 179).clone(), rt::index(&rt::g_checked(n::G_COLD_REPLIES, "COLD_REPLIES")?, rt::k(K + 175 /* thawed */))?, rt::k(K + 180).clone(), V::Int(4), rt::k(K + 181).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 182 /* cold-kept-shut */).clone(), rt::k(K + 183).clone(), rt::index(&rt::g_checked(n::G_COLD_REPLIES, "COLD_REPLIES")?, rt::k(K + 172 /* cut */))?, rt::add(&rt::g_checked(n::G_COLD_NOT, "COLD_NOT")?, rt::k(K + 184))?, V::Int(4), rt::k(K + 185).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 186 /* cold-door-open */).clone(), rt::k(K + 187).clone(), rt::k(K + 188).clone(), rt::add(&rt::add(&rt::g_checked(n::G_COLD_NOT, "COLD_NOT")?, rt::k(K + 189))?, &rt::g_checked(n::G_REFREEZE_WORDS, "REFREEZE_WORDS")?)?, V::Int(3), rt::k(K + 190).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 191 /* cold-clear-out */).clone(), rt::k(K + 192).clone(), rt::index(&rt::g_checked(n::G_COLD_REPLIES, "COLD_REPLIES")?, rt::k(K + 175 /* thawed */))?, rt::g_checked(n::G_COLD_NOT, "COLD_NOT")?, V::Int(3), rt::k(K + 193).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 194 /* cold-fridge */).clone(), V::tuple(vec![rt::k(K + 195).clone(), rt::add(&rt::g_checked(n::G_WHEN_WORDS, "WHEN_WORDS")?, rt::k(K + 196))?]), rt::index(&rt::g_checked(n::G_COLD_REPLIES, "COLD_REPLIES")?, rt::k(K + 197 /* fridge */))?, rt::add(&rt::g_checked(n::G_COLD_NOT, "COLD_NOT")?, rt::k(K + 198))?, V::Int(5), rt::add(&rt::g_checked(n::G_CUT_WORDS, "CUT_WORDS")?, rt::k(K + 199))?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 200 /* cold-ice-cream */).clone(), V::tuple(vec![rt::k(K + 201).clone(), rt::add(&rt::add(&rt::g_checked(n::G_THAW_WORDS, "THAW_WORDS")?, &rt::g_checked(n::G_REFREEZE_WORDS, "REFREEZE_WORDS")?)?, rt::k(K + 202))?]), rt::index(&rt::g_checked(n::G_COLD_REPLIES, "COLD_REPLIES")?, rt::k(K + 203 /* icecream */))?, rt::g_checked(n::G_COLD_NOT, "COLD_NOT")?, V::Int(4), rt::k(K + 204).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]);
    rt::iadd(&mut y136, &z136)?;
    rt::gset(n::G_ENTRIES, y136);
    rt::gset(n::G_UNDER_RIPE, rt::k(K + 205).clone());
    rt::gset(n::G_RIPEN_WORDS, rt::add(&rt::g_checked(n::G_UNDER_RIPE, "UNDER_RIPE")?, rt::k(K + 206))?);
    rt::gset(n::G_RIPEN_TABLE, rt::k(K + 207).clone());
    rt::gset(n::G_KEEP_ASKS, rt::k(K + 208).clone());
    rt::gset(n::G_RIPEN_ASKS, rt::add(&rt::g_checked(n::G_UNDER_RIPE, "UNDER_RIPE")?, rt::k(K + 209))?);
    rt::gset(n::G_TELL_ASKS, rt::k(K + 210).clone());
    rt::gset(n::G_RIPEN_ASIDE, rt::k(K + 211).clone());
    rt::gset(n::G__ripen_lead, rt::def(&SIG__ripen_lead, vec![], self::_ripen_lead));
    rt::gset(n::G__ripens, rt::def(&SIG__ripens, vec![], self::_ripens));
    let mut y137 = rt::g_checked(n::G_ENTRIES, "ENTRIES")?;
    let z137 = V::list({ let mut l138: Vec<V> = Vec::new();
    for x139 in rt::iter(&rt::g_checked(n::G_RIPEN_TABLE, "RIPEN_TABLE")?)? {
    let u140 = rt::unpack(&x139, 4)?;
    let v_names = u140[0].clone();
    let v_test = u140[1].clone();
    let v_trick = u140[2].clone();
    let v_keep = u140[3].clone();
    l138.push(crate::knowledge::lookup::entry(&[rt::rem(rt::k(K + 212 /* ripen-%s */), &rt::index(&v_names, &V::Int(0))?)?, V::tuple(vec![v_names.clone(), rt::add(&rt::b(B::tuple, &[rt::g_checked(n::G_KEEPING_KEY, "KEEPING_KEY")?], &[])?, &rt::g_checked(n::G_RIPEN_WORDS, "RIPEN_WORDS")?)?]), self::_ripens(&[v_test.clone(), v_trick.clone(), v_keep.clone()])?, rt::add(&rt::g_checked(n::G__STAND_DOWN, "_STAND_DOWN")?, &rt::g_checked(n::G_RIPEN_ASIDE, "RIPEN_ASIDE")?)?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    }
l138 });
    rt::iadd(&mut y137, &z137)?;
    rt::gset(n::G_ENTRIES, y137);
    rt::gset(n::G_UNRIPE_STATED, rt::add(&rt::g_checked(n::G_UNDER_RIPE, "UNDER_RIPE")?, rt::k(K + 213))?);
    rt::gset(n::G__RIPEN_ASIDE_KEEPING, rt::k(K + 214).clone());
    rt::gset(n::G__STAND_DOWN_HARD, V::tuple({ let mut l141: Vec<V> = Vec::new();
    for x142 in rt::iter(&rt::g_checked(n::G__STAND_DOWN, "_STAND_DOWN")?)? {
    let v_word = x142;
    if !!{ let mut r143 = false;
    'g143: for x144 in rt::iter(&rt::g_checked(n::G_DISH_ASK, "DISH_ASK")?)? {
    let v_dish = x144;
    if (rt::contains(&v_word, &v_dish)? || rt::contains(&v_dish, &v_word)?) { r143 = true; break 'g143; }
    }
r143 } { continue; }
    l141.push(v_word.clone());
    }
l141 }));
    rt::gset(n::G__ripen_haystack, rt::def(&SIG__ripen_haystack, vec![], self::_ripen_haystack));
    rt::gset(n::G__ripen_row_for, rt::def(&SIG__ripen_row_for, vec![], self::_ripen_row_for));
    rt::gset(n::G__ripen_from_the_chat, rt::def(&SIG__ripen_from_the_chat, vec![], self::_ripen_from_the_chat));
    let mut y145 = rt::g_checked(n::G_ENTRIES, "ENTRIES")?;
    let z145 = V::list({ let mut l146: Vec<V> = Vec::new();
    for x147 in rt::iter(&rt::g_checked(n::G_RIPEN_TABLE, "RIPEN_TABLE")?)? {
    let u148 = rt::unpack(&x147, 4)?;
    let v_names = u148[0].clone();
    let v_test = u148[1].clone();
    let v_trick = u148[2].clone();
    let v_keep = u148[3].clone();
    l146.push(crate::knowledge::lookup::entry(&[rt::rem(rt::k(K + 215 /* ripen-stated-%s */), &rt::index(&v_names, &V::Int(0))?)?, V::tuple(vec![v_names.clone(), rt::g_checked(n::G_UNRIPE_STATED, "UNRIPE_STATED")?]), self::_ripens(&[v_test.clone(), v_trick.clone(), v_keep.clone()])?, rt::add(&rt::g_checked(n::G__STAND_DOWN_HARD, "_STAND_DOWN_HARD")?, &rt::g_checked(n::G__RIPEN_ASIDE_KEEPING, "_RIPEN_ASIDE_KEEPING")?)?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    }
l146 });
    rt::iadd(&mut y145, &z145)?;
    rt::gset(n::G_ENTRIES, y145);
    rt::gset(n::G__NOT_A_FRUIT, rt::k(K + 216).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 217 /* ripen-from-the-chat */).clone(), rt::k(K + 218).clone(), rt::g(n::G__ripen_from_the_chat), rt::add(rt::k(K + 219), &rt::g_checked(n::G__NOT_A_FRUIT, "_NOT_A_FRUIT")?)?, V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

fn init_3() -> R<()> {
    let mut y149 = rt::g_checked(n::G_ENTRIES, "ENTRIES")?;
    let z149 = V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 220 /* cheese-store-by-name */).clone(), V::tuple(vec![rt::g_checked(n::G_CHEESE_NAMES, "CHEESE_NAMES")?, rt::g_checked(n::G_STORE_ASKS, "STORE_ASKS")?]), rt::k(K + 221).clone(), rt::add(rt::k(K + 222), &rt::g_checked(n::G_MOULD_WORDS, "MOULD_WORDS")?)?, V::Int(2), rt::g_checked(n::G_STORE_ASKS, "STORE_ASKS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 223 /* cheese-mould-by-name */).clone(), V::tuple(vec![rt::add(&rt::add(&rt::g_checked(n::G_CHEESE_NAMES, "CHEESE_NAMES")?, &rt::g_checked(n::G_SOFT_CHEESES, "SOFT_CHEESES")?)?, &rt::g_checked(n::G_BLUE_CHEESES, "BLUE_CHEESES")?)?, rt::add(&rt::g_checked(n::G_MOULD_WORDS, "MOULD_WORDS")?, rt::k(K + 224))?]), rt::g(n::G__cheese_mould), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(3), rt::g_checked(n::G_MOULD_WORDS, "MOULD_WORDS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 225 /* pasta-sauce-keep */).clone(), V::tuple(vec![rt::g_checked(n::G_PASTA_SAUCE_WORDS, "PASTA_SAUCE_WORDS")?, rt::g_checked(n::G_SAUCE_KEEPING_WORDS, "SAUCE_KEEPING_WORDS")?]), rt::g(n::G__pasta_sauce_keep), rt::k(K + 226).clone(), V::Int(2), rt::g_checked(n::G_SAUCE_KEEPING_WORDS, "SAUCE_KEEPING_WORDS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 227 /* storecupboard-keep */).clone(), V::tuple(vec![rt::g_checked(n::G_SC_KEEP_NAMES, "SC_KEEP_NAMES")?, rt::g_checked(n::G_SC_KEEP_ASKS, "SC_KEEP_ASKS")?]), rt::g(n::G__storecupboard_keep), rt::g_checked(n::G_SC_KEEP_AVOID, "SC_KEEP_AVOID")?, V::Int(1), rt::g_checked(n::G_SC_KEEP_ASKS, "SC_KEEP_ASKS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 228 /* jam-mould */).clone(), rt::k(K + 229).clone(), rt::k(K + 230).clone(), rt::k(K + 231).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]);
    rt::iadd(&mut y149, &z149)?;
    rt::gset(n::G_ENTRIES, y149);
    rt::gset(n::G__CRUNCH_FOODS, rt::k(K + 232).clone());
    rt::gset(n::G__CRUNCH_STATE, rt::k(K + 233).clone());
    rt::gset(n::G__CRUNCH_OWN, rt::k(K + 234).clone());
    rt::gset(n::G__CRUNCH_VERDICT, rt::k(K + 235).clone());
    rt::gset(n::G__CRUNCH_FIX, rt::k(K + 236).clone());
    rt::gset(n::G__CRUNCH_KEEP, rt::k(K + 237).clone());
    rt::gset(n::G__YOGHURT_WHEY, rt::k(K + 238).clone());
    rt::gset(n::G__YOGHURT_FIX, rt::k(K + 239).clone());
    rt::gset(n::G__SALT_CLUMPS, rt::k(K + 240).clone());
    rt::gset(n::G__FLOUR_LUMPS, rt::k(K + 241).clone());
    rt::gset(n::G__FLOUR_MITES, rt::k(K + 242).clone());
    rt::gset(n::G__said_anything, rt::def(&SIG__said_anything, vec![], self::_said_anything));
    rt::gset(n::G__CRUNCH_SAFE, rt::k(K + 243).clone());
    rt::gset(n::G__crunch_reply, rt::def(&SIG__crunch_reply, vec![], self::_crunch_reply));
    rt::gset(n::G__yoghurt_reply, rt::def(&SIG__yoghurt_reply, vec![], self::_yoghurt_reply));
    rt::gset(n::G__flour_reply, rt::def(&SIG__flour_reply, vec![], self::_flour_reply));
    rt::gset(n::G__STATE_NOT_FOOD, rt::add(&rt::g_checked(n::G_KEEP_NOT_KEEPING, "KEEP_NOT_KEEPING")?, rt::k(K + 244))?);
    let mut y150 = rt::g_checked(n::G_ENTRIES, "ENTRIES")?;
    let z150 = V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 245 /* keep-crunch-gone */).clone(), V::tuple(vec![rt::g_checked(n::G__CRUNCH_FOODS, "_CRUNCH_FOODS")?, rt::g_checked(n::G__CRUNCH_STATE, "_CRUNCH_STATE")?]), rt::g(n::G__crunch_reply), rt::add(&rt::g_checked(n::G__STATE_NOT_FOOD, "_STATE_NOT_FOOD")?, rt::k(K + 246))?, V::Int(2), rt::k(K + 247).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 248 /* keep-crunch-fresh */).clone(), V::tuple(vec![rt::g_checked(n::G__CRUNCH_OWN, "_CRUNCH_OWN")?, rt::k(K + 249).clone()]), rt::add(&rt::add(&rt::g_checked(n::G__CRUNCH_KEEP, "_CRUNCH_KEEP")?, rt::k(K + 0 /*   */))?, &rt::g_checked(n::G__CRUNCH_FIX, "_CRUNCH_FIX")?)?, rt::add(&rt::g_checked(n::G__STATE_NOT_FOOD, "_STATE_NOT_FOOD")?, rt::k(K + 250))?, V::Int(2), rt::k(K + 251).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 252 /* keep-yoghurt-whey */).clone(), rt::k(K + 253).clone(), rt::g(n::G__yoghurt_reply), rt::add(&rt::g_checked(n::G__STATE_NOT_FOOD, "_STATE_NOT_FOOD")?, rt::k(K + 254))?, V::Int(2), rt::k(K + 255).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 256 /* keep-salt-clumps */).clone(), rt::k(K + 257).clone(), rt::g_checked(n::G__SALT_CLUMPS, "_SALT_CLUMPS")?, rt::add(&rt::g_checked(n::G_KEEP_NOT_KEEPING, "KEEP_NOT_KEEPING")?, rt::k(K + 258))?, V::Int(2), rt::k(K + 259).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 260 /* keep-flour-lumps */).clone(), rt::k(K + 261).clone(), rt::g(n::G__flour_reply), rt::add(&rt::g_checked(n::G_KEEP_NOT_KEEPING, "KEEP_NOT_KEEPING")?, rt::k(K + 262))?, V::Int(2), rt::k(K + 263).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?]);
    rt::iadd(&mut y150, &z150)?;
    rt::gset(n::G_ENTRIES, y150);
    rt::gset(n::G_OFF_BERRIES, rt::k(K + 264).clone());
    rt::gset(n::G_OFF_LEAVES, rt::k(K + 265).clone());
    rt::gset(n::G_OFF_SOFT, rt::k(K + 266).clone());
    rt::gset(n::G_OFF_CITRUS, rt::k(K + 267).clone());
    rt::gset(n::G_OFF_FIRM, rt::k(K + 268).clone());
    rt::gset(n::G_OFF_ANY, rt::k(K + 269).clone());
    rt::gset(n::G_OFF_WORDS, rt::k(K + 270).clone());
    rt::gset(n::G_OFF_AVOID, rt::k(K + 271).clone());
    rt::gset(n::G_OFF_NAMES, rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_OFF_BERRIES, "OFF_BERRIES")?, &rt::g_checked(n::G_OFF_LEAVES, "OFF_LEAVES")?)?, &rt::g_checked(n::G_OFF_CITRUS, "OFF_CITRUS")?)?, &rt::g_checked(n::G_OFF_SOFT, "OFF_SOFT")?)?, &rt::g_checked(n::G_OFF_FIRM, "OFF_FIRM")?)?, &rt::g_checked(n::G_OFF_ANY, "OFF_ANY")?)?);
    rt::gset(n::G__produce_is_named, rt::def(&SIG__produce_is_named, vec![], self::_produce_is_named));
    rt::gset(n::G__OFF_GROUP_WORDS, rt::b(B::frozenset, &[rt::k(K + 272).clone()], &[])?);
    rt::gset(n::G__off_one, rt::def(&SIG__off_one, vec![], self::_off_one));
    rt::gset(n::G__produce_gone_off, rt::def(&SIG__produce_gone_off, vec![], self::_produce_gone_off));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 273 /* produce-gone-off */).clone(), V::tuple(vec![rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_OFF_BERRIES, "OFF_BERRIES")?, &rt::g_checked(n::G_OFF_LEAVES, "OFF_LEAVES")?)?, &rt::g_checked(n::G_OFF_CITRUS, "OFF_CITRUS")?)?, &rt::g_checked(n::G_OFF_SOFT, "OFF_SOFT")?)?, &rt::g_checked(n::G_OFF_FIRM, "OFF_FIRM")?)?, &rt::g_checked(n::G_OFF_ANY, "OFF_ANY")?)?, rt::g_checked(n::G_OFF_WORDS, "OFF_WORDS")?]), rt::g(n::G__produce_gone_off), rt::g_checked(n::G_OFF_AVOID, "OFF_AVOID")?, V::Int(4), rt::g_checked(n::G_OFF_WORDS, "OFF_WORDS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__produce_is_named), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 274 /* freeze-sweet */).clone(), V::tuple(vec![rt::g_checked(n::G_FREEZE_SWEET_NAMES, "FREEZE_SWEET_NAMES")?, rt::g_checked(n::G_FREEZE_WORDS, "FREEZE_WORDS")?]), rt::g(n::G__freeze_a_sweet), rt::g_checked(n::G_FREEZE_SWEET_AVOID, "FREEZE_SWEET_AVOID")?, V::Int(3), rt::g_checked(n::G_FREEZE_SWEET_NAMES, "FREEZE_SWEET_NAMES")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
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
